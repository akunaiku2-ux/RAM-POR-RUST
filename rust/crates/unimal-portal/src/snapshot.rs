//! Penyimpanan snapshot Portal offline (satu transaksi per tipe).

use unimal_db::portal_store;
use unimal_db::store::Database;
use unimal_model::{KhsCourse, KrsCourse, ScheduleEntry};
use unimal_model::{PortalKind, PortalSnapshot};

use crate::error::PortalError;
use crate::parser::ParsedKhs;

/// Menyimpan jadwal hasil parse.
pub fn save_schedule(
    db: &Database,
    entries: &[ScheduleEntry],
    source_is_https: bool,
    parser_mode: &str,
    now_ms: i64,
) -> Result<(), PortalError> {
    let payload = serde_json::to_string(entries).map_err(|err| PortalError::InvalidInput {
        field: "schedule".to_owned(),
        reason: err.to_string(),
    })?;
    db.with_conn(|conn| {
        portal_store::save_snapshot(
            conn,
            PortalKind::Schedule,
            &payload,
            source_is_https,
            parser_mode,
            now_ms,
        )
    })?;
    Ok(())
}

/// Membaca jadwal tersimpan.
pub fn load_schedule(db: &Database) -> Result<Option<Vec<ScheduleEntry>>, PortalError> {
    let snapshot = db.with_conn(|conn| portal_store::get_snapshot(conn, PortalKind::Schedule))?;
    Ok(snapshot.and_then(|snapshot| serde_json::from_str(&snapshot.payload_json).ok()))
}

/// Menyimpan KRS hasil parse.
pub fn save_krs(
    db: &Database,
    courses: &[KrsCourse],
    source_is_https: bool,
    parser_mode: &str,
    now_ms: i64,
) -> Result<(), PortalError> {
    let payload = serde_json::to_string(courses).map_err(|err| PortalError::InvalidInput {
        field: "krs".to_owned(),
        reason: err.to_string(),
    })?;
    db.with_conn(|conn| {
        portal_store::save_snapshot(
            conn,
            PortalKind::Krs,
            &payload,
            source_is_https,
            parser_mode,
            now_ms,
        )
    })?;
    Ok(())
}

/// Menyimpan KHS hasil parse.
pub fn save_khs(
    db: &Database,
    courses: &[KhsCourse],
    ips: Option<f64>,
    source_is_https: bool,
    parser_mode: &str,
    now_ms: i64,
) -> Result<(), PortalError> {
    let payload =
        serde_json::to_string(&(courses, ips)).map_err(|err| PortalError::InvalidInput {
            field: "khs".to_owned(),
            reason: err.to_string(),
        })?;
    db.with_conn(|conn| {
        portal_store::save_snapshot(
            conn,
            PortalKind::Khs,
            &payload,
            source_is_https,
            parser_mode,
            now_ms,
        )
    })?;
    Ok(())
}

/// Membaca KHS tersimpan.
pub fn load_khs(db: &Database) -> Result<Option<ParsedKhs>, PortalError> {
    let snapshot = db.with_conn(|conn| portal_store::get_snapshot(conn, PortalKind::Khs))?;
    Ok(snapshot.and_then(|snapshot| {
        serde_json::from_str::<(Vec<KhsCourse>, Option<f64>)>(&snapshot.payload_json)
            .ok()
            .map(|(courses, ips)| ParsedKhs { courses, ips })
    }))
}

/// Semua snapshot tersimpan.
pub fn list(db: &Database) -> Result<Vec<PortalSnapshot>, PortalError> {
    Ok(db.with_conn(|conn| portal_store::list_snapshots(conn))?)
}

/// Menghapus seluruh data Portal.
pub fn purge(db: &Database) -> Result<u64, PortalError> {
    Ok(db.with_conn(|conn| portal_store::purge(conn))?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use unimal_model::ScheduleDay;

    fn db() -> Database {
        Database::open_in_memory().expect("db")
    }

    #[test]
    fn schedule_round_trip() {
        let db = db();
        let entries = vec![ScheduleEntry {
            day: ScheduleDay::Senin,
            start_minute: 480,
            end_minute: 580,
            course_name: "Matematika Contoh".to_owned(),
            room: Some("Ruang A".to_owned()),
            lecturer: None,
        }];
        save_schedule(&db, &entries, true, "unverified_custom", 10).expect("simpan");
        let loaded = load_schedule(&db).expect("muat").expect("ada");
        assert_eq!(loaded, entries);
    }

    #[test]
    fn khs_round_trip_and_purge() {
        let db = db();
        let courses = vec![KhsCourse {
            code: "IF101".to_owned(),
            name: "Algoritma".to_owned(),
            sks: 3,
            grade_letter: "A".to_owned(),
            recognized_grade: true,
        }];
        save_khs(&db, &courses, Some(3.5), true, "unverified_custom", 10).expect("simpan");
        let loaded = load_khs(&db).expect("muat").expect("ada");
        assert_eq!(loaded.courses, courses);
        assert_eq!(loaded.ips, Some(3.5));
        assert_eq!(list(&db).expect("list").len(), 1);
        purge(&db).expect("purge");
        assert!(load_khs(&db).expect("muat").is_none());
    }
}
