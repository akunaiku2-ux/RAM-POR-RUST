//! Pemeriksaan mandiri tanpa jaringan.

use unimal_db::MIN_SQLITE_VERSION;
use unimal_db::store::Database;
use unimal_model::{GpaCourse, GpaScale, RetakePolicy};

use crate::config::EngineConfig;
use crate::logger::{RingLogger, compiled_rule_count, declared_rule_count, redact};

/// Satu butir hasil pemeriksaan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelfCheckItem {
    pub name: String,
    pub ok: bool,
    pub detail: String,
}

impl SelfCheckItem {
    fn new(name: &str, ok: bool, detail: impl Into<String>) -> Self {
        Self {
            name: name.to_owned(),
            ok,
            detail: detail.into(),
        }
    }
}

fn sqlite_check(_db: &Database) -> SelfCheckItem {
    let version = unimal_db::store::sqlite_version();
    let mut parts = version.split('.');
    let major: u32 = parts.next().unwrap_or("0").parse().unwrap_or(0);
    let minor: u32 = parts.next().unwrap_or("0").parse().unwrap_or(0);
    let patch: u32 = parts
        .next()
        .unwrap_or("0")
        .split(|c: char| !c.is_ascii_digit())
        .next()
        .unwrap_or("0")
        .parse()
        .unwrap_or(0);
    let ok = (major, minor, patch) >= MIN_SQLITE_VERSION;
    SelfCheckItem::new(
        "sqlite_version",
        ok,
        format!(
            "{version} (minimal {}.{}.{})",
            MIN_SQLITE_VERSION.0, MIN_SQLITE_VERSION.1, MIN_SQLITE_VERSION.2
        ),
    )
}

fn fts_check(db: &Database) -> SelfCheckItem {
    SelfCheckItem::new("fts5", db.fts5_available(), "tabel virtual FTS5")
}

fn pragma_check(db: &Database) -> SelfCheckItem {
    let foreign_keys = db.pragma_text("foreign_keys").unwrap_or_default();
    let secure_delete = db.pragma_text("secure_delete").unwrap_or_default();
    SelfCheckItem::new(
        "pragmas",
        foreign_keys == "1" && secure_delete == "1",
        format!("foreign_keys={foreign_keys}, secure_delete={secure_delete}"),
    )
}

/// Integritas fisik basis data (`PRAGMA quick_check`). Menangkap korupsi halaman setelah
/// kejadian mati mendadak/OEM agresif — kondisi yang paling sering dilaporkan di perangkat.
fn integrity_check(db: &Database) -> SelfCheckItem {
    match db.with_conn(|conn| {
        let result: String = conn.query_row("PRAGMA quick_check(1)", [], |row| row.get(0))?;
        Ok(result)
    }) {
        Ok(value) => {
            let ok = value.eq_ignore_ascii_case("ok");
            SelfCheckItem::new("db_integrity", ok, value)
        }
        Err(error) => SelfCheckItem::new("db_integrity", false, error.to_string()),
    }
}

/// Konsistensi indeks FTS: jumlah baris `rama_fts_map` harus sama dengan jumlah record hidup.
/// Selisih menandakan tulisan yang terpotong (crash di tengah halaman) — perlu reindex.
fn fts_consistency_check(db: &Database) -> SelfCheckItem {
    let counts = db.with_conn(|conn| {
        let live: i64 = conn.query_row(
            "SELECT COUNT(*) FROM rama_records WHERE is_deleted = 0",
            [],
            |row| row.get(0),
        )?;
        let mapped: i64 =
            conn.query_row("SELECT COUNT(*) FROM rama_fts_map", [], |row| row.get(0))?;
        Ok((live, mapped))
    });
    match counts {
        Ok((live, mapped)) => SelfCheckItem::new(
            "fts_index_consistency",
            live == mapped,
            format!("{mapped}/{live} record terindeks"),
        ),
        Err(error) => SelfCheckItem::new("fts_index_consistency", false, error.to_string()),
    }
}

fn parse_check() -> SelfCheckItem {
    const SAMPLE: &str = r#"<OAI-PMH xmlns="http://www.openarchives.org/OAI/2.0/">
<ListRecords><record><header><identifier>oai::3</identifier>
<datestamp>2025-05-05T05:05:05Z</datestamp></header>
<metadata><uketd_dc:uketddc xmlns:uketd_dc="x" xmlns:dc="y">
<dc:title>Judul Contoh Energi</dc:title></uketd_dc:uketddc></metadata></record></ListRecords></OAI-PMH>"#;
    match unimal_rama::parse_oai_page(SAMPLE, unimal_model::MetadataSource::UketdDc, 2026) {
        Ok(page) => SelfCheckItem::new(
            "uketd_dc_parse",
            page.records.len() == 1,
            format!("{} record terbaca", page.records.len()),
        ),
        Err(error) => SelfCheckItem::new("uketd_dc_parse", false, error.to_string()),
    }
}

fn setspec_check() -> SelfCheckItem {
    let decoded = unimal_rama::setspec::decode_set_spec("7374617475733D707562");
    SelfCheckItem::new("hex_setspec", decoded == "status=pub", decoded)
}

fn gpa_check() -> SelfCheckItem {
    let courses = vec![GpaCourse {
        name: "Contoh".to_owned(),
        code: Some("X1".to_owned()),
        sks: 10,
        grade_letter: "B+".to_owned(),
        is_retake: false,
    }];
    let result = unimal_academic::compute(
        &courses,
        &GpaScale::indonesia_default(),
        RetakePolicy::BestGrade,
    );
    SelfCheckItem::new("gpa_math", result.ips == 3.5, format!("ips={}", result.ips))
}

