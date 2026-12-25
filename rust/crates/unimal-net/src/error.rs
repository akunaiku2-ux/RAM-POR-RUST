//! Galat jaringan bertipe.

/// Galat pada lapisan jaringan bersama.
#[derive(Debug, thiserror::Error, Clone, PartialEq, Eq)]
pub enum NetError {
    #[error("skema URL tidak diizinkan: {scheme}")]
    SchemeNotAllowed { scheme: String },
    #[error("host tidak ada dalam allowlist: {host}")]
    HostNotAllowed { host: String },
    #[error("URL memuat userinfo (ditolak)")]
    UserInfoPresent,
    #[error("port tidak diizinkan: {port}")]
    PortNotAllowed { port: u16 },
    #[error("host berupa literal IP (ditolak)")]
    IpLiteralHost,
    #[error("alamat privat/loopback diblokir: {addr}")]
    PrivateAddressBlocked { addr: String },
    #[error("koneksi tidak terenkripsi ditolak")]
    InsecureHttpNotAllowed,
    #[error("kemungkinan captive portal Wi-Fi")]
    CaptivePortalSuspected,
    #[error("respons melebihi batas {limit_bytes} byte")]
    TooLarge { limit_bytes: u64 },
    #[error("URL tidak valid: {reason}")]
    InvalidUrl { reason: String },
    #[error("galat TLS")]
    Tls,
    #[error("galat jaringan: {code}")]
    Transport { code: String, retryable: bool },
    #[error("server mengembalikan status {status}")]
    Server { status: u16 },
    #[error("dibatasi server (429/503), tunggu {retry_after_secs:?} detik")]
    RateLimited { retry_after_secs: Option<u32> },
    #[error("gagal membangun klien HTTP")]
    ClientBuild,
}

impl NetError {
    /// Kode stabil untuk UI.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            NetError::SchemeNotAllowed { .. }
            | NetError::HostNotAllowed { .. }
            | NetError::UserInfoPresent
            | NetError::PortNotAllowed { .. }
            | NetError::IpLiteralHost
            | NetError::PrivateAddressBlocked { .. } => "E_SECURITY_BLOCKED",
            NetError::InsecureHttpNotAllowed => "E_INSECURE_HTTP_NOT_ALLOWED",
            NetError::CaptivePortalSuspected => "E_NETWORK_CAPTIVE",
            NetError::TooLarge { .. } => "E_TOO_LARGE",
            NetError::InvalidUrl { .. } => "E_INVALID_INPUT",
            NetError::Tls => "E_TLS",
            NetError::Transport { .. } => "E_NETWORK",
            NetError::Server { .. } | NetError::RateLimited { .. } => "E_SERVER",
            NetError::ClientBuild => "E_INTERNAL",
        }
    }

    /// Apakah aman untuk dicoba ulang.
    #[must_use]
    pub fn retryable(&self) -> bool {
        match self {
            NetError::Transport { retryable, .. } => *retryable,
            // 429/503 adalah sinyal "coba lagi nanti", bukan kegagalan permanen.
            NetError::RateLimited { .. } => true,
            NetError::Server { status } => (500..=599).contains(status),
            _ => false,
        }
    }
}
