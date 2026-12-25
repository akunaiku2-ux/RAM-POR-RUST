//! Galat `unimal-academic`.

/// Galat perhitungan akademik.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum AcademicError {
    #[error("tidak ada SKS tersisa untuk menghitung target")]
    NoRemainingCredits,
    #[error("masukan tidak valid pada {field}: {reason}")]
    InvalidInput { field: String, reason: String },
    #[error("tidak ada jadwal untuk diproses")]
    EmptySchedule,
}

impl AcademicError {
    /// Kode stabil untuk UI.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            AcademicError::NoRemainingCredits => "E_NO_REMAINING_CREDITS",
            AcademicError::InvalidInput { .. } => "E_INVALID_INPUT",
            AcademicError::EmptySchedule => "E_EMPTY_SCHEDULE",
        }
    }
}
