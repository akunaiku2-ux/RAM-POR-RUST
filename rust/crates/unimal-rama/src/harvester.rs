//! Polite incremental harvester OAI-PMH 2.0.
//!
//! Aturan inti (§7.6): satu halaman per iterasi, jeda sopan minimal 1 detik,
//! watermark hanya maju setelah daftar selesai penuh, dan `Pause` harus
//! menghentikan proses dalam waktu kurang dari 500 ms.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use tokio_util::sync::CancellationToken;
use unimal_db::store::Database;
use unimal_db::{records, sync_state};
use unimal_model::timefmt;
use unimal_model::{MetadataSource, SyncMode};

use crate::client::{BoxFuture, MetadataPrefix, OaiRequest, OaiTransport};

/// Jeda 90 hari untuk `QuickRecent`.
pub const QUICK_RECENT_WINDOW_MS: i64 = 90 * 24 * 60 * 60 * 1_000;
/// Batas pengaman halaman per sesi.
pub const MAX_PAGES_PER_SESSION: u32 = 10_000;
/// Margin minimum sebelum token dianggap kedaluwarsa.
pub const TOKEN_MARGIN_MS: i64 = 60_000;

/// Sumber waktu yang dapat diinjeksi.
pub trait Clock: Send + Sync {
    /// Waktu sekarang dalam epoch milidetik UTC.
    fn now_ms(&self) -> i64;
}

/// Jam sistem sebenarnya.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now_ms(&self) -> i64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_millis() as i64)
            .unwrap_or(0)
    }
}

/// Penidur yang dapat diganti pada tes (waktu tiruan).
pub trait AsyncSleeper: Send + Sync {
    /// Menunggu `ms` milidetik.
    fn sleep_ms(&self, ms: u64) -> BoxFuture<()>;
}

/// Penidur produksi.
#[derive(Debug, Clone, Copy, Default)]
pub struct TokioSleeper;

impl AsyncSleeper for TokioSleeper {
    fn sleep_ms(&self, ms: u64) -> BoxFuture<()> {
        Box::pin(tokio::time::sleep(std::time::Duration::from_millis(ms)))
    }
}

/// Kemajuan satu halaman untuk diteruskan sebagai event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HarvestProgress {
    pub mode: SyncMode,
    pub pages: u32,
    pub records: u64,
    pub deleted: u64,
    pub duration_ms: u64,
}

/// Hasil akhir satu sesi harvest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HarvestOutcome {
    Completed {
        records: u64,
        deleted: u64,
        watermark: Option<String>,
    },
    Paused,
    Failed {
        code: String,
    },
}

/// Penjaga agar hanya satu harvest aktif (berlaku juga untuk `ListSets`).
#[derive(Debug, Clone, Default)]
pub struct RunningGuard {
    running: Arc<AtomicBool>,
}

impl RunningGuard {
    /// Mencoba mengambil hak jalan; `false` bila sudah ada yang berjalan.
    pub fn try_acquire(&self) -> bool {
        self.running
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_ok()
    }

    /// Melepas hak jalan (idempoten).
    pub fn release(&self) {
        self.running.store(false, Ordering::SeqCst);
    }

    /// Apakah ada harvest aktif.
    #[must_use]
    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::SeqCst)
    }
}

/// Memilih permintaan berikutnya berdasarkan state tersimpan.
#[must_use]
pub fn plan_request(
    base_url: &str,
    state: &sync_state::SyncStateRow,
    mode: SyncMode,
    prefix: MetadataPrefix,
    now_ms: i64,
) -> OaiRequest {
    if let Some(token) = state.active_resumption_token.as_deref() {
        let token_valid = match state.token_expires_at_utc.as_deref() {
            Some(expires) => timefmt::iso_is_future(expires, now_ms, TOKEN_MARGIN_MS),
            None => true,
        };
        if token_valid && !token.is_empty() {
            return OaiRequest::resume(base_url, token);
        }
    }
    let from = match mode {
        SyncMode::QuickRecent => Some(timefmt::format_iso8601_utc(now_ms - QUICK_RECENT_WINDOW_MS)),
        SyncMode::Incremental => state.last_complete_datestamp.clone(),
        SyncMode::Full => None,
    };
    OaiRequest::list_records(base_url, prefix, from)
}

