//! `unimal-ffi` — permukaan UniFFI 0.32.2 untuk Android (`arm64-v8a`, 16 KB aligned).
//!
//! Semua metode lokal bersifat cepat; operasi jaringan dijalankan di latar
//! belakang dan dilaporkan lewat event. Panggilan yang memblokir (probe, ekspor)
//! didokumentasikan di `docs/contracts/uniffi-contract.md` agar UI memanggilnya
//! dari thread non-UI.
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::todo,
    clippy::unimplemented
)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used, clippy::panic))]

use std::sync::Arc;

use unimal_core::{CoreEvent, EngineConfig, SelfCheckItem, UnimalEngine, UnimalError};
use unimal_model::{
    ExportFormat, GpaCourse, GpaScalePreset, KhsCourse, Page, PortalKind, RetakePolicy,
    ScheduleEntry, SearchFilters, SyncMode,
};

/// Galat FFI yang stabil.
#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum FfiError {
    /// Engine sudah ditutup.
    #[error("engine sudah ditutup")]
    EngineClosed,
    /// Masukan tidak valid.
    #[error("masukan tidak valid: {message}")]
    InvalidInput { message: String },
    /// Data tidak ditemukan.
    #[error("data tidak ditemukan")]
    NotFound,
    /// Sinkronisasi sudah berjalan.
    #[error("sinkronisasi sudah berjalan")]
    SyncAlreadyRunning,
    /// Selektor Portal belum terverifikasi.
    #[error("selektor Portal belum terverifikasi")]
    SelectorsNotVerified,
    /// Koneksi tidak terenkripsi tidak diizinkan.
    #[error("koneksi tidak terenkripsi tidak diizinkan")]
    InsecureHttpNotAllowed,
    /// Kredensial salah.
    #[error("username atau password salah")]
    InvalidCredentials,
    /// Sesi berakhir.
    #[error("sesi berakhir")]
    SessionExpired,
    /// Terlalu banyak percobaan login.
    #[error("terlalu banyak percobaan login; tunggu {seconds} detik")]
    LoginCooldown { seconds: u32 },
    /// Tampilan Portal berubah.
    #[error("tampilan Portal berubah: {page}")]
    LayoutChanged { page: String },
    /// Diblokir aturan keamanan.
    #[error("diblokir aturan keamanan: {rule}")]
    SecurityBlocked { rule: String },
    /// Kesalahan internal (termasuk panic yang tertangkap).
    #[error("kesalahan internal")]
    Internal,
}

impl From<UnimalError> for FfiError {
    fn from(error: UnimalError) -> Self {
        match error {
            UnimalError::EngineClosed => FfiError::EngineClosed,
            UnimalError::InvalidInput { field, reason } => FfiError::InvalidInput {
                message: format!("{field}: {reason}"),
            },
            UnimalError::NotFound => FfiError::NotFound,
            UnimalError::SyncAlreadyRunning => FfiError::SyncAlreadyRunning,
            UnimalError::SelectorsNotVerified => FfiError::SelectorsNotVerified,
            UnimalError::InsecureHttpNotAllowed => FfiError::InsecureHttpNotAllowed,
            UnimalError::InvalidCredentials => FfiError::InvalidCredentials,
            UnimalError::SessionExpired => FfiError::SessionExpired,
            UnimalError::LoginCooldown { seconds } => FfiError::LoginCooldown { seconds },
            UnimalError::LayoutChanged { page } => FfiError::LayoutChanged { page },
            UnimalError::SecurityBlocked { rule } => FfiError::SecurityBlocked { rule },
            _ => FfiError::Internal,
        }
    }
}

/// Event lintas bahasa.
#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiEvent {
    /// Kode stabil (mis. `E_SYNC_PROGRESS`).
    pub code: String,
    /// Payload JSON tambahan (kosong bila tidak ada).
    pub payload_json: String,
}

/// Listener event dari sisi UI.
#[uniffi::export(with_foreign)]
pub trait FfiEventListener: Send + Sync {
    /// Dipanggil untuk setiap event engine.
    fn on_event(&self, event: FfiEvent);
}

/// Satu butir hasil `self_check`.
#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiSelfCheckItem {
    /// Nama pemeriksaan.
    pub name: String,
    /// Lulus atau tidak.
    pub ok: bool,
    /// Detail singkat.
    pub detail: String,
}

