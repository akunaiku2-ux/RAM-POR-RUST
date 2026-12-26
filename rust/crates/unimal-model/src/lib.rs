//! DTO inti Unimal One. Murni data: tanpa SQL, tanpa HTTP, tanpa jam sistem.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::todo,
    clippy::unimplemented
)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used, clippy::panic))]

pub mod timefmt;
pub mod timeparse;

use serde::{Deserialize, Serialize};

/// Status publikasi record RAMA.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StatusCode {
    Published,
    Unpublished,
    Submitted,
    InPress,
    Unknown,
}

impl StatusCode {
    #[must_use]
    pub fn as_db(self) -> &'static str {
        match self {
            StatusCode::Published => "pub",
            StatusCode::Unpublished => "unpub",
            StatusCode::Submitted => "submitted",
            StatusCode::InPress => "inpress",
            StatusCode::Unknown => "unknown",
        }
    }

    #[must_use]
    pub fn from_db(raw: &str) -> Self {
        match raw {
            "pub" => StatusCode::Published,
            "unpub" => StatusCode::Unpublished,
            "submitted" => StatusCode::Submitted,
            "inpress" => StatusCode::InPress,
            _ => StatusCode::Unknown,
        }
    }

    /// `true` bila record boleh tampil pada filter bawaan (hanya terbit).
    #[must_use]
    pub fn is_published(self) -> bool {
        matches!(self, StatusCode::Published)
    }
}

/// Jenjang studi yang dikenali.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum QualificationLevel {
    D3,
    S1,
    S2,
    S3,
}

impl QualificationLevel {
    #[must_use]
    pub fn as_db(self) -> &'static str {
        match self {
            QualificationLevel::D3 => "D3",
            QualificationLevel::S1 => "S1",
            QualificationLevel::S2 => "S2",
            QualificationLevel::S3 => "S3",
        }
    }

    /// Nilai tak dikenal tidak menggagalkan record: dikembalikan `None`.
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        let upper = raw.trim().to_ascii_uppercase();
        match upper.as_str() {
            "D3" => Some(QualificationLevel::D3),
            "S1" => Some(QualificationLevel::S1),
            "S2" => Some(QualificationLevel::S2),
            "S3" => Some(QualificationLevel::S3),
            _ => None,
        }
    }
}

/// Kategori lampiran hasil klasifikasi nama berkas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AttachmentCategory {
    Cover,
    Abstract,
    Chapter1,
    References,
    FullText,
    Guide,
    Other,
}

impl AttachmentCategory {
    #[must_use]
    pub fn as_db(self) -> &'static str {
        match self {
            AttachmentCategory::Cover => "cover",
            AttachmentCategory::Abstract => "abstract",
            AttachmentCategory::Chapter1 => "chapter_1",
            AttachmentCategory::References => "references",
            AttachmentCategory::FullText => "full_text",
            AttachmentCategory::Guide => "guide",
            AttachmentCategory::Other => "other",
        }
    }

    #[must_use]
    pub fn from_db(raw: &str) -> Self {
        match raw {
            "cover" => AttachmentCategory::Cover,
            "abstract" => AttachmentCategory::Abstract,
            "chapter_1" => AttachmentCategory::Chapter1,
            "references" => AttachmentCategory::References,
            "full_text" => AttachmentCategory::FullText,
            "guide" => AttachmentCategory::Guide,
            _ => AttachmentCategory::Other,
        }
    }
}

/// Hak akses lampiran.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AccessRights {
    Public,
    Restricted,
    Unknown,
}

impl AccessRights {
    #[must_use]
    pub fn as_db(self) -> &'static str {
        match self {
            AccessRights::Public => "public",
            AccessRights::Restricted => "restricted",
            AccessRights::Unknown => "unknown",
        }
    }

    #[must_use]
    pub fn from_db(raw: &str) -> Self {
        match raw {
            "public" => AccessRights::Public,
            "restricted" => AccessRights::Restricted,
            _ => AccessRights::Unknown,
        }
    }
}

/// Kelengkapan teks penuh sebuah record.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AttachmentTier {
    FullPdf,
    Partial,
    MetadataOnly,
}