/// Konfigurasi satu sesi harvest.
pub struct HarvestRun<'a> {
    pub transport: &'a dyn OaiTransport,
    pub sleeper: &'a dyn AsyncSleeper,
    pub clock: &'a dyn Clock,
    pub cancel: CancellationToken,
    pub base_url: String,
    pub delay_ms: u32,
    pub current_year: i32,
    pub prefix: MetadataPrefix,
    pub on_progress: &'a (dyn Fn(HarvestProgress) + Send + Sync),
    pub on_backoff: &'a (dyn Fn(u32) + Send + Sync),
}

fn is_fatal(error: &crate::error::RamaError) -> bool {
    !error.retryable()
}

async fn sleep_or_cancel(run: &HarvestRun<'_>, ms: u64) -> bool {
    if run.cancel.is_cancelled() {
        return false;
    }
    tokio::select! {
        () = run.sleeper.sleep_ms(ms) => true,
        () = run.cancel.cancelled() => false,
    }
}

impl HarvestRun<'_> {
    /// Menjalankan satu sesi harvest sampai `Completed`, `Paused`, atau `Failed`.
    pub async fn run(
        &self,
        db: &Database,
        mode: SyncMode,
        guard: &RunningGuard,
    ) -> Result<HarvestOutcome, crate::error::RamaError> {
        if !guard.try_acquire() {
            return Err(crate::error::RamaError::SyncAlreadyRunning);
        }
        let outcome = self.run_inner(db, mode).await;
        guard.release();
        outcome
    }

    async fn run_inner(
        &self,
        db: &Database,
        mode: SyncMode,
    ) -> Result<HarvestOutcome, crate::error::RamaError> {
        let source: MetadataSource = self.prefix.source();
        let mut state = db.with_conn(|conn| sync_state::load(conn))?;
        state.active_mode = Some(mode.as_db().to_owned());
        db.with_conn(|conn| sync_state::save(conn, &state))?;

        let mut pages: u32 = 0;
        let mut records_written: u64 = 0;
        let mut deleted_written: u64 = 0;
        let mut bad_token_retries: u32 = 0;

        loop {
            if self.cancel.is_cancelled() {
                let state = db.with_conn(|conn| sync_state::load(conn))?;
                db.with_conn(|conn| sync_state::save(conn, &state))?;
                return Ok(HarvestOutcome::Paused);
            }
            if pages >= MAX_PAGES_PER_SESSION {
                return Err(crate::error::RamaError::TooLarge {
                    limit: u64::from(MAX_PAGES_PER_SESSION),
                });
            }

            let now = self.clock.now_ms();
            let request = plan_request(&self.base_url, &state, mode, self.prefix, now);
            let body = self.fetch_with_backoff(&request).await?;
            let page = crate::parser::parse_oai_page(&body, source, self.current_year)?;

            if let Some(code) = page.error_code.as_deref() {
                match code {
                    "badResumptionToken" if bad_token_retries == 0 => {
                        bad_token_retries += 1;
                        db.with_conn(|conn| sync_state::set_token(conn, None, None))?;
                        state.active_resumption_token = None;
                        state.token_expires_at_utc = None;
                        continue;
                    }
                    "noRecordsMatch" => {
                        let watermark = page
                            .response_date
                            .clone()
                            .or_else(|| state.active_list_started_at_utc.clone());
                        if mode != SyncMode::QuickRecent || state.last_complete_datestamp.is_some()
                        {
                            db.with_conn(|conn| {
                                sync_state::set_watermark(conn, watermark.as_deref())
                            })?;
                        }
                        db.with_conn(|conn| sync_state::set_token(conn, None, None))?;
                        return Ok(HarvestOutcome::Completed {
                            records: records_written,
                            deleted: deleted_written,
                            watermark,
                        });
                    }
                    other => {
                        let message = format!("error OAI: {other}");
                        db.with_conn(|conn| sync_state::set_last_error(conn, Some(&message)))?;
                        return Ok(HarvestOutcome::Failed {
                            code: other.to_owned(),
                        });
                    }
                }
            }

            if state.active_list_started_at_utc.is_none() {
                state.active_list_started_at_utc = page.response_date.clone();
                let snapshot = state.clone();
                db.with_conn(|conn| sync_state::save(conn, &snapshot))?;
            }

            let next_token = page.token.clone().filter(|token| !token.trim().is_empty());
            if next_token.is_some() && next_token == state.active_resumption_token {
                return Err(crate::error::RamaError::TokenLoop);
            }

            let outcome =
                db.with_conn(|conn| records::apply_harvest_page(conn, &page.records, now))?;
            records_written += u64::from(outcome.records_upserted);
            deleted_written += u64::from(outcome.deleted_upserted);
            for path in &outcome.attachments_removed {
                let _ = std::fs::remove_file(path);
            }
            pages += 1;
            db.with_conn(|conn| {
                sync_state::bump_page_counters(conn, u64::from(outcome.records_upserted), now)
            })?;

            (self.on_progress)(HarvestProgress {
                mode,
                pages,
                records: records_written,
                deleted: deleted_written,
                duration_ms: 0,
            });

            match next_token {
                None => {
                    let watermark = state.active_list_started_at_utc.clone();
                    let may_advance =
                        mode != SyncMode::QuickRecent || state.last_complete_datestamp.is_some();
                    if may_advance {
                        db.with_conn(|conn| sync_state::set_watermark(conn, watermark.as_deref()))?;
                    }
                    db.with_conn(|conn| sync_state::set_token(conn, None, None))?;
                    return Ok(HarvestOutcome::Completed {
                        records: records_written,
                        deleted: deleted_written,
                        watermark,
                    });
                }
                Some(token) => {
                    state.active_resumption_token = Some(token.clone());
                    state.token_expires_at_utc = page.token_expires_at.clone();
                    let snapshot = state.clone();
                    db.with_conn(|conn| {
                        sync_state::set_token(
                            conn,
                            Some(token.as_str()),
                            snapshot.token_expires_at_utc.as_deref(),
                        )
                    })?;
                }
            }

            let delay = u64::from(crate::client::polite_delay_ms(self.delay_ms));
            if !sleep_or_cancel(self, delay).await {
                return Ok(HarvestOutcome::Paused);
            }
        }
    }

    async fn fetch_with_backoff(
        &self,
        request: &OaiRequest,
    ) -> Result<String, crate::error::RamaError> {
        let mut attempt: u32 = 0;
        loop {
            if self.cancel.is_cancelled() {
                return Err(crate::error::RamaError::Cancelled);
            }
            match self.transport.fetch(request).await {
                Ok(body) => return Ok(body),
                Err(error) => {
                    if is_fatal(&error) || attempt >= 5 {
                        return Err(error);
                    }
                    let wait_ms = match &error {
                        crate::error::RamaError::Net(unimal_net::NetError::RateLimited {
                            retry_after_secs,
                        }) => {
                            let seconds = retry_after_secs.unwrap_or(0);
                            let capped = u64::from(seconds).min(600);
                            capped.max(1) * 1_000
                        }
                        _ => crate::client::backoff_ms(attempt),
                    };
                    (self.on_backoff)(u32::try_from(wait_ms / 1_000).unwrap_or(u32::MAX));
                    if !sleep_or_cancel(self, wait_ms).await {
                        return Err(crate::error::RamaError::Cancelled);
                    }
                    attempt += 1;
                }
            }
        }
    }
}
