package id.ac.unimal.one.ui.viewmodel

import android.app.Application
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import id.ac.unimal.one.UnimalApp
import id.ac.unimal.one.core.ErrorLocalizer
import id.ac.unimal.one.core.GatewayException
import id.ac.unimal.one.core.SchedulePayloads
import id.ac.unimal.one.core.RamaStatistics
import id.ac.unimal.one.core.SettingsDto
import id.ac.unimal.one.core.SyncStatus
import id.ac.unimal.one.core.SyncUiState
import id.ac.unimal.one.core.UnimalGateway
import id.ac.unimal.one.core.DownloadState
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.launch
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.doubleOrNull
import kotlinx.serialization.json.intOrNull
import kotlinx.serialization.json.jsonPrimitive

/** Basis bersama semua ViewModel: gateway dari Application + pemetaan kode galat. */
abstract class GatewayViewModel(app: Application) : AndroidViewModel(app) {
    protected val gateway: UnimalGateway
        get() = checkNotNull((getApplication<UnimalApp>()).gatewayState.value) {
            "Gateway belum siap"
        }

    protected fun codeOf(error: Throwable): String =
        (error as? GatewayException)?.code
            ?: ErrorLocalizer.codeForExceptionSimpleName(error::class.simpleName)
}

/**
 * State sinkronisasi global dari event stream engine + hasil kalkulator
 * sesi terakhir (untuk kartu IPK di Beranda; jujur kosong bila belum dihitung).
 */
class AppViewModel(app: Application) : GatewayViewModel(app) {

    private val _syncState = MutableStateFlow(SyncUiState())
    val syncState: StateFlow<SyncUiState> = _syncState.asStateFlow()

    var lastGpaIpk by mutableStateOf<Double?>(null)
        private set
    var lastGpaTotalSks by mutableStateOf<Long?>(null)
        private set

    init {
        viewModelScope.launch {
            gateway.events.collect { event ->
                val payload = runCatching {
                    SchedulePayloads.json.parseToJsonElement(event.payloadJson) as? JsonObject
                }.getOrNull()
                _syncState.update { state ->
                    when (event.code) {
                        "E_SYNC_STARTED" -> state.copy(
                            running = true,
                            mode = payload?.get("mode")?.jsonPrimitive?.content,
                            lastErrorCode = null,
                        )
                        "E_SYNC_PROGRESS" -> state.copy(
                            running = true,
                            pages = payload?.get("pages")?.jsonPrimitive?.intOrNull?.toLong() ?: state.pages,
                            records = payload?.get("records")?.jsonPrimitive?.intOrNull?.toLong() ?: state.records,
                        )
                        "E_SYNC_COMPLETED", "E_SYNC_PAUSED" -> state.copy(running = false)
                        "E_SYNC_FAILED" -> state.copy(
                            running = false,
                            lastErrorCode = payload?.get("error_code")?.jsonPrimitive?.content ?: "E_INTERNAL",
                        )
                        "E_DOWNLOAD_PROGRESS" -> {
                            val id = payload?.get("attachment_id")?.jsonPrimitive?.intOrNull?.toLong()
                            if (id != null) {
                                state.copy(downloads = state.downloads + (id to DownloadState.Running))
                            } else state
                        }
                        "E_DOWNLOAD_FINISHED" -> {
                            val id = payload?.get("attachment_id")?.jsonPrimitive?.intOrNull?.toLong()
                            // Path lokal diambil ulang dari detail record oleh RamaViewModel;
                            // indikator "mengunduh" wajib berhenti pada event ini.
                            if (id != null) {
                                state.copy(downloads = state.downloads - id)
                            } else state
                        }
                        "E_DOWNLOAD_FAILED" -> {
                            val id = payload?.get("attachment_id")?.jsonPrimitive?.intOrNull?.toLong()
                            val code = payload?.get("error_code")?.jsonPrimitive?.content ?: "E_INTERNAL"
                            if (id != null) {
                                if (code == "E_CANCELLED") {
                                    // Batal oleh pengguna: kembali ke tombol unduh, bukan galat.
                                    state.copy(downloads = state.downloads - id)
                                } else {
                                    state.copy(downloads = state.downloads + (id to DownloadState.Failed(code)))
                                }
                            } else state
                        }
                        else -> state
                    }
                }
            }
        }
    }

