//! Facade `UnimalEngine`: satu pintu untuk RAMA, Portal, akademik, dan pengaturan.

use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use tokio_util::sync::CancellationToken;
use unimal_academic::{campus_links, diff, gpa, schedule};
use unimal_db::store::Database;
use unimal_db::{portal_store, records, settings as db_settings, sync_state};
use unimal_model::{
    AdvisorSummary, CacheBreakdown, CampusLink, Department, ExportFormat, GpaCourse, GpaResult,
    GpaScale, GpaScalePreset, GpaScenario, GradeEvent, NextClass, Page, PortalKind, PortalSnapshot,
    PortalTransportReport, PortalTransportStatus, RamaRecord, RamaStatistics, ReminderPlan,
    RetakePolicy, ScheduleConflict, ScheduleEntry, SearchFilters, SearchPage,
    SelectorProfileStatus, Settings, Subject, SyncMode, SyncStatus, TargetIpsResult,
};
use unimal_portal::transport::{PortalProber, TransportPolicy};
use unimal_portal::{LoadedProfile, PortalError, import_profile_toml, snapshot};
use unimal_rama::advisors;
use unimal_rama::client::{HttpTransport, OaiRequest, OaiTransport};
use unimal_rama::downloader;
use unimal_rama::export;
use unimal_rama::harvester::{HarvestOutcome, HarvestProgress, HarvestRun, RunningGuard};

use crate::config::EngineConfig;
use crate::error::UnimalError;
use crate::events::{CoreEvent, EventBus};
use crate::logger::RingLogger;
use crate::selfcheck::{SelfCheckItem, self_check_items};

/// Jam yang dipakai engine (dapat diinjeksi pada tes).
pub trait EngineClock: Send + Sync {
    /// Waktu sekarang dalam epoch milidetik UTC.
    fn now_ms(&self) -> i64;
}

/// Jam sistem.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemEngineClock;

impl EngineClock for SystemEngineClock {
    fn now_ms(&self) -> i64 {
        unimal_rama::harvester::Clock::now_ms(&unimal_rama::harvester::SystemClock)
    }
}

/// Hasil satu kali sinkronisasi Portal (ringkas).
///
/// `transport` selalu memuat `is_insecure_http` (CORE-HC-09) agar UI dapat menampilkan
/// peringatan Wi-Fi publik pada layar hasil sinkronisasi, bukan hanya pada probe.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct PortalSyncSummary {
    pub snapshots_written: u32,
    pub grade_changes: u32,
    pub parser_mode: String,
    pub transport: PortalTransportReport,
}

/// Engine utama Unimal One.
pub struct UnimalEngine {
    config: EngineConfig,
    db: Arc<Database>,
    settings: Mutex<Settings>,
    selector_profile: Mutex<LoadedProfile>,
    bus: EventBus,
    logger: RingLogger,
    guard: RunningGuard,
    cancel: Mutex<CancellationToken>,
    downloads: Mutex<std::collections::HashMap<i64, CancellationToken>>,
    clock: Arc<dyn EngineClock>,
    closed: AtomicBool,
    lock_file: Mutex<Option<std::fs::File>>,
}

impl std::fmt::Debug for UnimalEngine {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("UnimalEngine")
            .field("config", &self.config)
            .field("closed", &self.closed.load(Ordering::SeqCst))
            .finish()
    }
}