impl AttachmentTier {
    #[must_use]
    pub fn as_db(self) -> &'static str {
        match self {
            AttachmentTier::FullPdf => "full_pdf",
            AttachmentTier::Partial => "partial",
            AttachmentTier::MetadataOnly => "metadata_only",
        }
    }

    #[must_use]
    pub fn from_db(raw: &str) -> Self {
        match raw {
            "full_pdf" => AttachmentTier::FullPdf,
            "partial" => AttachmentTier::Partial,
            _ => AttachmentTier::MetadataOnly,
        }
    }
}

/// Sumber metadata. Sengaja TIDAK ada varian `Rdf` (CORE-HC-02).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MetadataSource {
    UketdDc,
    OaiDc,
}

impl MetadataSource {
    #[must_use]
    pub fn as_db(self) -> &'static str {
        match self {
            MetadataSource::UketdDc => "uketd_dc",
            MetadataSource::OaiDc => "oai_dc",
        }
    }

    #[must_use]
    pub fn from_db(raw: &str) -> Self {
        match raw {
            "oai_dc" => MetadataSource::OaiDc,
            _ => MetadataSource::UketdDc,
        }
    }
}

/// Nama orang: `raw` apa adanya dari server, `display` sudah disanitasi.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersonName {
    pub raw: String,
    pub display: String,
}

/// Subjek terkontrol dari `dc:subject` atau `setSpec`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Subject {
    pub code: String,
    pub label: String,
}

/// Lampiran RAMA (PDF/DOCX/DOC).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RamaAttachment {
    pub id: Option<i64>,
    pub doc_slot: Option<u32>,
    pub url: String,
    pub file_name: String,
    pub extension: String,
    pub category: AttachmentCategory,
    pub access_rights: AccessRights,
    pub local_path: Option<String>,
    pub local_size_bytes: Option<u64>,
}

/// Satu record RAMA.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RamaRecord {
    pub oai_identifier: String,
    pub eprint_id: Option<i64>,
    pub datestamp_utc: String,
    pub is_deleted: bool,
    pub status: StatusCode,
    pub record_type: String,
    pub qualification_level: Option<QualificationLevel>,
    pub qualification_name: Option<String>,
    pub prodi_code: Option<String>,
    pub prodi_name: Option<String>,
    pub title_raw: String,
    pub title_clean: String,
    pub title_is_ocr_noisy: bool,
    pub abstract_raw: Option<String>,
    pub abstract_clean: Option<String>,
    pub authors: Vec<PersonName>,
    pub advisors: Vec<PersonName>,
    pub subjects: Vec<Subject>,
    pub set_specs: Vec<String>,
    pub date_raw: Option<String>,
    pub issued_raw: Option<String>,
    pub pub_year: Option<i32>,
    pub eprint_url: Option<String>,
    pub attachments: Vec<RamaAttachment>,
    pub tier: AttachmentTier,
    pub source: MetadataSource,
    pub is_bookmarked: bool,
}

impl RamaRecord {
    /// Record tombstone untuk identifier yang terhapus sebelum pernah tersinkron.
    #[must_use]
    pub fn tombstone(oai_identifier: &str, datestamp_utc: &str) -> Self {
        Self {
            oai_identifier: oai_identifier.to_owned(),
            eprint_id: None,
            datestamp_utc: datestamp_utc.to_owned(),
            is_deleted: true,
            status: StatusCode::Unknown,
            record_type: String::new(),
            qualification_level: None,
            qualification_name: None,
            prodi_code: None,
            prodi_name: None,
            title_raw: String::new(),
            title_clean: String::new(),
            title_is_ocr_noisy: false,
            abstract_raw: None,
            abstract_clean: None,
            authors: Vec::new(),
            advisors: Vec::new(),
            subjects: Vec::new(),
            set_specs: Vec::new(),
            date_raw: None,
            issued_raw: None,
            pub_year: None,
            eprint_url: None,
            attachments: Vec::new(),
            tier: AttachmentTier::MetadataOnly,
            source: MetadataSource::UketdDc,
            is_bookmarked: false,
        }
    }
}

