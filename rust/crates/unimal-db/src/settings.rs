//! Pengaturan lokal bertipe dengan validasi rentang.

use rusqlite::{Connection, OptionalExtension};
use unimal_model::Settings;

use crate::error::DbError;

/// Kunci pengaturan yang dikenal.
pub const KEY_RAMA_DELAY_MS: &str = "rama_delay_ms";
/// Lihat [`KEY_RAMA_DELAY_MS`].
pub const KEY_DEFAULT_PUBLISHED_ONLY: &str = "rama_default_published_only";
/// Kuota cache lampiran.
pub const KEY_CACHE_QUOTA: &str = "rama_pdf_cache_quota_bytes";
/// Persetujuan HTTP Portal (hanya lewat `set_allow_insecure_http_portal`).
pub const KEY_ALLOW_INSECURE: &str = "portal_allow_insecure_http";
/// Menit sebelum kelas untuk pengingat.
pub const KEY_REMINDER_MINUTES: &str = "class_reminder_minutes_before";
/// Preset skala IPK.
pub const KEY_GPA_PRESET: &str = "gpa_scale_preset";

/// Batas kuota cache: 100 MiB ..= 20 GiB.
pub const CACHE_QUOTA_MIN: u64 = 100 * 1024 * 1024;
/// Batas atas kuota cache.
pub const CACHE_QUOTA_MAX: u64 = 20 * 1024 * 1024 * 1024;

fn read_json(conn: &Connection, key: &str) -> Result<Option<String>, DbError> {
    let value: Option<String> = conn
        .query_row(
            "SELECT value_json FROM app_settings WHERE key = ?1",
            rusqlite::params![key],
            |row| row.get(0),
        )
        .optional()?;
    Ok(value)
}

fn write_json(conn: &Connection, key: &str, json: &str, now_ms: i64) -> Result<(), DbError> {
    conn.execute(
        "INSERT INTO app_settings (key, value_json, updated_at_ms) VALUES (?1, ?2, ?3)
         ON CONFLICT(key) DO UPDATE SET value_json = excluded.value_json,
             updated_at_ms = excluded.updated_at_ms",
        rusqlite::params![key, json, now_ms],
    )?;
    Ok(())
}

/// Membaca seluruh pengaturan dengan nilai bawaan bila belum ada.
pub fn load(conn: &Connection) -> Result<Settings, DbError> {
    let mut settings = Settings::default();
    if let Some(raw) = read_json(conn, KEY_RAMA_DELAY_MS)? {
        if let Ok(value) = serde_json::from_str::<u32>(&raw) {
            settings.rama_delay_ms = value;
        }
    }
    if let Some(raw) = read_json(conn, KEY_DEFAULT_PUBLISHED_ONLY)? {
        if let Ok(value) = serde_json::from_str::<bool>(&raw) {
            settings.rama_default_published_only = value;
        }
    }
    if let Some(raw) = read_json(conn, KEY_CACHE_QUOTA)? {
        if let Ok(value) = serde_json::from_str::<u64>(&raw) {
            settings.rama_pdf_cache_quota_bytes = value;
        }
    }
    if let Some(raw) = read_json(conn, KEY_ALLOW_INSECURE)? {
        if let Ok(value) = serde_json::from_str::<bool>(&raw) {
            settings.portal_allow_insecure_http = value;
        }
    }
    if let Some(raw) = read_json(conn, KEY_REMINDER_MINUTES)? {
        if let Ok(value) = serde_json::from_str::<u32>(&raw) {
            settings.class_reminder_minutes_before = value;
        }
    }
    if let Some(raw) = read_json(conn, KEY_GPA_PRESET)? {
        if let Ok(value) = serde_json::from_str::<String>(&raw) {
            settings.gpa_scale_preset = value;
        }
    }
    Ok(settings)
}

