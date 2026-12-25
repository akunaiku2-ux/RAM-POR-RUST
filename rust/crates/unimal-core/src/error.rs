//! Katalog galat publik `UnimalError` dengan kode stabil.

use unimal_academic::AcademicError;
use unimal_db::DbError;
use unimal_net::NetError;
use unimal_portal::PortalError;
use unimal_rama::RamaError;

/// Galat yang dikirim ke UI.
#[derive(Debug, thiserror::Error)]
pub enum UnimalError {
    #[error("engine sudah ditutup")]
    EngineClosed,
    #[error("masukan tidak valid pada {field}: {reason}")]
    InvalidInput { field: String, reason: String },
    #[error("data tidak ditemukan")]
    NotFound,
    #[error("sinkronisasi sudah berjalan")]
    SyncAlreadyRunning,
    #[error("dibatalkan")]
    Cancelled,
    #[error("galat jaringan ({code})")]
    Network { code: String, retryable: bool },
    #[error("galat TLS")]
    Tls,
    #[error("server mengembalikan status {http_status}")]
    Server { http_status: u16 },
    #[error("galat protokol {code}")]
    Protocol { code: String },
    #[error("gagal mengurai data: {context}")]
    Parse { context: String },
    #[error("galat basis data ({code})")]
    Database { code: String },
    #[error("penyimpanan penuh")]
    StorageFull,
    #[error("data melebihi batas {limit_bytes} byte")]
    TooLarge { limit_bytes: u64 },
    #[error("diblokir aturan keamanan: {rule}")]
    SecurityBlocked { rule: String },
    #[error("koneksi tidak terenkripsi tidak diizinkan")]
    InsecureHttpNotAllowed,
    #[error("username atau password salah")]
    InvalidCredentials,
    #[error("sesi berakhir")]
    SessionExpired,
    #[error("terlalu banyak percobaan login; tunggu {seconds} detik")]
    LoginCooldown { seconds: u32 },
    #[error("selektor Portal belum terverifikasi")]
    SelectorsNotVerified,
    #[error("tampilan Portal berubah pada {page}")]
    LayoutChanged { page: String },
    #[error("kesalahan internal")]
    Internal,
}

impl UnimalError {
    /// Kode stabil untuk UI (lihat `docs/contracts/events-and-errors.md`).
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            UnimalError::EngineClosed => "E_ENGINE_CLOSED",
            UnimalError::InvalidInput { .. } => "E_INVALID_INPUT",
            UnimalError::NotFound => "E_NOT_FOUND",
            UnimalError::SyncAlreadyRunning => "E_SYNC_ALREADY_RUNNING",
            UnimalError::Cancelled => "E_CANCELLED",
            UnimalError::Network { .. } => "E_NETWORK",
            UnimalError::Tls => "E_TLS",
            UnimalError::Server { .. } => "E_SERVER",
            UnimalError::Protocol { .. } => "E_PROTOCOL",
            UnimalError::Parse { .. } => "E_PARSE",
            UnimalError::Database { .. } => "E_DATABASE",
            UnimalError::StorageFull => "E_STORAGE_FULL",
            UnimalError::TooLarge { .. } => "E_TOO_LARGE",
            UnimalError::SecurityBlocked { .. } => "E_SECURITY_BLOCKED",
            UnimalError::InsecureHttpNotAllowed => "E_INSECURE_HTTP_NOT_ALLOWED",
            UnimalError::InvalidCredentials => "E_INVALID_CREDENTIALS",
            UnimalError::SessionExpired => "E_SESSION_EXPIRED",
            UnimalError::LoginCooldown { .. } => "E_LOGIN_COOLDOWN",
            UnimalError::SelectorsNotVerified => "E_SELECTORS_NOT_VERIFIED",
            UnimalError::LayoutChanged { .. } => "E_LAYOUT_CHANGED",
            UnimalError::Internal => "E_INTERNAL",
        }
    }

    /// Apakah operasi dapat dicoba ulang.
    #[must_use]
    pub fn retryable(&self) -> bool {
        matches!(
            self,
            UnimalError::Network {
                retryable: true,
                ..
            }
        )
    }
}

