//! `unimal-rama` — klien OAI-PMH 2.0 RAMA Unimal (`uketd_dc` utama, `oai_dc`
//! fallback). Prefix `rdf` tidak mungkin dikirim (CORE-HC-02).
//!
//! Verifikasi langsung terhadap server nyata tersedia sebagai contoh yang hanya
//! mencetak agregat: `cargo run --example live_probe --locked`
//! (lihat `docs/rama-live-check.md`).
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::todo,
    clippy::unimplemented
)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used, clippy::panic))]

pub mod advisors;
pub mod attachments;
pub mod client;
pub mod downloader;
pub mod error;
pub mod export;
pub mod harvester;
pub mod parser;
pub mod sanitize;
pub mod setspec;

pub use client::{HttpTransport, MetadataPrefix, OaiRequest, OaiTransport, RAMA_OAI_BASE};
pub use error::RamaError;
pub use harvester::{
    AsyncSleeper, Clock, HarvestOutcome, HarvestProgress, HarvestRun, RunningGuard, SystemClock,
    TokioSleeper,
};
pub use parser::{OaiPage, parse_department, parse_oai_page};

#[cfg(test)]
mod integration_tests {
    use std::sync::Mutex;

    use unimal_db::store::Database;
    use unimal_db::{records, sync_state};
    use unimal_model::{Page, SearchFilters, SyncMode};

    use crate::RamaError;
    use crate::client::{BoxFuture, MetadataPrefix, OaiRequest, OaiTransport};
    use crate::harvester::{AsyncSleeper, Clock, HarvestOutcome, HarvestRun, RunningGuard};

    struct FakeClock(i64);

    impl Clock for FakeClock {
        fn now_ms(&self) -> i64 {
            self.0
        }
    }

    struct RecordingSleeper {
        requested: Mutex<Vec<u64>>,
    }

    impl RecordingSleeper {
        fn new() -> Self {
            Self {
                requested: Mutex::new(Vec::new()),
            }
        }
    }

    impl AsyncSleeper for RecordingSleeper {
        fn sleep_ms(&self, ms: u64) -> BoxFuture<()> {
            if let Ok(mut guard) = self.requested.lock() {
                guard.push(ms);
            }
            Box::pin(std::future::ready(()))
        }
    }

    struct ScriptedTransport {
        responses: Mutex<Vec<Result<String, RamaError>>>,
        seen: Mutex<Vec<OaiRequest>>,
    }

    impl ScriptedTransport {
        fn new(responses: Vec<Result<String, RamaError>>) -> Self {
            Self {
                responses: Mutex::new(responses),
                seen: Mutex::new(Vec::new()),
            }
        }
    }

    impl OaiTransport for ScriptedTransport {
        fn fetch(&self, request: &OaiRequest) -> BoxFuture<Result<String, RamaError>> {
            if let Ok(mut seen) = self.seen.lock() {
                seen.push(request.clone());
            }
            let response = self
                .responses
                .lock()
                .ok()
                .and_then(|mut guard| {
                    if guard.is_empty() {
                        None
                    } else {
                        Some(guard.remove(0))
                    }
                })
                .unwrap_or_else(|| {
                    Err(RamaError::Io {
                        message: "tidak ada respons tersisa".to_owned(),
                    })
                });
            Box::pin(std::future::ready(response))
        }
    }

    fn page(token: Option<&str>, identifier: &str, title: &str) -> String {
        let token_xml = match token {
            Some(value) => format!("<resumptionToken>{value}</resumptionToken>"),
            None => String::new(),
        };
        format!(
            r#"<OAI-PMH xmlns="http://www.openarchives.org/OAI/2.0/">
<responseDate>2026-01-01T00:00:00Z</responseDate>
<ListRecords><record><header>
<identifier>{identifier}</identifier><datestamp>2025-05-05T05:05:05Z</datestamp>
<setSpec>7374617475733D707562</setSpec></header>
<metadata><uketd_dc:uketddc xmlns:uketd_dc="x" xmlns:dc="y">
<dc:title>{title}</dc:title>
<uketdterms:department xmlns:uketdterms="z">KODEPRODI21101#S2_Teknik_Energi_Terbarukan</uketdterms:department>
</uketd_dc:uketddc></metadata></record>{token_xml}</ListRecords></OAI-PMH>"#
        )
    }

    fn run_with(
        db: &Database,
        transport: &ScriptedTransport,
        sleeper: &RecordingSleeper,
        mode: SyncMode,
        cancel: tokio_util::sync::CancellationToken,
    ) -> HarvestOutcome {
        let clock = FakeClock(1_800_000_000_000);
        let progress = |_progress: crate::harvester::HarvestProgress| {};
        let backoff = |_seconds: u32| {};
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("runtime");
        let run = HarvestRun {
            transport: transport as &dyn OaiTransport,
            sleeper: sleeper as &dyn AsyncSleeper,
            clock: &clock as &dyn Clock,
            cancel,
            base_url: crate::RAMA_OAI_BASE.to_owned(),
            delay_ms: 1_500,
            current_year: 2026,
            prefix: MetadataPrefix::UketdDc,
            on_progress: &progress,
            on_backoff: &backoff,
        };
        let guard = RunningGuard::default();
        runtime
            .block_on(run.run(db, mode, &guard))
            .expect("harvest berjalan")
    }