fn to_ffi_event(event: &CoreEvent) -> FfiEvent {
    let payload = match event {
        CoreEvent::SyncStarted { mode } => format!("{{\"mode\":\"{}\"}}", mode.as_db()),
        CoreEvent::SyncProgress {
            pages,
            records,
            total_estimate,
        } => format!(
            "{{\"pages\":{pages},\"records\":{records},\"total_estimate\":{}}}",
            total_estimate
                .map(|value| value.to_string())
                .unwrap_or_else(|| "null".to_owned())
        ),
        CoreEvent::SyncBackingOff { seconds } => format!("{{\"seconds\":{seconds}}}"),
        CoreEvent::SyncCompleted { records, deleted } => {
            format!("{{\"records\":{records},\"deleted\":{deleted}}}")
        }
        CoreEvent::SyncFailed { error_code } => format!("{{\"error_code\":\"{error_code}\"}}"),
        CoreEvent::DownloadProgress {
            attachment_id,
            received,
            total,
        } => format!(
            "{{\"attachment_id\":{attachment_id},\"received\":{received},\"total\":{}}}",
            total
                .map(|value| value.to_string())
                .unwrap_or_else(|| "null".to_owned())
        ),
        CoreEvent::DownloadFinished { attachment_id } => {
            format!("{{\"attachment_id\":{attachment_id}}}")
        }
        CoreEvent::DownloadFailed {
            attachment_id,
            error_code,
        } => format!("{{\"attachment_id\":{attachment_id},\"error_code\":\"{error_code}\"}}"),
        CoreEvent::PortalSynced { snapshots } => format!("{{\"snapshots\":{snapshots}}}"),
        CoreEvent::GradeChanged { count } => format!("{{\"count\":{count}}}"),
        CoreEvent::SyncPaused => "{}".to_owned(),
        CoreEvent::DatabaseRecovered => "{}".to_owned(),
    };
    FfiEvent {
        code: event.code().to_owned(),
        payload_json: payload,
    }
}

fn catch_panic<T>(f: impl FnOnce() -> Result<T, FfiError>) -> Result<T, FfiError> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
        Ok(result) => result,
        Err(_) => Err(FfiError::Internal),
    }
}

fn parse_mode(raw: &str) -> Result<SyncMode, FfiError> {
    match raw {
        "quick_recent" => Ok(SyncMode::QuickRecent),
        "full" => Ok(SyncMode::Full),
        "incremental" => Ok(SyncMode::Incremental),
        other => Err(FfiError::InvalidInput {
            message: format!("mode tidak dikenal: {other}"),
        }),
    }
}

fn parse_format(raw: &str) -> Result<ExportFormat, FfiError> {
    match raw {
        "ris" => Ok(ExportFormat::Ris),
        "bibtex" => Ok(ExportFormat::BibTex),
        "csv" => Ok(ExportFormat::Csv),
        other => Err(FfiError::InvalidInput {
            message: format!("format tidak dikenal: {other}"),
        }),
    }
}

fn parse_preset(raw: &str) -> Result<GpaScalePreset, FfiError> {
    match raw {
        "indonesia_default" => Ok(GpaScalePreset::IndonesiaDefault),
        "plus_minus_370" => Ok(GpaScalePreset::PlusMinus370),
        "custom" => Ok(GpaScalePreset::Custom),
        other => Err(FfiError::InvalidInput {
            message: format!("preset tidak dikenal: {other}"),
        }),
    }
}

fn parse_policy(raw: &str) -> Result<RetakePolicy, FfiError> {
    match raw {
        "best_grade" => Ok(RetakePolicy::BestGrade),
        "last_grade" => Ok(RetakePolicy::LastGrade),
        "all_attempts" => Ok(RetakePolicy::AllAttempts),
        other => Err(FfiError::InvalidInput {
            message: format!("kebijakan retake tidak dikenal: {other}"),
        }),
    }
}

fn parse_kind(raw: &str) -> Result<PortalKind, FfiError> {
    match raw {
        "profile_summary" => Ok(PortalKind::ProfileSummary),
        "schedule" => Ok(PortalKind::Schedule),
        "krs" => Ok(PortalKind::Krs),
        "khs" => Ok(PortalKind::Khs),
        "transcript" => Ok(PortalKind::Transcript),
        other => Err(FfiError::InvalidInput {
            message: format!("jenis Portal tidak dikenal: {other}"),
        }),
    }
}

fn json<T: serde::Serialize>(value: &T) -> Result<String, FfiError> {
    serde_json::to_string(value).map_err(|_| FfiError::Internal)
}

/// Pegangan engine untuk UI.
#[derive(uniffi::Object)]
pub struct UnimalHandle {
    engine: Arc<UnimalEngine>,
    listeners: std::sync::Mutex<Vec<(u64, Arc<dyn FfiEventListener>)>>,
}

#[uniffi::export]
impl UnimalHandle {
    /// Membuka engine pada direktori yang diberikan UI.
    #[uniffi::constructor]
    pub fn new(
        data_dir: String,
        cache_dir: String,
        app_version: String,
    ) -> Result<Arc<Self>, FfiError> {
        catch_panic(|| {
            let config = EngineConfig::new(data_dir.into(), cache_dir.into(), &app_version);
            let engine = UnimalEngine::initialize(config)?;
            Ok(Arc::new(Self {
                engine,
                listeners: std::sync::Mutex::new(Vec::new()),
            }))
        })
    }

    /// Mendaftarkan listener event; referensi kuat disimpan sampai `shutdown`.
    pub fn add_listener(&self, listener: Arc<dyn FfiEventListener>) -> Result<u64, FfiError> {
        let weak = Arc::downgrade(&listener);
        let id = self.engine.events().subscribe(move |event| {
            if let Some(listener) = weak.upgrade() {
                listener.on_event(to_ffi_event(&event));
            }
        });
        if let Ok(mut listeners) = self.listeners.lock() {
            listeners.push((id, listener));
        }
        Ok(id)
    }

