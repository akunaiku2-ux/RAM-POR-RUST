//! Galat basis data.

/// Galat `unimal-db`.
#[derive(Debug, thiserror::Error)]
pub enum DbError {
    #[error("galat SQLite: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("checksum migrasi berbeda untuk versi {version}")]
    MigrationChecksumMismatch { version: i64 },
    #[error("skema basis data lebih baru (versi {found}) daripada aplikasi (versi {supported})")]
    SchemaTooNew { found: i64, supported: i64 },
    #[error("basis data korup: {0}")]
    Corrupt(String),
    #[error("galat I/O: {0}")]
    Io(String),
    #[error("data JSON tidak valid: {0}")]
    Json(String),
    #[error("record tidak ditemukan: {0}")]
    NotFound(String),
    #[error("nilai pengaturan tidak valid untuk {key}: {reason}")]
    InvalidSetting { key: String, reason: String },
}

impl DbError {
    /// Kode stabil untuk UI.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            DbError::MigrationChecksumMismatch { .. } | DbError::SchemaTooNew { .. } => {
                "E_DATABASE"
            }
            DbError::Corrupt(_) => "E_DATABASE_CORRUPT",
            DbError::NotFound(_) => "E_NOT_FOUND",
            DbError::InvalidSetting { .. } => "E_INVALID_INPUT",
            _ => "E_DATABASE",
        }
    }
}

impl From<serde_json::Error> for DbError {
    fn from(err: serde_json::Error) -> Self {
        DbError::Json(err.to_string())
    }
}

impl From<std::io::Error> for DbError {
    fn from(err: std::io::Error) -> Self {
        DbError::Io(err.to_string())
    }
}
