package id.ac.unimal.one.core

import android.content.Context

/** Gerbang peringatan HTTP (UI-HC-07): persetujuan hanya berlaku per sesi proses. */
object HttpWarningGate {
    @Volatile
    var acknowledged: Boolean = false

    /**
     * Warning wajib tampil bila transport tidak aman dan belum diakui sesi
     * ini. Sekali menampilkan, gerbang mengunci (session-once) agar tidak
     * menumpuk dialog; [acknowledge] tetap boleh dipanggil eksplisit.
     */
    fun shouldWarn(isInsecureHttp: Boolean): Boolean {
        if (!isInsecureHttp || acknowledged) return false
        acknowledged = true
        return true
    }

    fun acknowledge() {
        acknowledged = true
    }

    /** Hanya untuk unit test JVM. */
    fun resetForTesting() {
        acknowledged = false
    }
}

/**
 * Preferensi UI lokal (bukan data engine). Nilai engine (delay RAMA, kuota,
 * preset GPA, izin HTTP) tetap otoritatif di SQLite engine; di sini hanya
 * preferensi tampilan & perilaku shell.
 */
class StateStore(context: Context) {
    private val prefs = context.getSharedPreferences("unimal_ui", Context.MODE_PRIVATE)

    var onboardingDone: Boolean
        get() = prefs.getBoolean(KEY_ONBOARDING_DONE, false)
        set(value) = prefs.edit().putBoolean(KEY_ONBOARDING_DONE, value).apply()

    /** "id" | "en" | null (sistem). Default aplikasi: Indonesia. */
    var languageCode: String?
        get() = prefs.getString(KEY_LANGUAGE, null)
        set(value) = prefs.edit().putString(KEY_LANGUAGE, value).apply()

    /** system | light | dark | amoled */
    var themeMode: String
        get() = prefs.getString(KEY_THEME, "system") ?: "system"
        set(value) = prefs.edit().putString(KEY_THEME, value).apply()

    var dynamicColor: Boolean
        get() = prefs.getBoolean(KEY_DYNAMIC, false)
        set(value) = prefs.edit().putBoolean(KEY_DYNAMIC, value).apply()

    var publishedOnlyDefault: Boolean
        get() = prefs.getBoolean(KEY_PUBLISHED_ONLY, true)
        set(value) = prefs.edit().putBoolean(KEY_PUBLISHED_ONLY, value).apply()

    var appLockBiometric: Boolean
        get() = prefs.getBoolean(KEY_APP_LOCK, false)
        set(value) = prefs.edit().putBoolean(KEY_APP_LOCK, value).apply()

    var flagSecure: Boolean
        get() = prefs.getBoolean(KEY_FLAG_SECURE, false)
        set(value) = prefs.edit().putBoolean(KEY_FLAG_SECURE, value).apply()

    var wifiOnlySync: Boolean
        get() = prefs.getBoolean(KEY_WIFI_ONLY, true)
        set(value) = prefs.edit().putBoolean(KEY_WIFI_ONLY, value).apply()

    var reminderEnabled: Boolean
        get() = prefs.getBoolean(KEY_REMINDER_ENABLED, true)
        set(value) = prefs.edit().putBoolean(KEY_REMINDER_ENABLED, value).apply()

    var reminderMinutes: Int
        get() = prefs.getInt(KEY_REMINDER_MINUTES, 15)
        set(value) = prefs.edit().putInt(KEY_REMINDER_MINUTES, value).apply()

    companion object {
        private const val KEY_ONBOARDING_DONE = "onboarding_done"
        private const val KEY_LANGUAGE = "language_code"
        private const val KEY_THEME = "theme_mode"
        private const val KEY_DYNAMIC = "dynamic_color"
        private const val KEY_PUBLISHED_ONLY = "published_only_default"
        private const val KEY_APP_LOCK = "app_lock_biometric"
        private const val KEY_FLAG_SECURE = "flag_secure"
        private const val KEY_WIFI_ONLY = "wifi_only_sync"
        private const val KEY_REMINDER_ENABLED = "reminder_enabled"
        private const val KEY_REMINDER_MINUTES = "reminder_minutes"
    }
}
