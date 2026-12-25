//! Resolusi direktori data (mode portable vs terpasang).
//!
//! - Bila berkas `portable.mode` ada di samping exe: seluruh data di
//!   `<exe_dir>/data/` dan `<exe_dir>/cache/` (dapat dipindah lewat USB).
//! - Jika tidak: `%APPDATA%\UnimalOne\data` (Windows). Bila `%APPDATA%`
//!   tidak tersedia, jatuh ke `<exe_dir>/data` agar aplikasi tetap dapat jalan.

use std::path::{Path, PathBuf};

/// Jalur data yang dipakai aplikasi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PortablePaths {
    /// Direktori exe.
    pub exe_dir: PathBuf,
    /// true bila mode portable aktif (`portable.mode` ditemukan).
    pub portable: bool,
    /// Direktori data (SQLite, log, pengaturan UI).
    pub data_dir: PathBuf,
    /// Direktori cache (unduhan PDF/DOCX).
    pub cache_dir: PathBuf,
}

/// Resolusi murni (dapat dites tanpa menyentuh filesystem).
pub fn resolve_with(exe_dir: &Path, appdata: Option<&Path>, portable_marker: bool) -> PortablePaths {
    let base = if portable_marker {
        exe_dir.join("data")
    } else if let Some(appdata) = appdata {
        appdata.join("UnimalOne").join("data")
    } else {
        exe_dir.join("data")
    };
    let cache_dir = base.join("cache");
    PortablePaths {
        exe_dir: exe_dir.to_path_buf(),
        portable: portable_marker,
        data_dir: base,
        cache_dir,
    }
}

/// Resolusi dari lingkungan proses saat ini.
pub fn current() -> PortablePaths {
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|p| p.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."));
    let marker = exe_dir.join("portable.mode").is_file();
    let appdata = std::env::var_os("APPDATA").map(PathBuf::from);
    resolve_with(&exe_dir, appdata.as_deref(), marker)
}

impl PortablePaths {
    /// Membuat direktori bila belum ada.
    pub fn ensure_dirs(&self) -> std::io::Result<()> {
        std::fs::create_dir_all(&self.data_dir)?;
        std::fs::create_dir_all(&self.cache_dir)?;
        Ok(())
    }

    /// Berkas pengaturan UI (di luar basis data engine).
    pub fn ui_settings_path(&self) -> PathBuf {
        self.data_dir.join("ui-settings.json")
    }

    /// Berkas kredensial terenkripsi DPAPI (opsional).
    pub fn credentials_path(&self) -> PathBuf {
        self.data_dir.join("portal-credentials.dpapi.json")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portable_mode_uses_exe_local_data() {
        let exe = Path::new("D:/USB/UnimalOne");
        let appdata = Path::new("C:/Users/x/AppData/Roaming");
        let paths = resolve_with(exe, Some(appdata), true);
        assert!(paths.portable);
        assert_eq!(paths.data_dir, exe.join("data"));
        assert_eq!(paths.cache_dir, exe.join("data").join("cache"));
    }

    #[test]
    fn installed_mode_uses_appdata() {
        let exe = Path::new("C:/Program Files/UnimalOne");
        let appdata = Path::new("C:/Users/x/AppData/Roaming");
        let paths = resolve_with(exe, Some(appdata), false);
        assert!(!paths.portable);
        assert_eq!(
            paths.data_dir,
            appdata.join("UnimalOne").join("data")
        );
    }

    #[test]
    fn installed_without_appdata_falls_back_to_exe_dir() {
        let exe = Path::new("C:/Portable");
        let paths = resolve_with(exe, None, false);
        assert_eq!(paths.data_dir, exe.join("data"));
    }
}
