package mv.nis.zerotier.manager

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color
import androidx.lifecycle.viewmodel.compose.viewModel

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContent {
            ZeroTierTheme {
                val viewModel: MainViewModel = viewModel()
                App(viewModel, onQuit = { finishAffinity() })
            }
        }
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
