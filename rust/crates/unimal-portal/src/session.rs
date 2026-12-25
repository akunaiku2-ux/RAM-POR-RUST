//! Sesi Portal: kredensial di memori, cookie jar di memori, tanpa penyimpanan password.

use std::sync::Arc;

use unimal_model::PortalTransportStatus;
use zeroize::Zeroizing;

use crate::BoxFuture;
use crate::error::PortalError;
use crate::selectors::LoadedProfile;
use crate::transport::TransportPolicy;

/// Batas kegagalan sebelum jeda 5 menit (mencegah penguncian akun).
pub const MAX_LOGIN_FAILURES: u32 = 3;
/// Jeda setelah terlalu banyak kegagalan.
pub const LOGIN_COOLDOWN_MS: i64 = 5 * 60 * 1_000;
/// Jeda minimum antar permintaan halaman data.
pub const MIN_PAGE_DELAY_MS: u64 = 1_000;

/// Respons HTTP sederhana untuk sesi Portal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PortalResponse {
    pub status: u16,
    pub body: String,
}

/// Transport HTTP yang dapat diganti pada tes.
pub trait PortalHttp: Send + Sync {
    /// GET satu halaman.
    fn get(&self, url: String) -> BoxFuture<Result<PortalResponse, PortalError>>;
    /// POST form satu halaman.
    fn post_form(
        &self,
        url: String,
        fields: Vec<(String, String)>,
    ) -> BoxFuture<Result<PortalResponse, PortalError>>;
}

/// Kredensial yang langsung di-zeroize setelah dipakai.
#[derive(Debug)]
pub struct Credentials {
    pub username: Zeroizing<String>,
    pub password: Zeroizing<String>,
}

impl Credentials {
    /// Membungkus kredensial pengguna.
    #[must_use]
    pub fn new(username: &str, password: &str) -> Self {
        Self {
            username: Zeroizing::new(username.to_owned()),
            password: Zeroizing::new(password.to_owned()),
        }
    }
}

/// Sesi Portal dalam memori (cookie jar tidak pernah ditulis ke disk).
pub struct PortalSession {
    profile: LoadedProfile,
    policy: TransportPolicy,
    http: Arc<dyn PortalHttp>,
    failures: u32,
    cooldown_until_ms: i64,
    logged_in: bool,
}

impl PortalSession {
    /// Membuat sesi baru.
    pub fn new(profile: LoadedProfile, policy: TransportPolicy, http: Arc<dyn PortalHttp>) -> Self {
        Self {
            profile,
            policy,
            http,
            failures: 0,
            cooldown_until_ms: 0,
            logged_in: false,
        }
    }

    /// Profil yang sedang dipakai.
    #[must_use]
    pub fn profile(&self) -> &LoadedProfile {
        &self.profile
    }

    /// Apakah sesi sedang login.
    #[must_use]
    pub fn is_logged_in(&self) -> bool {
        self.logged_in
    }

    /// Menghapus sesi (cookie jar dibuang bersama instance klien).
    pub fn logout(&mut self) {
        self.logged_in = false;
    }

    fn gate(&self, transport: PortalTransportStatus, now_ms: i64) -> Result<String, PortalError> {
        if !self.profile.status.can_parse() {
            return Err(PortalError::SelectorsNotVerified);
        }
        if self.cooldown_until_ms > now_ms {
            let seconds = ((self.cooldown_until_ms - now_ms) / 1_000).max(1);
            return Err(PortalError::LoginCooldown {
                seconds: u32::try_from(seconds).unwrap_or(u32::MAX),
            });
        }
        let base = self.policy.login_base(transport)?;
        Ok(base.to_owned())
    }

