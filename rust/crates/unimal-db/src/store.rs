//! Pembuka basis data, pragma wajib, dan mesin migrasi.

use std::path::Path;
use std::sync::Mutex;

use rusqlite::Connection;
use sha2::{Digest, Sha256};

use crate::error::DbError;

/// Satu langkah migrasi yang ditanam di biner.
#[derive(Debug)]
pub struct Migration {
    pub version: i64,
    pub name: &'static str,
    pub sql: &'static str,
}

/// Daftar migrasi berurutan. `V001` boleh disunting sebelum `core-ready-v1.0.0`.
pub const MIGRATIONS: &[Migration] = &[Migration {
    version: 1,
    name: "initial",
    sql: include_str!("../migrations/V001__initial.sql"),
}];

/// Versi skema tertinggi yang dikenal biner ini.
#[must_use]
pub fn supported_schema_version() -> i64 {
    MIGRATIONS.iter().map(|m| m.version).max().unwrap_or(0)
}

/// Pragma wajib (WAL, NORMAL, FK, busy timeout, secure delete).
pub fn apply_pragmas(conn: &Connection) -> rusqlite::Result<()> {
    conn.pragma_update(None, "journal_mode", "WAL")?;
    conn.pragma_update(None, "synchronous", "NORMAL")?;
    conn.pragma_update(None, "foreign_keys", "ON")?;
    conn.pragma_update(None, "busy_timeout", 5000)?;
    conn.pragma_update(None, "secure_delete", "ON")?;
    Ok(())
}

/// Versi SQLite yang tertaut.
#[must_use]
pub fn sqlite_version() -> String {
    rusqlite::version().to_owned()
}

/// Checksum SHA-256 dengan akhir baris dinormalisasi ke LF.
#[must_use]
pub fn migration_checksum(sql: &str) -> String {
    let normalized = sql.replace("\r\n", "\n").replace('\r', "\n");
    let mut hasher = Sha256::new();
    hasher.update(normalized.as_bytes());
    let digest = hasher.finalize();
    let mut out = String::with_capacity(64);
    for byte in digest {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

/// Pemeriksaan cepat apakah galat SQLite menandakan korupsi.
#[must_use]
pub fn looks_corrupt(err: &rusqlite::Error) -> bool {
    let text = err.to_string().to_ascii_lowercase();
    text.contains("malformed") || text.contains("not a database") || text.contains("corrupt")
}

/// Basis data lokal dengan satu koneksi penulis yang dilindungi mutex.
#[derive(Debug)]
pub struct Database {
    conn: Mutex<Connection>,
    path: Option<std::path::PathBuf>,
}

impl Database {
    /// Membuka basis data berkas: pragma, migrasi, siap pakai.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, DbError> {
        let path = path.as_ref().to_path_buf();
        let conn = Connection::open(&path)?;
        apply_pragmas(&conn)?;
        let db = Self {
            conn: Mutex::new(conn),
            path: Some(path),
        };
        db.migrate()?;
        Ok(db)
    }

    /// Basis data in-memory (tes dan `self_check`).
    pub fn open_in_memory() -> Result<Self, DbError> {
        let conn = Connection::open_in_memory()?;
        apply_pragmas(&conn)?;
        let db = Self {
            conn: Mutex::new(conn),
            path: None,
        };
        db.migrate()?;
        Ok(db)
    }

    /// Jalur berkas basis data, bila ada.
    #[must_use]
    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    fn lock(&self) -> Result<std::sync::MutexGuard<'_, Connection>, DbError> {
        self.conn
            .lock()
            .map_err(|_| DbError::Corrupt("mutex database teracuni".to_owned()))
    }

    /// Akses baca/tulis dengan lock.
    pub fn with_conn<T>(
        &self,
        f: impl FnOnce(&mut Connection) -> Result<T, DbError>,
    ) -> Result<T, DbError> {
        let mut guard = self.lock()?;
        f(&mut guard)
    }

    /// Menjalankan semua migrasi yang belum diterapkan, satu transaksi per versi.
    pub fn migrate(&self) -> Result<(), DbError> {
        let mut guard = self.lock()?;
        migrate_conn(&mut guard)
    }

    /// Uji cepat ketersediaan FTS5.
    pub fn fts5_available(&self) -> bool {
        let Ok(guard) = self.lock() else {
            return false;
        };
        let sql = "CREATE VIRTUAL TABLE IF NOT EXISTS temp.fts_probe USING fts5(x)";
        if guard.execute_batch(sql).is_err() {
            return false;
        }
        guard
            .execute_batch("DROP TABLE IF EXISTS temp.fts_probe")
            .is_ok()
    }

    /// Membaca satu pragma sebagai teks (untuk `self_check`).
    pub fn pragma_text(&self, name: &str) -> Option<String> {
        let guard = self.lock().ok()?;
        let sql = format!("PRAGMA {name}");
        // Sebagian pragma mengembalikan INTEGER (mis. `foreign_keys`, `secure_delete`),
        // sebagian TEXT (mis. `journal_mode`), jadi tipenya dibaca longgar.
        guard
            .query_row(&sql, [], |row| {
                use rusqlite::types::ValueRef;
                Ok(match row.get_ref(0)? {
                    ValueRef::Null => String::new(),
                    ValueRef::Integer(value) => value.to_string(),
                    ValueRef::Real(value) => value.to_string(),
                    ValueRef::Text(text) => String::from_utf8_lossy(text).into_owned(),
                    ValueRef::Blob(bytes) => String::from_utf8_lossy(bytes).into_owned(),
                })
            })
            .ok()
    }
}