fn redactor_check() -> SelfCheckItem {
    let redacted = redact("password=rahasia NIM 000111222333");
    let ok = !redacted.contains("rahasia") && !redacted.contains("000111222333");
    SelfCheckItem::new("redactor", ok, redacted)
}

fn rules_check() -> SelfCheckItem {
    let compiled = compiled_rule_count();
    let declared = declared_rule_count();
    SelfCheckItem::new(
        "redactor_rules",
        compiled == declared,
        format!("{compiled}/{declared} aturan"),
    )
}

fn writable_check(config: &EngineConfig) -> SelfCheckItem {
    let probe = config.data_dir.join(".write-probe");
    let ok = std::fs::write(&probe, b"probe").is_ok() && std::fs::remove_file(&probe).is_ok();
    SelfCheckItem::new(
        "data_dir_writable",
        ok,
        config.data_dir.to_string_lossy().to_string(),
    )
}

fn tls_check() -> SelfCheckItem {
    match unimal_net::tls_config() {
        Ok(_) => SelfCheckItem::new("tls_config", true, "rustls + webpki-roots siap"),
        Err(error) => SelfCheckItem::new("tls_config", false, error.to_string()),
    }
}

fn cache_check(config: &EngineConfig) -> SelfCheckItem {
    let ok = std::fs::create_dir_all(&config.cache_dir).is_ok();
    SelfCheckItem::new(
        "cache_dir",
        ok,
        config.cache_dir.to_string_lossy().to_string(),
    )
}

/// Menjalankan seluruh pemeriksaan mandiri (tanpa jaringan).
#[must_use]
pub fn self_check_items(
    db: &Database,
    config: &EngineConfig,
    logger: &RingLogger,
) -> Vec<SelfCheckItem> {
    let items = vec![
        sqlite_check(db),
        fts_check(db),
        integrity_check(db),
        fts_consistency_check(db),
        pragma_check(db),
        parse_check(),
        setspec_check(),
        gpa_check(),
        redactor_check(),
        rules_check(),
        writable_check(config),
        cache_check(config),
        tls_check(),
    ];
    logger.log(
        "INFO",
        &format!(
            "self_check: {}/{} lulus",
            items.iter().filter(|item| item.ok).count(),
            items.len()
        ),
    );
    items
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Direktori terpisah per tes: `cargo test` menjalankan tes secara paralel, dan dua tes yang
    /// memakai direktori sama membuat SQLite gagal "disk I/O error" saat salah satunya menghapus.
    fn config(tag: &str) -> EngineConfig {
        let base =
            std::env::temp_dir().join(format!("unimal-selfcheck-{}-{tag}", std::process::id()));
        EngineConfig::new(base.join("data"), base.join("cache"), "1.0.0")
    }

    #[test]
    fn all_checks_pass_without_network() {
        let config = config("all");
        std::fs::create_dir_all(&config.data_dir).expect("dir");
        std::fs::create_dir_all(&config.cache_dir).expect("cache");
        let db = Database::open(config.database_path()).expect("db");
        let logger = RingLogger::new(16);
        let items = self_check_items(&db, &config, &logger);
        for item in &items {
            assert!(item.ok, "gagal: {} ({})", item.name, item.detail);
        }
        let _ = std::fs::remove_dir_all(config.data_dir.parent().unwrap_or(&config.data_dir));
    }

    #[test]
    fn fts_drift_is_reported_as_failure() {
        let config = config("drift");
        std::fs::create_dir_all(&config.data_dir).expect("dir");
        std::fs::create_dir_all(&config.cache_dir).expect("cache");
        let db = Database::open_in_memory().expect("db");
        let logger = RingLogger::new(8);

        let mut record = unimal_model::RamaRecord::tombstone("oai::3", "2025-05-05T05:05:05Z");
        record.is_deleted = false;
        record.title_clean = "Judul Contoh Energi".to_owned();
        db.with_conn(|conn| unimal_db::records::apply_harvest_page(conn, &[record], 1))
            .expect("tulis");

        let ok_items = self_check_items(&db, &config, &logger);
        let consistency = ok_items
            .iter()
            .find(|item| item.name == "fts_index_consistency")
            .expect("butir konsistensi ada");
        assert!(consistency.ok, "{}", consistency.detail);

        // Rusak peta FTS secara sengaja: self_check wajib melaporkannya, bukan diam.
        db.with_conn(|conn| {
            conn.execute("DELETE FROM rama_fts_map", [])?;
            Ok(())
        })
        .expect("hapus peta");
        let broken = self_check_items(&db, &config, &logger);
        let consistency = broken
            .iter()
            .find(|item| item.name == "fts_index_consistency")
            .expect("butir konsistensi ada");
        assert!(!consistency.ok, "drift harus terdeteksi");
        assert_eq!(consistency.detail, "0/1 record terindeks");

        let _ = std::fs::remove_dir_all(config.data_dir.parent().unwrap_or(&config.data_dir));
    }

    #[test]
    fn self_check_reports_names() {
        let config = config("names");
        std::fs::create_dir_all(&config.data_dir).expect("dir");
        let db = Database::open_in_memory().expect("db");
        let logger = RingLogger::new(8);
        let names: Vec<String> = self_check_items(&db, &config, &logger)
            .into_iter()
            .map(|item| item.name)
            .collect();
        for expected in [
            "sqlite_version",
            "fts5",
            "pragmas",
            "uketd_dc_parse",
            "hex_setspec",
            "gpa_math",
            "redactor",
            "tls_config",
        ] {
            assert!(
                names.iter().any(|name| name == expected),
                "hilang: {expected}"
            );
        }
    }
}
