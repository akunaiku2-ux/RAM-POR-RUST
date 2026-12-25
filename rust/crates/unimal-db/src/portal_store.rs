//! Penyimpanan snapshot Portal, riwayat nilai, dan skenario IPK.

use rusqlite::{Connection, OptionalExtension};
use unimal_model::{GpaCourse, GpaScenario, GradeEvent, PortalKind, PortalSnapshot};

use crate::error::DbError;

/// Menyimpan (upsert) satu snapshot Portal.
pub fn save_snapshot(
    conn: &Connection,
    kind: PortalKind,
    payload_json: &str,
    source_is_https: bool,
    parser_mode: &str,
    fetched_at_ms: i64,
) -> Result<(), DbError> {
    conn.execute(
        "INSERT INTO portal_snapshots (kind, payload_json, source_is_https, parser_mode, fetched_at_ms)
         VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(kind) DO UPDATE SET
            payload_json = excluded.payload_json,
            source_is_https = excluded.source_is_https,
            parser_mode = excluded.parser_mode,
            fetched_at_ms = excluded.fetched_at_ms",
        rusqlite::params![
            kind.as_db(),
            payload_json,
            source_is_https,
            parser_mode,
            fetched_at_ms
        ],
    )?;
    Ok(())
}

/// Membaca satu snapshot.
pub fn get_snapshot(
    conn: &Connection,
    kind: PortalKind,
) -> Result<Option<PortalSnapshot>, DbError> {
    let row = conn
        .query_row(
            "SELECT kind, payload_json, source_is_https, parser_mode, fetched_at_ms
             FROM portal_snapshots WHERE kind = ?1",
            rusqlite::params![kind.as_db()],
            |row| {
                Ok(PortalSnapshot {
                    kind,
                    payload_json: row.get(1)?,
                    source_is_https: row.get::<_, i64>(2)? == 1,
                    parser_mode: row.get(3)?,
                    fetched_at_ms: row.get(4)?,
                })
            },
        )
        .optional()?;
    Ok(row)
}