    #[test]
    fn hv01_two_pages_are_harvested_with_polite_delay() {
        let db = Database::open_in_memory().expect("db");
        let transport = ScriptedTransport::new(vec![
            Ok(page(Some("tok-page-2"), "oai::1", "Judul Satu")),
            Ok(page(None, "oai::2", "Judul Dua")),
        ]);
        let sleeper = RecordingSleeper::new();
        let outcome = run_with(
            &db,
            &transport,
            &sleeper,
            SyncMode::Full,
            tokio_util::sync::CancellationToken::new(),
        );
        assert!(matches!(
            outcome,
            HarvestOutcome::Completed { records: 2, .. }
        ));
        let delays = sleeper.requested.lock().expect("delays").clone();
        assert!(!delays.is_empty());
        assert!(delays.iter().all(|delay| *delay >= 1_000));
        let total = db
            .with_conn(|conn| records::count_records(conn))
            .expect("count");
        assert_eq!(total, 2);
    }

    #[test]
    fn hv02_token_with_encoded_equals_is_forwarded_verbatim() {
        let db = Database::open_in_memory().expect("db");
        let token = "metadataPrefix%3Duketd_dc%26offset%3D160";
        let transport = ScriptedTransport::new(vec![
            Ok(page(Some(token), "oai::1", "Judul")),
            Ok(page(None, "oai::2", "Judul Dua")),
        ]);
        let sleeper = RecordingSleeper::new();
        let _ = run_with(
            &db,
            &transport,
            &sleeper,
            SyncMode::Full,
            tokio_util::sync::CancellationToken::new(),
        );
        let seen = transport.seen.lock().expect("seen").clone();
        assert_eq!(seen.len(), 2);
        assert_eq!(seen[1].resumption_token.as_deref(), Some(token));
    }

    #[test]
    fn hv03_bad_token_falls_back_and_retries_once() {
        let db = Database::open_in_memory().expect("db");
        let bad = r#"<OAI-PMH><responseDate>2026-01-01T00:00:00Z</responseDate>
<error code="badResumptionToken">Token kedaluwarsa</error></OAI-PMH>"#;
        let transport = ScriptedTransport::new(vec![
            Ok(page(Some("kedaluwarsa"), "oai::1", "Judul")),
            Ok(bad.to_owned()),
            Ok(page(None, "oai::2", "Judul Dua")),
        ]);
        let sleeper = RecordingSleeper::new();
        let outcome = run_with(
            &db,
            &transport,
            &sleeper,
            SyncMode::Incremental,
            tokio_util::sync::CancellationToken::new(),
        );
        assert!(matches!(outcome, HarvestOutcome::Completed { .. }));
        let seen = transport.seen.lock().expect("seen").clone();
        assert_eq!(seen.len(), 3);
        assert!(seen[2].resumption_token.is_none());
    }

    #[test]
    fn hv04_no_records_match_completes_and_advances_watermark() {
        let db = Database::open_in_memory().expect("db");
        db.with_conn(|conn| sync_state::set_watermark(conn, Some("2025-01-01T00:00:00Z")))
            .expect("watermark");
        let empty = r#"<OAI-PMH><responseDate>2026-02-02T00:00:00Z</responseDate>
<error code="noRecordsMatch">kosong</error></OAI-PMH>"#;
        let transport = ScriptedTransport::new(vec![Ok(empty.to_owned())]);
        let sleeper = RecordingSleeper::new();
        let outcome = run_with(
            &db,
            &transport,
            &sleeper,
            SyncMode::Incremental,
            tokio_util::sync::CancellationToken::new(),
        );
        assert!(matches!(outcome, HarvestOutcome::Completed { .. }));
        let state = db.with_conn(|conn| sync_state::load(conn)).expect("state");
        assert_eq!(
            state.last_complete_datestamp.as_deref(),
            Some("2026-02-02T00:00:00Z")
        );
    }

    #[test]
    fn hv05_rate_limit_waits_long_enough() {
        let db = Database::open_in_memory().expect("db");
        let transport = ScriptedTransport::new(vec![
            Err(RamaError::Net(unimal_net::NetError::RateLimited {
                retry_after_secs: Some(5),
            })),
            Ok(page(None, "oai::1", "Judul")),
        ]);
        let sleeper = RecordingSleeper::new();
        let outcome = run_with(
            &db,
            &transport,
            &sleeper,
            SyncMode::Full,
            tokio_util::sync::CancellationToken::new(),
        );
        assert!(matches!(outcome, HarvestOutcome::Completed { .. }));
        let delays = sleeper.requested.lock().expect("delays").clone();
        assert!(
            delays.iter().any(|delay| *delay >= 5_000),
            "delays: {delays:?}"
        );
    }

