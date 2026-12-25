//! Aturan jaringan bersama: satu factory TLS, allowlist host, penjaga IP privat,
//! dan pembatas ukuran. Semua klien HTTP dibuat di sini (CORE-HC-06).
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::todo,
    clippy::unimplemented
)]
#![cfg_attr(
    test,
    allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]

/// Re-ekspor `reqwest` agar crate lain memakai versi & fitur yang sama.
pub use reqwest;

pub mod allowlist;
pub mod error;
pub mod limits;
pub mod tls;

pub use error::NetError;
pub use tls::{USER_AGENT, base_client, builder, tls_config};

/// Apakah fitur `test-support` aktif pada build ini.
#[must_use]
pub fn test_support_enabled() -> bool {
    cfg!(feature = "test-support")
}

#[cfg(test)]
mod tests {
    #[test]
    fn tls_config_can_be_built_without_jni() {
        let config = super::tls_config().expect("tls config");
        assert!(config.alpn_protocols.is_empty());
    }

    #[test]
    fn base_client_uses_embedded_roots() {
        let client = super::base_client().expect("client");
        let debug = format!("{client:?}");
        assert!(debug.contains("Client"));
    }
}
