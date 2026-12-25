package id.ac.unimal.one.ui.screens

import android.content.Intent
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectable
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Language
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.RadioButton
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import id.ac.unimal.one.R
import id.ac.unimal.one.core.Formatters
import id.ac.unimal.one.core.HttpWarningGate
import id.ac.unimal.one.core.StateStore
import id.ac.unimal.one.platform.KeystoreManager
import id.ac.unimal.one.platform.NotificationHelper
import id.ac.unimal.one.ui.components.ErrorBanner
import id.ac.unimal.one.ui.components.HttpWarningDialog
import id.ac.unimal.one.ui.components.SectionCard
import id.ac.unimal.one.ui.theme.tabularTextStyle
import id.ac.unimal.one.ui.viewmodel.SettingsViewModel
import java.util.Locale

/** Grup 6 — Pengaturan: tema/bahasa, RAMA, Portal HTTP, privasi, diagnostik, tentang (BAB 6.6). */
@Composable
fun SettingsScreen(
    settingsVm: SettingsViewModel,
    store: StateStore,
    onThemeChanged: (String) -> Unit,
    onDynamicColorChanged: (Boolean) -> Unit,
    onFlagSecureChanged: (Boolean) -> Unit,
    onLanguageChanged: (String) -> Unit,
) {
    val context = LocalContext.current
    val locale = Locale.getDefault()
    var themeMode by remember { mutableStateOf(store.themeMode) }
    var dynamicColor by remember { mutableStateOf(store.dynamicColor) }
    var flagSecure by remember { mutableStateOf(store.flagSecure) }
    var appLockBiometric by remember { mutableStateOf(store.appLockBiometric) }
    var showLanguageDialog by remember { mutableStateOf(false) }
    var showHttpDialog by remember { mutableStateOf(false) }
    var confirmDeleteCreds by remember { mutableStateOf(false) }
    var quotaText by remember { mutableStateOf("") }
    var delayText by remember { mutableStateOf("") }
    var reminderMinutesText by remember { mutableStateOf("") }
    var logsCopied by remember { mutableStateOf(false) }
    var settingsLoaded by remember { mutableStateOf(false) }

    LaunchedEffect(Unit) {
        settingsVm.load()
    }
    LaunchedEffect(settingsVm.engineSettings) {
        val settings = settingsVm.engineSettings ?: return@LaunchedEffect
        quotaText = settings.ramaPdfCacheQuotaBytes.toString()
        delayText = settings.ramaSyncDelayMs.toString()
        reminderMinutesText = settings.classReminderMinutesBefore.toString()
        settingsLoaded = true
    }

    val s = settingsVm.engineSettings

    LazyColumn(
        modifier = Modifier
            .fillMaxSize()
            .padding(horizontal = 16.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        item {
            Text(
                text = stringResource(R.string.nav_settings),
                style = MaterialTheme.typography.headlineMedium,
                modifier = Modifier.padding(top = 16.dp),
            )
        }
        settingsVm.errorCode?.let { code ->
            item { ErrorBanner(code = code) }
        }

        // Tampilan
        item {
            SectionCard(title = stringResource(R.string.settings_appearance)) {
                Column(modifier = Modifier.padding(16.dp)) {
                    ThemeRow(stringResource(R.string.theme_system), themeMode == "system") {
                        themeMode = "system"
                        onThemeChanged("system")
                    }
                    ThemeRow(stringResource(R.string.theme_light), themeMode == "light") {
                        themeMode = "light"
                        onThemeChanged("light")
                    }
                    ThemeRow(stringResource(R.string.theme_dark), themeMode == "dark") {
                        themeMode = "dark"
                        onThemeChanged("dark")
                    }
                    ThemeRow(stringResource(R.string.theme_amoled), themeMode == "amoled") {
                        themeMode = "amoled"
                        onThemeChanged("amoled")
                    }
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(top = 8.dp),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Text(stringResource(R.string.settings_dynamic_color))
                        Switch(
                            checked = dynamicColor && android.os.Build.VERSION.SDK_INT >= 31,
                            onCheckedChange = { enabled ->
                                dynamicColor = enabled
                                store.dynamicColor = enabled
                                onDynamicColorChanged(enabled)
                            },
                        )
                    }
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Text(stringResource(R.string.settings_flag_secure))
                        Switch(
                            checked = flagSecure,
                            onCheckedChange = { enabled ->
                                flagSecure = enabled
                                onFlagSecureChanged(enabled)
                            },
                        )
                    }
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Text(stringResource(R.string.settings_app_lock))
                        Switch(
                            checked = appLockBiometric,
                            onCheckedChange = { enabled ->
                                appLockBiometric = enabled
                                store.appLockBiometric = enabled
                            },
                        )
                    }
                }
            }
        }

        // Bahasa
        item {
            SectionCard(title = stringResource(R.string.settings_language)) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(16.dp),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text(
                        text = if (store.languageCode == "en") {
                            stringResource(R.string.language_en)
                        } else {
                            stringResource(R.string.language_id)
                        },
                        style = MaterialTheme.typography.bodyLarge,
                    )
                    IconButton(onClick = { showLanguageDialog = true }) {
                        Icon(
                            imageVector = Icons.Filled.Language,
                            contentDescription = stringResource(R.string.settings_language),
                        )
                    }
                }
            }
        }

        // RAMA
        item {
            SectionCard(title = stringResource(R.string.settings_rama)) {
                Column(modifier = Modifier.padding(16.dp)) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Text(stringResource(R.string.rama_published_only))
                        Switch(
                            checked = s?.publishedOnlyDefault ?: true,
                            onCheckedChange = { enabled ->
                                settingsVm.updateSetting("published_only_default", enabled.toString())
                            },
                        )
                    }
                    OutlinedTextField(
                        value = delayText,
                        onValueChange = { delayText = it },
                        label = { Text(stringResource(R.string.settings_sync_delay)) },
                        singleLine = true,
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(top = 12.dp),
                    )
                    OutlinedTextField(
                        value = quotaText,
                        onValueChange = { quotaText = it },
                        label = { Text(stringResource(R.string.settings_cache_quota)) },
                        singleLine = true,
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(top = 8.dp),
                    )
                    Button(
                        onClick = {
                            delayText.toLongOrNull()?.let { value ->
                                settingsVm.updateSetting("rama_sync_delay_ms", value.toString())
                            }
                            quotaText.toLongOrNull()?.let { value ->
                                settingsVm.updateSetting("rama_pdf_cache_quota_bytes", value.toString())
                            }
                        },
                        modifier = Modifier.padding(top = 12.dp),
                    ) {
                        Text(stringResource(R.string.action_save))
                    }
                }
            }
        }

        // Portal HTTP
        item {
            SectionCard(title = stringResource(R.string.settings_portal_http)) {
                Column(modifier = Modifier.padding(16.dp)) {
                    Text(
                        text = stringResource(R.string.settings_allow_http),
                        style = MaterialTheme.typography.bodyMedium,
                    )
                    if (s?.portalAllowInsecureHttp == true) {
                        Text(
                            text = stringResource(R.string.http_warning_title),
                            style = MaterialTheme.typography.bodySmall,
                            color = MaterialTheme.colorScheme.error,
                            modifier = Modifier.padding(top = 4.dp),
                        )
                    }
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(top = 8.dp),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Text(stringResource(R.string.settings_allow_http))
                        Switch(
                            checked = s?.portalAllowInsecureHttp ?: false,
                            onCheckedChange = { enabled ->
                                if (enabled) {
                                    showHttpDialog = true
                                } else {
                                    settingsVm.setAllowInsecureHttp(false)
                                }
                            },
                        )
                    }
                    TextButton(
                        onClick = { confirmDeleteCreds = true },
                        modifier = Modifier.padding(top = 8.dp),
                    ) {
                        Text(stringResource(R.string.cred_delete))
                    }
                }
            }
        }

        // Pengingat
        item {
            SectionCard(title = stringResource(R.string.settings_reminders)) {
                Column(modifier = Modifier.padding(16.dp)) {
                    OutlinedTextField(
                        value = reminderMinutesText,
                        onValueChange = { reminderMinutesText = it },
                        label = { Text(stringResource(R.string.settings_reminder_minutes)) },
                        singleLine = true,
                        modifier = Modifier.fillMaxWidth(),
                    )
                    Button(
                        onClick = {
                            reminderMinutesText.toLongOrNull()?.let { value ->
                                settingsVm.updateSetting("class_reminder_minutes_before", value.toString())
                            }
                        },
                        modifier = Modifier.padding(top = 12.dp),
                    ) {
                        Text(stringResource(R.string.action_save))
                    }
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(top = 12.dp),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Text(stringResource(R.string.settings_reminder_test))
                        Button(
                            onClick = {
                                NotificationHelper(context).showClassReminder(
                                    title = context.getString(R.string.settings_reminder_test),
                                    body = context.getString(R.string.app_tagline),
                                )
                            },
                        ) {
                            Text(stringResource(R.string.action_test))
                        }
                    }
                }
            }
        }

        // Diagnostik
        item {
            SectionCard(title = stringResource(R.string.settings_diagnostics)) {
                Column(modifier = Modifier.padding(16.dp)) {
                    val version = s?.appVersion ?: settingsVm.appVersion
                    if (version.isNotBlank()) {
                        Text(
                            text = "${stringResource(R.string.settings_app_version)}: $version",
                            style = MaterialTheme.typography.bodyMedium.merge(tabularTextStyle),
                        )
                    }
                    if (settingsVm.databasePath.isNotBlank()) {
                        Text(
                            text = "${stringResource(R.string.settings_db_path)}: ${settingsVm.databasePath}",
                            style = MaterialTheme.typography.bodySmall.merge(tabularTextStyle),
                        )
                    }
                    if (settingsVm.selfCheck.isNotEmpty()) {
                        Text(
                            text = stringResource(R.string.selfcheck_title),
                            style = MaterialTheme.typography.titleSmall,
                            modifier = Modifier.padding(top = 12.dp),
                        )
                        settingsVm.selfCheck.forEach { item ->
                            val status = if (item.passed) "✓" else "✗"
                            Text(
                                text = "$status ${item.label}",
                                style = MaterialTheme.typography.bodySmall.merge(tabularTextStyle),
                            )
                        }
                        TextButton(onClick = { settingsVm.load() }) {
                            Text(stringResource(R.string.selfcheck_run))
                        }
                    }
                    Row(
                        modifier = Modifier.padding(top = 12.dp),
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        TextButton(
                            onClick = {
                                val clipboard = context.getSystemService(
                                    android.content.Context.CLIPBOARD_SERVICE,
                                ) as? android.content.ClipboardManager
                                clipboard?.setPrimaryClip(
                                    android.content.ClipData.newPlainText(
                                        "logs",
                                        settingsVm.logs.joinToString("\n"),
                                    ),
                                )
                                logsCopied = true
                            },
                        ) {
                            Text(stringResource(R.string.logs_copy))
                        }
                        if (logsCopied) {
                            Text(
                                text = stringResource(R.string.logs_copied),
                                style = MaterialTheme.typography.bodySmall,
                                color = MaterialTheme.colorScheme.primary,
                                modifier = Modifier.align(Alignment.CenterVertically),
                            )
                        }
                    }
                    if (settingsVm.logs.isNotEmpty()) {
                        Card(
                            modifier = Modifier.fillMaxWidth(),
                            colors = CardDefaults.cardColors(
                                containerColor = MaterialTheme.colorScheme.surfaceVariant,
                            ),
                        ) {
                            Column(modifier = Modifier.padding(12.dp)) {
                                settingsVm.logs.takeLast(40).forEach { line ->
                                    Text(
                                        text = line,
                                        style = MaterialTheme.typography.bodySmall.merge(tabularTextStyle),
                                    )
                                }
                            }
                        }
                    }
                }
            }
        }

        // Tentang
        item {
            SectionCard(title = stringResource(R.string.settings_about)) {
                Column(modifier = Modifier.padding(16.dp)) {
                    Text(
                        text = stringResource(R.string.about_text),
                        style = MaterialTheme.typography.bodyMedium,
                    )
                    Text(
                        text = stringResource(R.string.app_unofficial_long),
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        modifier = Modifier.padding(top = 8.dp),
                    )
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(top = 12.dp)
                            .horizontalScroll(rememberScrollState()),
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Button(
                            onClick = {
                                val intent = Intent(
                                    android.provider.Settings.ACTION_APPLICATION_DETAILS_SETTINGS,
                                    android.net.Uri.parse("package:${context.packageName}"),
                                )
                                context.startActivity(intent)
                            },
                        ) {
                            Text(stringResource(R.string.settings_app_details))
                        }
                        TextButton(
                            onClick = {
                                val intent = Intent(Intent.ACTION_SEND).apply {
                                    type = "text/plain"
                                    putExtra(
                                        Intent.EXTRA_SUBJECT,
                                        context.getString(R.string.settings_share_subject),
                                    )
                                    putExtra(
                                        Intent.EXTRA_TEXT,
                                        context.getString(
                                            R.string.settings_share_text,
                                            settingsVm.appVersion.ifBlank { "1.0.0" },
                                        ),
                                    )
                                }
                                context.startActivity(Intent.createChooser(intent, null))
                            },
                        ) {
                            Text(stringResource(R.string.settings_share))
                        }
                    }
                    val quotaMb = s?.let { Formatters.formatBytes(it.ramaPdfCacheQuotaBytes, locale) }
                    if (quotaMb != null) {
                        Text(
                            text = "${stringResource(R.string.settings_cache_quota)}: $quotaMb",
                            style = MaterialTheme.typography.bodySmall.merge(tabularTextStyle),
                            modifier = Modifier.padding(top = 8.dp),
                        )
                    }
                }
            }
        }
    }

    if (showLanguageDialog) {
        AlertDialog(
            onDismissRequest = { showLanguageDialog = false },
            title = { Text(stringResource(R.string.settings_language)) },
            text = {
                Column {
                    LanguageRow(
                        label = stringResource(R.string.language_id),
                        selected = store.languageCode != "en",
                        onClick = {
                            showLanguageDialog = false
                            onLanguageChanged("id")
                        },
                    )
                    LanguageRow(
                        label = stringResource(R.string.language_en),
                        selected = store.languageCode == "en",
                        onClick = {
                            showLanguageDialog = false
                            onLanguageChanged("en")
                        },
                    )
                }
            },
            confirmButton = {
                TextButton(onClick = { showLanguageDialog = false }) {
                    Text(stringResource(R.string.action_close))
                }
            },
        )
    }

    if (showHttpDialog) {
        HttpWarningDialog(
            onAcknowledge = {
                HttpWarningGate.acknowledge()
                showHttpDialog = false
                settingsVm.setAllowInsecureHttp(true)
            },
            onCancel = { showHttpDialog = false },
        )
    }

    if (confirmDeleteCreds) {
        AlertDialog(
            onDismissRequest = { confirmDeleteCreds = false },
            title = { Text(stringResource(R.string.cred_delete)) },
            text = { Text(stringResource(R.string.cred_delete_confirm)) },
            confirmButton = {
                TextButton(
                    onClick = {
                        KeystoreManager(context).deleteCredentials()
                        confirmDeleteCreds = false
                    },
                ) {
                    Text(stringResource(R.string.action_delete))
                }
            },
            dismissButton = {
                TextButton(onClick = { confirmDeleteCreds = false }) {
                    Text(stringResource(R.string.action_cancel))
                }
            },
        )
    }
}

@Composable
private fun ThemeRow(label: String, selected: Boolean, onClick: () -> Unit) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .selectable(selected = selected, onClick = onClick)
            .padding(vertical = 4.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        RadioButton(selected = selected, onClick = onClick)
        Text(text = label, modifier = Modifier.padding(start = 8.dp))
    }
}

@Composable
private fun LanguageRow(label: String, selected: Boolean, onClick: () -> Unit) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .selectable(selected = selected, onClick = onClick)
            .padding(vertical = 4.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        RadioButton(selected = selected, onClick = onClick)
        Text(text = label, modifier = Modifier.padding(start = 8.dp))
    }
}
