package id.ac.unimal.one.core

import androidx.annotation.StringRes
import id.ac.unimal.one.R

/**
 * Memetakan galat FFI/engine ke kode stabil lalu ke string resource.
 * UI TIDAK PERNAH melogikakan dari teks exception (kontrak events-and-errors).
 */
object ErrorLocalizer {

    /** Nama kelas sederhana exception UniFFI -> kode stabil. */
    fun codeForExceptionSimpleName(simpleName: String?): String = when (simpleName) {
        "EngineClosed" -> "E_ENGINE_CLOSED"
        "InvalidInput" -> "E_INVALID_INPUT"
        "NotFound" -> "E_NOT_FOUND"
        "SyncAlreadyRunning" -> "E_SYNC_ALREADY_RUNNING"
        "SelectorsNotVerified" -> "E_SELECTORS_NOT_VERIFIED"
        "InsecureHttpNotAllowed" -> "E_INSECURE_HTTP_NOT_ALLOWED"
        "InvalidCredentials" -> "E_INVALID_CREDENTIALS"
        "SessionExpired" -> "E_SESSION_EXPIRED"
        "LoginCooldown" -> "E_LOGIN_COOLDOWN"
        "LayoutChanged" -> "E_LAYOUT_CHANGED"
        "SecurityBlocked" -> "E_SECURITY_BLOCKED"
        // Exception transport JVM/Kotlin dari lapisan gateway (bukan UniFFI):
        // kegagalan jaringan vs TLS dibedakan agar pesan UI jujur.
        "IOException", "SocketTimeoutException", "ConnectException",
        "UnknownHostException", "NoRouteToHostException" -> "E_NETWORK"
        "SSLHandshakeException", "SSLPeerUnverifiedException",
        "CertificateException", "CertPathValidatorException" -> "E_TLS"
        else -> "E_INTERNAL"
    }

    @StringRes
    fun messageResId(code: String): Int = when (code) {
        "E_ENGINE_CLOSED" -> R.string.error_E_ENGINE_CLOSED
        "E_INVALID_INPUT" -> R.string.error_E_INVALID_INPUT
        "E_NOT_FOUND" -> R.string.error_E_NOT_FOUND
        "E_SYNC_ALREADY_RUNNING" -> R.string.error_E_SYNC_ALREADY_RUNNING
        "E_CANCELLED" -> R.string.error_E_CANCELLED
        "E_NETWORK" -> R.string.error_E_NETWORK
        "E_TLS" -> R.string.error_E_TLS
        "E_SERVER" -> R.string.error_E_SERVER
        "E_PROTOCOL" -> R.string.error_E_PROTOCOL
        "E_PARSE" -> R.string.error_E_PARSE
        "E_DATABASE" -> R.string.error_E_DATABASE
        "E_STORAGE_FULL" -> R.string.error_E_STORAGE_FULL
        "E_TOO_LARGE" -> R.string.error_E_TOO_LARGE
        "E_SECURITY_BLOCKED" -> R.string.error_E_SECURITY_BLOCKED
        "E_INSECURE_HTTP_NOT_ALLOWED" -> R.string.error_E_INSECURE_HTTP_NOT_ALLOWED
        "E_INVALID_CREDENTIALS" -> R.string.error_E_INVALID_CREDENTIALS
        "E_SESSION_EXPIRED" -> R.string.error_E_SESSION_EXPIRED
        "E_LOGIN_COOLDOWN" -> R.string.error_E_LOGIN_COOLDOWN
        "E_SELECTORS_NOT_VERIFIED" -> R.string.error_E_SELECTORS_NOT_VERIFIED
        "E_LAYOUT_CHANGED" -> R.string.error_E_LAYOUT_CHANGED
        else -> R.string.error_E_INTERNAL
    }
}
