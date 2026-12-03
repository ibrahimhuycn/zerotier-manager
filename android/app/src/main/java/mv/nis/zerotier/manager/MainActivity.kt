package mv.nis.zerotier.manager

import android.os.Bundle
import android.os.SystemClock
import androidx.activity.compose.setContent
import androidx.activity.viewModels
import androidx.biometric.BiometricManager
import androidx.biometric.BiometricPrompt
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color
import androidx.core.content.ContextCompat
import androidx.fragment.app.FragmentActivity

class MainActivity : FragmentActivity() {

    private val viewModel: MainViewModel by viewModels()
    private var stoppedAt = 0L

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContent {
            ZeroTierTheme {
                App(
                    viewModel = viewModel,
                    onQuit = { finishAffinity() },
                    onRequestUnlock = ::promptUnlock,
                )
            }
        }
    }

    override fun onStart() {
        super.onStart()
        // Re-lock when coming back after a while; immediate returns stay open.
        if (stoppedAt > 0L && SystemClock.elapsedRealtime() - stoppedAt >= LOCK_AFTER_MS) {
            viewModel.lock()
        }
        stoppedAt = 0L
    }

    override fun onStop() {
        super.onStop()
        stoppedAt = SystemClock.elapsedRealtime()
    }

    /** Fingerprint, or whatever screen lock the device has (PIN/pattern/password). */
    private fun promptUnlock() {
        val authenticators =
            BiometricManager.Authenticators.BIOMETRIC_WEAK or
                BiometricManager.Authenticators.DEVICE_CREDENTIAL

        val availability = BiometricManager.from(this).canAuthenticate(authenticators)
        if (availability != BiometricManager.BIOMETRIC_SUCCESS) {
            viewModel.lockUnavailable("No fingerprint or screen lock is set on this device.")
            return
        }

        val prompt = BiometricPrompt(
            this,
            ContextCompat.getMainExecutor(this),
            object : BiometricPrompt.AuthenticationCallback() {
                override fun onAuthenticationSucceeded(
                    result: BiometricPrompt.AuthenticationResult,
                ) {
                    viewModel.unlock()
                }

                override fun onAuthenticationError(errorCode: Int, errString: CharSequence) {
                    if (errorCode == BiometricPrompt.ERROR_NEGATIVE_BUTTON ||
                        errorCode == BiometricPrompt.ERROR_USER_CANCELED
                    ) {
                        return
                    }
                    viewModel.authenticationFailed(errString.toString())
                }
            },
        )

        prompt.authenticate(
            BiometricPrompt.PromptInfo.Builder()
                .setTitle("Unlock ZeroTier Manager")
                .setSubtitle("Confirm it's you to manage members")
                .setAllowedAuthenticators(authenticators)
                .build(),
        )
    }

    private companion object {
        const val LOCK_AFTER_MS = 60_000L
    }
}

@Composable
fun ZeroTierTheme(content: @Composable () -> Unit) {
    val dark = isSystemInDarkTheme()
    val colors = if (dark) {
        darkColorScheme(primary = Color(0xFFFFB25B))
    } else {
        lightColorScheme(primary = Color(0xFF8A5300))
    }
    MaterialTheme(colorScheme = colors, content = content)
}
