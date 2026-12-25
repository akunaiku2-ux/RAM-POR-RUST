package id.ac.unimal.one

import android.app.Application
import id.ac.unimal.one.core.HttpWarningGate
import id.ac.unimal.one.core.UniFFIGateway
import id.ac.unimal.one.core.UnimalGateway
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import java.io.File

/**
 * Application: membuka engine UniFFI sekali di thread IO dan mengekspos
 * gateway sebagai [StateFlow] agar UI menampilkan keadaan memuat/gagal
 * secara jujur (tidak pernah layar kosong tanpa penjelasan).
 */
class UnimalApp : Application() {

    private val appScope = CoroutineScope(SupervisorJob() + Dispatchers.IO)

    private val _gatewayState = MutableStateFlow<UnimalGateway?>(null)
    val gatewayState: StateFlow<UnimalGateway?> = _gatewayState.asStateFlow()

    private val _initErrorCode = MutableStateFlow<String?>(null)
    val initErrorCode: StateFlow<String?> = _initErrorCode.asStateFlow()

    override fun onCreate() {
        super.onCreate()
        // Persetujuan peringatan HTTP berlaku per sesi proses (UI-HC-07).
        HttpWarningGate.acknowledged = false
        val dataDir = File(filesDir, "data")
        val cacheDir = File(cacheDir, "cache")
        appScope.launch {
            try {
                val gateway = UniFFIGateway.create(
                    dataDir = dataDir,
                    cacheDir = cacheDir,
                    appVersion = BuildConfig.VERSION_NAME,
                )
                _gatewayState.value = gateway
            } catch (e: Exception) {
                _initErrorCode.value =
                    id.ac.unimal.one.core.ErrorLocalizer.codeForExceptionSimpleName(e::class.simpleName)
            }
        }
    }
}