    /// Menutup engine (idempoten).
    pub fn shutdown(&self) -> Result<(), FfiError> {
        catch_panic(|| {
            self.engine.shutdown();
            if let Ok(mut listeners) = self.listeners.lock() {
                listeners.clear();
            }
            Ok(())
        })
    }

    /// Versi aplikasi.
    pub fn app_version(&self) -> String {
        self.engine.app_version().to_owned()
    }

    /// Jalur basis data aktif.
    pub fn database_path(&self) -> String {
        self.engine.database_path().to_string_lossy().to_string()
    }

    /// Pemeriksaan mandiri tanpa jaringan.
    pub fn self_check(&self) -> Result<Vec<FfiSelfCheckItem>, FfiError> {
        catch_panic(|| {
            let items: Vec<SelfCheckItem> = self.engine.self_check();
            Ok(items
                .into_iter()
                .map(|item| FfiSelfCheckItem {
                    name: item.name,
                    ok: item.ok,
                    detail: item.detail,
                })
                .collect())
        })
    }

    /// **Nama kontrak** untuk `redacted_logs`.
    pub fn get_redacted_logs(&self) -> Result<Vec<String>, FfiError> {
        self.redacted_logs()
    }

    /// Log yang sudah disensor.
    pub fn redacted_logs(&self) -> Result<Vec<String>, FfiError> {
        catch_panic(|| Ok(self.engine.get_redacted_logs()))
    }

    /// Pencarian lokal; hasil berupa JSON `SearchPage`.
    pub fn search_rama(
        &self,
        query: String,
        filters_json: String,
        limit: u32,
        offset: u32,
    ) -> Result<String, FfiError> {
        catch_panic(|| {
            let filters: SearchFilters =
                serde_json::from_str(&filters_json).map_err(|error| FfiError::InvalidInput {
                    message: error.to_string(),
                })?;
            let page = self
                .engine
                .search_rama(&query, &filters, Page { limit, offset })?;
            json(&page)
        })
    }

    /// **Nama kontrak** untuk `search_rama` (`docs/contracts/core-api-spec.md` §RAMA).
    pub fn search_rama_fts(
        &self,
        query: String,
        filters_json: String,
        limit: u32,
        offset: u32,
    ) -> Result<String, FfiError> {
        self.search_rama(query, filters_json, limit, offset)
    }

    /// Detail satu record (JSON).
    pub fn get_rama_record_detail(&self, oai_identifier: String) -> Result<String, FfiError> {
        catch_panic(|| {
            let record = self.engine.get_record(&oai_identifier)?;
            json(&record)
        })
    }

    /// Membalik status bookmark.
    pub fn toggle_bookmark(&self, oai_identifier: String) -> Result<bool, FfiError> {
        catch_panic(|| Ok(self.engine.toggle_bookmark(&oai_identifier)?))
    }

    /// Daftar bookmark (JSON).
    pub fn list_bookmarks(&self, limit: u32, offset: u32) -> Result<String, FfiError> {
        catch_panic(|| json(&self.engine.list_bookmarks(Page { limit, offset })?))
    }

    /// Katalog prodi (JSON).
    pub fn list_departments(&self) -> Result<String, FfiError> {
        catch_panic(|| json(&self.engine.list_departments()?))
    }

    /// Daftar subjek (JSON).
    pub fn list_subjects(&self) -> Result<String, FfiError> {
        catch_panic(|| json(&self.engine.list_subjects()?))
    }

    /// Ringkasan pembimbing (JSON).
    pub fn list_advisors(&self, published_only: bool) -> Result<String, FfiError> {
        catch_panic(|| json(&self.engine.list_advisors(published_only)?))
    }

    /// Ringkasan satu pembimbing (JSON).
    pub fn get_advisor_summary(&self, advisor_key: String) -> Result<String, FfiError> {
        catch_panic(|| json(&self.engine.get_advisor_summary(&advisor_key)?))
    }

    /// Status sinkronisasi (JSON).
    pub fn get_rama_sync_status(&self) -> Result<String, FfiError> {
        catch_panic(|| json(&self.engine.get_rama_sync_status()?))
    }

    /// Daftar set RAMA yang tersimpan (JSON array). Lokal, tanpa jaringan.
    pub fn list_rama_sets(&self) -> Result<String, FfiError> {
        catch_panic(|| json(&self.engine.list_rama_sets()?))
    }

    /// Membangun ulang indeks FTS (perbaikan setelah `self_check` melaporkan `fts_index_consistency`
    /// gagal). Mengembalikan jumlah record yang terindeks ulang. Panggil dari thread kerja UI.
    pub fn reindex_rama_fts(&self) -> Result<u64, FfiError> {
        catch_panic(|| self.engine.reindex_rama_fts().map_err(FfiError::from))
    }

