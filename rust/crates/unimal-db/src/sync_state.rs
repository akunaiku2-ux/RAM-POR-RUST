//! State harvester OAI-PMH: token, watermark, penghitung.

use rusqlite::{Connection, OptionalExtension};

use crate::error::DbError;

/// Isi baris `rama_sync_state` (selalu tepat satu baris, `id = 1`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SyncStateRow {
    pub metadata_prefix: String,
    pub last_complete_datestamp: Option<String>,
    pub active_mode: Option<String>,
    pub active_list_started_at_utc: Option<String>,
    pub active_resumption_token: Option<String>,
    pub token_expires_at_utc: Option<String>,
    pub pages_fetched_session: u32,
    pub records_total_indexed: u64,
    pub complete_list_size: Option<i64>,
    pub last_sync_at_ms: Option<i64>,
    pub last_error: Option<String>,
}

/// Membaca state harvester.
pub fn load(conn: &Connection) -> Result<SyncStateRow, DbError> {
    let row = conn
        .query_row(
            "SELECT metadata_prefix, last_complete_datestamp, active_mode,
                    active_list_started_at_utc, active_resumption_token, token_expires_at_utc,
                    pages_fetched_session, records_total_indexed, complete_list_size,
                    last_sync_at_ms, last_error
             FROM rama_sync_state WHERE id = 1",
            [],
            |row| {
                Ok(SyncStateRow {
                    metadata_prefix: row.get(0)?,
                    last_complete_datestamp: row.get(1)?,
                    active_mode: row.get(2)?,
                    active_list_started_at_utc: row.get(3)?,
                    active_resumption_token: row.get(4)?,
                    token_expires_at_utc: row.get(5)?,
                    pages_fetched_session: row.get::<_, i64>(6)? as u32,
                    records_total_indexed: row.get::<_, i64>(7)? as u64,
                    complete_list_size: row.get(8)?,
                    last_sync_at_ms: row.get(9)?,
                    last_error: row.get(10)?,
                })
            },
        )
        .optional()?
        .unwrap_or_else(|| SyncStateRow {
            metadata_prefix: "uketd_dc".to_owned(),
            ..SyncStateRow::default()
        });
    Ok(row)
}

/// Menyimpan state harvester secara utuh.
pub fn save(conn: &Connection, state: &SyncStateRow) -> Result<(), DbError> {
    conn.execute(
        "UPDATE rama_sync_state SET
            metadata_prefix = ?1,
            last_complete_datestamp = ?2,
            active_mode = ?3,
            active_list_started_at_utc = ?4,
            active_resumption_token = ?5,
            token_expires_at_utc = ?6,
            pages_fetched_session = ?7,
            records_total_indexed = ?8,
            complete_list_size = ?9,
            last_sync_at_ms = ?10,
            last_error = ?11
         WHERE id = 1",
        rusqlite::params![
            state.metadata_prefix,
            state.last_complete_datestamp,
            state.active_mode,
            state.active_list_started_at_utc,
            state.active_resumption_token,
            state.token_expires_at_utc,
            i64::from(state.pages_fetched_session),
            state.records_total_indexed as i64,
            state.complete_list_size,
            state.last_sync_at_ms,
            state.last_error,
        ],
    )?;
    Ok(())
}

/// Mengganti format metadata: token dan watermark dihapus (aturan §7.6.2).
pub fn switch_metadata_prefix(conn: &Connection, prefix: &str) -> Result<(), DbError> {
    conn.execute(
        "UPDATE rama_sync_state SET metadata_prefix = ?1, active_resumption_token = NULL,
            token_expires_at_utc = NULL, last_complete_datestamp = NULL,
            active_list_started_at_utc = NULL
         WHERE id = 1",
        rusqlite::params![prefix],
    )?;
    Ok(())
}

/// Menyimpan token berikutnya beserta masa berlakunya.
pub fn set_token(
    conn: &Connection,
    token: Option<&str>,
    expires_at_utc: Option<&str>,
) -> Result<(), DbError> {
    conn.execute(
        "UPDATE rama_sync_state SET active_resumption_token = ?1, token_expires_at_utc = ?2
         WHERE id = 1",
        rusqlite::params![token, expires_at_utc],
    )?;
    Ok(())
}

/// Watermark hanya boleh maju setelah daftar selesai penuh.
pub fn set_watermark(conn: &Connection, watermark: Option<&str>) -> Result<(), DbError> {
    conn.execute(
        "UPDATE rama_sync_state SET last_complete_datestamp = ?1 WHERE id = 1",
        rusqlite::params![watermark],
    )?;
    Ok(())
}

/// Menambah penghitung sesi setelah satu halaman di-commit.
pub fn bump_page_counters(
    conn: &Connection,
    records: u64,
    now_ms: i64,
) -> Result<(), DbError> {
    conn.execute(
        "UPDATE rama_sync_state SET
            pages_fetched_session = pages_fetched_session + 1,
            records_total_indexed = records_total_indexed + ?1,
            last_sync_at_ms = ?2
         WHERE id = 1",
        rusqlite::params![records as i64, now_ms],
    )?;
    Ok(())
}

/// Mencatat galat terakhir (tanpa data pribadi).
pub fn set_last_error(conn: &Connection, message: Option<&str>) -> Result<(), DbError> {
    conn.execute(
        "UPDATE rama_sync_state SET last_error = ?1 WHERE id = 1",
        rusqlite::params![message],
    )?;
    Ok(())
}

/// Mengosongkan state sesi (dipakai saat mulai ulang bersih).
pub fn reset_session(conn: &Connection) -> Result<(), DbError> {
    conn.execute(
        "UPDATE rama_sync_state SET active_mode = NULL, active_list_started_at_utc = NULL,
            active_resumption_token = NULL, token_expires_at_utc = NULL,
            pages_fetched_session = 0, last_error = NULL
         WHERE id = 1",
        [],
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::Database;

    #[test]
    fn defaults_are_present() {
        let db = Database::open_in_memory().expect("db");
        let state = db.with_conn(|conn| load(conn)).expect("load");
        assert_eq!(state.metadata_prefix, "uketd_dc");
        assert!(state.last_complete_datestamp.is_none());
    }

    #[test]
    fn switching_prefix_clears_token_and_watermark() {
        let db = Database::open_in_memory().expect("db");
        db.with_conn(|conn| {
            set_token(conn, Some("tok"), Some("2026-01-01T00:00:00Z"))?;
            set_watermark(conn, Some("2025-01-01T00:00:00Z"))?;
            switch_metadata_prefix(conn, "oai_dc")?;
            let state = load(conn)?;
            assert_eq!(state.metadata_prefix, "oai_dc");
            assert!(state.active_resumption_token.is_none());
            assert!(state.last_complete_datestamp.is_none());
            Ok(())
        })
        .expect("switch");
    }

    #[test]
    fn counters_accumulate() {
        let db = Database::open_in_memory().expect("db");
        db.with_conn(|conn| {
            bump_page_counters(conn, 10, 111)?;
            bump_page_counters(conn, 5, 222)?;
            let state = load(conn)?;
            assert_eq!(state.pages_fetched_session, 2);
            assert_eq!(state.records_total_indexed, 15);
            assert_eq!(state.last_sync_at_ms, Some(222));
            Ok(())
        })
        .expect("counters");
    }
}