/// Satu set OAI (sudah didekode dari hex).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RamaSet {
    pub set_spec_raw: String,
    pub set_spec_decoded: String,
    pub set_kind: String,
    pub set_name: String,
}

/// Katalog program studi.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Department {
    pub code: String,
    pub display_name: String,
    pub raw_value: String,
    pub record_count: u32,
}

/// Ringkasan seorang pembimbing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdvisorSummary {
    pub advisor_key: String,
    pub display_names: Vec<String>,
    pub thesis_count: u32,
    pub top_keywords: Vec<KeywordCount>,
    pub per_year: Vec<YearCount>,
    pub per_level: Vec<LevelCount>,
    pub coverage_note: String,
}

/// Kata kunci dengan frekuensi.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeywordCount {
    pub keyword: String,
    pub count: u32,
}

/// Distribusi per tahun.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct YearCount {
    pub year: i32,
    pub count: u32,
}

/// Distribusi per jenjang.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LevelCount {
    pub level: String,
    pub count: u32,
}

/// Mode sinkronisasi RAMA.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SyncMode {
    QuickRecent,
    Full,
    Incremental,
}

impl SyncMode {
    #[must_use]
    pub fn as_db(self) -> &'static str {
        match self {
            SyncMode::QuickRecent => "quick_recent",
            SyncMode::Full => "full",
            SyncMode::Incremental => "incremental",
        }
    }
}

/// Keadaan harvester.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SyncState {
    Idle,
    Fetching,
    Committing,
    Waiting,
    BackingOff,
    Paused,
    Completed,
    Failed,
}

impl SyncState {
    #[must_use]
    pub fn as_db(self) -> &'static str {
        match self {
            SyncState::Idle => "idle",
            SyncState::Fetching => "fetching",
            SyncState::Committing => "committing",
            SyncState::Waiting => "waiting",
            SyncState::BackingOff => "backing_off",
            SyncState::Paused => "paused",
            SyncState::Completed => "completed",
            SyncState::Failed => "failed",
        }
    }
}

/// Status sinkronisasi yang dilaporkan ke UI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncStatus {
    pub mode: Option<SyncMode>,
    pub state: SyncState,
    pub pages_fetched_session: u32,
    pub records_total_indexed: u64,
    pub last_complete_datestamp: Option<String>,
    pub token_expires_at_utc: Option<String>,
    pub last_sync_at_ms: Option<i64>,
    pub last_error: Option<String>,
}

/// Statistik katalog lokal — **angka nyata** saat ini, bukan penghitung kumulatif.
///
/// `SyncStatus::records_total_indexed` bersifat kumulatif (hanya bertambah saat record hidup
/// ditulis) sehingga bisa menyimpang dari isi tabel setelah ada tombstone. Struktur ini
/// menghitung ulang dari tabel supaya UI tidak pernah menampilkan angka basi.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RamaStatistics {
    /// Record hidup (`is_deleted = 0`) yang dapat dicari.
    pub records_live: u64,
    /// Baris tombstone (`is_deleted = 1`) yang dipertahankan.
    pub records_tombstoned: u64,
    /// Record yang di-bookmark dan masih hidup.
    pub bookmarks: u64,
    /// Seluruh lampiran yang diketahui untuk record hidup.
    pub attachments_total: u64,
    /// Lampiran dengan `doc_slot` terisi (kualitas metadata).
    pub attachments_with_slot: u64,
    /// Lampiran yang berkasnya sudah tersimpan lokal.
    pub attachments_downloaded: u64,
    /// Total byte berkas lampiran yang tersimpan lokal.
    pub attachments_bytes: u64,
    /// Jumlah prodi pada katalog.
    pub departments: u64,
    pub subjects: u64,
    /// Ukuran berkas basis data (byte) menurut `page_count * page_size`.
    pub database_bytes: u64,
    /// Halaman ter-commit pada sesi sinkronisasi terakhir (persisten).
    pub pages_fetched_session: u32,
    /// Kumulatif `records_total_indexed` (dipertahankan untuk kompatibilitas).
    pub records_total_indexed: u64,
    pub last_sync_at_ms: Option<i64>,
}