    /// Statistik katalog lokal (JSON, angka nyata dari tabel).
    pub fn get_rama_statistics(&self) -> Result<String, FfiError> {
        catch_panic(|| json(&self.engine.get_rama_statistics()?))
    }

    /// Memulai sinkronisasi di latar belakang (segera kembali).
    pub fn start_rama_sync(&self, mode: String) -> Result<(), FfiError> {
        catch_panic(|| {
            let mode = parse_mode(&mode)?;
            self.engine.start_rama_sync(mode)?;
            Ok(())
        })
    }

    /// Menghentikan sinkronisasi (< 500 ms).
    pub fn pause_rama_sync(&self) -> Result<(), FfiError> {
        catch_panic(|| {
            self.engine.pause_rama_sync();
            Ok(())
        })
    }

    /// **Nama kontrak** untuk `start_rama_sets_sync`: sinkron set dan kembalikan jumlahnya.
    pub async fn sync_rama_sets(&self) -> Result<u32, FfiError> {
        let engine = Arc::clone(&self.engine);
        match tokio::spawn(async move { engine.sync_rama_sets().await }).await {
            Ok(Ok(count)) => Ok(u32::try_from(count).unwrap_or(u32::MAX)),
            Ok(Err(error)) => Err(error.into()),
            Err(_) => Err(FfiError::Internal),
        }
    }

    /// Memulai sinkronisasi daftar set RAMA di latar belakang.
    pub fn start_rama_sets_sync(&self) -> Result<(), FfiError> {
        catch_panic(|| {
            let engine = Arc::clone(&self.engine);
            let handle = tokio::runtime::Handle::try_current().map_err(|_| FfiError::Internal)?;
            handle.spawn(async move {
                let _ = engine.sync_rama_sets().await;
            });
            Ok(())
        })
    }

    /// **Nama kontrak**: unduh lampiran dan tunggu hasil (path lokal).
    ///
    /// UI yang tidak ingin menunggu tetap dapat memakai `start_download_attachment`,
    /// yang melaporkan kemajuan lewat event.
    pub async fn download_attachment(&self, attachment_id: i64) -> Result<String, FfiError> {
        let engine = Arc::clone(&self.engine);
        match tokio::spawn(async move { engine.download_attachment(attachment_id).await }).await {
            Ok(Ok(path)) => Ok(path),
            Ok(Err(error)) => Err(error.into()),
            Err(_) => Err(FfiError::Internal),
        }
    }

    /// Memulai unduhan lampiran di latar belakang; hasil lewat event.
    pub fn start_download_attachment(&self, attachment_id: i64) -> Result<(), FfiError> {
        catch_panic(|| {
            let engine = Arc::clone(&self.engine);
            let handle = tokio::runtime::Handle::try_current().map_err(|_| FfiError::Internal)?;
            handle.spawn(async move {
                let _ = engine.download_attachment(attachment_id).await;
            });
            Ok(())
        })
    }

    /// Pemakaian cache lampiran (JSON).
    pub fn get_cache_breakdown(&self) -> Result<String, FfiError> {
        catch_panic(|| json(&self.engine.get_cache_breakdown()?))
    }

    /// Membatalkan unduhan lampiran (idempoten).
    pub fn cancel_download(&self, attachment_id: i64) -> Result<(), FfiError> {
        catch_panic(|| {
            self.engine.cancel_download(attachment_id)?;
            Ok(())
        })
    }

    /// Membersihkan cache lampiran.
    pub fn clear_pdf_cache(&self, include_bookmarked: bool) -> Result<u64, FfiError> {
        catch_panic(|| Ok(self.engine.clear_pdf_cache(include_bookmarked)?))
    }

    /// Ekspor record ke format sitasi.
    pub fn export_records(
        &self,
        oai_ids: Vec<String>,
        format: String,
    ) -> Result<Vec<u8>, FfiError> {
        catch_panic(|| {
            let format = parse_format(&format)?;
            Ok(self.engine.export_records(&oai_ids, format)?)
        })
    }

    /// Pengaturan saat ini (JSON).
    pub fn get_settings(&self) -> Result<String, FfiError> {
        catch_panic(|| json(&self.engine.get_settings()?))
    }

    /// Memperbarui satu pengaturan.
    pub fn update_setting(&self, key: String, json_value: String) -> Result<String, FfiError> {
        catch_panic(|| json(&self.engine.update_setting(&key, &json_value)?))
    }

    /// Menyetujui/mencabut izin HTTP Portal.
    pub fn set_allow_insecure_http_portal(&self, allow: bool) -> Result<String, FfiError> {
        catch_panic(|| json(&self.engine.set_allow_insecure_http_portal(allow)?))
    }

    /// Status profil selektor Portal (JSON snake_case, mis. `"unverified_default"`).
    pub fn get_selector_profile_status(&self) -> String {
        let status = self.engine.get_selector_profile_status();
        serde_json::to_string(&status).unwrap_or_else(|_| "\"unverified_default\"".to_owned())
    }

