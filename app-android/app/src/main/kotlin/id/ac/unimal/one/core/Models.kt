package id.ac.unimal.one.core

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable

/**
 * DTO UI yang memetakan JSON [unimal-model] (serde snake_case) dari
 * `docs/contracts/`. Enum diterjemahkan sebagai String mentah agar varian
 * tak dikenal tidak menggagalkan dekode (kontrak: nilai tak dikenal -> aman).
 */
@Serializable
data class PersonName(val raw: String = "", val display: String = "")

@Serializable
data class Subject(val code: String = "", val label: String = "")

@Serializable
data class RamaAttachment(
    val id: Long? = null,
    @SerialName("doc_slot") val docSlot: Long? = null,
    val url: String = "",
    @SerialName("file_name") val fileName: String = "",
    val extension: String = "",
    val category: String = "other",
    @SerialName("access_rights") val accessRights: String = "unknown",
    @SerialName("local_path") val localPath: String? = null,
    @SerialName("local_size_bytes") val localSizeBytes: Long? = null,
)

@Serializable
data class RamaRecord(
    @SerialName("oai_identifier") val oaiIdentifier: String = "",
    @SerialName("eprint_id") val eprintId: Long? = null,
    @SerialName("datestamp_utc") val datestampUtc: String = "",
    @SerialName("is_deleted") val isDeleted: Boolean = false,
    val status: String = "unknown",
    @SerialName("record_type") val recordType: String = "",
    @SerialName("qualification_level") val qualificationLevel: String? = null,
    @SerialName("qualification_name") val qualificationName: String? = null,
    @SerialName("prodi_code") val prodiCode: String? = null,
    @SerialName("prodi_name") val prodiName: String? = null,
    @SerialName("title_raw") val titleRaw: String = "",
    @SerialName("title_clean") val titleClean: String = "",
    @SerialName("title_is_ocr_noisy") val titleIsOcrNoisy: Boolean = false,
    @SerialName("abstract_raw") val abstractRaw: String? = null,
    @SerialName("abstract_clean") val abstractClean: String? = null,
    val authors: List<PersonName> = emptyList(),
    val advisors: List<PersonName> = emptyList(),
    val subjects: List<Subject> = emptyList(),
    @SerialName("set_specs") val setSpecs: List<String> = emptyList(),
    @SerialName("date_raw") val dateRaw: String? = null,
    @SerialName("issued_raw") val issuedRaw: String? = null,
    @SerialName("pub_year") val pubYear: Int? = null,
    @SerialName("eprint_url") val eprintUrl: String? = null,
    val attachments: List<RamaAttachment> = emptyList(),
    val tier: String = "metadata_only",
    val source: String = "uketd_dc",
    @SerialName("is_bookmarked") val isBookmarked: Boolean = false,
)

@Serializable
data class Department(
    val code: String = "",
    @SerialName("display_name") val displayName: String = "",
    @SerialName("raw_value") val rawValue: String = "",
    @SerialName("record_count") val recordCount: Long = 0,
)

@Serializable
data class KeywordCount(val keyword: String = "", val count: Long = 0)

@Serializable
data class YearCount(val year: Int = 0, val count: Long = 0)

@Serializable
data class LevelCount(val level: String = "", val count: Long = 0)

@Serializable
data class AdvisorSummary(
    @SerialName("advisor_key") val advisorKey: String = "",
    @SerialName("display_names") val displayNames: List<String> = emptyList(),
    @SerialName("thesis_count") val thesisCount: Long = 0,
    @SerialName("top_keywords") val topKeywords: List<KeywordCount> = emptyList(),
    @SerialName("per_year") val perYear: List<YearCount> = emptyList(),
    @SerialName("per_level") val perLevel: List<LevelCount> = emptyList(),
    @SerialName("coverage_note") val coverageNote: String = "",
)

@Serializable
data class SyncStatus(
    val mode: String? = null,
    val state: String = "idle",
    @SerialName("pages_fetched_session") val pagesFetchedSession: Long = 0,
    @SerialName("records_total_indexed") val recordsTotalIndexed: Long = 0,
    @SerialName("last_complete_datestamp") val lastCompleteDatestamp: String? = null,
    @SerialName("token_expires_at_utc") val tokenExpiresAtUtc: String? = null,
    @SerialName("last_sync_at_ms") val lastSyncAtMs: Long? = null,
    @SerialName("last_error") val lastError: String? = null,
)

@Serializable
data class SearchFilters(
    val status: String? = null,
    @SerialName("prodi_code") val prodiCode: String? = null,
    @SerialName("qualification_level") val qualificationLevel: String? = null,
    @SerialName("year_from") val yearFrom: Int? = null,
    @SerialName("year_to") val yearTo: Int? = null,
    @SerialName("full_text_only") val fullTextOnly: Boolean = false,
)

@Serializable
data class SearchHit(
    @SerialName("oai_identifier") val oaiIdentifier: String = "",
    @SerialName("title_clean") val titleClean: String = "",
    @SerialName("pub_year") val pubYear: Int? = null,
    @SerialName("prodi_name") val prodiName: String? = null,
    val snippet: String? = null,
    val score: Double = 0.0,
)

@Serializable
data class SearchPage(
    val items: List<SearchHit> = emptyList(),
    val total: Long = 0,
    @SerialName("has_more") val hasMore: Boolean = false,
)