/// Filter pencarian lokal.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SearchFilters {
    pub status: Option<StatusCode>,
    pub prodi_code: Option<String>,
    pub qualification_level: Option<QualificationLevel>,
    pub year_from: Option<i32>,
    pub year_to: Option<i32>,
    pub full_text_only: bool,
    /// Saring menurut `set_spec` RAMA (`list_rama_sets().set_spec_raw`), mis. `status=pub` atau
    /// `driver`. `None`/kosong = semua set. Record tanpa set hanya muncul bila filter kosong.
    pub set_spec: Option<String>,
    /// Saring menurut `Subject::code` (`list_subjects().code`). `None`/kosong = semua subjek.
    pub subject_code: Option<String>,
    /// Saring menurut nama pembimbing (`AdvisorSummary::display_names` dari `list_advisors`).
    /// Pencocokan **substring tanpa beda huruf besar/kecil** pada `raw`/`display` penulis pembimbing,
    /// karena `advisor_key` (yang menormalkan gelar & urutan nama) tidak dapat dihitung di SQL.
    pub advisor_name: Option<String>,
}

/// Satu baris hasil pencarian.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SearchHit {
    pub oai_identifier: String,
    pub title_clean: String,
    pub pub_year: Option<i32>,
    pub prodi_name: Option<String>,
    pub snippet: Option<String>,
    pub score: f64,
}

/// Halaman hasil pencarian.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SearchPage {
    pub items: Vec<SearchHit>,
    pub total: u64,
    pub has_more: bool,
}

/// Halaman permintaan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Page {
    pub limit: u32,
    pub offset: u32,
}

impl Default for Page {
    fn default() -> Self {
        Self {
            limit: 20,
            offset: 0,
        }
    }
}

impl Page {
    /// Menjepit `limit` ke `1..=100` sesuai kontrak.
    #[must_use]
    pub fn clamped(self) -> Self {
        let limit = self.limit.clamp(1, 100);
        Self {
            limit,
            offset: self.offset,
        }
    }
}

/// Format ekspor sitasi.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExportFormat {
    Ris,
    BibTex,
    Csv,
}

/// Ringkasan pemakaian cache lampiran.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CacheBreakdown {
    pub total_bytes: u64,
    pub file_count: u32,
}

/// Status transport Portal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PortalTransportStatus {
    HttpsAvailable,
    HttpOnlyAvailable { tls_failure: bool },
    Unreachable,
}

impl PortalTransportStatus {
    #[must_use]
    pub fn is_insecure_http(self) -> bool {
        matches!(self, PortalTransportStatus::HttpOnlyAvailable { .. })
    }
}

/// Laporan probe transport Portal.
///
/// `is_insecure_http` **selalu** dipancarkan (CORE-HC-09) agar UI dapat menampilkan
/// peringatan Wi-Fi publik tanpa harus menafsirkan enum sendiri.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PortalTransportReport {
    pub status: PortalTransportStatus,
    pub is_insecure_http: bool,
    pub warning: Option<String>,
}

impl PortalTransportReport {
    /// Membungkus status transport menjadi laporan dengan flag keamanan + peringatan.
    #[must_use]
    pub fn new(status: PortalTransportStatus) -> Self {
        let is_insecure_http = status.is_insecure_http();
        let warning = if is_insecure_http {
            Some(
                "Portal hanya tersedia lewat HTTP polos: kredensial dapat disadap di Wi-Fi publik.                  Gunakan hanya di jaringan tepercaya."
                    .to_owned(),
            )
        } else {
            None
        };
        Self {
            status,
            is_insecure_http,
            warning,
        }
    }
}

/// Asal profil selektor Portal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SelectorProfileStatus {
    UnverifiedDefault,
    UserImported,
    Verified,
}

impl SelectorProfileStatus {
    #[must_use]
    pub fn parser_mode(self) -> &'static str {
        match self {
            SelectorProfileStatus::UserImported => "unverified_custom",
            SelectorProfileStatus::Verified => "verified_native",
            SelectorProfileStatus::UnverifiedDefault => "unverified_custom",
        }
    }

    /// Profil impor pengguna tidak pernah boleh menaikkan dirinya menjadi `Verified`.
    #[must_use]
    pub fn can_parse(self) -> bool {
        matches!(
            self,
            SelectorProfileStatus::UserImported | SelectorProfileStatus::Verified
        )
    }
}