    /// Probe transport Portal (JSON) — selalu memuat `is_insecure_http` (CORE-HC-09).
    pub async fn probe_portal_transport(&self) -> Result<String, FfiError> {
        let engine = Arc::clone(&self.engine);
        match tokio::spawn(async move { engine.probe_portal_transport_report().await }).await {
            Ok(Ok(report)) => json(&report),
            Ok(Err(error)) => Err(error.into()),
            Err(_) => Err(FfiError::Internal),
        }
    }

    /// Login Portal lalu sinkronkan (JSON ringkasan, memuat `is_insecure_http`).
    ///
    /// Password di-zeroize setelah dipakai dan tidak pernah ditulis ke DB maupun log.
    pub async fn portal_login_and_sync(
        &self,
        username: String,
        password: String,
    ) -> Result<String, FfiError> {
        let engine = Arc::clone(&self.engine);
        let username = zeroize::Zeroizing::new(username);
        let password = zeroize::Zeroizing::new(password);
        match tokio::spawn(async move {
            engine
                .portal_login_and_sync(username.as_str(), password.as_str())
                .await
        })
        .await
        {
            Ok(Ok(summary)) => json(&summary),
            Ok(Err(error)) => Err(error.into()),
            Err(_) => Err(FfiError::Internal),
        }
    }

    /// Menutup sesi Portal (idempoten; cookie jar tidak pernah dipersistensikan).
    pub fn portal_logout(&self) -> Result<(), FfiError> {
        catch_panic(|| {
            self.engine.portal_logout()?;
            Ok(())
        })
    }

    /// Mengimpor profil selektor dari TOML pengguna.
    pub fn import_portal_selector_profile(&self, toml_text: String) -> Result<String, FfiError> {
        catch_panic(|| {
            let status = self.engine.import_portal_selector_profile(&toml_text)?;
            json(&status)
        })
    }

    /// Menguji parse HTML tersimpan tanpa jaringan.
    pub fn test_parse_portal_html(&self, kind: String, html: String) -> Result<String, FfiError> {
        catch_panic(|| {
            let kind = parse_kind(&kind)?;
            Ok(self.engine.test_parse_portal_html(kind, &html)?)
        })
    }

    /// Snapshot Portal tersimpan (JSON).
    pub fn get_portal_cached_snapshots(&self) -> Result<String, FfiError> {
        catch_panic(|| json(&self.engine.get_portal_cached_snapshots()?))
    }

    /// Menghapus seluruh data Portal.
    pub fn purge_portal_data(&self) -> Result<u64, FfiError> {
        catch_panic(|| Ok(self.engine.purge_portal_data()?))
    }

    /// Event perubahan nilai (JSON).
    pub fn list_grade_events(&self, limit: u32) -> Result<String, FfiError> {
        catch_panic(|| json(&self.engine.list_grade_events(limit)?))
    }

    /// Menandai event nilai sebagai dibaca.
    pub fn mark_grade_events_read(&self) -> Result<u32, FfiError> {
        catch_panic(|| Ok(self.engine.mark_grade_events_read()?))
    }

    /// Menyimpan snapshot KHS baru dan menghasilkan event diff.
    pub fn store_khs_snapshot(
        &self,
        semester_label: String,
        courses_json: String,
        ips: Option<f64>,
        parser_mode: String,
        source_is_https: bool,
    ) -> Result<u32, FfiError> {
        catch_panic(|| {
            let courses: Vec<KhsCourse> =
                serde_json::from_str(&courses_json).map_err(|error| FfiError::InvalidInput {
                    message: error.to_string(),
                })?;
            Ok(self.engine.store_khs_snapshot(
                &semester_label,
                &courses,
                ips,
                &parser_mode,
                source_is_https,
            )?)
        })
    }

    /// Hitung IPS/IPK (JSON `GpaResult`).
    pub fn compute_gpa_what_if(
        &self,
        courses_json: String,
        preset: String,
        policy: String,
    ) -> Result<String, FfiError> {
        catch_panic(|| {
            let courses: Vec<GpaCourse> =
                serde_json::from_str(&courses_json).map_err(|error| FfiError::InvalidInput {
                    message: error.to_string(),
                })?;
            json(&self.engine.compute_gpa_what_if(
                &courses,
                parse_preset(&preset)?,
                parse_policy(&policy)?,
            )?)
        })
    }

    /// Hitung IPS minimum untuk target IPK (JSON).
    pub fn compute_target_ips(
        &self,
        current_sks: i64,
        current_gpa: f64,
        remaining_sks: i64,
        target_gpa: f64,
    ) -> Result<String, FfiError> {
        catch_panic(|| {
            json(&self.engine.compute_target_ips(
                current_sks,
                current_gpa,
                remaining_sks,
                target_gpa,
            )?)
        })
    }

    /// Menyimpan skenario IPK.
    pub fn save_gpa_scenario(
        &self,
        id: String,
        label: String,
        courses_json: String,
    ) -> Result<(), FfiError> {
        catch_panic(|| {
            let courses: Vec<GpaCourse> =
                serde_json::from_str(&courses_json).map_err(|error| FfiError::InvalidInput {
                    message: error.to_string(),
                })?;
            Ok(self.engine.save_gpa_scenario(&id, &label, &courses)?)
        })
    }

