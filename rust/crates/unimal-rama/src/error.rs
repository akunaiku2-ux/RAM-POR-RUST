//! Galat `unimal-rama`.

use unimal_db::DbError;
use unimal_net::NetError;

/// Galat pada lapisan RAMA (OAI-PMH 2.0).
#[derive(Debug, thiserror::Error)]
pub enum RamaError {
    #[error("galat jaringan: {0}")]
    Net(#[from] NetError),
    #[error("galat basis data: {0}")]
    Db(#[from] DbError),
    #[error("XML tidak valid: {context}")]
    Xml { context: String },
    #[error("konten bukan OAI-PMH (kemungkinan halaman HTML)")]
    UnexpectedContent,
    #[error("galat protokol OAI-PMH: {code}")]
    Protocol { code: String },
    #[error("resumptionToken berulang (loop)")]
    TokenLoop,
    #[error("sinkronisasi lain sedang berjalan")]
    SyncAlreadyRunning,
    #[error("dibatalkan")]
    Cancelled,
    #[error("data melebihi batas {limit}")]
    TooLarge { limit: u64 },
    #[error("diblokir aturan keamanan: {rule}")]
    SecurityBlocked { rule: String },
    #[error("berkas tidak ditemukan: {path}")]
    NotFound { path: String },
    #[error("galat I/O: {message}")]
    Io { message: String },
}

impl RamaError {
    /// Kode stabil untuk UI.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            RamaError::Net(err) => err.code(),
            RamaError::Db(err) => err.code(),
            RamaError::Xml { .. } | RamaError::UnexpectedContent => "E_PARSE",
            RamaError::Protocol { .. } => "E_PROTOCOL",
            RamaError::TokenLoop => "E_PROTOCOL",
            RamaError::SyncAlreadyRunning => "E_SYNC_ALREADY_RUNNING",
            RamaError::Cancelled => "E_CANCELLED",
            RamaError::TooLarge { .. } => "E_TOO_LARGE",
            RamaError::SecurityBlocked { .. } => "E_SECURITY_BLOCKED",
            RamaError::NotFound { .. } => "E_NOT_FOUND",
            RamaError::Io { .. } => "E_INTERNAL",
        }
    }

    /// Apakah galat bersifat sementara dan layak dicoba ulang.
    #[must_use]
    pub fn retryable(&self) -> bool {
        match self {
            RamaError::Net(err) => err.retryable(),
            RamaError::Xml { .. } | RamaError::UnexpectedContent => true,
            _ => false,
        }
    }
}

impl From<std::io::Error> for RamaError {
    fn from(err: std::io::Error) -> Self {
        RamaError::Io {
            message: err.to_string(),
        }
    }
}