/// Jenis data Portal yang dapat diambil.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PortalKind {
    ProfileSummary,
    Schedule,
    Krs,
    Khs,
    Transcript,
}

impl PortalKind {
    #[must_use]
    pub fn as_db(self) -> &'static str {
        match self {
            PortalKind::ProfileSummary => "profile_summary",
            PortalKind::Schedule => "schedule",
            PortalKind::Krs => "krs",
            PortalKind::Khs => "khs_list",
            PortalKind::Transcript => "transcript",
        }
    }
}

/// Satu mata kuliah pada KRS.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KrsCourse {
    pub code: String,
    pub name: String,
    pub sks: i64,
    pub class_label: Option<String>,
    pub status: Option<String>,
}

/// Satu mata kuliah pada KHS.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KhsCourse {
    pub code: String,
    pub name: String,
    pub sks: i64,
    pub grade_letter: String,
    pub recognized_grade: bool,
}

/// Satu pertemuan jadwal kuliah.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScheduleEntry {
    pub day: ScheduleDay,
    pub start_minute: i32,
    pub end_minute: i32,
    pub course_name: String,
    pub room: Option<String>,
    pub lecturer: Option<String>,
}

/// Hari dalam sepekan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScheduleDay {
    Senin,
    Selasa,
    Rabu,
    Kamis,
    Jumat,
    Sabtu,
    Minggu,
}

impl ScheduleDay {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            ScheduleDay::Senin => "Senin",
            ScheduleDay::Selasa => "Selasa",
            ScheduleDay::Rabu => "Rabu",
            ScheduleDay::Kamis => "Kamis",
            ScheduleDay::Jumat => "Jumat",
            ScheduleDay::Sabtu => "Sabtu",
            ScheduleDay::Minggu => "Minggu",
        }
    }

    /// Menerima `Jum'at`, `Jumat`, `Ahad`, dan variasi kapitalisasi.
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        let lower = raw.trim().to_ascii_lowercase().replace('\'', "");
        match lower.as_str() {
            "senin" => Some(ScheduleDay::Senin),
            "selasa" => Some(ScheduleDay::Selasa),
            "rabu" => Some(ScheduleDay::Rabu),
            "kamis" => Some(ScheduleDay::Kamis),
            "jumat" | "jamat" => Some(ScheduleDay::Jumat),
            "sabtu" => Some(ScheduleDay::Sabtu),
            "minggu" | "ahad" => Some(ScheduleDay::Minggu),
            _ => None,
        }
    }
}

/// Jadwal yang dikelompokkan per hari.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DaySchedule {
    pub day: ScheduleDay,
    pub entries: Vec<ScheduleEntry>,
}

/// Bentrok dua pertemuan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScheduleConflict {
    pub day: ScheduleDay,
    pub first_course: String,
    pub second_course: String,
}

/// Kelas berikutnya dalam WIB.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NextClass {
    pub ongoing: Option<ScheduleEntry>,
    pub next: Option<ScheduleEntry>,
    pub fire_at_utc_ms: Option<i64>,
}

/// Rencana pengingat (UI yang menjadwalkan notifikasi).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReminderPlan {
    pub fire_at_utc_ms: i64,
    pub class: ScheduleEntry,
}

/// Huruf nilai yang dikenali.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GradeLetter {
    A,
    AMinus,
    BPlus,
    B,
    BMinus,
    CPlus,
    C,
    D,
    E,
}

