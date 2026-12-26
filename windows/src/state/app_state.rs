//! State aplikasi Windows: navigasi, filter RAMA, editor GPA, kredensial
//! DPAPI, dan pemuat data engine. Fungsi validasi/reducer bersifat murni
//! agar dapat diuji tanpa jendela (BAB 31 prompt).

use std::collections::HashSet;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};
use unimal_core::{SelfCheckItem, UnimalEngine};
use unimal_model::{
    AdvisorSummary, CacheBreakdown, CampusLink, Department, GpaCourse, GpaResult,
    GpaScenario, GpaScalePreset, GradeEvent, PortalSnapshot, PortalTransportStatus, RamaRecord,
    RamaStatistics, RetakePolicy, ScheduleConflict, SearchFilters, SearchHit,
    SelectorProfileStatus, Settings,
    StatusCode, SyncMode, SyncStatus, TargetIpsResult,
};
use zeroize::Zeroize;

use crate::platform::dpapi;
use crate::platform::single_instance::SingleInstance;
use crate::platform::tray::TrayCmd;
use crate::portable::PortablePaths;
use crate::theme::palette::{visuals, ThemeMode};

use super::bridge::{self, AsyncMsg, SyncUiState};
use super::format;
use super::i18n::{localize_error, Lang, StrKey};

/// Halaman utama (sidebar).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Home,
    Rama,
    Portal,
    Tools,
    Settings,
    Logs,
}

/// Tab di halaman Portal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PortalTab {
    #[default]
    Schedule,
    Krs,
    Khs,
    Transcript,
    Web,
}

/// Aksi yang ditahan sampai pengguna mengakui peringatan HTTP (UI-HC-07).
#[derive(Debug, Clone, PartialEq)]
pub enum HttpAction {
    OpenPortalWeb,
    Login,
    SetAllowHttp(bool),
    OpenUrl(String),
}

/// Pengaturan UI lokal (di luar engine): bahasa & tema.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiSettings {
    pub lang: Lang,
    pub theme: ThemeMode,
}

impl Default for UiSettings {
    fn default() -> Self {
        Self {
            lang: Lang::Id,
            theme: ThemeMode::System,
        }
    }
}

impl UiSettings {
    pub fn load(path: &std::path::Path) -> Self {
        match std::fs::read(path) {
            Ok(bytes) => serde_json::from_slice(&bytes).unwrap_or_default(),
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self, path: &std::path::Path) {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(bytes) = serde_json::to_vec_pretty(self) {
            let _ = std::fs::write(path, bytes);
        }
    }
}

/// Huruf nilai yang diakui kalkulator.
pub const GRADES: [&str; 9] = ["A", "A-", "B+", "B", "B-", "C+", "C", "D", "E"];

/// Preset skala nilai (indeks ComboBox → enum engine).
pub fn preset_from_index(index: usize) -> GpaScalePreset {
    match index {
        1 => GpaScalePreset::PlusMinus370,
        2 => GpaScalePreset::Custom,
        _ => GpaScalePreset::IndonesiaDefault,
    }
}

/// Kebijakan retake (indeks ComboBox → enum engine).
pub fn policy_from_index(index: usize) -> RetakePolicy {
    match index {
        1 => RetakePolicy::LastGrade,
        2 => RetakePolicy::AllAttempts,
        _ => RetakePolicy::BestGrade,
    }
}

/// Satu baris editor GPA (teks mentah dari pengguna).
#[derive(Debug, Clone)]
pub struct GpaRow {
    pub name: String,
    pub code: String,
    pub sks: String,
    pub grade: String,
    pub retake: bool,
}

impl Default for GpaRow {
    fn default() -> Self {
        Self {
            name: String::new(),
            code: String::new(),
            sks: "3".to_owned(),
            grade: "A".to_owned(),
            retake: false,
        }
    }
}

/// Galat validasi input GPA.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GpaInputError {
    EmptyName,
    BadSks,
    BadGrade,
}

