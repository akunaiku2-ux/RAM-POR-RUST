//! Konfigurasi engine.

use std::path::PathBuf;

/// Konfigurasi engine yang diberikan UI (core tidak menebak lokasi).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineConfig {
    pub data_dir: PathBuf,
    pub cache_dir: PathBuf,
    pub app_version: String,
    pub log_capacity: usize,
}

impl EngineConfig {
    /// Konfigurasi dengan kapasitas log bawaan 2000 entri.
    #[must_use]
    pub fn new(data_dir: PathBuf, cache_dir: PathBuf, app_version: &str) -> Self {
        Self {
            data_dir,
            cache_dir,
            app_version: app_version.to_owned(),
            log_capacity: 2_000,
        }
    }

    /// Jalur basis data di dalam `data_dir`.
    #[must_use]
    pub fn database_path(&self) -> PathBuf {
        self.data_dir.join("unimal.sqlite3")
    }

    /// Jalur berkas kunci (mencegah dua engine pada direktori yang sama).
    #[must_use]
    pub fn lock_path(&self) -> PathBuf {
        self.data_dir.join("unimal.lock")
    }
}
