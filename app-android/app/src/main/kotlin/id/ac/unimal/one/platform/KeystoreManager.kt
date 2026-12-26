package id.ac.unimal.one.platform

import android.content.Context
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.Base64
import java.security.KeyStore
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

/**
 * Penyimpanan kredensial opsional Portal di Android Keystore (AES-GCM).
 * Password tidak pernah disimpan polos, tidak pernah masuk log/backup
 * (UI-HC-10, data_extraction_rules.xml). Hanya dipakai untuk autofill
 * Mode Web setelah klik eksplisit pengguna.
 */
class KeystoreManager(context: Context) {
    private val prefs = context.getSharedPreferences("unimal_ui", Context.MODE_PRIVATE)

    fun saveCredentials(username: String, password: String) {
        val plain = encode(username, password).toByteArray(Charsets.UTF_8)
        try {
            val cipher = Cipher.getInstance(TRANSFORMATION)
            cipher.init(Cipher.ENCRYPT_MODE, getOrCreateKey())
            val iv = cipher.iv
            val encrypted = cipher.doFinal(plain)
            val blob = iv + encrypted
            encryptedBlob = Base64.encodeToString(blob, Base64.NO_WRAP)
        } finally {
            plain.fill(0)
        }
    }

    /** Mengembalikan (username, password) atau null bila belum disimpan/gagal dekripsi. */
    fun loadCredentials(): Pair<String, String>? {
        val stored = encryptedBlob ?: return null
        return try {
            val blob = Base64.decode(stored, Base64.NO_WRAP)
            val ivLen = 12
            if (blob.size <= ivLen) return null
            val iv = blob.copyOfRange(0, ivLen)
            val encrypted = blob.copyOfRange(ivLen, blob.size)
            val cipher = Cipher.getInstance(TRANSFORMATION)
            cipher.init(Cipher.DECRYPT_MODE, getOrCreateKey(), GCMParameterSpec(128, iv))
            val plain = cipher.doFinal(encrypted)
            try {
                decode(String(plain, Charsets.UTF_8))
            } finally {
                plain.fill(0)
            }
        } catch (_: Exception) {
            null
        }
    }

    fun deleteCredentials() {
        encryptedBlob = null
    }

    val hasCredentials: Boolean get() = encryptedBlob != null

    private fun encode(username: String, password: String): String =
        // Format internal: username \n password (bukan format jaringan).
        username + "\n" + password

    private fun decode(text: String): Pair<String, String>? {
        val idx = text.indexOf('\n')
        if (idx < 0) return null
        return text.substring(0, idx) to text.substring(idx + 1)
    }

    private fun getOrCreateKey(): SecretKey {
        val keyStore = KeyStore.getInstance(ANDROID_KEYSTORE)
        keyStore.load(null)
        (keyStore.getEntry(ALIAS, null) as? KeyStore.SecretKeyEntry)?.let { return it.secretKey }
        val generator = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, ANDROID_KEYSTORE)
        val spec = KeyGenParameterSpec.Builder(
            ALIAS,
            KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT,
        )
            .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
            .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
            .setKeySize(256)
            .build()
        generator.init(spec)
        return generator.generateKey()
    }


    // Blob terenkripsi disimpan di SharedPreferences privat yang
    // dikecualikan dari backup cloud (data_extraction_rules.xml).
    private var encryptedBlob: String?
        get() = prefs.getString(KEY_BLOB, null)
        set(value) {
            prefs.edit().putString(KEY_BLOB, value).apply()
        }

    companion object {
        private const val ANDROID_KEYSTORE = "AndroidKeyStore"
        private const val ALIAS = "unimal_portal_credentials"
        private const val TRANSFORMATION = "AES/GCM/NoPadding"
        private const val KEY_BLOB = "portal_credentials_blob"
    }
}