/// Mengonversi baris editor menjadi `GpaCourse` engine (reducer murni).
pub fn rows_to_courses(rows: &[GpaRow]) -> Result<Vec<GpaCourse>, GpaInputError> {
    let mut out = Vec::new();
    for row in rows {
        let name = row.name.trim();
        if name.is_empty() {
            return Err(GpaInputError::EmptyName);
        }
        let sks: i64 = row.sks.trim().parse().map_err(|_| GpaInputError::BadSks)?;
        if !(1..=12).contains(&sks) {
            return Err(GpaInputError::BadSks);
        }
        let grade = row.grade.trim().to_ascii_uppercase();
        if !GRADES.contains(&grade.as_str()) {
            return Err(GpaInputError::BadGrade);
        }
        out.push(GpaCourse {
            name: name.to_owned(),
            code: {
                let c = row.code.trim();
                if c.is_empty() {
                    None
                } else {
                    Some(c.to_owned())
                }
            },
            sks,
            grade_letter: grade,
            is_retake: row.retake,
        });
    }
    Ok(out)
}

/// Filter RAMA dari UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RamaFiltersUi {
    pub query: String,
    pub prodi_code: Option<String>,
    pub level_label: Option<String>,
    pub published_only: bool,
    pub year_from_text: String,
    pub year_to_text: String,
    pub full_text_only: bool,
    pub bookmarks_only: bool,
}

impl Default for RamaFiltersUi {
    fn default() -> Self {
        Self {
            query: String::new(),
            prodi_code: None,
            level_label: None,
            published_only: true,
            year_from_text: String::new(),
            year_to_text: String::new(),
            full_text_only: false,
            bookmarks_only: false,
        }
    }
}

impl RamaFiltersUi {
    /// Membangun `SearchFilters` engine dari state UI.
    pub fn to_filters(&self) -> SearchFilters {
        let year = |text: &str| text.trim().parse::<i32>().ok();
        SearchFilters {
            status: if self.published_only {
                Some(StatusCode::Published)
            } else {
                None
            },
            prodi_code: self.prodi_code.clone(),
            qualification_level: self
                .level_label
                .as_deref()
                .and_then(unimal_model::QualificationLevel::parse),
            year_from: year(&self.year_from_text),
            year_to: year(&self.year_to_text),
            full_text_only: self.full_text_only,
            // Filter set/subjek belum dipakai di UI Windows; `None` = semua.
            set_spec: None,
            subject_code: None,
            advisor_name: None,
        }
    }
}

/// Data kredensial tersimpan (terenkripsi DPAPI).
#[derive(Serialize, Deserialize)]
struct StoredCredentials {
    username: String,
    secret_b64: String,
}

/// State utama aplikasi.
pub struct App {
    pub paths: PortablePaths,
    pub ui: UiSettings,
    pub engine: Option<Arc<UnimalEngine>>,
    pub init_error: Option<String>,
    pub page: Page,
    pub sync_ui: Arc<Mutex<SyncUiState>>,
    pub async_tx: Sender<AsyncMsg>,
    async_rx: Receiver<AsyncMsg>,
    tray_rx: Option<Receiver<TrayCmd>>,
    runtime: Option<tokio::runtime::Runtime>,
    _single: Option<SingleInstance>,
    pub status_message: Option<String>,
    pub error_message: Option<String>,
    // data engine
    pub sync_status: Option<SyncStatus>,
    pub rama_statistics: Option<RamaStatistics>,
    pub departments: Vec<Department>,
    pub snapshots: Vec<PortalSnapshot>,
    pub grade_events: Vec<GradeEvent>,
    pub directory: Vec<CampusLink>,
    pub cache: Option<CacheBreakdown>,
    pub logs: Vec<String>,
    pub self_check: Vec<SelfCheckItem>,
    pub engine_settings: Option<Settings>,
    pub selector_status: SelectorProfileStatus,
    // RAMA
    pub filters: RamaFiltersUi,
    pub hits: Vec<SearchHit>,
    pub hits_total: u64,
    pub hits_has_more: bool,
    pub selected: Option<RamaRecord>,
    pub advisor_summary: Option<AdvisorSummary>,
    pub bookmarks: Vec<RamaRecord>,
    pub sync_mode_index: usize,
    // Portal
    pub portal_tab: PortalTab,
    pub portal_username: String,
    pub portal_password: String,
    pub remember_credentials: bool,
    pub has_saved_credentials: bool,
    pub probe_result: Option<Result<PortalTransportStatus, String>>,
    pub probe_pending: bool,
    pub login_pending: bool,
    pub http_action: Option<HttpAction>,
    pub http_acknowledged: bool,
    pub allow_http_confirm: bool,
    pub purge_confirm: bool,
    pub portal_import_result: Option<String>,
    pub test_html: String,
    pub test_kind_index: usize,
    pub test_result: Option<String>,
    pub schedule_conflicts: Vec<ScheduleConflict>,
    // Tools / GPA
    pub gpa_rows: Vec<GpaRow>,
    pub gpa_preset_index: usize,
    pub gpa_policy_index: usize,
    pub gpa_result: Option<GpaResult>,
    pub gpa_error: Option<GpaInputError>,
    pub target_current_sks: String,
    pub target_current_gpa: String,
    pub target_remaining_sks: String,
    pub target_gpa: String,
    pub target_result: Option<TargetIpsResult>,
    pub target_error: bool,
    pub scenario_label: String,
    pub scenarios: Vec<GpaScenario>,
    pub cache_include_bookmarked: bool,
    pub cache_message: Option<String>,
    // Settings mirrors
    pub delay_text: String,
    pub reminder_text: String,
    pub published_only_setting: bool,
    pub downloads_pending: HashSet<i64>,
    pub tray_restore_pending: bool,
}

