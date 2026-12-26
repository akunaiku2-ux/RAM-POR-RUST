package id.ac.unimal.one.core

import kotlinx.coroutines.flow.SharedFlow

/** Event engine yang sudah diterjemahkan dari FFI (kode stabil + payload JSON). */
data class FfiEventUi(val code: String, val payloadJson: String)

/** Galat gateway dengan kode stabil `E_*` (UI melokalkan berdasarkan kode). */
class GatewayException(val code: String, message: String? = null) : Exception(message)

/** Status unduhan lampiran per id. */
sealed interface DownloadState {
    data object Running : DownloadState
    data class Done(val localPath: String) : DownloadState
    data class Failed(val code: String) : DownloadState
}

/** Ringkasan sinkronisasi yang dipantau UI dari event stream. */
data class SyncUiState(
    val running: Boolean = false,
    val mode: String? = null,
    val pages: Long = 0,
    val records: Long = 0,
    val lastErrorCode: String? = null,
    val downloads: Map<Long, DownloadState> = emptyMap(),
)

/**
 * Gerbang UI di atas engine. Implementasi release memakai UniFFI
 * ([UniFFIGateway]); mock hanya boleh ada di source set debug/test
 * dan TIDAK PERNAH di build release (UI-HC-08) — sesi ini tidak
 * mengikutsertakan mock sama sekali agar tidak bocor ke rilis.
 */
interface UnimalGateway {
    val events: SharedFlow<FfiEventUi>

    suspend fun selfCheck(): List<SelfCheckItemUi>
    suspend fun redactedLogs(): List<String>
    suspend fun databasePath(): String
    suspend fun appVersion(): String

    suspend fun searchRama(query: String, filters: SearchFilters, limit: Int, offset: Int): SearchPage
    suspend fun recordDetail(oaiIdentifier: String): RamaRecord
    suspend fun toggleBookmark(oaiIdentifier: String): Boolean
    suspend fun listBookmarks(limit: Int, offset: Int): List<RamaRecord>
    suspend fun departments(): List<Department>
    suspend fun subjects(): List<Subject>
    suspend fun advisors(publishedOnly: Boolean): List<AdvisorSummary>
    suspend fun advisorSummary(advisorKey: String): AdvisorSummary

    suspend fun syncStatus(): SyncStatus
    /** mode: "quick_recent" | "incremental" | "full" */
    suspend fun startSync(mode: String)
    suspend fun pauseSync()
    /** Sinkronisasi taksonomi set RAMA (async engine, kanonik v1.2.0). Mengembalikan jumlah set. */
    suspend fun syncRamaSets(): Int
    /** Unduh lampiran sampai selesai (async engine, kanonik v1.2.0). Mengembalikan path lokal. */
    suspend fun downloadAttachment(attachmentId: Long): String
    /** Batalkan unduhan berjalan; pemanggil async akan gagal dengan E_CANCELLED. */
    suspend fun cancelDownload(attachmentId: Long)

    suspend fun cacheBreakdown(): CacheBreakdown
    suspend fun clearCache(includeBookmarked: Boolean): Long
    suspend fun exportRecords(ids: List<String>, format: String): ByteArray
    suspend fun exportRecordsToFd(ids: List<String>, format: String, fd: Int): Int
    suspend fun copyAttachmentToFd(attachmentId: Long, fd: Int): Long

    suspend fun settings(): SettingsDto
    suspend fun updateSetting(key: String, jsonValue: String): SettingsDto
    suspend fun setAllowInsecureHttp(allow: Boolean): SettingsDto

    /** Nilai mentah status selektor dari FFI: JSON `"unverified_default"` | `"user_imported"` | `"verified"`. */
    suspend fun selectorStatusRaw(): String
    suspend fun importSelectorProfile(tomlText: String): String
    suspend fun testParsePortalHtml(kind: String, html: String): String
    suspend fun snapshots(): List<PortalSnapshot>
    /** Statistik katalog RAMA nyata (core v1.3.0). */
    suspend fun ramaStatistics(): RamaStatistics
    /** Probe transport Portal tanpa login (async engine). */
    suspend fun probePortalTransport(): PortalTransportReportUi
    /** Login Portal lalu sinkronkan snapshot (async engine). Password tidak disimpan. */
    suspend fun portalLoginAndSync(username: String, password: String): PortalSyncSummaryUi
    suspend fun portalLogout()

    suspend fun purgePortalData(): Long
    suspend fun gradeEvents(limit: Int): List<GradeEvent>
    suspend fun markGradeEventsRead(): Int

    suspend fun computeGpa(courses: List<GpaCourse>, preset: String, policy: String): GpaResult
    suspend fun computeTarget(
        currentSks: Long,
        currentGpa: Double,
        remainingSks: Long,
        targetGpa: Double,
    ): TargetIpsResult

    suspend fun saveScenario(id: String, label: String, courses: List<GpaCourse>)
    suspend fun scenarios(): List<GpaScenario>
    suspend fun deleteScenario(id: String): Boolean

    suspend fun scheduleConflicts(entries: List<ScheduleEntry>): List<ScheduleConflict>
    suspend fun nextClass(entries: List<ScheduleEntry>, nowUtcMs: Long): NextClass
    suspend fun reminders(entries: List<ScheduleEntry>, minutesBefore: Int): List<ReminderPlan>
    suspend fun directory(): List<CampusLink>

    fun shutdown()
}