/// Menyimpan pengaturan yang telah divalidasi.
pub fn save(conn: &Connection, settings: &Settings, now_ms: i64) -> Result<(), DbError> {
    write_json(
        conn,
        KEY_RAMA_DELAY_MS,
        &serde_json::to_string(&settings.rama_delay_ms)?,
        now_ms,
    )?;
    write_json(
        conn,
        KEY_DEFAULT_PUBLISHED_ONLY,
        &serde_json::to_string(&settings.rama_default_published_only)?,
        now_ms,
    )?;
    write_json(
        conn,
        KEY_CACHE_QUOTA,
        &serde_json::to_string(&settings.rama_pdf_cache_quota_bytes)?,
        now_ms,
    )?;
    write_json(
        conn,
        KEY_ALLOW_INSECURE,
        &serde_json::to_string(&settings.portal_allow_insecure_http)?,
        now_ms,
    )?;
    write_json(
        conn,
        KEY_REMINDER_MINUTES,
        &serde_json::to_string(&settings.class_reminder_minutes_before)?,
        now_ms,
    )?;
    write_json(
        conn,
        KEY_GPA_PRESET,
        &serde_json::to_string(&settings.gpa_scale_preset)?,
        now_ms,
    )?;
    Ok(())
}

/// Validasi satu nilai pengaturan sebelum disimpan.
pub fn validate_value(key: &str, json_value: &str) -> Result<(), DbError> {
    let invalid = |reason: &str| DbError::InvalidSetting {
        key: key.to_owned(),
        reason: reason.to_owned(),
    };
    match key {
        KEY_RAMA_DELAY_MS => {
            let value: u32 =
                serde_json::from_str(json_value).map_err(|_| invalid("bukan angka"))?;
            if !(1000..=60000).contains(&value) {
                return Err(invalid("harus 1000..=60000 ms"));
            }
        }
        KEY_CACHE_QUOTA => {
            let value: u64 =
                serde_json::from_str(json_value).map_err(|_| invalid("bukan angka"))?;
            if !(CACHE_QUOTA_MIN..=CACHE_QUOTA_MAX).contains(&value) {
                return Err(invalid("harus 100 MiB..=20 GiB"));
            }
        }
        KEY_REMINDER_MINUTES => {
            let value: u32 =
                serde_json::from_str(json_value).map_err(|_| invalid("bukan angka"))?;
            if value > 180 {
                return Err(invalid("harus 0..=180 menit"));
            }
        }
        KEY_DEFAULT_PUBLISHED_ONLY | KEY_ALLOW_INSECURE => {
            let _: bool = serde_json::from_str(json_value).map_err(|_| invalid("bukan boolean"))?;
        }
        KEY_GPA_PRESET => {
            let value: String =
                serde_json::from_str(json_value).map_err(|_| invalid("bukan teks"))?;
            if !["indonesia_default", "plus_minus_370", "custom"].contains(&value.as_str()) {
                return Err(invalid("preset tidak dikenal"));
            }
        }
        _ => return Err(invalid("kunci tidak dikenal")),
    }
    Ok(())
}

/// Menyimpan satu pengaturan bertipe setelah validasi.
pub fn set_value(
    conn: &Connection,
    key: &str,
    json_value: &str,
    now_ms: i64,
) -> Result<(), DbError> {
    validate_value(key, json_value)?;
    write_json(conn, key, json_value, now_ms)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::Database;

    #[test]
    fn defaults_are_read_from_database() {
        let db = Database::open_in_memory().expect("db");
        let settings = db.with_conn(|conn| load(conn)).expect("load");
        assert_eq!(settings.rama_delay_ms, 1500);
        assert!(!settings.portal_allow_insecure_http);
    }

    #[test]
    fn ranges_are_validated() {
        assert!(validate_value(KEY_RAMA_DELAY_MS, "999").is_err());
        assert!(validate_value(KEY_RAMA_DELAY_MS, "1000").is_ok());
        assert!(validate_value(KEY_CACHE_QUOTA, "1024").is_err());
        assert!(validate_value(KEY_REMINDER_MINUTES, "181").is_err());
        assert!(validate_value(KEY_GPA_PRESET, "\"custom\"").is_ok());
        assert!(validate_value("tidak_ada", "1").is_err());
    }

    #[test]
    fn saving_round_trips() {
        let db = Database::open_in_memory().expect("db");
        db.with_conn(|conn| {
            set_value(conn, KEY_RAMA_DELAY_MS, "2500", 5)?;
            let mut settings = load(conn)?;
            assert_eq!(settings.rama_delay_ms, 2500);
            settings.rama_pdf_cache_quota_bytes = CACHE_QUOTA_MIN;
            save(conn, &settings, 6)?;
            let reloaded = load(conn)?;
            assert_eq!(reloaded.rama_pdf_cache_quota_bytes, CACHE_QUOTA_MIN);
            Ok(())
        })
        .expect("roundtrip");
    }
}