impl App {
    /// Membuat aplikasi dari hasil pembukaan engine (kegagalan ditampilkan
    /// sebagai layar galat, bukan panic).
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        paths: PortablePaths,
        engine_result: Result<Arc<UnimalEngine>, unimal_core::UnimalError>,
        single: Option<SingleInstance>,
        tray_rx: Option<Receiver<TrayCmd>>,
    ) -> Self {
        let ui = UiSettings::load(&paths.ui_settings_path());
        cc.egui_ctx.set_visuals(visuals(
            ui.theme,
            matches!(cc.egui_ctx.theme(), egui::Theme::Dark),
        ));
        let (async_tx, async_rx) = channel::<AsyncMsg>();
        let sync_ui = Arc::new(Mutex::new(SyncUiState::default()));
        let (engine, init_error) = match engine_result {
            Ok(engine) => {
                bridge::subscribe_events(&engine, Arc::clone(&sync_ui));
                (Some(engine), None)
            }
            Err(err) => (None, Some(err.code().to_owned())),
        };
        let mut app = Self {
            paths,
            ui,
            engine,
            init_error,
            page: Page::Home,
            sync_ui,
            async_tx,
            async_rx,
            tray_rx,
            runtime: None,
            _single: single,
            status_message: None,
            error_message: None,
            sync_status: None,
            rama_statistics: None,
            departments: Vec::new(),
            snapshots: Vec::new(),
            grade_events: Vec::new(),
            directory: Vec::new(),
            cache: None,
            logs: Vec::new(),
            self_check: Vec::new(),
            engine_settings: None,
            selector_status: SelectorProfileStatus::UnverifiedDefault,
            filters: RamaFiltersUi::default(),
            hits: Vec::new(),
            hits_total: 0,
            hits_has_more: false,
            selected: None,
            advisor_summary: None,
            bookmarks: Vec::new(),
            sync_mode_index: 1,
            portal_tab: PortalTab::Schedule,
            portal_username: String::new(),
            portal_password: String::new(),
            remember_credentials: false,
            has_saved_credentials: false,
            probe_result: None,
            probe_pending: false,
            login_pending: false,
            http_action: None,
            http_acknowledged: false,
            allow_http_confirm: false,
            purge_confirm: false,
            portal_import_result: None,
            test_html: String::new(),
            test_kind_index: 0,
            test_result: None,
            schedule_conflicts: Vec::new(),
            gpa_rows: vec![GpaRow::default()],
            gpa_preset_index: 0,
            gpa_policy_index: 0,
            gpa_result: None,
            gpa_error: None,
            target_current_sks: "80".to_owned(),
            target_current_gpa: "3.20".to_owned(),
            target_remaining_sks: "20".to_owned(),
            target_gpa: "3.50".to_owned(),
            target_result: None,
            target_error: false,
            scenario_label: String::new(),
            scenarios: Vec::new(),
            cache_include_bookmarked: false,
            cache_message: None,
            delay_text: "1500".to_owned(),
            reminder_text: "15".to_owned(),
            published_only_setting: true,
            downloads_pending: HashSet::new(),
            tray_restore_pending: false,
        };
        app.load_saved_credentials();
        app.refresh_all();
        app.do_search(false);
        app
    }

    /// Teks lokalisasi.
    pub fn t(&self, key: StrKey) -> &'static str {
        crate::state::i18n::text(self.ui.lang, key)
    }

    /// Kode galat engine → pesan pengguna.
    pub fn err_text(&self, code: &str) -> String {
        localize_error(self.ui.lang, code)
    }

    fn set_error(&mut self, code: &str) {
        self.error_message = Some(self.err_text(code));
    }

    /// Menerapkan tema ke konteks egui.
    pub fn apply_theme(&self, ctx: &egui::Context) {
        ctx.set_visuals(visuals(
            self.ui.theme,
            matches!(ctx.theme(), egui::Theme::Dark),
        ));
    }

    /// Menyimpan UiSettings.
    pub fn save_ui_settings(&self) {
        self.ui.save(&self.paths.ui_settings_path());
    }

    /// Memuat ulang data ringkas dari engine (cepat, lokal).
    pub fn refresh_all(&mut self) {
        let Some(engine) = self.engine.clone() else {
            return;
        };
        match engine.get_rama_sync_status() {
            Ok(status) => self.sync_status = Some(status),
            Err(err) => self.set_error(err.code()),
        }
        // Statistik katalog nyata (gagal di sini tidak menggagalkan refresh).
        self.rama_statistics = engine.get_rama_statistics().ok();
        self.departments = engine.list_departments().unwrap_or_default();
        self.snapshots = engine.get_portal_cached_snapshots().unwrap_or_default();
        self.grade_events = engine.list_grade_events(50).unwrap_or_default();
        self.directory = engine.list_campus_directory();
        self.cache = engine.get_cache_breakdown().ok();
        self.logs = engine.get_redacted_logs();
        self.self_check = engine.self_check();
        self.selector_status = engine.get_selector_profile_status();
        self.scenarios = engine.list_gpa_scenarios().unwrap_or_default();
        if let Ok(settings) = engine.get_settings() {
            self.delay_text = settings.rama_delay_ms.to_string();
            self.reminder_text = settings.class_reminder_minutes_before.to_string();
            self.published_only_setting = settings.rama_default_published_only;
            self.engine_settings = Some(settings);
        }
        // Konflik jadwal dari snapshot (lokal, tanpa jaringan).
        let entries = bridge::schedules_from_snapshots(&self.snapshots);
        self.schedule_conflicts = if entries.is_empty() {
            Vec::new()
        } else {
            engine.list_schedule_conflicts(&entries)
        };
        if let Ok(records) = engine.list_bookmarks(unimal_model::Page {
            limit: 100,
            offset: 0,
        }) {
            self.bookmarks = records;
        }
    }

    /// Pencarian RAMA lokal (atau daftar bookmark bila mode bookmark aktif).
    pub fn do_search(&mut self, append: bool) {
        let Some(engine) = self.engine.clone() else {
            return;
        };
        if self.filters.bookmarks_only {
            match engine.list_bookmarks(unimal_model::Page {
                limit: 100,
                offset: if append { self.bookmarks.len() as u32 } else { 0 },
            }) {
                Ok(records) => {
                    if append {
                        self.bookmarks.extend(records);
                    } else {
                        self.bookmarks = records;
                    }
                }
                Err(err) => self.set_error(err.code()),
            }
            return;
        }
        let filters = self.filters.to_filters();
        let offset = if append { self.hits.len() as u32 } else { 0 };
        match engine.search_rama(
            &self.filters.query,
            &filters,
            unimal_model::Page {
                limit: 50,
                offset,
            },
        ) {
            Ok(page) => {
                if append {
                    self.hits.extend(page.items);
                } else {
                    self.hits = page.items;
                }
                self.hits_total = page.total;
                self.hits_has_more = page.has_more;
            }
            Err(err) => self.set_error(err.code()),
        }
    }

    /// Memuat detail satu record.
    pub fn load_detail(&mut self, oai_identifier: &str) {
        let Some(engine) = self.engine.clone() else {
            return;
        };
        match engine.get_record(oai_identifier) {
            Ok(record) => self.selected = Some(record),
            Err(err) => self.set_error(err.code()),
        }
    }

    /// Membalik bookmark record terpilih.
    pub fn toggle_selected_bookmark(&mut self) {
        let (Some(engine), Some(record)) = (self.engine.clone(), self.selected.clone()) else {
            return;
        };
        match engine.toggle_bookmark(&record.oai_identifier) {
            Ok(now_bookmarked) => {
                if let Some(sel) = &mut self.selected {
                    sel.is_bookmarked = now_bookmarked;
                }
                self.refresh_all();
                if self.filters.bookmarks_only {
                    self.do_search(false);
                }
            }
            Err(err) => self.set_error(err.code()),
        }
    }

    /// Memulai sinkronisasi RAMA latar (memerlukan runtime tokio yang hidup).
    pub fn start_sync(&mut self, mode: SyncMode) {
        let Some(engine) = self.engine.clone() else {
            return;
        };
        if self.runtime.is_none() {
            match tokio::runtime::Runtime::new() {
                Ok(rt) => self.runtime = Some(rt),
                Err(_) => {
                    self.set_error("E_INTERNAL");
                    return;
                }
            }
        }
        let runtime = self.runtime.as_ref().expect("runtime dibuat di atas");
        let _guard = runtime.enter();
        match engine.start_rama_sync(mode) {
            Ok(()) => {}
            Err(err) => self.set_error(err.code()),
        }
    }

    /// Menjeda sinkronisasi (< 500 ms).
    pub fn pause_sync(&mut self) {
        if let Some(engine) = &self.engine {
            engine.pause_rama_sync();
        }
    }

    /// Memproses pesan async & tray yang masuk (dipanggil tiap frame).
    pub fn poll_background(&mut self) {
        let mut changed = false;
        while let Ok(msg) = self.async_rx.try_recv() {
            changed = true;
            match msg {
                AsyncMsg::ProbeDone(result) => {
                    self.probe_pending = false;
                    self.probe_result = Some(result);
                }
                AsyncMsg::LoginDone(result) => {
                    self.login_pending = false;
                    let mut password = std::mem::take(&mut self.portal_password);
                    password.zeroize();
                    match result {
                        Ok(summary) => {
                            let parts: Vec<&str> = summary.split(':').collect();
                            self.status_message = Some(format!(
                                "{}: {} / {} ({})",
                                self.t(StrKey::Saved),
                                parts.first().copied().unwrap_or("0"),
                                parts.get(1).copied().unwrap_or("0"),
                                parts.get(2).copied().unwrap_or(""),
                            ));
                            if self.remember_credentials {
                                self.save_credentials();
                            }
                            self.refresh_all();
                        }
                        Err(code) => self.set_error(&code),
                    }
                }
                AsyncMsg::DownloadDone(id, result) => {
                    self.downloads_pending.remove(&id);
                    if let Ok(mut state) = self.sync_ui.lock() {
                        match result {
                            Ok(path) => {
                                state.downloads.insert(id, bridge::DownloadUi::Done(path));
                            }
                            Err(code) => {
                                if code == "E_CANCELLED" {
                                    // Batal oleh pengguna: kembali ke tombol unduh.
                                    state.downloads.remove(&id);
                                } else {
                                    state.downloads.insert(id, bridge::DownloadUi::Failed(code));
                                }
                            }
                        }
                    }
                    if let Some(sel) = &self.selected {
                        let oai = sel.oai_identifier.clone();
                        self.load_detail(&oai);
                    }
                }
                AsyncMsg::SetsSyncDone(result) => match result {
                    Ok(count) => {
                        self.status_message =
                            Some(format!("{}: {}", self.t(StrKey::Saved), count));
                    }
                    Err(code) => self.set_error(&code),
                },
            }
        }
        if let Some(rx) = &self.tray_rx {
            while let Ok(cmd) = rx.try_recv() {
                match cmd {
                    TrayCmd::Restore => {
                        self.page = Page::Home;
                        self.tray_restore_pending = true;
                    }
                    TrayCmd::Exit => {
                        // Penanganan keluar dilakukan shell (request close).
                        self.status_message = Some("exit".to_owned());
                    }
                }
            }
        }
        if changed {
            self.refresh_all();
        }
    }

    /// Apakah thread tray Windows aktif.
    pub fn tray_available(&self) -> bool {
        self.tray_rx.is_some()
    }

    /// Apakah tray meminta keluar (pesan status khusus dari poll_background).
    pub fn tray_exit_requested(&self) -> bool {
        self.status_message.as_deref() == Some("exit")
    }

    /// Mengeksekusi aksi yang tertahan setelah peringatan HTTP diakui.
    pub fn execute_http_action(&mut self, action: HttpAction) {
        match action {
            HttpAction::OpenPortalWeb | HttpAction::OpenUrl(_) => {
                self.open_portal_in_browser();
            }
            HttpAction::Login => self.start_login_now(),
            HttpAction::SetAllowHttp(allow) => self.set_allow_http_now(allow),
        }
    }

    /// Membuka Portal di browser default sistem (Windows: nol WebView2).
    pub fn open_portal_in_browser(&mut self) {
        if let Err(err) = open::that("https://portal.unimal.ac.id") {
            self.error_message = Some(err.to_string());
        }
    }

    /// Membuka URL direktori kampus di browser default.
    pub fn open_url(&mut self, url: &str) {
        if let Err(err) = open::that(url) {
            self.error_message = Some(err.to_string());
        }
    }

    /// Memulai login Portal sekarang (setelah gerbang HTTP bila diperlukan).
    pub fn start_login_now(&mut self) {
        let Some(engine) = self.engine.clone() else {
            return;
        };
        if self.portal_username.trim().is_empty() || self.portal_password.is_empty() {
            self.set_error("E_INVALID_INPUT");
            return;
        }
        self.login_pending = true;
        bridge::spawn_login(
            engine,
            self.portal_username.clone(),
            self.portal_password.clone(),
            self.async_tx.clone(),
        );
    }

    /// Menyimpan/mencabut izin HTTP Portal di engine.
    pub fn set_allow_http_now(&mut self, allow: bool) {
        let Some(engine) = self.engine.clone() else {
            return;
        };
        match engine.set_allow_insecure_http_portal(allow) {
            Ok(settings) => {
                self.engine_settings = Some(settings);
                self.status_message = Some(self.t(StrKey::Saved).to_owned());
            }
            Err(err) => self.set_error(err.code()),
        }
    }

    /// Memuat kredensial tersimpan (DPAPI) ke kolom login.
    pub fn load_saved_credentials(&mut self) {
        let path = self.paths.credentials_path();
        let Ok(text) = std::fs::read_to_string(&path) else {
            return;
        };
        let Ok(stored) = serde_json::from_str::<StoredCredentials>(&text) else {
            return;
        };
        let Ok(protected) = dpapi::from_base64(&stored.secret_b64) else {
            return;
        };
        let Ok(secret) = dpapi::unprotect(&protected) else {
            return;
        };
        self.portal_username = stored.username;
        self.portal_password = String::from_utf8_lossy(&secret).into_owned();
        self.has_saved_credentials = true;
        self.remember_credentials = true;
    }

    /// Menyimpan kredensial (DPAPI) bila checkbox aktif.
    pub fn save_credentials(&mut self) {
        let mut secret = self.portal_password.clone().into_bytes();
        let result = dpapi::protect(&secret);
        secret.zeroize();
        match result {
            Ok(protected) => {
                let stored = StoredCredentials {
                    username: self.portal_username.clone(),
                    secret_b64: dpapi::to_base64(&protected),
                };
                if let Ok(bytes) = serde_json::to_vec(&stored) {
                    let _ = std::fs::write(self.paths.credentials_path(), bytes);
                }
                self.has_saved_credentials = true;
            }
            Err(code) => self.set_error(&code),
        }
    }

    /// Menghapus kredensial tersimpan.
    pub fn delete_credentials(&mut self) {
        let _ = std::fs::remove_file(self.paths.credentials_path());
        self.has_saved_credentials = false;
        self.remember_credentials = false;
        let mut password = std::mem::take(&mut self.portal_password);
        password.zeroize();
    }

    /// Memformat epoch ms untuk label "terakhir sinkron".
    pub fn format_epoch(&self, ms: Option<i64>) -> String {
        match ms {
            Some(value) => format::format_epoch_ms(value),
            None => self.t(StrKey::Never).to_owned(),
        }
    }

    /// Menutup engine & runtime (dipanggil saat aplikasi keluar).
    pub fn shutdown_all(&mut self) {
        if let Some(engine) = &self.engine {
            engine.pause_rama_sync();
            engine.shutdown();
        }
        if let Some(runtime) = self.runtime.take() {
            drop(runtime);
        }
        let mut password = std::mem::take(&mut self.portal_password);
        password.zeroize();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gpa_row_conversion_validates() {
        let rows = vec![
            GpaRow {
                name: "Aljabar".into(),
                code: "MTK1".into(),
                sks: "3".into(),
                grade: "a".into(),
                retake: false,
            },
            GpaRow {
                name: "Kalkulus".into(),
                code: "".into(),
                sks: "4".into(),
                grade: "B+".into(),
                retake: true,
            },
        ];
        let courses = rows_to_courses(&rows).expect("valid");
        assert_eq!(courses[0].grade_letter, "A");
        assert_eq!(courses[1].code, None);
        assert!(courses[1].is_retake);

        let bad_sks = vec![GpaRow {
            sks: "0".into(),
            ..GpaRow::default()
        }];
        // name kosong lebih dulu → EmptyName
        assert_eq!(rows_to_courses(&bad_sks), Err(GpaInputError::EmptyName));
        let bad_sks_named = vec![GpaRow {
            name: "X".into(),
            sks: "99".into(),
            ..GpaRow::default()
        }];
        assert_eq!(rows_to_courses(&bad_sks_named), Err(GpaInputError::BadSks));
    }

    #[test]
    fn rama_filters_map_to_engine_filters() {
        let mut filters = RamaFiltersUi {
            prodi_code: Some("21101".into()),
            level_label: Some("S2".into()),
            year_from_text: "2020".into(),
            year_to_text: "2024".into(),
            full_text_only: true,
            ..RamaFiltersUi::default()
        };
        let engine_filters = filters.to_filters();
        assert_eq!(engine_filters.status, Some(StatusCode::Published));
        assert_eq!(engine_filters.prodi_code.as_deref(), Some("21101"));
        assert_eq!(
            engine_filters.qualification_level,
            Some(unimal_model::QualificationLevel::S2)
        );
        assert_eq!(engine_filters.year_from, Some(2020));
        assert!(engine_filters.full_text_only);

        filters.published_only = false;
        assert_eq!(filters.to_filters().status, None);
    }

    #[test]
    fn preset_policy_indices() {
        assert_eq!(preset_from_index(0), GpaScalePreset::IndonesiaDefault);
        assert_eq!(preset_from_index(1), GpaScalePreset::PlusMinus370);
        assert_eq!(preset_from_index(9), GpaScalePreset::IndonesiaDefault);
        assert_eq!(policy_from_index(2), RetakePolicy::AllAttempts);
    }

    #[test]
    fn integration_engine_gpa_roundtrip_tmp() {
        // Integrasi nyata dengan engine pada direktori temporer unik.
        let base = std::env::temp_dir().join(format!(
            "unimal-win-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        let data = base.join("data");
        let cache = base.join("cache");
        let config =
            unimal_core::EngineConfig::new(data.clone(), cache, "1.0.0-test");
        let engine = UnimalEngine::initialize(config).expect("engine");
        let items = engine.self_check();
        assert!(items.iter().all(|i| i.ok), "{items:?}");
        let courses = vec![GpaCourse {
            name: "Contoh".into(),
            code: None,
            sks: 3,
            grade_letter: "A".into(),
            is_retake: false,
        }];
        let result = engine
            .compute_gpa_what_if(
                &courses,
                GpaScalePreset::IndonesiaDefault,
                RetakePolicy::BestGrade,
            )
            .expect("gpa");
        assert_eq!(result.ips, 4.0);
        engine.shutdown();
        let _ = std::fs::remove_dir_all(&base);
    }
}
