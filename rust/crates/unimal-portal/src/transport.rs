//! HTTPS-first probe dan penjaga keamanan transport Portal.

use std::sync::Arc;
use unimal_net::reqwest;

use unimal_model::PortalTransportStatus;
use unimal_net::allowlist::{HostAllowlist, PORTAL_HOST, SchemePolicy, validate_url};

use crate::error::PortalError;

/// Base URL Portal (HTTP polos menurut verifikasi Desember 2026).
pub const PORTAL_BASE_HTTP: &str = "http://portal.unimal.ac.id/";
/// Base URL Portal via HTTPS (diprobe lebih dulu).
pub const PORTAL_BASE_HTTPS: &str = "https://portal.unimal.ac.id/";
/// Teks peringatan rujukan untuk UI.
pub const INSECURE_WARNING: &str = "Koneksi ke Portal tidak terenkripsi. Orang lain di jaringan yang sama dapat melihat username dan password Anda. Gunakan data seluler pribadi dan hindari Wi-Fi publik.";

/// Kebijakan transport Portal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransportPolicy {
    pub allow_insecure_http: bool,
}

impl Default for TransportPolicy {
    fn default() -> Self {
        Self {
            allow_insecure_http: false,
        }
    }
}

impl TransportPolicy {
    /// Allowlist Portal (cookie & redirect tidak boleh keluar host).
    #[must_use]
    pub fn allowlist() -> HostAllowlist {
        HostAllowlist::portal_only()
    }

    /// Validasi URL tujuan sebelum dipakai.
    pub fn validate(&self, raw: &str) -> Result<url::Url, PortalError> {
        let policy = SchemePolicy::AllowInsecureIfConsented {
            consent: self.allow_insecure_http,
        };
        let url = validate_url(&self.resolve(raw), &Self::allowlist(), policy)?;
        Ok(url)
    }

    /// URL relatif diselesaikan terhadap base Portal.
    #[must_use]
    pub fn resolve(&self, raw: &str) -> String {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return PORTAL_BASE_HTTPS.to_owned();
        }
        if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
            return trimmed.to_owned();
        }
        format!("{PORTAL_BASE_HTTPS}{}", trimmed.trim_start_matches('/'))
    }

    /// Apakah hasil probe boleh dipakai untuk login.
    pub fn login_base(&self, status: PortalTransportStatus) -> Result<&'static str, PortalError> {
        match status {
            PortalTransportStatus::HttpsAvailable => Ok(PORTAL_BASE_HTTPS),
            PortalTransportStatus::HttpOnlyAvailable { .. } => {
                if self.allow_insecure_http {
                    Ok(PORTAL_BASE_HTTP)
                } else {
                    Err(PortalError::InsecureHttpNotAllowed)
                }
            }
            PortalTransportStatus::Unreachable => {
                Err(PortalError::Net(unimal_net::NetError::Transport {
                    code: "portal-unreachable".to_owned(),
                    retryable: true,
                }))
            }
        }
    }
}

/// Hasil satu probe (disederhanakan agar dapat diuji tanpa jaringan).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProbeResult {
    /// Host menjawab dengan status HTTP yang diterima.
    Reachable { tls_ok: bool },
    /// Tidak ada jawaban.
    Unreachable,
}

/// Keputusan transport murni dari dua hasil probe.
#[must_use]
pub fn decide_transport(https: ProbeResult, http: ProbeResult) -> PortalTransportStatus {
    match (https, http) {
        (ProbeResult::Reachable { tls_ok: true }, _) => PortalTransportStatus::HttpsAvailable,
        (ProbeResult::Reachable { tls_ok: false }, _) => {
            PortalTransportStatus::HttpOnlyAvailable { tls_failure: true }
        }
        (_, ProbeResult::Reachable { .. }) => {
            PortalTransportStatus::HttpOnlyAvailable { tls_failure: false }
        }
        _ => PortalTransportStatus::Unreachable,
    }
}

/// Klien probe HTTPS-first yang sebenarnya.
pub struct PortalProber {
    client: reqwest::Client,
}

impl PortalProber {
    /// Membangun prober dengan klien TLS bersama.
    pub fn new() -> Result<Self, PortalError> {
        Ok(Self {
            client: unimal_net::base_client()?,
        })
    }