/// Mesin migrasi yang bekerja pada koneksi mentah.
pub fn migrate_conn(conn: &mut Connection) -> Result<(), DbError> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
            version         INTEGER PRIMARY KEY,
            name            TEXT    NOT NULL,
            checksum_sha256 TEXT    NOT NULL,
            applied_at_ms   INTEGER NOT NULL
        ) STRICT;",
    )?;

    let applied: Vec<(i64, String)> = {
        let mut stmt = conn.prepare("SELECT version, checksum_sha256 FROM schema_migrations")?;
        let rows = stmt.query_map([], |row| {
            Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
        })?;
        rows.collect::<rusqlite::Result<Vec<_>>>()?
    };

    if let Some((highest, _)) = applied.iter().max_by_key(|(version, _)| *version)
        && *highest > supported_schema_version()
    {
        return Err(DbError::SchemaTooNew {
            found: *highest,
            supported: supported_schema_version(),
        });
    }

    for migration in MIGRATIONS {
        let checksum = migration_checksum(migration.sql);
        if let Some((_, stored)) = applied.iter().find(|(v, _)| *v == migration.version) {
            if stored != &checksum {
                return Err(DbError::MigrationChecksumMismatch {
                    version: migration.version,
                });
            }
            continue;
        }
        let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        tx.execute_batch(migration.sql)?;
        tx.execute(
            "INSERT INTO schema_migrations (version, name, checksum_sha256, applied_at_ms) VALUES (?1, ?2, ?3, ?4)",
            rusqlite::params![migration.version, migration.name, checksum, 0_i64],
        )?;
        tx.commit()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn db04_migrations_are_idempotent() {
        let db = Database::open_in_memory().expect("db");
        db.migrate().expect("migrate sekali lagi");
        db.migrate().expect("migrate ketiga kalinya");
        let count: i64 = db
            .with_conn(|conn| {
                Ok(
                    conn.query_row("SELECT COUNT(*) FROM schema_migrations", [], |row| {
                        row.get(0)
                    })?,
                )
            })
            .expect("count");
        assert_eq!(count, MIGRATIONS.len() as i64);
    }

    #[test]
    fn db05_checksum_mismatch_is_detected_without_data_loss() {
        let db = Database::open_in_memory().expect("db");
        db.with_conn(|conn| {
            conn.execute(
                "INSERT INTO app_settings (key, value_json, updated_at_ms) VALUES ('x', '1', 0)",
                [],
            )?;
            conn.execute(
                "UPDATE schema_migrations SET checksum_sha256 = 'deadbeef' WHERE version = 1",
                [],
            )?;
            Ok(())
        })
        .expect("rusak checksum");
        let err = db.migrate().expect_err("harus gagal");
        assert!(matches!(
            err,
            DbError::MigrationChecksumMismatch { version: 1 }
        ));
        let still_there: i64 = db
            .with_conn(|conn| {
                Ok(conn.query_row(
                    "SELECT COUNT(*) FROM app_settings WHERE key = 'x'",
                    [],
                    |row| row.get(0),
                )?)
            })
            .expect("data utuh");
        assert_eq!(still_there, 1);
    }

    #[test]
    fn schema_too_new_is_rejected() {
        let db = Database::open_in_memory().expect("db");
        db.with_conn(|conn| {
            conn.execute(
                "INSERT INTO schema_migrations (version, name, checksum_sha256, applied_at_ms)
                 VALUES (999, 'future', 'x', 0)",
                [],
            )?;
            Ok(())
        })
        .expect("insert versi masa depan");
        let err = db.migrate().expect_err("harus menolak");
        assert!(matches!(err, DbError::SchemaTooNew { found: 999, .. }));
    }

    #[test]
    fn pragmas_are_applied() {
        let db = Database::open_in_memory().expect("db");
        assert_eq!(db.pragma_text("foreign_keys").as_deref(), Some("1"));
        assert_eq!(db.pragma_text("secure_delete").as_deref(), Some("1"));
        assert!(db.fts5_available());
    }

    #[test]
    fn checksum_normalises_line_endings() {
        let lf = "SELECT 1;\nSELECT 2;\n";
        let crlf = "SELECT 1;\r\nSELECT 2;\r\n";
        assert_eq!(migration_checksum(lf), migration_checksum(crlf));
        assert_eq!(migration_checksum(lf).len(), 64);
    }
}