    /// Alur login: validasi profil → validasi transport → GET → POST → tentukan hasil.
    pub async fn login(
        &mut self,
        credentials: Credentials,
        transport: PortalTransportStatus,
        now_ms: i64,
    ) -> Result<(), PortalError> {
        let base = self.gate(transport, now_ms)?;
        let login_url = self.policy.resolve(&self.profile.profile.login.submit_url);
        let login_page_url = base;
        // 1. GET halaman login (cookie awal + token CSRF).
        let page = self.http.get(login_page_url).await?;
        if page.status >= 400 {
            return Err(PortalError::UnexpectedPage);
        }
        let mut fields: Vec<(String, String)> = Vec::new();
        if !self.profile.profile.login.username_input.is_empty() {
            fields.push((
                self.profile.profile.login.username_input.clone(),
                credentials.username.to_string(),
            ));
        }
        if !self.profile.profile.login.password_input.is_empty() {
            fields.push((
                self.profile.profile.login.password_input.clone(),
                credentials.password.to_string(),
            ));
        }
        if !self.profile.profile.login.csrf_hidden_input.is_empty() {
            if let Some(token) =
                extract_hidden_value(&page.body, &self.profile.profile.login.csrf_hidden_input)
            {
                fields.push((self.profile.profile.login.csrf_hidden_input.clone(), token));
            }
        }
        // 2. POST form ke URL satu origin yang sudah divalidasi.
        self.policy.validate(&login_url)?;
        let response = self.http.post_form(login_url, fields).await?;
        drop(credentials);
        if response
            .body
            .contains(&self.profile.profile.login.logged_in_marker)
            && !self.profile.profile.login.logged_in_marker.is_empty()
        {
            self.logged_in = true;
            self.failures = 0;
            return Ok(());
        }
        if crate::parser::is_login_page(&self.profile, &response.body) || response.status >= 400 {
            self.failures += 1;
            if self.failures >= MAX_LOGIN_FAILURES {
                self.cooldown_until_ms = now_ms + LOGIN_COOLDOWN_MS;
                self.failures = 0;
            }
            return Err(PortalError::InvalidCredentials);
        }
        Err(PortalError::UnexpectedPage)
    }

    /// Mengambil satu halaman data setelah login.
    pub async fn fetch_page(&self, url: &str) -> Result<PortalResponse, PortalError> {
        if !self.logged_in {
            return Err(PortalError::SessionExpired);
        }
        let validated = self.policy.validate(url)?;
        let response = self.http.get(validated.to_string()).await?;
        if crate::parser::is_login_page(&self.profile, &response.body) {
            return Err(PortalError::SessionExpired);
        }
        Ok(response)
    }
}

