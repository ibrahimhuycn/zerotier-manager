package mv.nis.zerotier.manager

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
 * The token lives in the Android Keystore: an AES-256-GCM key that never leaves
 * the TEE/StrongBox, with the ciphertext in private SharedPreferences. The same
 * rule as the desktop app — never a plaintext file, never in the config.
 */
object TokenStore {
    private const val PREFS = "zerotier-manager"
    private const val TOKEN = "api-token"
    private const val LAST_NETWORK = "last-network"
    private const val SORT = "sort"
    private const val ALIAS = "zerotier-api-token"

    fun token(context: Context): String? =
        prefs(context).getString(TOKEN, null)?.let(::decrypt)

    fun storeToken(context: Context, token: String) {
        prefs(context).edit().putString(TOKEN, encrypt(token)).apply()
    }

    fun clearToken(context: Context) {
        prefs(context).edit().remove(TOKEN).apply()
    }

    fun lastNetwork(context: Context): String? = prefs(context).getString(LAST_NETWORK, null)

    fun setLastNetwork(context: Context, networkId: String) {
        prefs(context).edit().putString(LAST_NETWORK, networkId).apply()
    }

    fun sortMode(context: Context): SortMode =
        prefs(context).getString(SORT, null)
            ?.let { stored -> SortMode.entries.firstOrNull { it.name == stored } }
            ?: SortMode.Name

    fun setSortMode(context: Context, mode: SortMode) {
        prefs(context).edit().putString(SORT, mode.name).apply()
    }

    private fun prefs(context: Context) =
        context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)

    private fun key(): SecretKey {
        val keyStore = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }
        (keyStore.getEntry(ALIAS, null) as? KeyStore.SecretKeyEntry)?.let { return it.secretKey }

        val generator = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore")
        generator.init(
            KeyGenParameterSpec.Builder(
                ALIAS,
                KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT,
            )
                .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
                .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
                .setKeySize(256)
                .build(),
        )
        return generator.generateKey()
    }

    private fun encrypt(plain: String): String {
        val cipher = Cipher.getInstance("AES/GCM/NoPadding")
        cipher.init(Cipher.ENCRYPT_MODE, key())
        val encrypted = cipher.doFinal(plain.toByteArray())
        return Base64.encodeToString(cipher.iv, Base64.NO_WRAP) +
            ":" + Base64.encodeToString(encrypted, Base64.NO_WRAP)
    }

    private fun decrypt(stored: String): String? = runCatching {
        val parts = stored.split(":", limit = 2)
        val cipher = Cipher.getInstance("AES/GCM/NoPadding")
        cipher.init(
            Cipher.DECRYPT_MODE,
            key(),
            GCMParameterSpec(128, Base64.decode(parts[0], Base64.NO_WRAP)),
        )
        String(cipher.doFinal(Base64.decode(parts[1], Base64.NO_WRAP)))
    }.getOrNull()
}
