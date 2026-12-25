package id.ac.unimal.one

import android.content.Context
import android.os.Bundle
import android.view.WindowManager
import androidx.activity.compose.setContent
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.fragment.app.FragmentActivity
import androidx.lifecycle.viewmodel.compose.viewModel
import id.ac.unimal.one.core.ErrorLocalizer
import id.ac.unimal.one.core.StateStore
import id.ac.unimal.one.ui.navigation.MainScaffold
import id.ac.unimal.one.ui.screens.OnboardingScreen
import id.ac.unimal.one.ui.theme.UnimalTheme
import id.ac.unimal.one.ui.viewmodel.AppViewModel
import java.util.Locale

class MainActivity : FragmentActivity() {

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val store = StateStore(this)
        applyLocale(this, store.languageCode ?: "id")
        applyFlagSecure(store.flagSecure)

        setContent {
            AppRoot(
                onThemeChanged = { mode ->
                    store.themeMode = mode
                },
                onFlagSecureChanged = { enabled ->
                    store.flagSecure = enabled
                    applyFlagSecure(enabled)
                },
                onLanguageChanged = { code ->
                    store.languageCode = code
                    applyLocale(this@MainActivity, code)
                    recreate()
                },
            )
        }
    }

    private fun applyFlagSecure(enabled: Boolean) {
        if (enabled) {
            window.addFlags(WindowManager.LayoutParams.FLAG_SECURE)
        } else {
            window.clearFlags(WindowManager.LayoutParams.FLAG_SECURE)
        }
    }

    companion object {
        fun applyLocale(context: Context, languageCode: String) {
            val locale = Locale.forLanguageTag(languageCode)
            Locale.setDefault(locale)
            val config = context.resources.configuration
            config.setLocale(locale)
            @Suppress("DEPRECATION")
            context.resources.updateConfiguration(config, context.resources.displayMetrics)
        }
    }
}

@Composable
private fun AppRoot(
    onThemeChanged: (String) -> Unit,
    onFlagSecureChanged: (Boolean) -> Unit,
    onLanguageChanged: (String) -> Unit,
) {
    val context = androidx.compose.ui.platform.LocalContext.current
    val store = remember { StateStore(context) }
    var themeMode by remember { mutableStateOf(store.themeMode) }
    var dynamicColor by remember { mutableStateOf(store.dynamicColor) }

    val app = context.applicationContext as UnimalApp
    val gateway by app.gatewayState.collectAsState()
    val initError by app.initErrorCode.collectAsState()

    UnimalTheme(themeMode = themeMode, dynamicColor = dynamicColor) {
        Surface(
            modifier = Modifier.fillMaxSize(),
            color = MaterialTheme.colorScheme.surface,
        ) {
            when {
                gateway == null && initError == null -> {
                    // Memuat engine (thread IO) — layar jujur, bukan layar kosong.
                    Box(modifier = Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
                        Column(horizontalAlignment = Alignment.CenterHorizontally) {
                            CircularProgressIndicator()
                            Text(
                                text = stringResource(R.string.loading),
                                style = MaterialTheme.typography.bodyMedium,
                                modifier = Modifier.padding(top = 16.dp),
                            )
                            Text(
                                text = stringResource(R.string.app_tagline),
                                style = MaterialTheme.typography.bodySmall,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                            )
                        }
                    }
                }
                gateway == null -> {
                    val code = initError ?: "E_INTERNAL"
                    Box(modifier = Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
                        Column(horizontalAlignment = Alignment.CenterHorizontally) {
                            Text(text = stringResource(ErrorLocalizer.messageResId(code)))
                            Button(
                                onClick = { (context as? MainActivity)?.recreate() },
                                modifier = Modifier.padding(top = 16.dp),
                            ) {
                                Text(stringResource(R.string.action_refresh))
                            }
                        }
                    }
                }
                !store.onboardingDone -> {
                    val appVm: AppViewModel = viewModel()
                    OnboardingScreen(
                        onFinish = { syncMode, publishedOnly ->
                            store.publishedOnlyDefault = publishedOnly
                            store.onboardingDone = true
                            if (syncMode != null) {
                                appVm.startSync(syncMode)
                            }
                        },
                    )
                }
                else -> {
                    MainScaffold(
                        store = store,
                        onThemeChanged = { mode ->
                            themeMode = mode
                            store.themeMode = mode
                            onThemeChanged(mode)
                        },
                        onDynamicColorChanged = { enabled ->
                            dynamicColor = enabled
                            store.dynamicColor = enabled
                        },
                        onFlagSecureChanged = onFlagSecureChanged,
                        onLanguageChanged = onLanguageChanged,
                    )
                }
            }
        }
    }
}