    /// Daftar skenario IPK (JSON).
    pub fn list_gpa_scenarios(&self) -> Result<String, FfiError> {
        catch_panic(|| json(&self.engine.list_gpa_scenarios()?))
    }

    /// Menghapus satu skenario IPK.
    pub fn delete_gpa_scenario(&self, id: String) -> Result<bool, FfiError> {
        catch_panic(|| Ok(self.engine.delete_gpa_scenario(&id)?))
    }

    /// Bentrok jadwal (JSON).
    pub fn list_schedule_conflicts(&self, entries_json: String) -> Result<String, FfiError> {
        catch_panic(|| {
            let entries: Vec<ScheduleEntry> =
                serde_json::from_str(&entries_json).map_err(|error| FfiError::InvalidInput {
                    message: error.to_string(),
                })?;
            json(&self.engine.list_schedule_conflicts(&entries))
        })
    }

    /// Kelas berikutnya dalam WIB (JSON).
    pub fn get_next_class_wib(
        &self,
        entries_json: String,
        now_utc_ms: i64,
    ) -> Result<String, FfiError> {
        catch_panic(|| {
            let entries: Vec<ScheduleEntry> =
                serde_json::from_str(&entries_json).map_err(|error| FfiError::InvalidInput {
                    message: error.to_string(),
                })?;
            json(&self.engine.get_next_class_wib(&entries, now_utc_ms))
        })
    }

    /// Rencana pengingat 7 hari (JSON).
    pub fn plan_class_reminders(
        &self,
        entries_json: String,
        minutes_before: u32,
    ) -> Result<String, FfiError> {
        catch_panic(|| {
            let entries: Vec<ScheduleEntry> =
                serde_json::from_str(&entries_json).map_err(|error| FfiError::InvalidInput {
                    message: error.to_string(),
                })?;
            json(&self.engine.plan_class_reminders(&entries, minutes_before))
        })
    }

    /// Direktori resmi kampus (JSON).
    pub fn list_campus_directory(&self) -> Result<String, FfiError> {
        catch_panic(|| json(&self.engine.list_campus_directory()))
    }
}

/// Menyalin lampiran ke deskriptor berkas Android (SAF).
///
/// Kepemilikan FD berpindah ke Rust dan ditutup tepat satu kali.
#[cfg(unix)]
#[uniffi::export]
pub fn copy_attachment_to_fd(
    handle: Arc<UnimalHandle>,
    attachment_id: i64,
    fd: i32,
) -> Result<u64, FfiError> {
    use std::os::fd::FromRawFd;

    if fd < 0 {
        return Err(FfiError::InvalidInput {
            message: "fd negatif ditolak".to_owned(),
        });
    }
    // SAFETY: kontrak FFI menyatakan FD diserahkan (detachFd) dan ditutup di sini.
    let mut file = unsafe { std::fs::File::from_raw_fd(fd) };
    catch_panic(|| {
        use std::io::Write;
        let written = handle
            .engine
            .copy_attachment_to_writer(attachment_id, &mut file)?;
        let _ = file.flush();
        Ok(written)
    })
}

/// Mengekspor record ke deskriptor berkas Android (SAF).
#[cfg(unix)]
#[uniffi::export]
pub fn export_records_to_fd(
    handle: Arc<UnimalHandle>,
    oai_ids: Vec<String>,
    format: String,
    fd: i32,
) -> Result<u32, FfiError> {
    use std::os::fd::FromRawFd;

    if fd < 0 {
        return Err(FfiError::InvalidInput {
            message: "fd negatif ditolak".to_owned(),
        });
    }
    // SAFETY: kontrak FFI menyatakan FD diserahkan (detachFd) dan ditutup di sini.
    let mut file = unsafe { std::fs::File::from_raw_fd(fd) };
    catch_panic(|| {
        use std::io::Write;
        let format = parse_format(&format)?;
        let written = handle
            .engine
            .export_records_to_writer(&oai_ids, format, &mut file)?;
        let _ = file.flush();
        Ok(written)
    })
}