    fun rememberGpaResult(ipk: Double, totalSks: Long) {
        lastGpaIpk = ipk
        lastGpaTotalSks = totalSks
    }

    fun startSync(mode: String, onError: (String) -> Unit = {}) {
        viewModelScope.launch {
            runCatching { gateway.startSync(mode) }
                .onFailure { onError(codeOf(it)) }
        }
    }

    fun pauseSync() {
        viewModelScope.launch {
            runCatching { gateway.pauseSync() }
        }
    }
}

/** Data Beranda (BAB 6.2). */
class HomeViewModel(app: Application) : GatewayViewModel(app) {

    var syncStatus by mutableStateOf<SyncStatus?>(null)
        private set
    var bookmarkCount by mutableStateOf(0)
        private set
    var nextClass by mutableStateOf<id.ac.unimal.one.core.NextClass?>(null)
        private set
    var conflictCount by mutableStateOf(0)
        private set
    var unreadGradeCount by mutableStateOf(0)
        private set
    var selectorRaw by mutableStateOf("\"unverified_default\"")
        private set
    var snapshotCount by mutableStateOf(0)
        private set
    var ramaStatistics by mutableStateOf<RamaStatistics?>(null)
        private set
    var errorCode by mutableStateOf<String?>(null)
        private set

    fun load() {
        viewModelScope.launch {
            runCatching {
                syncStatus = gateway.syncStatus()
                bookmarkCount = gateway.listBookmarks(100, 0).size
                val snapshots = gateway.snapshots()
                snapshotCount = snapshots.size
                selectorRaw = gateway.selectorStatusRaw()
                val entries = SchedulePayloads.schedules(snapshots)
                if (entries.isNotEmpty()) {
                    nextClass = gateway.nextClass(entries, System.currentTimeMillis())
                    conflictCount = gateway.scheduleConflicts(entries).size
                } else {
                    nextClass = null
                    conflictCount = 0
                }
                unreadGradeCount = gateway.gradeEvents(50).count { !it.isRead }
                // Statistik katalog: gagal di sini tidak boleh menggagalkan Beranda.
                ramaStatistics = try {
                    gateway.ramaStatistics()
                } catch (e: CancellationException) {
                    throw e
                } catch (e: Exception) {
                    null
                }
                errorCode = null
            }.onFailure { errorCode = codeOf(it) }
        }
    }
}

/** Diagnostik & pengaturan engine (BAB 6.6). */
class SettingsViewModel(app: Application) : GatewayViewModel(app) {

    var engineSettings by mutableStateOf<SettingsDto?>(null)
        private set
    var logs by mutableStateOf<List<String>>(emptyList())
        private set
    var selfCheck by mutableStateOf<List<id.ac.unimal.one.core.SelfCheckItemUi>>(emptyList())
        private set
    var databasePath by mutableStateOf("")
        private set
    var appVersion by mutableStateOf("")
        private set
    var errorCode by mutableStateOf<String?>(null)
        private set
    var savedTick by mutableStateOf(0)
        private set

    fun load() {
        viewModelScope.launch {
            runCatching {
                engineSettings = gateway.settings()
                logs = gateway.redactedLogs()
                selfCheck = gateway.selfCheck()
                databasePath = gateway.databasePath()
                appVersion = gateway.appVersion()
                errorCode = null
            }.onFailure { errorCode = codeOf(it) }
        }
    }

    fun updateSetting(key: String, jsonValue: String) {
        viewModelScope.launch {
            runCatching {
                engineSettings = gateway.updateSetting(key, jsonValue)
                savedTick++
                errorCode = null
            }.onFailure { errorCode = codeOf(it) }
        }
    }

    fun setAllowInsecureHttp(allow: Boolean) {
        viewModelScope.launch {
            runCatching {
                engineSettings = gateway.setAllowInsecureHttp(allow)
                savedTick++
                errorCode = null
            }.onFailure { errorCode = codeOf(it) }
        }
    }
}
