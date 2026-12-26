package id.ac.unimal.one.ui.viewmodel

import android.app.Application
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.lifecycle.viewModelScope
import id.ac.unimal.one.core.GradeEvent
import id.ac.unimal.one.core.KhsCourse
import id.ac.unimal.one.core.KrsCourse
import id.ac.unimal.one.core.PortalSnapshot
import id.ac.unimal.one.core.ScheduleConflict
import id.ac.unimal.one.core.ScheduleEntry
import id.ac.unimal.one.core.SchedulePayloads
import kotlinx.coroutines.launch

/** Status selektor yang dipahami UI dari nilai mentah FFI. */
enum class SelectorKind { UNVERIFIED, IMPORTED, VERIFIED }

object SelectorStatus {
    /** FFI mengembalikan Debug enum: "UnverifiedDefault" | "UserImported" | "Verified". */
    fun fromRaw(raw: String): SelectorKind = when (raw.trim()) {
        "Verified" -> SelectorKind.VERIFIED
        "UserImported" -> SelectorKind.IMPORTED
        else -> SelectorKind.UNVERIFIED
    }
}

/**
 * Data Portal dari snapshot engine. CATATAN KEJUJURAN: FFI saat ini belum
 * mengekspor `probe_portal_transport`/`portal_login_and_sync` (handoff
 * `handoff:ui-to-core` dibuka). Karena itu tab Mode Web adalah jalur resmi
 * dan status ditampilkan apa adanya — tidak ada login native palsu.
 */
class PortalViewModel(app: Application) : GatewayViewModel(app) {

    var snapshots by mutableStateOf<List<PortalSnapshot>>(emptyList())
        private set
    var selectorRaw by mutableStateOf("UnverifiedDefault")
        private set
    val selectorKind: SelectorKind get() = SelectorStatus.fromRaw(selectorRaw)
    var entries by mutableStateOf<List<ScheduleEntry>>(emptyList())
        private set
    var conflicts by mutableStateOf<List<ScheduleConflict>>(emptyList())
        private set
    var krsCourses by mutableStateOf<List<KrsCourse>>(emptyList())
        private set
    var khsCourses by mutableStateOf<List<KhsCourse>>(emptyList())
        private set
    var khsIps by mutableStateOf<Double?>(null)
        private set
    var transcriptCourses by mutableStateOf<List<KhsCourse>>(emptyList())
        private set
    var gradeEvents by mutableStateOf<List<GradeEvent>>(emptyList())
        private set
    var allowHttp by mutableStateOf(false)
        private set
    var loading by mutableStateOf(false)
        private set
    var errorCode by mutableStateOf<String?>(null)
        private set
    var importResult by mutableStateOf<String?>(null)
        private set
    var testResult by mutableStateOf<String?>(null)
        private set

    /** Transport dianggap tidak aman bila ada snapshot HTTP atau izin HTTP aktif. */
    val isInsecureHttp: Boolean
        get() = allowHttp || snapshots.any { !it.sourceIsHttps }

    fun load() {
        viewModelScope.launch {
            loading = true
            try {
                snapshots = gateway.snapshots()
                selectorRaw = gateway.selectorStatusRaw()
                allowHttp = gateway.settings().portalAllowInsecureHttp
                entries = SchedulePayloads.schedules(snapshots)
                conflicts = if (entries.isEmpty()) {
                    emptyList()
                } else {
                    gateway.scheduleConflicts(entries)
                }
                krsCourses = SchedulePayloads.krs(snapshots)
                val (khs, ips) = SchedulePayloads.khs(snapshots)
                khsCourses = khs
                khsIps = ips
                transcriptCourses = SchedulePayloads.transcript(snapshots)
                gradeEvents = gateway.gradeEvents(50)
                errorCode = null
            } catch (e: Exception) {
                errorCode = codeOf(e)
            } finally {
                loading = false
            }
        }
    }

    fun markGradeEventsRead() {
        viewModelScope.launch {
            runCatching {
                gateway.markGradeEventsRead()
                gradeEvents = gateway.gradeEvents(50)
            }.onFailure { errorCode = codeOf(it) }
        }
    }

    fun purge(onDone: () -> Unit) {
        viewModelScope.launch {
            runCatching {
                gateway.purgePortalData()
                load()
                onDone()
            }.onFailure { errorCode = codeOf(it) }
        }
    }

    fun updateAllowHttp(allow: Boolean) {
        viewModelScope.launch {
            runCatching {
                allowHttp = gateway.setAllowInsecureHttp(allow).portalAllowInsecureHttp
            }.onFailure { errorCode = codeOf(it) }
        }
    }

    fun importProfile(tomlText: String) {
        viewModelScope.launch {
            runCatching {
                selectorRaw = gateway.importSelectorProfile(tomlText)
                importResult = selectorRaw
            }.onFailure { importResult = codeOf(it) }
        }
    }

    fun testParse(kind: String, html: String) {
        viewModelScope.launch {
            runCatching {
                testResult = gateway.testParsePortalHtml(kind, html)
            }.onFailure { testResult = codeOf(it) }
        }
    }
}