impl From<DbError> for UnimalError {
    fn from(err: DbError) -> Self {
        match err {
            DbError::NotFound(_) => UnimalError::NotFound,
            DbError::InvalidSetting { key, reason } => {
                UnimalError::InvalidInput { field: key, reason }
            }
            other => UnimalError::Database {
                code: other.code().to_owned(),
            },
        }
    }
}

impl From<RamaError> for UnimalError {
    fn from(err: RamaError) -> Self {
        match err {
            RamaError::Net(net) => UnimalError::from(net),
            RamaError::Db(db) => UnimalError::from(db),
            RamaError::Xml { context } => UnimalError::Parse { context },
            RamaError::UnexpectedContent => UnimalError::Parse {
                context: "bukan halaman OAI-PMH".to_owned(),
            },
            RamaError::Protocol { code } => UnimalError::Protocol { code },
            RamaError::TokenLoop => UnimalError::Protocol {
                code: "tokenLoop".to_owned(),
            },
            RamaError::SyncAlreadyRunning => UnimalError::SyncAlreadyRunning,
            RamaError::Cancelled => UnimalError::Cancelled,
            RamaError::TooLarge { limit } => UnimalError::TooLarge { limit_bytes: limit },
            RamaError::SecurityBlocked { rule } => UnimalError::SecurityBlocked { rule },
            RamaError::NotFound { path } => UnimalError::Parse {
                context: format!("berkas hilang: {path}"),
            },
            RamaError::Io { message } => UnimalError::Parse { context: message },
        }
    }
}

impl From<NetError> for UnimalError {
    fn from(err: NetError) -> Self {
        match err {
            NetError::TooLarge { limit_bytes } => UnimalError::TooLarge { limit_bytes },
            NetError::Tls => UnimalError::Tls,
            NetError::Server { status } => UnimalError::Server {
                http_status: status,
            },
            NetError::RateLimited { .. } => UnimalError::Server { http_status: 429 },
            NetError::InsecureHttpNotAllowed => UnimalError::InsecureHttpNotAllowed,
            NetError::Transport { retryable, .. } => UnimalError::Network {
                code: "transport".to_owned(),
                retryable,
            },
            NetError::CaptivePortalSuspected => UnimalError::Network {
                code: "captive-portal".to_owned(),
                retryable: false,
            },
            other => UnimalError::SecurityBlocked {
                rule: other.to_string(),
            },
        }
    }
}

impl From<PortalError> for UnimalError {
    fn from(err: PortalError) -> Self {
        match err {
            PortalError::Net(net) => UnimalError::from(net),
            PortalError::Db(db) => UnimalError::from(db),
            PortalError::InsecureHttpNotAllowed => UnimalError::InsecureHttpNotAllowed,
            PortalError::InvalidCredentials => UnimalError::InvalidCredentials,
            PortalError::SessionExpired => UnimalError::SessionExpired,
            PortalError::LoginCooldown { seconds } => UnimalError::LoginCooldown { seconds },
            PortalError::SelectorsNotVerified => UnimalError::SelectorsNotVerified,
            PortalError::LayoutChanged { page } => UnimalError::LayoutChanged { page },
            PortalError::UnexpectedPage => UnimalError::LayoutChanged {
                page: "unknown".to_owned(),
            },
            PortalError::ProfileRejected { reason } => UnimalError::InvalidInput {
                field: "profile".to_owned(),
                reason,
            },
            PortalError::InvalidInput { field, reason } => {
                UnimalError::InvalidInput { field, reason }
            }
            PortalError::Cancelled => UnimalError::Cancelled,
        }
    }
}

impl From<AcademicError> for UnimalError {
    fn from(err: AcademicError) -> Self {
        match err {
            AcademicError::InvalidInput { field, reason } => {
                UnimalError::InvalidInput { field, reason }
            }
            AcademicError::NoRemainingCredits => UnimalError::InvalidInput {
                field: "remaining_sks".to_owned(),
                reason: "tidak ada SKS tersisa".to_owned(),
            },
            AcademicError::EmptySchedule => UnimalError::NotFound,
        }
    }
}

impl From<std::io::Error> for UnimalError {
    fn from(err: std::io::Error) -> Self {
        if err.kind() == std::io::ErrorKind::StorageFull {
            UnimalError::StorageFull
        } else {
            UnimalError::Internal
        }
    }
}