impl GradeLetter {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            GradeLetter::A => "A",
            GradeLetter::AMinus => "A-",
            GradeLetter::BPlus => "B+",
            GradeLetter::B => "B",
            GradeLetter::BMinus => "B-",
            GradeLetter::CPlus => "C+",
            GradeLetter::C => "C",
            GradeLetter::D => "D",
            GradeLetter::E => "E",
        }
    }

    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        let normalized = raw.trim().to_ascii_uppercase().replace(' ', "");
        match normalized.as_str() {
            "A" => Some(GradeLetter::A),
            "A-" => Some(GradeLetter::AMinus),
            "B+" => Some(GradeLetter::BPlus),
            "B" => Some(GradeLetter::B),
            "B-" => Some(GradeLetter::BMinus),
            "C+" => Some(GradeLetter::CPlus),
            "C" => Some(GradeLetter::C),
            "D" => Some(GradeLetter::D),
            "E" => Some(GradeLetter::E),
            _ => None,
        }
    }
}

/// Satu mata kuliah dalam perhitungan IPK.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GpaCourse {
    pub name: String,
    pub code: Option<String>,
    pub sks: i64,
    pub grade_letter: String,
    pub is_retake: bool,
}

/// Preset skala nilai.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GpaScalePreset {
    IndonesiaDefault,
    PlusMinus370,
    Custom,
}

impl GpaScalePreset {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            GpaScalePreset::IndonesiaDefault => "indonesia_default",
            GpaScalePreset::PlusMinus370 => "plus_minus_370",
            GpaScalePreset::Custom => "custom",
        }
    }
}

/// Kebijakan nilai pengulangan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RetakePolicy {
    BestGrade,
    LastGrade,
    AllAttempts,
}

/// Vektor bobot skala 4.00 dalam integer ratusan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GpaScale {
    pub preset: GpaScalePreset,
    pub a: i32,
    pub a_minus: i32,
    pub b_plus: i32,
    pub b: i32,
    pub b_minus: i32,
    pub c_plus: i32,
    pub c: i32,
    pub d: i32,
    pub e: i32,
}

impl GpaScale {
    /// Preset `indonesia_default`.
    #[must_use]
    pub fn indonesia_default() -> Self {
        Self {
            preset: GpaScalePreset::IndonesiaDefault,
            a: 400,
            a_minus: 375,
            b_plus: 350,
            b: 300,
            b_minus: 275,
            c_plus: 250,
            c: 200,
            d: 100,
            e: 0,
        }
    }

    /// Preset `plus_minus_370`.
    #[must_use]
    pub fn plus_minus_370() -> Self {
        Self {
            preset: GpaScalePreset::PlusMinus370,
            a: 400,
            a_minus: 370,
            b_plus: 330,
            b: 300,
            b_minus: 270,
            c_plus: 230,
            c: 200,
            d: 100,
            e: 0,
        }
    }

    /// Bobot untuk huruf tertentu.
    #[must_use]
    pub fn weight(&self, grade: GradeLetter) -> i32 {
        match grade {
            GradeLetter::A => self.a,
            GradeLetter::AMinus => self.a_minus,
            GradeLetter::BPlus => self.b_plus,
            GradeLetter::B => self.b,
            GradeLetter::BMinus => self.b_minus,
            GradeLetter::CPlus => self.c_plus,
            GradeLetter::C => self.c,
            GradeLetter::D => self.d,
            GradeLetter::E => self.e,
        }
    }

    /// Bobot minimum yang dianggap lulus (bawaan `D`).
    #[must_use]
    pub fn passing_weight(&self) -> i32 {
        self.d
    }
}

/// Hasil perhitungan IPS/IPK.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GpaResult {
    pub total_sks: i64,
    pub total_sks_lulus: i64,
    pub weighted_points: i64,
    pub ips: f64,
    pub ipk: f64,
    pub scale_is_official: bool,
    pub excluded: Vec<String>,
}

/// Hasil perhitungan target IPS minimum.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TargetIpsResult {
    pub target_reachable: bool,
    pub required_ips_min: Option<f64>,
    pub required_ips_display: Option<f64>,
    pub max_reachable_gpa: f64,
}

/// Tautan resmi kampus.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CampusLink {
    pub url: String,
    pub label: String,
    pub description: String,
    pub supports_https: Option<bool>,
    pub verified_on: String,
}

/// Snapshot Portal tersimpan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PortalSnapshot {
    pub kind: PortalKind,
    pub payload_json: String,
    pub source_is_https: bool,
    pub parser_mode: String,
    pub fetched_at_ms: i64,
}