@Serializable
data class SettingsDto(
    @SerialName("rama_delay_ms") val ramaDelayMs: Long = 1500,
    @SerialName("rama_default_published_only") val ramaDefaultPublishedOnly: Boolean = true,
    @SerialName("rama_pdf_cache_quota_bytes") val ramaPdfCacheQuotaBytes: Long = 1073741824,
    @SerialName("portal_allow_insecure_http") val portalAllowInsecureHttp: Boolean = false,
    @SerialName("class_reminder_minutes_before") val classReminderMinutesBefore: Long = 15,
    @SerialName("gpa_scale_preset") val gpaScalePreset: String = "indonesia_default",
)

@Serializable
data class CacheBreakdown(
    @SerialName("total_bytes") val totalBytes: Long = 0,
    @SerialName("file_count") val fileCount: Long = 0,
)

/** Statistik katalog RAMA nyata dari engine (`get_rama_statistics`, core v1.3.0). */
@Serializable
data class RamaStatistics(
    @SerialName("records_live") val recordsLive: Long = 0,
    @SerialName("records_tombstoned") val recordsTombstoned: Long = 0,
    val bookmarks: Long = 0,
    @SerialName("attachments_total") val attachmentsTotal: Long = 0,
    @SerialName("attachments_with_slot") val attachmentsWithSlot: Long = 0,
    @SerialName("attachments_downloaded") val attachmentsDownloaded: Long = 0,
    @SerialName("attachments_bytes") val attachmentsBytes: Long = 0,
    val departments: Long = 0,
    val subjects: Long = 0,
    @SerialName("database_bytes") val databaseBytes: Long = 0,
    @SerialName("pages_fetched_session") val pagesFetchedSession: Long = 0,
    @SerialName("records_total_indexed") val recordsTotalIndexed: Long = 0,
    @SerialName("last_sync_at_ms") val lastSyncAtMs: Long? = null,
)

@Serializable
data class CampusLink(
    val url: String = "",
    val label: String = "",
    val description: String = "",
    @SerialName("supports_https") val supportsHttps: Boolean? = null,
    @SerialName("verified_on") val verifiedOn: String = "",
)

@Serializable
data class PortalSnapshot(
    val kind: String = "",
    @SerialName("payload_json") val payloadJson: String = "",
    @SerialName("source_is_https") val sourceIsHttps: Boolean = false,
    @SerialName("parser_mode") val parserMode: String = "",
    @SerialName("fetched_at_ms") val fetchedAtMs: Long = 0,
)

@Serializable
data class GradeEvent(
    val id: Long = 0,
    @SerialName("semester_label") val semesterLabel: String = "",
    @SerialName("course_code") val courseCode: String = "",
    @SerialName("course_name") val courseName: String = "",
    @SerialName("old_grade") val oldGrade: String? = null,
    @SerialName("new_grade") val newGrade: String = "",
    @SerialName("is_read") val isRead: Boolean = false,
    @SerialName("detected_at_ms") val detectedAtMs: Long = 0,
)

@Serializable
data class KhsCourse(
    val code: String = "",
    val name: String = "",
    val sks: Long = 0,
    @SerialName("grade_letter") val gradeLetter: String = "",
    @SerialName("recognized_grade") val recognizedGrade: Boolean = false,
)

@Serializable
data class KrsCourse(
    val code: String = "",
    val name: String = "",
    val sks: Long = 0,
    @SerialName("class_label") val classLabel: String? = null,
    val status: String? = null,
)

@Serializable
data class ScheduleEntry(
    val day: String = "",
    @SerialName("start_minute") val startMinute: Int = 0,
    @SerialName("end_minute") val endMinute: Int = 0,
    @SerialName("course_name") val courseName: String = "",
    val room: String? = null,
    val lecturer: String? = null,
)

@Serializable
data class ScheduleConflict(
    val day: String = "",
    @SerialName("first_course") val firstCourse: String = "",
    @SerialName("second_course") val secondCourse: String = "",
)

@Serializable
data class NextClass(
    val ongoing: ScheduleEntry? = null,
    val next: ScheduleEntry? = null,
    @SerialName("fire_at_utc_ms") val fireAtUtcMs: Long? = null,
)

@Serializable
data class ReminderPlan(
    @SerialName("fire_at_utc_ms") val fireAtUtcMs: Long = 0,
    @SerialName("class") val scheduleClass: ScheduleEntry = ScheduleEntry(),
)

@Serializable
data class GpaCourse(
    val name: String = "",
    val code: String? = null,
    val sks: Long = 0,
    @SerialName("grade_letter") val gradeLetter: String = "",
    @SerialName("is_retake") val isRetake: Boolean = false,
)

@Serializable
data class GpaResult(
    @SerialName("total_sks") val totalSks: Long = 0,
    @SerialName("total_sks_lulus") val totalSksLulus: Long = 0,
    @SerialName("weighted_points") val weightedPoints: Long = 0,
    val ips: Double = 0.0,
    val ipk: Double = 0.0,
    @SerialName("scale_is_official") val scaleIsOfficial: Boolean = false,
    val excluded: List<String> = emptyList(),
)

@Serializable
data class TargetIpsResult(
    @SerialName("target_reachable") val targetReachable: Boolean = false,
    @SerialName("required_ips_min") val requiredIpsMin: Double? = null,
    @SerialName("required_ips_display") val requiredIpsDisplay: Double? = null,
    @SerialName("max_reachable_gpa") val maxReachableGpa: Double = 0.0,
)

@Serializable
data class GpaScenario(
    val id: String = "",
    val label: String = "",
    val courses: List<GpaCourse> = emptyList(),
    @SerialName("updated_at_ms") val updatedAtMs: Long = 0,
)

@Serializable
data class SelfCheckItemUi(val name: String = "", val ok: Boolean = false, val detail: String = "")
