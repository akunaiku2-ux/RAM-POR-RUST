//! Galat `unimal-portal`.

use unimal_db::DbError;
use unimal_net::NetError;

/// Galat Portal Akademik.
#[derive(Debug, thiserror::Error)]
pub enum PortalError {
    #[error("galat jaringan: {0}")]
    Net(#[from] NetError),
    #[error("galat basis data: {0}")]
    Db(#[from] DbError),
    #[error("koneksi tidak terenkripsi; persetujuan pengguna diperlukan")]
    InsecureHttpNotAllowed,
    #[error("username atau password salah")]
    InvalidCredentials,
    #[error("sesi berakhir; login ulang")]
    SessionExpired,
    #[error("terlalu banyak percobaan login; tunggu {seconds} detik")]
    LoginCooldown { seconds: u32 },
    #[error("selektor Portal belum terverifikasi")]
    SelectorsNotVerified,
    #[error("tampilan Portal berubah pada halaman {page}")]
    LayoutChanged { page: String },
    #[error("halaman tak terduga diterima")]
    UnexpectedPage,
    #[error("profil selektor ditolak: {reason}")]
    ProfileRejected { reason: String },
    #[error("masukan tidak valid pada {field}: {reason}")]
    InvalidInput { field: String, reason: String },
    #[error("dibatalkan")]
    Cancelled,
}

impl PortalError {
    /// Kode stabil untuk UI.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            PortalError::Net(err) => err.code(),
            PortalError::Db(err) => err.code(),
            PortalError::InsecureHttpNotAllowed => "E_INSECURE_HTTP_NOT_ALLOWED",
            PortalError::InvalidCredentials => "E_INVALID_CREDENTIALS",
            PortalError::SessionExpired => "E_SESSION_EXPIRED",
            PortalError::LoginCooldown { .. } => "E_LOGIN_COOLDOWN",
            PortalError::SelectorsNotVerified => "E_SELECTORS_NOT_VERIFIED",
            PortalError::LayoutChanged { .. } => "E_LAYOUT_CHANGED",
            PortalError::UnexpectedPage => "E_LAYOUT_CHANGED",
            PortalError::ProfileRejected { .. } => "E_INVALID_INPUT",
            PortalError::InvalidInput { .. } => "E_INVALID_INPUT",
            PortalError::Cancelled => "E_CANCELLED",
        }
    }
}
