package id.ac.unimal.one.core

import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.asSharedFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import kotlinx.serialization.encodeToString
import uniffi.unimal_ffi.FfiEvent
import uniffi.unimal_ffi.FfiEventListener
import uniffi.unimal_ffi.UnimalHandle
import uniffi.unimal_ffi.copyAttachmentToFd
import uniffi.unimal_ffi.exportRecordsToFd
import java.io.File

/**
 * Implementasi release di atas binding Kotlin UniFFI 0.32.2 yang dihasilkan
 * CI dari commit yang sama dengan `libunimal_ffi.so` (lihat
 * `.github/workflows/ci-android-arm64.yml`, kontrak `uniffi-contract.md`).
 *
 * Semua panggilan FFI selalu dijalankan di [Dispatchers.IO]; hasil JSON
 * diparsing ke DTO [kotlinx]. Sejak core v1.2.0+/v1.3.x alias legacy
 * digantikan nama kanonik ekspor FFI: `searchRamaFts`, `getRedactedLogs`,
 * `syncRamaSets`, `downloadAttachment` (suspend), `cancelDownload`,
 * `probePortalTransport`, `portalLoginAndSync`, `getRamaStatistics`.
 */
class UniFFIGateway private constructor(
    private val handle: UnimalHandle,
) : UnimalGateway {

    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.IO)
    private val _events = MutableSharedFlow<FfiEventUi>(extraBufferCapacity = 128)
    override val events: SharedFlow<FfiEventUi> = _events.asSharedFlow()

    init {
        handle.addListener(object : FfiEventListener {
            override fun onEvent(event: FfiEvent) {
                scope.launch {
                    _events.emit(FfiEventUi(code = event.code, payloadJson = event.payloadJson))
                }
            }
        })
    }

    private suspend fun <T> io(block: suspend () -> T): T = withContext(Dispatchers.IO) {
        try {
            block()
        } catch (e: CancellationException) {
            throw e
        } catch (e: GatewayException) {
            throw e
        } catch (e: Exception) {
            throw GatewayException(
                code = ErrorLocalizer.codeForExceptionSimpleName(e::class.simpleName),
                message = e.message,
            )
        }
    }

    private val json = SchedulePayloads.json

    override suspend fun selfCheck(): List<SelfCheckItemUi> = io {
        handle.selfCheck().map { SelfCheckItemUi(name = it.name, ok = it.ok, detail = it.detail) }
    }

    override suspend fun redactedLogs(): List<String> = io { handle.getRedactedLogs() }
    override suspend fun databasePath(): String = io { handle.databasePath() }
    override suspend fun appVersion(): String = handle.appVersion()

    override suspend fun searchRama(
        query: String,
        filters: SearchFilters,
        limit: Int,
        offset: Int,
    ): SearchPage = io {
        val filtersJson = json.encodeToString(filters)
        json.decodeFromString<SearchPage>(
            handle.searchRamaFts(query, filtersJson, limit.toUInt(), offset.toUInt()),
        )
    }

    override suspend fun recordDetail(oaiIdentifier: String): RamaRecord = io {
        json.decodeFromString<RamaRecord>(handle.getRamaRecordDetail(oaiIdentifier))
    }

    override suspend fun toggleBookmark(oaiIdentifier: String): Boolean = io {
        handle.toggleBookmark(oaiIdentifier)
    }

    override suspend fun listBookmarks(limit: Int, offset: Int): List<RamaRecord> = io {
        json.decodeFromString<List<RamaRecord>>(handle.listBookmarks(limit.toUInt(), offset.toUInt()))
    }

    override suspend fun departments(): List<Department> = io {
        json.decodeFromString<List<Department>>(handle.listDepartments())
    }

    override suspend fun subjects(): List<Subject> = io {
        json.decodeFromString<List<Subject>>(handle.listSubjects())
    }

    override suspend fun advisors(publishedOnly: Boolean): List<AdvisorSummary> = io {
        json.decodeFromString<List<AdvisorSummary>>(handle.listAdvisors(publishedOnly))
    }

    override suspend fun advisorSummary(advisorKey: String): AdvisorSummary = io {
        json.decodeFromString<AdvisorSummary>(handle.getAdvisorSummary(advisorKey))
    }

    override suspend fun syncStatus(): SyncStatus = io {
        json.decodeFromString<SyncStatus>(handle.getRamaSyncStatus())
    }

    override suspend fun startSync(mode: String) {
        io { handle.startRamaSync(mode) }
    }

    override suspend fun pauseSync() {
        io { handle.pauseRamaSync() }
    }

    override suspend fun syncRamaSets(): Int = io {
        handle.syncRamaSets().toInt()
    }

    override suspend fun downloadAttachment(attachmentId: Long): String = io {
        handle.downloadAttachment(attachmentId)
    }

    override suspend fun cancelDownload(attachmentId: Long) {
        io { handle.cancelDownload(attachmentId) }
    }

    override suspend fun cacheBreakdown(): CacheBreakdown = io {
        json.decodeFromString<CacheBreakdown>(handle.getCacheBreakdown())
    }

    override suspend fun clearCache(includeBookmarked: Boolean): Long = io {
        handle.clearPdfCache(includeBookmarked).toLong()
    }

    override suspend fun exportRecords(ids: List<String>, format: String): ByteArray = io {
        handle.exportRecords(ids, format)
    }

    override suspend fun exportRecordsToFd(ids: List<String>, format: String, fd: Int): Int = io {
        exportRecordsToFd(handle, ids, format, fd).toInt()
    }

    override suspend fun copyAttachmentToFd(attachmentId: Long, fd: Int): Long = io {
        copyAttachmentToFd(handle, attachmentId, fd).toLong()
    }

    override suspend fun settings(): SettingsDto = io {
        json.decodeFromString<SettingsDto>(handle.getSettings())
    }

    override suspend fun updateSetting(key: String, jsonValue: String): SettingsDto = io {
        json.decodeFromString<SettingsDto>(handle.updateSetting(key, jsonValue))
    }

    override suspend fun setAllowInsecureHttp(allow: Boolean): SettingsDto = io {
        json.decodeFromString<SettingsDto>(handle.setAllowInsecureHttpPortal(allow))
    }

    override suspend fun selectorStatusRaw(): String = io { handle.getSelectorProfileStatus() }

    override suspend fun importSelectorProfile(tomlText: String): String = io {
        handle.importPortalSelectorProfile(tomlText)
    }

    override suspend fun testParsePortalHtml(kind: String, html: String): String = io {
        handle.testParsePortalHtml(kind, html)
    }

    override suspend fun ramaStatistics(): RamaStatistics = io {
        json.decodeFromString<RamaStatistics>(handle.getRamaStatistics())
    }

    override suspend fun probePortalTransport(): PortalTransportReportUi =
        PortalTransportParser.parseReport(io { handle.probePortalTransport() })

    override suspend fun portalLoginAndSync(username: String, password: String): PortalSyncSummaryUi =
        PortalTransportParser.parseSummary(io { handle.portalLoginAndSync(username, password) })

    override suspend fun portalLogout() {
        io { handle.portalLogout() }
    }

    override suspend fun snapshots(): List<PortalSnapshot> = io {
        json.decodeFromString<List<PortalSnapshot>>(handle.getPortalCachedSnapshots())
    }

    override suspend fun purgePortalData(): Long = io { handle.purgePortalData().toLong() }

    override suspend fun gradeEvents(limit: Int): List<GradeEvent> = io {
        json.decodeFromString<List<GradeEvent>>(handle.listGradeEvents(limit.toUInt()))
    }

    override suspend fun markGradeEventsRead(): Int = io { handle.markGradeEventsRead().toInt() }

    override suspend fun computeGpa(courses: List<GpaCourse>, preset: String, policy: String): GpaResult = io {
        val coursesJson = json.encodeToString(courses)
        json.decodeFromString<GpaResult>(handle.computeGpaWhatIf(coursesJson, preset, policy))
    }

    override suspend fun computeTarget(
        currentSks: Long,
        currentGpa: Double,
        remainingSks: Long,
        targetGpa: Double,
    ): TargetIpsResult = io {
        json.decodeFromString<TargetIpsResult>(
            handle.computeTargetIps(currentSks, currentGpa, remainingSks, targetGpa),
        )
    }

    override suspend fun saveScenario(id: String, label: String, courses: List<GpaCourse>) {
        io { handle.saveGpaScenario(id, label, json.encodeToString(courses)) }
    }

    override suspend fun scenarios(): List<GpaScenario> = io {
        json.decodeFromString<List<GpaScenario>>(handle.listGpaScenarios())
    }

    override suspend fun deleteScenario(id: String): Boolean = io { handle.deleteGpaScenario(id) }

    override suspend fun scheduleConflicts(entries: List<ScheduleEntry>): List<ScheduleConflict> = io {
        json.decodeFromString<List<ScheduleConflict>>(
            handle.listScheduleConflicts(json.encodeToString(entries)),
        )
    }

    override suspend fun nextClass(entries: List<ScheduleEntry>, nowUtcMs: Long): NextClass = io {
        json.decodeFromString<NextClass>(
            handle.getNextClassWib(json.encodeToString(entries), nowUtcMs),
        )
    }

    override suspend fun reminders(entries: List<ScheduleEntry>, minutesBefore: Int): List<ReminderPlan> = io {
        json.decodeFromString<List<ReminderPlan>>(
            handle.planClassReminders(json.encodeToString(entries), minutesBefore.toUInt()),
        )
    }

    override suspend fun directory(): List<CampusLink> = io {
        json.decodeFromString<List<CampusLink>>(handle.listCampusDirectory())
    }

    override fun shutdown() {
        runCatching { handle.shutdown() }
    }

    companion object {
        /**
         * Membuka engine pada direktori aplikasi. Dipanggil sekali dari
         * [id.ac.unimal.one.UnimalApp] di thread IO.
         */
        fun create(dataDir: File, cacheDir: File, appVersion: String): UniFFIGateway {
            dataDir.mkdirs()
            cacheDir.mkdirs()
            val handle = UnimalHandle(
                dataDir = dataDir.absolutePath,
                cacheDir = cacheDir.absolutePath,
                appVersion = appVersion,
            )
            return UniFFIGateway(handle)
        }
    }
}