    /// Probe GET tanpa kredensial dan tanpa cookie.
    pub async fn probe(&self, url: &str, timeout_secs: u64) -> ProbeResult {
        let request = self
            .client
            .get(url)
            .timeout(std::time::Duration::from_secs(timeout_secs));
        match request.send().await {
            Ok(response) => {
                let tls_ok = url.starts_with("https://") && response.status().is_success();
                ProbeResult::Reachable { tls_ok }
            }
            Err(_) => ProbeResult::Unreachable,
        }
    }

    /// Probe lengkap: HTTPS dahulu, HTTP hanya untuk diagnosis.
    pub async fn probe_transport(&self) -> PortalTransportStatus {
        let https = self.probe(PORTAL_BASE_HTTPS, 6).await;
        if matches!(https, ProbeResult::Reachable { tls_ok: true }) {
            return PortalTransportStatus::HttpsAvailable;
        }
        let http = self.probe(PORTAL_BASE_HTTP, 6).await;
        decide_transport(https, http)
    }
}

/// Klien bersama untuk sesi Portal (cookie jar di memori).
pub fn session_client(allow_insecure_http: bool) -> Result<reqwest::Client, PortalError> {
    let builder = unimal_net::builder()?;
    let builder = builder
        .cookie_store(true)
        .pool_max_idle_per_host(2)
        .redirect(reqwest::redirect::Policy::custom(move |attempt| {
            if attempt.previous().len() > 3 {
                return attempt.stop();
            }
            let host = attempt.url().host_str().unwrap_or_default();
            let same_origin = host.eq_ignore_ascii_case(PORTAL_HOST);
            let scheme_ok = attempt.url().scheme() == "https"
                || (allow_insecure_http && attempt.url().scheme() == "http");
            if same_origin && scheme_ok {
                attempt.follow()
            } else {
                attempt.stop()
            }
        }));
    builder
        .build()
        .map_err(|_| PortalError::Net(unimal_net::NetError::ClientBuild))
}

/// Alias tipe untuk klien yang dibagi antar komponen.
pub type SharedClient = Arc<reqwest::Client>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn https_is_preferred() {
        assert_eq!(
            decide_transport(
                ProbeResult::Reachable { tls_ok: true },
                ProbeResult::Reachable { tls_ok: true }
            ),
            PortalTransportStatus::HttpsAvailable
        );
    }

    #[test]
    fn tls_failure_is_reported_explicitly() {
        assert_eq!(
            decide_transport(
                ProbeResult::Reachable { tls_ok: false },
                ProbeResult::Reachable { tls_ok: false }
            ),
            PortalTransportStatus::HttpOnlyAvailable { tls_failure: true }
        );
    }

    #[test]
    fn http_only_without_tls_failure() {
        assert_eq!(
            decide_transport(
                ProbeResult::Unreachable,
                ProbeResult::Reachable { tls_ok: false }
            ),
            PortalTransportStatus::HttpOnlyAvailable { tls_failure: false }
        );
    }

    #[test]
    fn unreachable_is_reported() {
        assert_eq!(
            decide_transport(ProbeResult::Unreachable, ProbeResult::Unreachable),
            PortalTransportStatus::Unreachable
        );
    }

    #[test]
    fn pt01_insecure_http_requires_consent() {
        let policy = TransportPolicy::default();
        let status = PortalTransportStatus::HttpOnlyAvailable { tls_failure: true };
        assert!(matches!(
            policy.login_base(status),
            Err(PortalError::InsecureHttpNotAllowed)
        ));
        assert!(policy.validate("http://portal.unimal.ac.id/login").is_err());
        let consenting = TransportPolicy {
            allow_insecure_http: true,
        };
        assert_eq!(
            consenting.login_base(status).expect("boleh"),
            PORTAL_BASE_HTTP
        );
        assert!(
            consenting
                .validate("http://portal.unimal.ac.id/login")
                .is_ok()
        );
    }

    #[test]
    fn pt02_other_hosts_are_rejected() {
        let policy = TransportPolicy {
            allow_insecure_http: true,
        };
        assert!(policy.validate("https://evil.example/login").is_err());
        assert!(
            policy
                .validate("https://portal.unimal.ac.id.evil.example/")
                .is_err()
        );
        assert!(policy.validate("/akademik/jadwal").is_ok());
    }

    #[test]
    fn https_always_wins_even_with_consent() {
        let policy = TransportPolicy {
            allow_insecure_http: true,
        };
        assert_eq!(
            policy
                .login_base(PortalTransportStatus::HttpsAvailable)
                .expect("https"),
            PORTAL_BASE_HTTPS
        );
    }
}