uniffi::setup_scaffolding!();

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicU32, Ordering};

    struct CountingListener {
        count: Arc<AtomicU32>,
        last: Arc<Mutex<String>>,
    }

    impl FfiEventListener for CountingListener {
        fn on_event(&self, event: FfiEvent) {
            self.count.fetch_add(1, Ordering::SeqCst);
            if let Ok(mut last) = self.last.lock() {
                *last = event.code;
            }
        }
    }

    fn temp_dirs(tag: &str) -> (String, String) {
        let base = std::env::temp_dir().join(format!("unimal-ffi-{tag}-{}", std::process::id()));
        (
            base.join("data").to_string_lossy().to_string(),
            base.join("cache").to_string_lossy().to_string(),
        )
    }

    #[test]
    fn self_check_and_lifecycle_work_through_ffi() {
        let (data_dir, cache_dir) = temp_dirs("lifecycle");
        let handle = UnimalHandle::new(data_dir, cache_dir, "1.0.0".to_owned()).expect("handle");
        let items = handle.self_check().expect("self check");
        assert!(items.iter().all(|item| item.ok));
        assert_eq!(handle.app_version(), "1.0.0");
        handle.shutdown().expect("shutdown");
        handle.shutdown().expect("shutdown idempoten");
        assert!(matches!(
            handle.search_rama(String::new(), "{}".to_owned(), 10, 0),
            Err(FfiError::EngineClosed)
        ));
    }

    /// CORE-HC-19: jalur `unsafe` (FD) diuji, bukan hanya diberi komentar `// SAFETY:`.
    #[cfg(unix)]
    #[test]
    fn ff04_fd_paths_write_and_reject_invalid_fd() {
        use std::os::fd::IntoRawFd;

        let (data_dir, cache_dir) = temp_dirs("ff04");
        let handle = UnimalHandle::new(data_dir, cache_dir, "1.0.0".to_owned()).expect("handle");

        // fd negatif ditolak sebelum `from_raw_fd` (tidak ada FD yang ditutup salah).
        assert!(matches!(
            copy_attachment_to_fd(Arc::clone(&handle), 1, -1),
            Err(FfiError::InvalidInput { .. })
        ));
        assert!(matches!(
            export_records_to_fd(Arc::clone(&handle), Vec::new(), "csv".to_owned(), -1),
            Err(FfiError::InvalidInput { .. })
        ));

        // FD sah: kepemilikan berpindah ke Rust dan ditutup tepat sekali.
        let path = std::env::temp_dir().join(format!("unimal-ff04-{}.csv", std::process::id()));
        let file = std::fs::File::create(&path).expect("create");
        let fd = file.into_raw_fd();
        let written = export_records_to_fd(Arc::clone(&handle), Vec::new(), "csv".to_owned(), fd)
            .expect("ekspor");
        assert_eq!(written, 0);
        // Berkas tetap dapat dibaca (FD ditutup rapi oleh Rust, bukan bocor).
        let _ = std::fs::read_to_string(&path).expect("baca");
        let _ = std::fs::remove_file(&path);

        // Lampiran yang tidak ada: galat rapi, bukan panic, dan FD tetap ditutup.
        let file = std::fs::File::create(&path).expect("create");
        let fd = file.into_raw_fd();
        assert!(matches!(
            copy_attachment_to_fd(Arc::clone(&handle), 999_999, fd),
            Err(FfiError::NotFound)
        ));
        let _ = std::fs::remove_file(&path);

        handle.shutdown().expect("shutdown");
    }

    /// Nama method pada `docs/contracts/core-api-spec.md` harus benar-benar ada di FFI.
    #[tokio::test]
    async fn ff05_contract_method_names_are_exported() {
        let (data_dir, cache_dir) = temp_dirs("ff05");
        let handle = UnimalHandle::new(data_dir, cache_dir, "1.0.0".to_owned()).expect("handle");

        // Bukti kompilasi: keempat nama kontrak ada sebagai fungsi.
        let _ = UnimalHandle::search_rama_fts;
        let _ = UnimalHandle::get_redacted_logs;
        let _ = UnimalHandle::sync_rama_sets;
        let _ = UnimalHandle::download_attachment;
        let _ = UnimalHandle::get_rama_statistics;
        let _ = UnimalHandle::reindex_rama_fts;
        let _ = UnimalHandle::list_rama_sets;

        let sets = handle.list_rama_sets().expect("daftar set");
        assert_eq!(sets, "[]", "belum disinkronkan = array kosong");

        let reindexed = handle.reindex_rama_fts().expect("reindex");
        assert_eq!(
            reindexed, 0,
            "katalog kosong: tidak ada yang perlu diindeks"
        );

        let stats = handle.get_rama_statistics().expect("statistik");
        assert!(stats.contains("\"records_live\""), "{stats}");
        assert!(stats.contains("\"records_tombstoned\""), "{stats}");
        assert!(stats.contains("\"database_bytes\""), "{stats}");

        let status = handle.get_selector_profile_status();
        assert_eq!(status, "\"unverified_default\"", "{status}");

        let logs_alias = handle.get_redacted_logs().expect("alias log");
        let logs_canonical = handle.redacted_logs().expect("log");
        assert_eq!(logs_alias.len(), logs_canonical.len());

        let page = handle
            .search_rama_fts(String::new(), "{}".to_owned(), 5, 0)
            .expect("alias cari");
        assert!(page.contains("\"items\""), "{page}");

        // Filter JSON v1.6.0: `set_spec` harus diterima tanpa mengubah bentuk panggilan lama.
        let filtered = handle
            .search_rama(
                String::new(),
                "{\"set_spec\":\"status=pub\"}".to_owned(),
                5,
                0,
            )
            .expect("filter set");
        assert!(filtered.contains("\"total\":0"), "{filtered}");

        let by_subject = handle
            .search_rama(
                String::new(),
                "{\"subject_code\":\"energi\"}".to_owned(),
                5,
                0,
            )
            .expect("filter subjek");
        assert!(by_subject.contains("\"total\":0"), "{by_subject}");

        let by_advisor = handle
            .search_rama(
                String::new(),
                "{\"advisor_name\":\"Siti Aminah\"}".to_owned(),
                5,
                0,
            )
            .expect("filter pembimbing");
        assert!(by_advisor.contains("\"total\":0"), "{by_advisor}");

        assert!(matches!(
            handle.download_attachment(999_999).await,
            Err(FfiError::NotFound)
        ));
        handle.shutdown().expect("shutdown");
    }

    #[test]
    fn ff03_portal_logout_and_cancel_are_idempotent() {
        let (data_dir, cache_dir) = temp_dirs("ff03");
        let handle = UnimalHandle::new(data_dir, cache_dir, "1.0.0".to_owned()).expect("handle");
        handle.portal_logout().expect("logout pertama");
        handle.portal_logout().expect("logout kedua");
        handle.cancel_download(999_999).expect("cancel pertama");
        handle.cancel_download(999_999).expect("cancel kedua");
        assert!(handle.portal_logout().is_ok());
        handle.shutdown().expect("shutdown");
    }

    #[test]
    fn ff02_shutdown_is_idempotent() {
        let (data_dir, cache_dir) = temp_dirs("ff02");
        let handle = UnimalHandle::new(data_dir, cache_dir, "1.0.0".to_owned()).expect("handle");
        handle.shutdown().expect("shutdown pertama");
        handle.shutdown().expect("shutdown kedua");
        assert!(matches!(
            handle.search_rama(String::new(), "{}".to_owned(), 10, 0),
            Err(FfiError::EngineClosed)
        ));
    }

    #[test]
    fn ff01_panic_becomes_internal_error() {
        let result: Result<(), FfiError> = catch_panic(|| panic!("panic disengaja"));
        assert!(matches!(result, Err(FfiError::Internal)));
    }

    #[test]
    fn events_are_forwarded_to_listener() {
        let (data_dir, cache_dir) = temp_dirs("events");
        let handle = UnimalHandle::new(data_dir, cache_dir, "1.0.0".to_owned()).expect("handle");
        let count = Arc::new(AtomicU32::new(0));
        let last = Arc::new(Mutex::new(String::new()));
        let listener = CountingListener {
            count: Arc::clone(&count),
            last: Arc::clone(&last),
        };
        let _id = handle.add_listener(Arc::new(listener)).expect("listener");
        handle.pause_rama_sync().expect("pause");
        assert_eq!(count.load(Ordering::SeqCst), 1);
        assert_eq!(last.lock().expect("last").as_str(), "E_SYNC_PAUSED");
        handle.shutdown().expect("shutdown");
    }

    #[test]
    fn gpa_and_schedule_round_trip_through_ffi() {
        let (data_dir, cache_dir) = temp_dirs("gpa");
        let handle = UnimalHandle::new(data_dir, cache_dir, "1.0.0".to_owned()).expect("handle");
        let courses =
            r#"[{"name":"Contoh","code":"X1","sks":3,"grade_letter":"A","is_retake":false}]"#;
        let result = handle
            .compute_gpa_what_if(
                courses.to_owned(),
                "indonesia_default".to_owned(),
                "best_grade".to_owned(),
            )
            .expect("gpa");
        assert!(result.contains("\"ips\":4.0"));
        let target = handle.compute_target_ips(80, 3.2, 64, 3.5).expect("target");
        assert!(target.contains("3.88"));
        let entries = r#"[{"day":"senin","start_minute":480,"end_minute":580,"course_name":"Matematika Contoh","room":"Ruang A","lecturer":"Dosen Satu"}]"#;
        let reminders = handle
            .plan_class_reminders(entries.to_owned(), 15)
            .expect("reminders");
        assert!(reminders.starts_with('['));
        let directory = handle.list_campus_directory().expect("directory");
        assert!(directory.contains("portal.unimal.ac.id"));
    }

    #[test]
    fn invalid_inputs_are_rejected() {
        let (data_dir, cache_dir) = temp_dirs("invalid");
        let handle = UnimalHandle::new(data_dir, cache_dir, "1.0.0".to_owned()).expect("handle");
        assert!(matches!(
            handle.start_rama_sync("tidak_ada".to_owned()),
            Err(FfiError::InvalidInput { .. })
        ));
        assert!(matches!(
            handle.export_records(vec!["oai::1".to_owned()], "rdf".to_owned()),
            Err(FfiError::InvalidInput { .. })
        ));
    }

    #[test]
    fn settings_are_exposed_as_json() {
        let (data_dir, cache_dir) = temp_dirs("settings");
        let handle = UnimalHandle::new(data_dir, cache_dir, "1.0.0".to_owned()).expect("handle");
        let settings = handle.get_settings().expect("settings");
        assert!(settings.contains("rama_delay_ms"));
        let updated = handle
            .update_setting("rama_delay_ms".to_owned(), "2000".to_owned())
            .expect("update");
        assert!(updated.contains("2000"));
        assert!(
            handle
                .update_setting("portal_allow_insecure_http".to_owned(), "true".to_owned())
                .is_err()
        );
    }
}
