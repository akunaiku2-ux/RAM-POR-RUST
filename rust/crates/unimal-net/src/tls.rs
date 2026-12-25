//! Satu-satunya tempat pembuatan klien HTTP dan konfigurasi TLS.
//!
//! `reqwest` 0.13 memakai `rustls-platform-verifier` secara bawaan, yang di Android
//! membutuhkan JNI. Karena itu setiap klien diberi konfigurasi `rustls` sendiri
//! dengan akar `webpki-roots`, sesuai ADR-0002 (CORE-HC-06).

use std::sync::Arc;

use crate::error::NetError;

/// User agent sopan untuk seluruh klien.
pub const USER_AGENT: &str = "UnimalOne/1.0 (+unofficial-student-companion; polite-oai-harvester)";

/// Konfigurasi TLS murni Rust dengan akar Mozilla tertanam.
///
/// Provider `ring` dipilih (bukan `aws-lc-rs`) agar build Android arm64 tidak
/// memerlukan CMake/toolchain C tambahan. `default_provider()` di-deprecate
/// rustls 0.23.48 hanya karena belum membawa algoritme pasca-kuantum; untuk
/// klien kampus itu trade-off yang diterima dan dicatat di ADR-0002.
pub fn tls_config() -> Result<rustls::ClientConfig, NetError> {
    let roots = rustls::RootCertStore {
        roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
    };
    #[allow(deprecated)]
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let config = rustls::ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(|_| NetError::Tls)?
        .with_root_certificates(roots)
        .with_no_client_auth();
    Ok(config)
}

/// Builder dasar: TLS prakonfigurasi, user agent, timeout konservatif.
pub fn builder() -> Result<reqwest::ClientBuilder, NetError> {
    Ok(reqwest::Client::builder()
        .tls_backend_preconfigured(tls_config()?)
        .user_agent(USER_AGENT)
        .connect_timeout(std::time::Duration::from_secs(10))
        .timeout(std::time::Duration::from_secs(60))
        .redirect(reqwest::redirect::Policy::none()))
}

/// Klien dasar tanpa cookie jar.
pub fn base_client() -> Result<reqwest::Client, NetError> {
    builder()?.build().map_err(|_| NetError::ClientBuild)
}
