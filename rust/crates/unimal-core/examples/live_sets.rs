//! Bukti **live** untuk rilis v1.5.0 + v1.6.0 pada server nyata `rama.unimal.ac.id`.
//!
//! Yang dibuktikan (tidak dapat dibuktikan oleh tes mock):
//! 1. `sync_rama_sets` menulis set hasil `ListSets` ke SQLite, dan `list_rama_sets` **membacanya
//!    kembali** (sebelum v1.5.0 data itu hanya ditulis, tak pernah dibaca);
//! 2. `SearchFilters::set_spec` benar-benar **menyaring** katalog nyata: jumlah per set status
//!    `<=` total katalog, cocok persis, dan nilai yang tidak ada menghasilkan 0;
//! 3. angka `get_rama_statistics` konsisten dengan hasil filter.
//!
//! Sopan terhadap server: satu halaman `ListRecords` (lalu pause), jeda bawaan `rama_delay_ms`,
//! dan keluaran **hanya agregat** (CORE-HC-03: tanpa judul, penulis, NIM, atau email pengguna).
//!
//! Jalankan di CI: `cargo run -p unimal-core --example live_sets --locked`

use std::collections::BTreeMap;
use std::sync::Arc;

use unimal_core::config::EngineConfig;
use unimal_core::engine::UnimalEngine;
use unimal_core::events::CoreEvent;
use unimal_db::store::Database;
use unimal_model::{Page, SearchFilters, SyncMode};
use unimal_rama::client::HttpTransport;

const ONE: Page = Page {
    limit: 1,
    offset: 0,
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = std::env::temp_dir().join(format!("unimal-live-sets-{}", std::process::id()));
    let data_dir = root.join("data");
    let cache_dir = root.join("cache");
    std::fs::create_dir_all(&data_dir)?;
    std::fs::create_dir_all(&cache_dir)?;
    let database_path = data_dir.join("unimal.sqlite3");

    let engine = UnimalEngine::initialize(EngineConfig::new(
        data_dir.clone(),
        cache_dir.clone(),
        "live-sets",
    ))?;

    // ---- 1) ListSets nyata → tulis → baca kembali ----
    let written = engine.sync_rama_sets().await?;
    let sets = engine.list_rama_sets()?;
    println!("LIVE_SETS sets_written={written}");
    println!("LIVE_SETS sets_read={}", sets.len());

    let mut per_kind: BTreeMap<String, usize> = BTreeMap::new();
    for set in &sets {
        *per_kind.entry(set.set_kind.clone()).or_insert(0) += 1;
    }
    println!("LIVE_SETS sets_per_kind={per_kind:?}");
    let hex_specs = sets
        .iter()
        .filter(|set| {
            !set.set_spec_raw.is_empty()
                && set
                    .set_spec_raw
                    .chars()
                    .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
                && set.set_spec_raw.len() > 6
        })
        .count();
    println!("LIVE_SETS sets_hex_spec={hex_specs}");
    println!(
        "LIVE_SETS sets_with_label={}",
        sets.iter().filter(|set| !set.set_name.is_empty()).count()
    );
    println!(
        "LIVE_SETS contoh_status={:?}",
        sets.iter()
            .filter(|set| set.set_kind == "status")
            .map(|set| set.set_name.as_str())
            .take(4)
            .collect::<Vec<_>>()
    );
    assert!(
        sets.len() >= 100,
        "server nyata punya 282 set; dapat {}",
        sets.len()
    );
    assert_eq!(written, sets.len(), "semua set tertulis harus terbaca");

    // ---- 2) Satu halaman record (lalu pause) agar filter punya data ----
    let weak = Arc::downgrade(&engine);
    let _subscriber = engine.events().subscribe(move |event| {
        if let CoreEvent::SyncProgress { pages, .. } = event
            && pages >= 1
            && let Some(engine) = weak.upgrade()
        {
            engine.pause_rama_sync();
        }
    });
    let transport = Arc::new(HttpTransport::new()?);
    let outcome = engine
        .run_rama_sync(SyncMode::Incremental, transport)
        .await?;
    println!("LIVE_SETS sync_outcome={outcome:?}");

    let stats = engine.get_rama_statistics()?;
    println!("LIVE_SETS records_live={}", stats.records_live);
    println!("LIVE_SETS records_tombstoned={}", stats.records_tombstoned);
    println!("LIVE_SETS attachments_total={}", stats.attachments_total);

    // ---- 3) Filter per set pada data nyata ----
    let semua = engine.search_rama("", &SearchFilters::default(), ONE)?;
    println!("LIVE_SETS tanpa_filter_total={}", semua.total);
    assert!(semua.total > 0, "satu halaman harus berisi record");

    let mut sum_status = 0u64;
    let mut status_terpakai = 0usize;
    for set in sets.iter().filter(|set| set.set_kind == "status") {
        let filters = SearchFilters {
            set_spec: Some(set.set_spec_raw.clone()),
            ..SearchFilters::default()
        };
        let page = engine.search_rama("", &filters, ONE)?;
        println!(
            "LIVE_SETS filter_status name={} total={}",
            set.set_name, page.total
        );
        assert!(
            page.total <= semua.total,
            "filter {} tidak boleh melebihi total",
            set.set_name
        );
        if page.total > 0 {
            status_terpakai += 1;
            sum_status += page.total;
        }
    }
    println!("LIVE_SETS status_terpakai={status_terpakai}");
    println!("LIVE_SETS status_sum_total={sum_status}");
    assert!(
        status_terpakai >= 1,
        "minimal satu chip status harus menyaring data nyata"
    );
    assert!(
        sum_status <= semua.total,
        "tiap record hanya punya satu status, jadi jumlah per set tidak boleh melebihi total"
    );

    // Nilai yang tidak ada di server harus menyaring habis (bukan mengabaikan filter).
    let fiktif = SearchFilters {
        set_spec: Some("status=tidak-ada-di-server".to_owned()),
        ..SearchFilters::default()
    };
    let kosong = engine.search_rama("", &fiktif, ONE)?;
    println!("LIVE_SETS filter_fiktif_total={}", kosong.total);
    assert_eq!(kosong.total, 0, "set fiktif harus menghasilkan 0");

    // ---- 4) Konsistensi angka dengan SQLite langsung ----
    let live_db: i64 = engine.get_rama_statistics()?.records_live as i64;
    engine.shutdown();
    let db = Database::open(&database_path)?;
    let live_sql: i64 = db.with_conn(|conn| {
        conn.query_row(
            "SELECT COUNT(*) FROM rama_records WHERE is_deleted = 0",
            [],
            |row| row.get(0),
        )
        .map_err(unimal_db::DbError::from)
    })?;
    println!("LIVE_SETS live_db={live_db} live_sql={live_sql}");
    assert_eq!(live_db, live_sql, "statistik engine = hitungan SQLite");

    println!("LIVE_SETS done");
    drop(db);
    let _ = std::fs::remove_dir_all(&root);
    Ok(())
}
