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
import id.ac.unimal.one.core.PortalSyncSummaryUi
import id.ac.unimal.one.core.PortalTransportReportUi
import id.ac.unimal.one.core.SchedulePayloads
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.launch

/** Status selektor yang dipahami UI dari nilai mentah FFI. */
enum class SelectorKind { UNVERIFIED, IMPORTED, VERIFIED }

object SelectorStatus {
    /**
     * FFI kini mengembalikan JSON enum serde (ADR-0010): string ter-quote
     * `"unverified_default"` | `"user_imported"` | `"verified"`. Parser
     * menoleransi tanda kutip, snake_case, dan nama Debug legacy
     * ("Verified"/"UserImported") agar tidak pernah salah-baca profil
     * terverifikasi sebagai unverified.
     */
    fun fromRaw(raw: String): SelectorKind {
        val normalized = raw.trim().trim('"').lowercase().replace("_", "")
        return when (normalized) {
            "verified" -> SelectorKind.VERIFIED
            "userimported" -> SelectorKind.IMPORTED
            else -> SelectorKind.UNVERIFIED
        }
    }
}

/**
 * Data Portal dari snapshot engine. Login native kini tersedia lewat
 * `portal_login_and_sync` (core v1.3.x) tetapi HANYA bila profil selektor
 * berstatus bisa-parse (impor pengguna / terverifikasi) — engine sendiri
 * menolak dengan E_SELECTORS_NOT_VERIFIED bila belum. Probe transport
 * (`probe_portal_transport`) memberi tahu UI apakah portal hanya HTTP
 * polos sebelum kredensial diminta (CORE-HC-09).
 */
class PortalViewModel(app: Application) : GatewayViewModel(app) {

    var snapshots by mutableStateOf<List<PortalSnapshot>>(emptyList())
        private set
    var selectorRaw by mutableStateOf("\"unverified_default\"")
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
    var transportReport by mutableStateOf<PortalTransportReportUi?>(null)
        private set
    var loginBusy by mutableStateOf(false)
        private set
    var loginSummary by mutableStateOf<PortalSyncSummaryUi?>(null)
        private set

    /** Transport dianggap tidak aman bila ada snapshot HTTP, izin HTTP aktif, atau probe HTTP-only. */
    val isInsecureHttp: Boolean
        get() = allowHttp || transportReport?.isInsecureHttp == true ||
            snapshots.any { !it.sourceIsHttps }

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

    fun probeTransport() {
        viewModelScope.launch {
            runCatching { transportReport = gateway.probePortalTransport() }
                .onFailure { errorCode = codeOf(it) }
        }
    }

    /**
     * Login native + sinkronisasi snapshot dalam satu panggilan engine.
     * Password hanya hidup selama panggilan ini (zeroized di Rust) dan
     * tidak pernah disimpan UI.
     */
    fun loginAndSync(username: String, password: String) {
        if (loginBusy) return
        viewModelScope.launch {
            loginBusy = true
            try {
                val summary = gateway.portalLoginAndSync(username, password)
                loginSummary = summary
                transportReport = summary.transport
                errorCode = null
                load()
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                errorCode = codeOf(e)
            } finally {
                loginBusy = false
            }
        }
    }

    fun logout() {
        viewModelScope.launch {
            runCatching { gateway.portalLogout() }
                .onFailure { errorCode = codeOf(it) }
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
