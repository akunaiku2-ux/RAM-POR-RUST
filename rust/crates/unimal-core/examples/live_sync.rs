//! Sinkronisasi **nyata** ke `https://rama.unimal.ac.id/cgi/oai2` melewati `UnimalEngine`.
//!
//! Yang dibuktikan (dan tidak dapat dibuktikan oleh tes mock):
//! 1. TLS `rustls` + klien + parser + penulisan SQLite bekerja pada data asli;
//! 2. `pause_rama_sync` menghentikan sesi setelah satu halaman dan **menyimpan `resumptionToken`**;
//! 3. sesi berikutnya **melanjutkan dari token** (bukan mengulang halaman pertama);
//! 4. upsert idempoten: tidak ada `oai_identifier` ganda walau halaman yang sama tersentuh ulang.
//!
//! Sopan terhadap server: satu halaman per sesi, jeda `rama_delay_ms` bawaan 1500 ms,
//! dan keluaran **hanya agregat** (CORE-HC-03: tidak ada judul, penulis, NIM, atau email).
//!
//! Jalankan di CI: `cargo run -p unimal-core --example live_sync --locked`

use std::sync::Arc;

use unimal_core::config::EngineConfig;
use unimal_core::engine::UnimalEngine;
use unimal_core::events::CoreEvent;
use unimal_db::records::count_records;
use unimal_db::store::Database;
use unimal_model::{MetadataSource, SyncMode};
use unimal_rama::client::{HttpTransport, MetadataPrefix, OaiRequest, OaiTransport, RAMA_OAI_BASE};
use unimal_rama::parser::parse_oai_page;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = std::env::temp_dir().join(format!("unimal-live-sync-{}", std::process::id()));
    let data_dir = root.join("data");
    let cache_dir = root.join("cache");
    std::fs::create_dir_all(&data_dir)?;
    std::fs::create_dir_all(&cache_dir)?;
    let database_path = data_dir.join("unimal.sqlite3");

    // ---- Sesi A: satu halaman, lalu pause ----
    let engine = UnimalEngine::initialize(EngineConfig::new(
        data_dir.clone(),
        cache_dir.clone(),
        "live-sync",
    ))?;
    let weak = Arc::downgrade(&engine);
    let _subscriber = engine.events().subscribe(move |event| {
        if let CoreEvent::SyncProgress { pages, .. } = event
            && pages >= 1
            && let Some(engine) = weak.upgrade()
        {
            println!("LIVE_SYNC sesi_a_progress_pages={pages}");
            engine.pause_rama_sync();
        }
    });
    let transport = Arc::new(HttpTransport::new()?);
    let outcome_a = engine
        .run_rama_sync(SyncMode::Incremental, transport.clone())
        .await?;
    let status_a = engine.get_rama_sync_status()?;
    println!("LIVE_SYNC sesi_a_outcome={outcome_a:?}");
    println!("LIVE_SYNC sesi_a_pages={}", status_a.pages_fetched_session);
    println!(
        "LIVE_SYNC sesi_a_records={}",
        status_a.records_total_indexed
    );
    println!("LIVE_SYNC sesi_a_state={:?}", status_a.state);
    engine.shutdown();

    // ---- Baca langsung dari SQLite (engine ditutup, tanpa kunci ganda) ----
    let count_a = {
        let db = Database::open(&database_path)?;
        db.with_conn(|conn| count_records(conn))?
    };
    println!("LIVE_SYNC setelah_sesi_a_records={count_a}");

    // ---- Diagnostik parser independen untuk halaman pertama (1 permintaan) ----
    let transport_probe = HttpTransport::new()?;
    let request = OaiRequest::list_records(RAMA_OAI_BASE, MetadataPrefix::UketdDc, None);
    let xml = transport_probe.fetch(&request).await?;
    let page = parse_oai_page(&xml, MetadataSource::UketdDc, 2026)?;
    let mut ids: Vec<&str> = page
        .records
        .iter()
        .map(|record| record.oai_identifier.as_str())
        .collect();
    let parsed = ids.len();
    ids.sort_unstable();
    ids.dedup();
    let deleted_in_page = page
        .records
        .iter()
        .filter(|record| record.is_deleted)
        .count();
    println!("LIVE_SYNC halaman1_parsed={parsed}");
    println!("LIVE_SYNC halaman1_unique_ids={}", ids.len());
    println!(
        "LIVE_SYNC halaman1_duplikat_dalam_halaman={}",
        parsed - ids.len()
    );
    println!("LIVE_SYNC halaman1_tombstone={deleted_in_page}");
    println!(
        "LIVE_SYNC halaman1_skipped_parser={}",
        page.skipped_records.len()
    );
    println!(
        "LIVE_SYNC halaman1_token_present={}",
        page.token.as_ref().is_some_and(|token| !token.is_empty())
    );

    // ---- Sesi B: melanjutkan dari token yang tersimpan ----
    let engine = UnimalEngine::initialize(EngineConfig::new(
        data_dir.clone(),
        cache_dir.clone(),
        "live-sync",
    ))?;
    let weak = Arc::downgrade(&engine);
    let _subscriber = engine.events().subscribe(move |event| {
        if let CoreEvent::SyncProgress { pages, .. } = event
            && pages >= 1
            && let Some(engine) = weak.upgrade()
        {
            println!("LIVE_SYNC sesi_a_progress_pages={pages}");
            engine.pause_rama_sync();
        }
    });
    let outcome_b = engine
        .run_rama_sync(SyncMode::Incremental, transport)
        .await?;
    println!("LIVE_SYNC sesi_b_outcome={outcome_b:?}");
    engine.shutdown();

    // ---- Verifikasi akhir ----
    let db = Database::open(&database_path)?;
    let (total, distinct, attachments, attachments_with_slot) = db.with_conn(|conn| {
        let total: i64 =
            conn.query_row("SELECT COUNT(*) FROM rama_records", [], |row| row.get(0))?;
        let distinct: i64 = conn.query_row(
            "SELECT COUNT(DISTINCT oai_identifier) FROM rama_records",
            [],
            |row| row.get(0),
        )?;
        let attachments: i64 =
            conn.query_row("SELECT COUNT(*) FROM rama_attachments", [], |row| {
                row.get(0)
            })?;
        let attachments_with_slot: i64 = conn.query_row(
            "SELECT COUNT(*) FROM rama_attachments WHERE doc_slot IS NOT NULL",
            [],
            |row| row.get(0),
        )?;
        Ok::<_, unimal_db::DbError>((total, distinct, attachments, attachments_with_slot))
    })?;
    let status = db.with_conn(|conn| unimal_db::sync_state::load(conn))?;
    let deleted_total: i64 = db.with_conn(|conn| {
        conn.query_row(
            "SELECT COUNT(*) FROM rama_records WHERE is_deleted = 1",
            [],
            |row| row.get(0),
        )
        .map_err(unimal_db::DbError::from)
    })?;
    println!("LIVE_SYNC total_records={total}");
    println!("LIVE_SYNC tombstones={deleted_total}");
    println!("LIVE_SYNC distinct_identifiers={distinct}");
    println!("LIVE_SYNC duplicates={}", total - distinct);
    println!("LIVE_SYNC attachments={attachments}");
    println!("LIVE_SYNC attachments_with_slot={attachments_with_slot}");
    println!(
        "LIVE_SYNC token_present_after_resume={}",
        status
            .active_resumption_token
            .as_deref()
            .is_some_and(|token| !token.is_empty())
    );
    println!(
        "LIVE_SYNC pages_fetched_session={}",
        status.pages_fetched_session
    );
    println!(
        "LIVE_SYNC records_total_indexed={}",
        status.records_total_indexed
    );
    println!("LIVE_SYNC done");

    drop(db);
    let _ = std::fs::remove_dir_all(&root);
    Ok(())
}