    #[test]
    fn hv06_cancellation_stops_immediately() {
        let db = Database::open_in_memory().expect("db");
        let transport = ScriptedTransport::new(vec![Ok(page(Some("tok"), "oai::1", "Judul"))]);
        let sleeper = RecordingSleeper::new();
        let cancel = tokio_util::sync::CancellationToken::new();
        cancel.cancel();
        let outcome = run_with(&db, &transport, &sleeper, SyncMode::Full, cancel);
        assert_eq!(outcome, HarvestOutcome::Paused);
    }

    #[test]
    fn hv07_resume_after_restart_continues_from_token() {
        let db = Database::open_in_memory().expect("db");
        db.with_conn(|conn| {
            sync_state::set_token(conn, Some("tok-halaman-2"), None)?;
            sync_state::set_watermark(conn, Some("2025-01-01T00:00:00Z"))
        })
        .expect("state");
        let transport = ScriptedTransport::new(vec![Ok(page(None, "oai::2", "Judul Dua"))]);
        let sleeper = RecordingSleeper::new();
        let _ = run_with(
            &db,
            &transport,
            &sleeper,
            SyncMode::Incremental,
            tokio_util::sync::CancellationToken::new(),
        );
        let seen = transport.seen.lock().expect("seen").clone();
        assert_eq!(seen[0].resumption_token.as_deref(), Some("tok-halaman-2"));
        let total = db
            .with_conn(|conn| records::count_records(conn))
            .expect("count");
        assert_eq!(total, 1);
    }

    #[test]
    fn hv08_quick_recent_never_advances_watermark_without_history() {
        let db = Database::open_in_memory().expect("db");
        let transport = ScriptedTransport::new(vec![Ok(page(None, "oai::1", "Judul"))]);
        let sleeper = RecordingSleeper::new();
        let _ = run_with(
            &db,
            &transport,
            &sleeper,
            SyncMode::QuickRecent,
            tokio_util::sync::CancellationToken::new(),
        );
        let state = db.with_conn(|conn| sync_state::load(conn)).expect("state");
        assert!(state.last_complete_datestamp.is_none());
        let seen = transport.seen.lock().expect("seen").clone();
        assert!(seen[0].from.is_some(), "quick recent memakai from");
    }

    #[test]
    fn hv09_repeated_token_is_a_loop() {
        let db = Database::open_in_memory().expect("db");
        let transport = ScriptedTransport::new(vec![
            Ok(page(Some("sama"), "oai::1", "Judul")),
            Ok(page(Some("sama"), "oai::2", "Judul Dua")),
        ]);
        let sleeper = RecordingSleeper::new();
        let clock = FakeClock(1_800_000_000_000);
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("runtime");
        let progress = |_progress: crate::harvester::HarvestProgress| {};
        let backoff = |_seconds: u32| {};
        let run = HarvestRun {
            transport: &transport as &dyn OaiTransport,
            sleeper: &sleeper as &dyn AsyncSleeper,
            clock: &clock as &dyn Clock,
            cancel: tokio_util::sync::CancellationToken::new(),
            base_url: crate::RAMA_OAI_BASE.to_owned(),
            delay_ms: 1_500,
            current_year: 2026,
            prefix: MetadataPrefix::UketdDc,
            on_progress: &progress,
            on_backoff: &backoff,
        };
        let guard = RunningGuard::default();
        let result = runtime.block_on(run.run(&db, SyncMode::Full, &guard));
        assert!(matches!(result, Err(RamaError::TokenLoop)));
        assert!(!guard.is_running());
    }

    #[test]
    fn hv10_second_start_is_rejected() {
        let guard = RunningGuard::default();
        assert!(guard.try_acquire());
        assert!(!guard.try_acquire());
        guard.release();
        assert!(guard.try_acquire());
    }

    #[test]
    fn hv11_harvest_requests_never_contain_rdf() {
        let db = Database::open_in_memory().expect("db");
        let transport = ScriptedTransport::new(vec![Ok(page(None, "oai::1", "Judul"))]);
        let sleeper = RecordingSleeper::new();
        let _ = run_with(
            &db,
            &transport,
            &sleeper,
            SyncMode::Full,
            tokio_util::sync::CancellationToken::new(),
        );
        let seen = transport.seen.lock().expect("seen").clone();
        for request in seen {
            let url = request.url().expect("url");
            assert!(!url.as_str().contains("rdf"));
        }
    }

    #[test]
    fn harvested_records_are_searchable() {
        let db = Database::open_in_memory().expect("db");
        let transport = ScriptedTransport::new(vec![Ok(page(None, "oai::1", "Energi Surya"))]);
        let sleeper = RecordingSleeper::new();
        let _ = run_with(
            &db,
            &transport,
            &sleeper,
            SyncMode::Full,
            tokio_util::sync::CancellationToken::new(),
        );
        let search = db
            .with_conn(|conn| {
                records::search(
                    conn,
                    "surya",
                    &SearchFilters::default(),
                    Page::default(),
                    true,
                )
            })
            .expect("search");
        assert_eq!(search.total, 1);
    }
}