/// Semua snapshot tersimpan.
pub fn list_snapshots(conn: &Connection) -> Result<Vec<PortalSnapshot>, DbError> {
    let mut stmt = conn.prepare(
        "SELECT kind, payload_json, source_is_https, parser_mode, fetched_at_ms
         FROM portal_snapshots ORDER BY kind",
    )?;
    let rows = stmt.query_map([], |row| {
        let kind_raw: String = row.get(0)?;
        let kind = match kind_raw.as_str() {
            "profile_summary" => PortalKind::ProfileSummary,
            "schedule" => PortalKind::Schedule,
            "krs" => PortalKind::Krs,
            "khs_list" => PortalKind::Khs,
            _ => PortalKind::Transcript,
        };
        Ok(PortalSnapshot {
            kind,
            payload_json: row.get(1)?,
            source_is_https: row.get::<_, i64>(2)? == 1,
            parser_mode: row.get(3)?,
            fetched_at_ms: row.get(4)?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
}

/// Menghapus seluruh data Portal (snapshot + riwayat nilai).
pub fn purge(conn: &Connection) -> Result<u64, DbError> {
    let removed = conn.execute("DELETE FROM portal_snapshots", [])?
        + conn.execute("DELETE FROM portal_grade_events", [])?;
    Ok(removed as u64)
}

/// Mencatat satu event perubahan nilai.
pub fn insert_grade_event(conn: &Connection, event: &GradeEvent) -> Result<(), DbError> {
    conn.execute(
        "INSERT INTO portal_grade_events
            (semester_label, course_code, course_name, old_grade, new_grade, is_read, detected_at_ms)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        rusqlite::params![
            event.semester_label,
            event.course_code,
            event.course_name,
            event.old_grade,
            event.new_grade,
            event.is_read,
            event.detected_at_ms
        ],
    )?;
    Ok(())
}

/// Daftar event nilai terbaru.
pub fn list_grade_events(conn: &Connection, limit: u32) -> Result<Vec<GradeEvent>, DbError> {
    let limit = limit.clamp(1, 500);
    let mut stmt = conn.prepare(
        "SELECT id, semester_label, course_code, course_name, old_grade, new_grade, is_read,
                detected_at_ms
         FROM portal_grade_events ORDER BY detected_at_ms DESC, id DESC LIMIT ?1",
    )?;
    let rows = stmt.query_map(rusqlite::params![limit], |row| {
        Ok(GradeEvent {
            id: row.get(0)?,
            semester_label: row.get(1)?,
            course_code: row.get(2)?,
            course_name: row.get(3)?,
            old_grade: row.get(4)?,
            new_grade: row.get(5)?,
            is_read: row.get::<_, i64>(6)? == 1,
            detected_at_ms: row.get(7)?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
}

/// Menandai semua event nilai sebagai sudah dibaca.
pub fn mark_grade_events_read(conn: &Connection) -> Result<u32, DbError> {
    let updated = conn.execute(
        "UPDATE portal_grade_events SET is_read = 1 WHERE is_read = 0",
        [],
    )?;
    Ok(updated as u32)
}

/// Menyimpan skenario IPK.
pub fn save_scenario(
    conn: &Connection,
    id: &str,
    label: &str,
    courses: &[GpaCourse],
    now_ms: i64,
) -> Result<(), DbError> {
    let json = serde_json::to_string(courses)?;
    conn.execute(
        "INSERT INTO gpa_scenarios (id, label, courses_json, updated_at_ms)
         VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(id) DO UPDATE SET label = excluded.label,
            courses_json = excluded.courses_json, updated_at_ms = excluded.updated_at_ms",
        rusqlite::params![id, label, json, now_ms],
    )?;
    Ok(())
}

/// Daftar skenario IPK.
pub fn list_scenarios(conn: &Connection) -> Result<Vec<GpaScenario>, DbError> {
    let mut stmt = conn.prepare(
        "SELECT id, label, courses_json, updated_at_ms FROM gpa_scenarios
         ORDER BY updated_at_ms DESC",
    )?;
    let rows = stmt.query_map([], |row| {
        let json: String = row.get(2)?;
        let courses: Vec<GpaCourse> = serde_json::from_str(&json).unwrap_or_default();
        Ok(GpaScenario {
            id: row.get(0)?,
            label: row.get(1)?,
            courses,
            updated_at_ms: row.get(3)?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
}

/// Menghapus satu skenario; `true` bila ada baris terhapus.
pub fn delete_scenario(conn: &Connection, id: &str) -> Result<bool, DbError> {
    let removed = conn.execute(
        "DELETE FROM gpa_scenarios WHERE id = ?1",
        rusqlite::params![id],
    )?;
    Ok(removed > 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::Database;

    #[test]
    fn snapshots_round_trip_and_upsert() {
        let db = Database::open_in_memory().expect("db");
        db.with_conn(|conn| {
            save_snapshot(
                conn,
                PortalKind::Schedule,
                "[]",
                true,
                "verified_native",
                10,
            )?;
            save_snapshot(
                conn,
                PortalKind::Schedule,
                "[1]",
                false,
                "unverified_custom",
                20,
            )?;
            let snapshot = get_snapshot(conn, PortalKind::Schedule)?.expect("ada");
            assert_eq!(snapshot.payload_json, "[1]");
            assert!(!snapshot.source_is_https);
            assert_eq!(snapshot.fetched_at_ms, 20);
            assert_eq!(list_snapshots(conn)?.len(), 1);
            Ok(())
        })
        .expect("snapshot");
    }

    #[test]
    fn grade_events_are_recorded_and_marked_read() {
        let db = Database::open_in_memory().expect("db");
        db.with_conn(|conn| {
            insert_grade_event(
                conn,
                &GradeEvent {
                    id: 0,
                    semester_label: "2025/2026 Ganjil".to_owned(),
                    course_code: "IF101".to_owned(),
                    course_name: "Algoritma".to_owned(),
                    old_grade: Some("C".to_owned()),
                    new_grade: "B".to_owned(),
                    is_read: false,
                    detected_at_ms: 100,
                },
            )?;
            let events = list_grade_events(conn, 10)?;
            assert_eq!(events.len(), 1);
            assert_eq!(mark_grade_events_read(conn)?, 1);
            assert_eq!(mark_grade_events_read(conn)?, 0);
            Ok(())
        })
        .expect("events");
    }

    #[test]
    fn purge_removes_everything_portal_related() {
        let db = Database::open_in_memory().expect("db");
        db.with_conn(|conn| {
            save_snapshot(conn, PortalKind::Khs, "[]", true, "verified_native", 1)?;
            purge(conn)?;
            assert!(list_snapshots(conn)?.is_empty());
            assert!(list_grade_events(conn, 10)?.is_empty());
            Ok(())
        })
        .expect("purge");
    }

    #[test]
    fn scenarios_crud() {
        let db = Database::open_in_memory().expect("db");
        db.with_conn(|conn| {
            let courses = vec![GpaCourse {
                name: "Algoritma".to_owned(),
                code: Some("IF101".to_owned()),
                sks: 3,
                grade_letter: "A".to_owned(),
                is_retake: false,
            }];
            save_scenario(conn, "s1", "Rencana", &courses, 5)?;
            let list = list_scenarios(conn)?;
            assert_eq!(list.len(), 1);
            assert_eq!(list[0].courses.len(), 1);
            assert!(delete_scenario(conn, "s1")?);
            assert!(!delete_scenario(conn, "s1")?);
            Ok(())
        })
        .expect("scenario");
    }
}