impl UnimalEngine {
    /// Membuka engine: validasi direktori, pragma, migrasi, bersihkan `.part`.
    pub fn initialize(config: EngineConfig) -> Result<Arc<Self>, UnimalError> {
        if config.log_capacity == 0 {
            return Err(UnimalError::InvalidInput {
                field: "log_capacity".to_owned(),
                reason: "harus lebih dari 0".to_owned(),
            });
        }
        std::fs::create_dir_all(&config.data_dir)?;
        std::fs::create_dir_all(&config.cache_dir)?;
        let lock_path = config.lock_path();
        let lock_file = std::fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&lock_path)?;
        if lock_file.try_lock().is_err() {
            return Err(UnimalError::InvalidInput {
                field: "data_dir".to_owned(),
                reason: "engine lain sudah memakai direktori ini".to_owned(),
            });
        }
        let database_path = config.database_path();
        let db = Database::open(&database_path)?;
        let loaded_settings = db.with_conn(|conn| db_settings::load(conn))?;
        let profile = LoadedProfile::builtin()?;
        let _ = downloader::clean_orphan_parts(&config.cache_dir);
        let logger = RingLogger::new(config.log_capacity);
        logger.log(
            "INFO",
            &format!("engine dimulai (versi {})", config.app_version),
        );
        Ok(Arc::new(Self {
            config,
            db: Arc::new(db),
            settings: Mutex::new(loaded_settings),
            selector_profile: Mutex::new(profile),
            bus: EventBus::default(),
            logger,
            guard: RunningGuard::default(),
            cancel: Mutex::new(CancellationToken::new()),
            downloads: Mutex::new(std::collections::HashMap::new()),
            clock: Arc::new(SystemEngineClock),
            closed: AtomicBool::new(false),
            lock_file: Mutex::new(Some(lock_file)),
        }))
    }

    /// Engine dengan jam tiruan (tes deterministik).
    pub fn initialize_with_clock(
        config: EngineConfig,
        clock: Arc<dyn EngineClock>,
    ) -> Result<Arc<Self>, UnimalError> {
        let engine = Self::initialize(config)?;
        // Bangun ulang dengan jam yang diinjeksi tanpa membuka database kedua.
        let inner = Arc::try_unwrap(engine).map_err(|_| UnimalError::Internal)?;
        Ok(Arc::new(Self { clock, ..inner }))
    }

    /// Menutup engine (idempoten): batalkan sync, lepas listener, tutup database.
    pub fn shutdown(&self) {
        if self.closed.swap(true, Ordering::SeqCst) {
            return;
        }
        if let Ok(cancel) = self.cancel.lock() {
            cancel.cancel();
        }
        self.bus.clear();
        if let Ok(mut lock) = self.lock_file.lock()
            && let Some(file) = lock.take()
        {
            let _ = file.unlock();
        }
        self.logger.log("INFO", "engine ditutup");
    }

    /// Apakah engine sudah ditutup.
    #[must_use]
    pub fn is_closed(&self) -> bool {
        self.closed.load(Ordering::SeqCst)
    }

    fn ensure_open(&self) -> Result<(), UnimalError> {
        if self.is_closed() {
            return Err(UnimalError::EngineClosed);
        }
        Ok(())
    }

    /// Waktu sekarang menurut jam engine.
    #[must_use]
    pub fn now_ms(&self) -> i64 {
        self.clock.now_ms()
    }

    /// Bus event untuk didaftari listener UI.
    #[must_use]
    pub fn events(&self) -> EventBus {
        self.bus.clone()
    }

    /// Versi aplikasi yang dilaporkan UI.
    #[must_use]
    pub fn app_version(&self) -> &str {
        &self.config.app_version
    }

    /// Jalur basis data aktif.
    #[must_use]
    pub fn database_path(&self) -> PathBuf {
        self.config.database_path()
    }

    /// Daftar pemeriksaan mandiri tanpa jaringan.
    #[must_use]
    pub fn self_check(&self) -> Vec<SelfCheckItem> {
        self_check_items(&self.db, &self.config, &self.logger)
    }

    /// Log yang sudah disensor.
    #[must_use]
    pub fn get_redacted_logs(&self) -> Vec<String> {
        self.logger.snapshot()
    }

    /// Pencarian lokal.
    pub fn search_rama(
        &self,
        query: &str,
        filters: &SearchFilters,
        page: Page,
    ) -> Result<SearchPage, UnimalError> {
        self.ensure_open()?;
        let published_default = self.settings_value()?.rama_default_published_only;
        Ok(self
            .db
            .with_conn(|conn| records::search(conn, query, filters, page, published_default))?)
    }

    /// Detail satu record.
    pub fn get_record(&self, oai_identifier: &str) -> Result<RamaRecord, UnimalError> {
        self.ensure_open()?;
        Ok(self
            .db
            .with_conn(|conn| records::get_record(conn, oai_identifier))?)
    }

    /// Membalik bookmark.
    pub fn toggle_bookmark(&self, oai_identifier: &str) -> Result<bool, UnimalError> {
        self.ensure_open()?;
        let now = self.now_ms();
        Ok(self
            .db
            .with_conn(|conn| records::toggle_bookmark(conn, oai_identifier, now))?)
    }

    /// Daftar bookmark.
    pub fn list_bookmarks(&self, page: Page) -> Result<Vec<RamaRecord>, UnimalError> {
        self.ensure_open()?;
        Ok(self
            .db
            .with_conn(|conn| records::list_bookmarks(conn, page))?)
    }

    /// Katalog prodi.
    pub fn list_departments(&self) -> Result<Vec<Department>, UnimalError> {
        self.ensure_open()?;
        Ok(self.db.with_conn(|conn| records::list_departments(conn))?)
    }

    /// Daftar subjek.
    pub fn list_subjects(&self) -> Result<Vec<Subject>, UnimalError> {
        self.ensure_open()?;
        Ok(self.db.with_conn(|conn| records::list_subjects(conn))?)
    }

    /// Ringkasan pembimbing.
    pub fn list_advisors(&self, published_only: bool) -> Result<Vec<AdvisorSummary>, UnimalError> {
        self.ensure_open()?;
        let records = self
            .db
            .with_conn(|conn| records::light_records(conn, published_only))?;
        Ok(advisors::summarize(&records, published_only))
    }

    /// Ringkasan satu pembimbing berdasarkan kunci.
    pub fn get_advisor_summary(&self, advisor_key: &str) -> Result<AdvisorSummary, UnimalError> {
        let summaries = self.list_advisors(true)?;
        summaries
            .into_iter()
            .find(|summary| summary.advisor_key == advisor_key)
            .ok_or(UnimalError::NotFound)
    }

    /// Status harvester RAMA.
    pub fn get_rama_sync_status(&self) -> Result<SyncStatus, UnimalError> {
        self.ensure_open()?;
        let state = self.db.with_conn(|conn| sync_state::load(conn))?;
        let mode = match state.active_mode.as_deref() {
            Some("quick_recent") => Some(SyncMode::QuickRecent),
            Some("incremental") => Some(SyncMode::Incremental),
            Some("full") => Some(SyncMode::Full),
            _ => None,
        };
        let sync_state_value = if self.guard.is_running() {
            unimal_model::SyncState::Fetching
        } else if state.last_error.is_some() {
            unimal_model::SyncState::Failed
        } else {
            unimal_model::SyncState::Idle
        };
        Ok(SyncStatus {
            mode,
            state: sync_state_value,
            pages_fetched_session: state.pages_fetched_session,
            records_total_indexed: state.records_total_indexed,
            last_complete_datestamp: state.last_complete_datestamp,
            token_expires_at_utc: state.token_expires_at_utc,
            last_sync_at_ms: state.last_sync_at_ms,
            last_error: state.last_error,
        })
    }

    /// Daftar set RAMA yang tersimpan (hasil `sync_rama_sets`). Lokal, tanpa jaringan.
    pub fn list_rama_sets(&self) -> Result<Vec<unimal_model::RamaSet>, UnimalError> {
        self.ensure_open()?;
        Ok(self.db.with_conn(|conn| records::list_rama_sets(conn))?)
    }

    /// Membangun ulang indeks FTS (perbaikan setelah `self_check` melaporkan drift).
    /// Mengembalikan jumlah record yang terindeks ulang. Blokir singkat: panggil dari thread kerja UI.
    pub fn reindex_rama_fts(&self) -> Result<u64, UnimalError> {
        self.ensure_open()?;
        let indexed = self.db.with_conn(records::reindex_fts)?;
        self.logger.log(
            "INFO",
            &format!("reindex_rama_fts: {indexed} record terindeks ulang"),
        );
        Ok(indexed)
    }

    /// Statistik katalog lokal (angka nyata, dihitung ulang dari tabel).
    pub fn get_rama_statistics(&self) -> Result<RamaStatistics, UnimalError> {
        self.ensure_open()?;
        Ok(self.db.with_conn(|conn| records::statistics(conn))?)
    }

    /// Menghentikan sinkronisasi yang sedang berjalan (< 500 ms).
    pub fn pause_rama_sync(&self) {
        if let Ok(cancel) = self.cancel.lock() {
            cancel.cancel();
        }
        self.bus.emit(CoreEvent::SyncPaused);
    }

    fn fresh_cancel(&self) -> CancellationToken {
        let token = CancellationToken::new();
        if let Ok(mut guard) = self.cancel.lock() {
            *guard = token.clone();
        }
        token
    }

    /// Menjalankan satu sesi harvest secara sinkron (dipakai tes dan UI Windows).
    pub async fn run_rama_sync(
        &self,
        mode: SyncMode,
        transport: Arc<dyn OaiTransport>,
    ) -> Result<HarvestOutcome, UnimalError> {
        self.ensure_open()?;
        if self.guard.is_running() {
            return Err(UnimalError::SyncAlreadyRunning);
        }
        let settings = self.settings_value()?;
        let cancel = self.fresh_cancel();
        let clock = unimal_rama::harvester::SystemClock;
        let sleeper = unimal_rama::harvester::TokioSleeper;
        let progress = |progress: HarvestProgress| {
            self.bus.emit(CoreEvent::SyncProgress {
                pages: progress.pages,
                records: progress.records,
                total_estimate: None,
            });
        };
        let backoff = |seconds: u32| {
            self.bus.emit(CoreEvent::SyncBackingOff { seconds });
        };
        self.bus.emit(CoreEvent::SyncStarted { mode });
        let run = HarvestRun {
            transport: transport.as_ref(),
            sleeper: &sleeper,
            clock: &clock,
            cancel,
            base_url: unimal_rama::RAMA_OAI_BASE.to_owned(),
            delay_ms: settings.rama_delay_ms,
            current_year: 2026,
            prefix: unimal_rama::MetadataPrefix::UketdDc,
            on_progress: &progress,
            on_backoff: &backoff,
        };
        let outcome = run.run(&self.db, mode, &RunningGuard::default()).await?;
        match &outcome {
            HarvestOutcome::Completed {
                records, deleted, ..
            } => {
                self.bus.emit(CoreEvent::SyncCompleted {
                    records: *records,
                    deleted: *deleted,
                });
            }
            HarvestOutcome::Paused => self.bus.emit(CoreEvent::SyncPaused),
            HarvestOutcome::Failed { code } => self.bus.emit(CoreEvent::SyncFailed {
                error_code: code.clone(),
            }),
        }
        Ok(outcome)
    }

    /// Menjalankan sinkronisasi di latar belakang (segera kembali).
    pub fn start_rama_sync(self: &Arc<Self>, mode: SyncMode) -> Result<(), UnimalError> {
        self.ensure_open()?;
        if self.guard.is_running() {
            return Err(UnimalError::SyncAlreadyRunning);
        }
        let handle =
            tokio::runtime::Handle::try_current().map_err(|_| UnimalError::InvalidInput {
                field: "runtime".to_owned(),
                reason: "sinkronisasi latar belakang memerlukan runtime tokio".to_owned(),
            })?;
        let engine = Arc::clone(self);
        let cancel = self.fresh_cancel();
        self.bus.emit(CoreEvent::SyncStarted { mode });
        handle.spawn(async move {
            if !engine.guard.try_acquire() {
                engine.bus.emit(CoreEvent::SyncFailed {
                    error_code: "E_SYNC_ALREADY_RUNNING".to_owned(),
                });
                return;
            }
            let result = engine.sync_once(mode, cancel).await;
            engine.guard.release();
            if let Err(error) = result {
                engine.bus.emit(CoreEvent::SyncFailed {
                    error_code: error.code().to_owned(),
                });
            }
        });
        Ok(())
    }

    async fn sync_once(
        &self,
        mode: SyncMode,
        cancel: CancellationToken,
    ) -> Result<HarvestOutcome, UnimalError> {
        let settings = self.settings_value()?;
        let transport = HttpTransport::new()?;
        let clock = unimal_rama::harvester::SystemClock;
        let sleeper = unimal_rama::harvester::TokioSleeper;
        let bus = self.bus.clone();
        let progress = move |progress: HarvestProgress| {
            bus.emit(CoreEvent::SyncProgress {
                pages: progress.pages,
                records: progress.records,
                total_estimate: None,
            });
        };
        let bus_backoff = self.bus.clone();
        let backoff = move |seconds: u32| {
            bus_backoff.emit(CoreEvent::SyncBackingOff { seconds });
        };
        let run = HarvestRun {
            transport: &transport,
            sleeper: &sleeper,
            clock: &clock,
            cancel,
            base_url: unimal_rama::RAMA_OAI_BASE.to_owned(),
            delay_ms: settings.rama_delay_ms,
            current_year: 2026,
            prefix: unimal_rama::MetadataPrefix::UketdDc,
            on_progress: &progress,
            on_backoff: &backoff,
        };
        Ok(run.run(&self.db, mode, &self.guard).await?)
    }

    /// Mengambil daftar set RAMA (satu koneksi, dijaga penjaga harvest).
    pub async fn sync_rama_sets(&self) -> Result<usize, UnimalError> {
        self.ensure_open()?;
        if !self.guard.try_acquire() {
            return Err(UnimalError::SyncAlreadyRunning);
        }
        let result = async {
            let transport = HttpTransport::new()?;
            let request = OaiRequest::list_sets(unimal_rama::RAMA_OAI_BASE);
            let body = transport.fetch(&request).await?;
            let page = unimal_rama::parse_oai_page(&body, unimal_model::MetadataSource::UketdDc, 2026)?;
            let now = self.now_ms();
            self.db.with_conn(|conn| {
                for set in &page.sets {
                    conn.execute(
                        "INSERT INTO rama_sets (set_spec_raw, set_spec_decoded, set_kind, set_name, updated_at_ms)
                         VALUES (?1, ?2, ?3, ?4, ?5)
                         ON CONFLICT(set_spec_raw) DO UPDATE SET
                            set_spec_decoded = excluded.set_spec_decoded,
                            set_kind = excluded.set_kind,
                            set_name = excluded.set_name,
                            updated_at_ms = excluded.updated_at_ms",
                        rusqlite::params![
                            &set.set_spec_raw,
                            &set.set_spec_decoded,
                            &set.set_kind,
                            &set.set_name,
                            now
                        ],
                    )?;
                }
                Ok(())
            })?;
            Ok(page.sets.len())
        }
        .await;
        self.guard.release();
        result
    }

    fn settings_value(&self) -> Result<Settings, UnimalError> {
        self.settings
            .lock()
            .map(|settings| settings.clone())
            .map_err(|_| UnimalError::Internal)
    }

    /// Pengaturan saat ini.
    pub fn get_settings(&self) -> Result<Settings, UnimalError> {
        self.ensure_open()?;
        self.settings_value()
    }

    /// Memperbarui satu pengaturan setelah validasi rentang.
    pub fn update_setting(&self, key: &str, json_value: &str) -> Result<Settings, UnimalError> {
        self.ensure_open()?;
        if key == db_settings::KEY_ALLOW_INSECURE {
            return Err(UnimalError::InvalidInput {
                field: key.to_owned(),
                reason: "gunakan set_allow_insecure_http_portal".to_owned(),
            });
        }
        let now = self.now_ms();
        self.db
            .with_conn(|conn| db_settings::set_value(conn, key, json_value, now))?;
        let reloaded = self.db.with_conn(|conn| db_settings::load(conn))?;
        if let Ok(mut settings) = self.settings.lock() {
            *settings = reloaded.clone();
        }
        Ok(reloaded)
    }

    /// Menyetujui/mencabut izin HTTP Portal.
    pub fn set_allow_insecure_http_portal(&self, allow: bool) -> Result<Settings, UnimalError> {
        self.ensure_open()?;
        let now = self.now_ms();
        let json = if allow { "true" } else { "false" };
        self.db.with_conn(|conn| {
            db_settings::set_value(conn, db_settings::KEY_ALLOW_INSECURE, json, now)
        })?;
        let mut settings = self.settings_value()?;
        settings.portal_allow_insecure_http = allow;
        if let Ok(mut guard) = self.settings.lock() {
            *guard = settings.clone();
        }
        Ok(settings)
    }

    /// Probe transport Portal.
    pub async fn probe_portal_transport(&self) -> Result<PortalTransportStatus, UnimalError> {
        self.ensure_open()?;
        let prober = PortalProber::new()?;
        Ok(prober.probe_transport().await)
    }

    /// Probe transport Portal beserta flag keamanan yang wajib dipancarkan (CORE-HC-09).
    pub async fn probe_portal_transport_report(
        &self,
    ) -> Result<PortalTransportReport, UnimalError> {
        Ok(PortalTransportReport::new(
            self.probe_portal_transport().await?,
        ))
    }

    /// Menutup sesi Portal.
    ///
    /// Cookie jar Portal hanya hidup di dalam satu pemanggilan `portal_login_and_sync`
    /// dan tidak pernah dipersistensikan, sehingga operasi ini idempoten dan tidak
    /// menghapus data pengguna (CORE-HC-17).
    pub fn portal_logout(&self) -> Result<(), UnimalError> {
        self.ensure_open()?;
        self.logger.log("INFO", "portal: sesi ditutup");
        Ok(())
    }

    /// Membatalkan unduhan lampiran (idempoten).
    ///
    /// Bila unduhan sedang berjalan, transfer dihentikan pada potongan badan berikutnya
    /// dan berkas `.part` tidak pernah dipromosikan menjadi berkas final.
    pub fn cancel_download(&self, attachment_id: i64) -> Result<(), UnimalError> {
        self.ensure_open()?;
        if let Ok(downloads) = self.downloads.lock()
            && let Some(token) = downloads.get(&attachment_id)
        {
            token.cancel();
        }
        Ok(())
    }

    /// Status profil selektor Portal.
    pub fn get_selector_profile_status(&self) -> SelectorProfileStatus {
        self.selector_profile
            .lock()
            .map(|profile| profile.status)
            .unwrap_or(SelectorProfileStatus::UnverifiedDefault)
    }

    /// Mengimpor profil selektor pengguna (tidak pernah menaikkan status).
    pub fn import_portal_selector_profile(
        &self,
        toml_text: &str,
    ) -> Result<SelectorProfileStatus, UnimalError> {
        self.ensure_open()?;
        let loaded = import_profile_toml(toml_text)?;
        let status = loaded.status;
        if let Ok(mut profile) = self.selector_profile.lock() {
            *profile = loaded;
        }
        Ok(status)
    }

    /// Menguji parse HTML tersimpan tanpa jaringan dan tanpa menyimpan apa pun.
    pub fn test_parse_portal_html(
        &self,
        kind: PortalKind,
        html: &str,
    ) -> Result<String, UnimalError> {
        self.ensure_open()?;
        let profile = self
            .selector_profile
            .lock()
            .map(|profile| profile.clone())
            .map_err(|_| UnimalError::Internal)?;
        let summary = match kind {
            PortalKind::Schedule => {
                let outcome = unimal_portal::parse_schedule(&profile, html)?;
                serde_json::json!({
                    "rows": outcome.items.len(),
                    "warnings": outcome.warnings,
                })
            }
            PortalKind::Krs => {
                let outcome = unimal_portal::parse_krs(&profile, html)?;
                serde_json::json!({
                    "rows": outcome.items.len(),
                    "warnings": outcome.warnings,
                })
            }
            PortalKind::Khs | PortalKind::Transcript | PortalKind::ProfileSummary => {
                let outcome = unimal_portal::parse_khs(&profile, html)?;
                serde_json::json!({
                    "rows": outcome.items.courses.len(),
                    "ips": outcome.items.ips,
                    "warnings": outcome.warnings,
                })
            }
        };
        Ok(summary.to_string())
    }

    /// Snapshot Portal tersimpan.
    pub fn get_portal_cached_snapshots(&self) -> Result<Vec<PortalSnapshot>, UnimalError> {
        self.ensure_open()?;
        Ok(snapshot::list(&self.db)?)
    }

    /// Menghapus seluruh data Portal.
    pub fn purge_portal_data(&self) -> Result<u64, UnimalError> {
        self.ensure_open()?;
        Ok(snapshot::purge(&self.db)?)
    }

    /// Event perubahan nilai KHS.
    pub fn list_grade_events(&self, limit: u32) -> Result<Vec<GradeEvent>, UnimalError> {
        self.ensure_open()?;
        Ok(self
            .db
            .with_conn(|conn| portal_store::list_grade_events(conn, limit))?)
    }

    /// Menandai seluruh event nilai sebagai dibaca.
    pub fn mark_grade_events_read(&self) -> Result<u32, UnimalError> {
        self.ensure_open()?;
        Ok(self
            .db
            .with_conn(|conn| portal_store::mark_grade_events_read(conn))?)
    }

    /// Menyimpan snapshot KHS baru dan menghasilkan event diff dalam satu transaksi.
    pub fn store_khs_snapshot(
        &self,
        semester_label: &str,
        courses: &[unimal_model::KhsCourse],
        ips: Option<f64>,
        parser_mode: &str,
        source_is_https: bool,
    ) -> Result<u32, UnimalError> {
        self.ensure_open()?;
        let now = self.now_ms();
        let previous = snapshot::load_khs(&self.db)?;
        let previous_semesters = previous.map(|previous| {
            vec![diff::SemesterKhs {
                label: semester_label.to_owned(),
                courses: previous.courses,
            }]
        });
        let current = vec![diff::SemesterKhs {
            label: semester_label.to_owned(),
            courses: courses.to_vec(),
        }];
        let changes = diff::diff_snapshots(previous_semesters.as_deref(), &current);
        let account = self.db.with_conn(|conn| {
            let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
            for change in &changes {
                portal_store::insert_grade_event(
                    &tx,
                    &GradeEvent {
                        id: 0,
                        semester_label: change.semester_label.clone(),
                        course_code: change.course_code.clone(),
                        course_name: change.course_name.clone(),
                        old_grade: change.old_grade.clone(),
                        new_grade: change.new_grade.clone(),
                        is_read: false,
                        detected_at_ms: now,
                    },
                )?;
            }
            portal_store::save_snapshot(
                &tx,
                PortalKind::Khs,
                &serde_json::to_string(&(courses, ips))?,
                source_is_https,
                parser_mode,
                now,
            )?;
            tx.commit()?;
            Ok(changes.len() as u32)
        })?;
        if account > 0 {
            self.bus.emit(CoreEvent::GradeChanged { count: account });
        }
        Ok(account)
    }

    /// Menghitung IPS/IPK dari daftar mata kuliah.
    pub fn compute_gpa_what_if(
        &self,
        courses: &[GpaCourse],
        preset: GpaScalePreset,
        policy: RetakePolicy,
    ) -> Result<GpaResult, UnimalError> {
        self.ensure_open()?;
        let scale = match preset {
            GpaScalePreset::IndonesiaDefault => GpaScale::indonesia_default(),
            GpaScalePreset::PlusMinus370 => GpaScale::plus_minus_370(),
            GpaScalePreset::Custom => {
                let settings = self.settings_value()?;
                match settings.gpa_scale_preset.as_str() {
                    "plus_minus_370" => GpaScale::plus_minus_370(),
                    _ => GpaScale::indonesia_default(),
                }
            }
        };
        Ok(gpa::compute(courses, &scale, policy))
    }

    /// Menghitung IPS minimum untuk target IPK.
    pub fn compute_target_ips(
        &self,
        current_sks: i64,
        current_gpa: f64,
        remaining_sks: i64,
        target_gpa: f64,
    ) -> Result<TargetIpsResult, UnimalError> {
        self.ensure_open()?;
        Ok(gpa::target_ips(
            current_sks,
            current_gpa,
            remaining_sks,
            target_gpa,
        )?)
    }

    /// Menyimpan skenario IPK.
    pub fn save_gpa_scenario(
        &self,
        id: &str,
        label: &str,
        courses: &[GpaCourse],
    ) -> Result<(), UnimalError> {
        self.ensure_open()?;
        if id.trim().is_empty() {
            return Err(UnimalError::InvalidInput {
                field: "id".to_owned(),
                reason: "tidak boleh kosong".to_owned(),
            });
        }
        let now = self.now_ms();
        Ok(self
            .db
            .with_conn(|conn| portal_store::save_scenario(conn, id, label, courses, now))?)
    }

    /// Daftar skenario IPK.
    pub fn list_gpa_scenarios(&self) -> Result<Vec<GpaScenario>, UnimalError> {
        self.ensure_open()?;
        Ok(self
            .db
            .with_conn(|conn| portal_store::list_scenarios(conn))?)
    }

    /// Menghapus skenario IPK.
    pub fn delete_gpa_scenario(&self, id: &str) -> Result<bool, UnimalError> {
        self.ensure_open()?;
        Ok(self
            .db
            .with_conn(|conn| portal_store::delete_scenario(conn, id))?)
    }

    /// Bentrok jadwal.
    pub fn list_schedule_conflicts(&self, entries: &[ScheduleEntry]) -> Vec<ScheduleConflict> {
        schedule::detect_conflicts(entries)
    }

    /// Kelas berikutnya (WIB).
    pub fn get_next_class_wib(&self, entries: &[ScheduleEntry], now_ms: i64) -> NextClass {
        schedule::next_class(entries, now_ms)
    }

    /// Rencana pengingat 7 hari.
    pub fn plan_class_reminders(
        &self,
        entries: &[ScheduleEntry],
        minutes_before: u32,
    ) -> Vec<ReminderPlan> {
        schedule::plan_reminders(entries, self.now_ms(), minutes_before)
    }

    /// Direktori resmi kampus.
    #[must_use]
    pub fn list_campus_directory(&self) -> Vec<CampusLink> {
        campus_links()
    }

    /// Pemakaian cache lampiran.
    pub fn get_cache_breakdown(&self) -> Result<CacheBreakdown, UnimalError> {
        self.ensure_open()?;
        let mut total: u64 = 0;
        let mut count: u32 = 0;
        if let Ok(entries) = std::fs::read_dir(&self.config.cache_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_file()
                    && let Ok(meta) = entry.metadata()
                {
                    total += meta.len();
                    count += 1;
                }
            }
        }
        Ok(CacheBreakdown {
            total_bytes: total,
            file_count: count,
        })
    }

    /// Membersihkan cache lampiran mengikuti kebijakan LRU/kuota.
    pub fn clear_pdf_cache(&self, include_bookmarked: bool) -> Result<u64, UnimalError> {
        self.ensure_open()?;
        let entries = self.db.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT a.local_path, a.local_size_bytes, a.last_accessed_ms,
                        COALESCE(r.is_bookmarked, 0)
                 FROM rama_attachments a
                 LEFT JOIN rama_records r ON r.oai_identifier = a.oai_identifier
                 WHERE a.local_path IS NOT NULL",
            )?;
            let rows = stmt.query_map([], |row| {
                Ok(unimal_rama::downloader::CacheEntry {
                    path: row.get(0)?,
                    size_bytes: row.get::<_, Option<i64>>(1)?.unwrap_or(0).max(0) as u64,
                    last_accessed_ms: row.get::<_, Option<i64>>(2)?.unwrap_or(0),
                    bookmarked: row.get::<_, i64>(3)? == 1,
                })
            })?;
            Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
        })?;
        let mut freed: u64 = 0;
        for entry in entries {
            if entry.bookmarked && !include_bookmarked {
                continue;
            }
            if std::fs::remove_file(&entry.path).is_ok() {
                freed += entry.size_bytes;
            }
            self.db.with_conn(|conn| {
                conn.execute(
                    "UPDATE rama_attachments SET local_path = NULL, local_size_bytes = NULL,
                        sha256_hex = NULL WHERE local_path = ?1",
                    rusqlite::params![entry.path],
                )?;
                Ok(())
            })?;
        }
        Ok(freed)
    }

    /// Ekspor record ke format sitasi.
    pub fn export_records(
        &self,
        ids: &[String],
        format: ExportFormat,
    ) -> Result<Vec<u8>, UnimalError> {
        self.ensure_open()?;
        let records = self
            .db
            .with_conn(|conn| records::records_by_ids(conn, ids))?;
        export::export(&records, format).map_err(|reason| UnimalError::InvalidInput {
            field: "export".to_owned(),
            reason,
        })
    }

    /// Ekspor langsung ke writer (dipakai FFI untuk Android SAF).
    pub fn export_records_to_writer(
        &self,
        ids: &[String],
        format: ExportFormat,
        writer: &mut dyn Write,
    ) -> Result<u32, UnimalError> {
        let count = ids.len() as u32;
        let bytes = self.export_records(ids, format)?;
        writer.write_all(&bytes)?;
        writer.flush()?;
        Ok(count)
    }

    /// Menyalin lampiran tersimpan ke writer (Android SAF).
    pub fn copy_attachment_to_writer(
        &self,
        attachment_id: i64,
        writer: &mut dyn Write,
    ) -> Result<u64, UnimalError> {
        self.ensure_open()?;
        let path: Option<String> = self.db.with_conn(|conn| {
            let path = conn
                .query_row(
                    "SELECT local_path FROM rama_attachments WHERE id = ?1",
                    rusqlite::params![attachment_id],
                    |row| row.get::<_, Option<String>>(0),
                )
                .ok()
                .flatten();
            Ok(path)
        })?;
        let path = path.ok_or(UnimalError::NotFound)?;
        let bytes = std::fs::read(&path)?;
        writer.write_all(&bytes)?;
        writer.flush()?;
        Ok(bytes.len() as u64)
    }

    /// Mengunduh satu lampiran ke cache.
    pub async fn download_attachment(&self, attachment_id: i64) -> Result<String, UnimalError> {
        self.ensure_open()?;
        let settings = self.settings_value()?;
        let rows = self.db.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT a.url, a.doc_slot, a.file_name, a.extension, a.access_rights,
                        COALESCE(r.eprint_id, 0)
                 FROM rama_attachments a
                 JOIN rama_records r ON r.oai_identifier = a.oai_identifier
                 WHERE a.id = ?1",
            )?;
            let rows = stmt.query_map(rusqlite::params![attachment_id], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, Option<i64>>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, i64>(5)?,
                ))
            })?;
            Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
        })?;
        let (url, slot, file_name, extension, access_rights, eprint_id) =
            rows.into_iter().next().ok_or(UnimalError::NotFound)?;
        if access_rights != "public" {
            return Err(UnimalError::SecurityBlocked {
                rule: "lampiran tidak publik tidak diunduh".to_owned(),
            });
        }
        let plan = downloader::plan_download(
            &url,
            eprint_id,
            slot.map(|value| value as u32),
            &file_name,
            &extension,
            settings.rama_pdf_cache_quota_bytes,
        )?;
        let client = unimal_net::base_client()?;
        self.bus.emit(CoreEvent::DownloadProgress {
            attachment_id,
            received: 0,
            total: None,
        });
        let cancel = CancellationToken::new();
        if let Ok(mut downloads) = self.downloads.lock() {
            downloads.insert(attachment_id, cancel.clone());
        }
        let result = downloader::download_attachment_cancellable(
            &client,
            &plan,
            &self.config.cache_dir,
            &cancel,
        )
        .await;
        if let Ok(mut downloads) = self.downloads.lock() {
            downloads.remove(&attachment_id);
        }
        match result {
            Ok(path) => {
                let size = std::fs::metadata(&path).map(|meta| meta.len()).unwrap_or(0);
                let now = self.now_ms();
                self.db.with_conn(|conn| {
                    conn.execute(
                        "UPDATE rama_attachments SET local_path = ?1, local_size_bytes = ?2,
                            last_accessed_ms = ?3 WHERE id = ?4",
                        rusqlite::params![
                            path.to_string_lossy().to_string(),
                            size as i64,
                            now,
                            attachment_id
                        ],
                    )?;
                    Ok(())
                })?;
                self.bus.emit(CoreEvent::DownloadFinished { attachment_id });
                Ok(path.to_string_lossy().to_string())
            }
            Err(error) => {
                self.bus.emit(CoreEvent::DownloadFailed {
                    attachment_id,
                    error_code: error.code().to_owned(),
                });
                Err(error.into())
            }
        }
    }

    /// Login Portal lalu sinkronkan seluruh halaman yang dikenal profil.
    ///
    /// Profil bawaan belum terverifikasi sehingga fungsi ini mengembalikan
    /// `SelectorsNotVerified` **sebelum** mengirim kredensial apa pun.
    pub async fn portal_login_and_sync(
        &self,
        username: &str,
        password: &str,
    ) -> Result<PortalSyncSummary, UnimalError> {
        self.ensure_open()?;
        let profile = self
            .selector_profile
            .lock()
            .map(|profile| profile.clone())
            .map_err(|_| UnimalError::Internal)?;
        if !profile.status.can_parse() {
            return Err(UnimalError::SelectorsNotVerified);
        }
        let policy = self.transport_policy()?;
        let prober = PortalProber::new()?;
        let transport = prober.probe_transport().await;
        let http = unimal_portal::ReqwestPortalHttp::new(policy.allow_insecure_http)?;
        let mut session =
            unimal_portal::PortalSession::new(profile.clone(), policy, Arc::new(http));
        session
            .login(
                unimal_portal::Credentials::new(username, password),
                transport,
                self.now_ms(),
            )
            .await?;
        let mut snapshots_written: u32 = 0;
        let mut grade_changes: u32 = 0;
        let parser_mode = profile.status.parser_mode();
        let source_is_https = matches!(transport, PortalTransportStatus::HttpsAvailable);

        let schedule_url = policy.resolve(&profile.profile.schedule.url);
        if !profile.profile.schedule.url.trim().is_empty() {
            let page = session.fetch_page(&schedule_url).await?;
            let outcome = unimal_portal::parse_schedule(&profile, &page.body)?;
            snapshot::save_schedule(
                &self.db,
                &outcome.items,
                source_is_https,
                parser_mode,
                self.now_ms(),
            )?;
            snapshots_written += 1;
        }
        let krs_url = policy.resolve(&profile.profile.krs.url);
        if !profile.profile.krs.url.trim().is_empty() {
            let page = session.fetch_page(&krs_url).await?;
            let outcome = unimal_portal::parse_krs(&profile, &page.body)?;
            snapshot::save_krs(
                &self.db,
                &outcome.items,
                source_is_https,
                parser_mode,
                self.now_ms(),
            )?;
            snapshots_written += 1;
        }
        let khs_url = policy.resolve(&profile.profile.khs.url);
        if !profile.profile.khs.url.trim().is_empty() {
            let page = session.fetch_page(&khs_url).await?;
            let outcome = unimal_portal::parse_khs(&profile, &page.body)?;
            grade_changes = self.store_khs_snapshot(
                &unimal_model::timefmt::format_date_utc(self.now_ms()),
                &outcome.items.courses,
                outcome.items.ips,
                parser_mode,
                source_is_https,
            )?;
            snapshots_written += 1;
        }
        session.logout();
        self.bus.emit(CoreEvent::PortalSynced {
            snapshots: snapshots_written,
        });
        Ok(PortalSyncSummary {
            snapshots_written,
            grade_changes,
            parser_mode: parser_mode.to_owned(),
            transport: PortalTransportReport::new(transport),
        })
    }

    /// Mencatat kegagalan Portal pada log yang disensor.
    pub fn note_portal_error(&self, error: &PortalError) {
        self.logger
            .log("WARN", &format!("portal: {}", error.code()));
    }

    /// Kebijakan transport yang sedang berlaku.
    pub fn transport_policy(&self) -> Result<TransportPolicy, UnimalError> {
        Ok(TransportPolicy {
            allow_insecure_http: self.settings_value()?.portal_allow_insecure_http,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use unimal_model::{PortalTransportReport, PortalTransportStatus};

    /// CORE-HC-09: ringkasan sinkronisasi wajib memuat flag `is_insecure_http`.
    #[test]
    fn summary_carries_insecure_http_flag() {
        let summary = PortalSyncSummary {
            snapshots_written: 2,
            grade_changes: 1,
            parser_mode: "user_imported".to_owned(),
            transport: PortalTransportReport::new(PortalTransportStatus::HttpOnlyAvailable {
                tls_failure: false,
            }),
        };
        assert!(summary.transport.is_insecure_http);
        let json = serde_json::to_string(&summary).expect("json");
        assert!(json.contains("\"is_insecure_http\":true"), "{json}");
        assert!(json.contains("\"warning\":"), "{json}");
    }

    /// Transport HTTPS tidak boleh memancarkan peringatan palsu.
    #[test]
    fn summary_with_https_has_no_warning() {
        let summary = PortalSyncSummary {
            snapshots_written: 0,
            grade_changes: 0,
            parser_mode: "unverified_default".to_owned(),
            transport: PortalTransportReport::new(PortalTransportStatus::HttpsAvailable),
        };
        assert!(!summary.transport.is_insecure_http);
        assert!(summary.transport.warning.is_none());
    }
}
