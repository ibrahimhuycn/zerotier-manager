package mv.nis.zerotier.manager

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.os.Bundle
import android.view.WindowManager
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
    private var listening = false

    /** The screen going off locks the device; lock the app at the same moment. */
    private val screenOff = object : BroadcastReceiver() {
        override fun onReceive(context: Context?, intent: Intent?) {
            if (intent?.action == Intent.ACTION_SCREEN_OFF) {
                viewModel.lock()
            }
        }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        // No screenshots and no recents thumbnail: the member list never appears
        // in the task switcher, and screen capture of the app is refused.
        window.setFlags(
            WindowManager.LayoutParams.FLAG_SECURE,
            WindowManager.LayoutParams.FLAG_SECURE,
        )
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
        if (!listening) {
            ContextCompat.registerReceiver(
                this,
                screenOff,
                IntentFilter(Intent.ACTION_SCREEN_OFF),
                ContextCompat.RECEIVER_NOT_EXPORTED,
            )
            listening = true
        }
    }

    override fun onStop() {
        super.onStop()
        // Leaving the foreground at all: switched away, screen off, device locked,
        // task swiped away. Locking here covers every one of those.
        viewModel.lock()
        if (listening) {
            runCatching { unregisterReceiver(screenOff) }
            listening = false
        }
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
                    // Dismissals are not failures: stay locked and stay quiet.
                    if (errorCode == BiometricPrompt.ERROR_NEGATIVE_BUTTON ||
                        errorCode == BiometricPrompt.ERROR_USER_CANCELED ||
                        errorCode == BiometricPrompt.ERROR_CANCELED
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