/// Event perubahan nilai KHS.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GradeEvent {
    pub id: i64,
    pub semester_label: String,
    pub course_code: String,
    pub course_name: String,
    pub old_grade: Option<String>,
    pub new_grade: String,
    pub is_read: bool,
    pub detected_at_ms: i64,
}

/// Skenario simulasi IPK.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GpaScenario {
    pub id: String,
    pub label: String,
    pub courses: Vec<GpaCourse>,
    pub updated_at_ms: i64,
}

/// Pengaturan bertipe.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settings {
    pub rama_delay_ms: u32,
    pub rama_default_published_only: bool,
    pub rama_pdf_cache_quota_bytes: u64,
    pub portal_allow_insecure_http: bool,
    pub class_reminder_minutes_before: u32,
    pub gpa_scale_preset: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            rama_delay_ms: 1500,
            rama_default_published_only: true,
            rama_pdf_cache_quota_bytes: 1_073_741_824,
            portal_allow_insecure_http: false,
            class_reminder_minutes_before: 15,
            gpa_scale_preset: "indonesia_default".to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transport_report_always_carries_insecure_flag() {
        let http_only = PortalTransportReport::new(PortalTransportStatus::HttpOnlyAvailable {
            tls_failure: true,
        });
        assert!(http_only.is_insecure_http);
        assert!(http_only.warning.is_some());

        let https = PortalTransportReport::new(PortalTransportStatus::HttpsAvailable);
        assert!(!https.is_insecure_http);
        assert!(https.warning.is_none());

        let json = serde_json::to_string(&http_only).expect("json");
        assert!(json.contains("\"is_insecure_http\":true"), "{json}");
    }

    #[test]
    fn no_rdf_metadata_source_exists() {
        // CORE-HC-02: hanya dua sumber metadata yang mungkin.
        let all = [MetadataSource::UketdDc, MetadataSource::OaiDc];
        for source in all {
            assert_ne!(source.as_db(), "rdf");
        }
    }

    #[test]
    fn status_code_roundtrip() {
        for status in [
            StatusCode::Published,
            StatusCode::Unpublished,
            StatusCode::Submitted,
            StatusCode::InPress,
            StatusCode::Unknown,
        ] {
            assert_eq!(StatusCode::from_db(status.as_db()), status);
        }
    }

    #[test]
    fn unknown_qualification_maps_to_none() {
        assert_eq!(QualificationLevel::parse("Profesi"), None);
        assert_eq!(
            QualificationLevel::parse("s2"),
            Some(QualificationLevel::S2)
        );
    }

    #[test]
    fn page_limit_is_clamped() {
        assert_eq!(
            Page {
                limit: 0,
                offset: 3
            }
            .clamped()
            .limit,
            1
        );
        assert_eq!(
            Page {
                limit: 5000,
                offset: 0
            }
            .clamped()
            .limit,
            100
        );
    }

    #[test]
    fn selector_status_never_escalates() {
        assert!(!SelectorProfileStatus::UnverifiedDefault.can_parse());
        assert!(SelectorProfileStatus::UserImported.can_parse());
        assert_eq!(
            SelectorProfileStatus::UserImported.parser_mode(),
            "unverified_custom"
        );
    }

    #[test]
    fn schedule_day_variants() {
        assert_eq!(ScheduleDay::parse("Jum'at"), Some(ScheduleDay::Jumat));
        assert_eq!(ScheduleDay::parse("Ahad"), Some(ScheduleDay::Minggu));
        assert_eq!(ScheduleDay::parse("Senin "), Some(ScheduleDay::Senin));
    }

    #[test]
    fn grade_letter_parsing() {
        assert_eq!(GradeLetter::parse("b+"), Some(GradeLetter::BPlus));
        assert_eq!(GradeLetter::parse("A-"), Some(GradeLetter::AMinus));
        assert_eq!(GradeLetter::parse("T"), None);
    }

    #[test]
    fn json_roundtrip_of_record() {
        let record = RamaRecord::tombstone("oai::1", "2025-01-01T00:00:00Z");
        let json = serde_json::to_string(&record).expect("serialize");
        let back: RamaRecord = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(record, back);
    }
}