fn extract_hidden_value(html: &str, field_name: &str) -> Option<String> {
    let needle = format!("name=\"{field_name}\"");
    let position = html.find(&needle)?;
    let tail = &html[position..];
    let value_position = tail.find("value=\"")?;
    let rest = &tail[value_position + 7..];
    let end = rest.find('"')?;
    Some(rest[..end].to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::selectors::{DEFAULT_PROFILE_TOML, import_profile_toml};
    use std::sync::Mutex;

    /// Log POST: (URL, pasangan field formulir).
    type PostLog = Vec<(String, Vec<(String, String)>)>;

    #[derive(Default)]
    struct FakeHttp {
        gets: Mutex<Vec<String>>,
        posts: Mutex<PostLog>,
        login_body: String,
        data_body: String,
    }

    impl PortalHttp for FakeHttp {
        fn get(&self, url: String) -> BoxFuture<Result<PortalResponse, PortalError>> {
            self.gets.lock().expect("gets").push(url);
            let body = self.login_body.clone();
            Box::pin(std::future::ready(Ok(PortalResponse { status: 200, body })))
        }

        fn post_form(
            &self,
            url: String,
            fields: Vec<(String, String)>,
        ) -> BoxFuture<Result<PortalResponse, PortalError>> {
            self.posts.lock().expect("posts").push((url, fields));
            let body = self.data_body.clone();
            Box::pin(std::future::ready(Ok(PortalResponse { status: 200, body })))
        }
    }

    fn verified_profile() -> LoadedProfile {
        let mut loaded = import_profile_toml(DEFAULT_PROFILE_TOML).expect("impor");
        loaded.profile.login.form_selector = "form#login".to_owned();
        loaded.profile.login.username_input = "username".to_owned();
        loaded.profile.login.password_input = "password".to_owned();
        loaded.profile.login.csrf_hidden_input = "csrf_token".to_owned();
        loaded.profile.login.submit_url = "/login".to_owned();
        loaded.profile.login.logged_in_marker = "Dashboard".to_owned();
        loaded
    }

    fn runtime() -> tokio::runtime::Runtime {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("runtime")
    }

    #[test]
    fn pt03_unverified_profile_sends_nothing() {
        let http = Arc::new(FakeHttp::default());
        let mut session = PortalSession::new(
            LoadedProfile::builtin().expect("builtin"),
            TransportPolicy::default(),
            http.clone(),
        );
        let err = runtime()
            .block_on(session.login(
                Credentials::new("mahasiswa", "rahasia"),
                PortalTransportStatus::HttpsAvailable,
                0,
            ))
            .expect_err("harus ditolak");
        assert!(matches!(err, PortalError::SelectorsNotVerified));
        assert!(http.gets.lock().expect("gets").is_empty());
        assert!(http.posts.lock().expect("posts").is_empty());
    }

    #[test]
    fn pt01_insecure_http_without_consent_sends_no_post() {
        let http = Arc::new(FakeHttp::default());
        let mut session =
            PortalSession::new(verified_profile(), TransportPolicy::default(), http.clone());
        let err = runtime()
            .block_on(session.login(
                Credentials::new("mahasiswa", "rahasia"),
                PortalTransportStatus::HttpOnlyAvailable { tls_failure: true },
                0,
            ))
            .expect_err("harus ditolak");
        assert!(matches!(err, PortalError::InsecureHttpNotAllowed));
        assert!(http.posts.lock().expect("posts").is_empty());
        assert!(http.gets.lock().expect("gets").is_empty());
    }

    #[test]
    fn successful_login_sets_session_and_drops_credentials() {
        let http = Arc::new(FakeHttp {
            login_body:
                "<form id=\"login\"><input type=\"hidden\" name=\"csrf_token\" value=\"abc\"></form>"
                    .to_owned(),
            data_body: "<html>Dashboard mahasiswa</html>".to_owned(),
            ..FakeHttp::default()
        });
        let mut session =
            PortalSession::new(verified_profile(), TransportPolicy::default(), http.clone());
        runtime()
            .block_on(session.login(
                Credentials::new("mahasiswa", "rahasia"),
                PortalTransportStatus::HttpsAvailable,
                0,
            ))
            .expect("login");
        assert!(session.is_logged_in());
        let posts = http.posts.lock().expect("posts").clone();
        assert_eq!(posts.len(), 1);
        assert_eq!(posts[0].0, "https://portal.unimal.ac.id/login");
        let field_names: Vec<String> = posts[0].1.iter().map(|(name, _)| name.clone()).collect();
        assert!(field_names.contains(&"username".to_owned()));
        assert!(field_names.contains(&"csrf_token".to_owned()));
    }

    #[test]
    fn invalid_credentials_trigger_cooldown_after_three_attempts() {
        let http = Arc::new(FakeHttp {
            login_body: "<form id=\"login\"></form>".to_owned(),
            data_body: "<form id=\"login\"></form>".to_owned(),
            ..FakeHttp::default()
        });
        let mut session =
            PortalSession::new(verified_profile(), TransportPolicy::default(), http.clone());
        for attempt in 0..MAX_LOGIN_FAILURES {
            let err = runtime()
                .block_on(session.login(
                    Credentials::new("mahasiswa", "salah"),
                    PortalTransportStatus::HttpsAvailable,
                    i64::from(attempt) * 1_000,
                ))
                .expect_err("gagal");
            assert!(matches!(err, PortalError::InvalidCredentials));
        }
        let err = runtime()
            .block_on(session.login(
                Credentials::new("mahasiswa", "salah"),
                PortalTransportStatus::HttpsAvailable,
                i64::from(MAX_LOGIN_FAILURES) * 1_000,
            ))
            .expect_err("cooldown");
        assert!(matches!(err, PortalError::LoginCooldown { .. }));
    }

    #[test]
    fn data_pages_require_login() {
        let http = Arc::new(FakeHttp::default());
        let session = PortalSession::new(verified_profile(), TransportPolicy::default(), http);
        let err = runtime()
            .block_on(session.fetch_page("/akademik/jadwal"))
            .expect_err("harus login");
        assert!(matches!(err, PortalError::SessionExpired));
    }

    #[test]
    fn hidden_values_are_extracted() {
        let html = "<input type=\"hidden\" name=\"csrf_token\" value=\"xyz123\">";
        assert_eq!(
            extract_hidden_value(html, "csrf_token").as_deref(),
            Some("xyz123")
        );
        assert!(extract_hidden_value(html, "tidak_ada").is_none());
    }
}
