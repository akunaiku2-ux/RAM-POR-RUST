package id.ac.unimal.one.ui.screens

import android.webkit.WebView
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Lock
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.ScrollableTabRow
import androidx.compose.material3.Tab
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.fragment.app.FragmentActivity
import id.ac.unimal.one.R
import id.ac.unimal.one.core.DAY_ORDER
import id.ac.unimal.one.core.Formatters
import id.ac.unimal.one.core.HttpWarningGate
import id.ac.unimal.one.core.PortalTransportKind
import id.ac.unimal.one.core.ScheduleEntry
import id.ac.unimal.one.core.StateStore
import id.ac.unimal.one.platform.BiometricGate
import id.ac.unimal.one.platform.DocOpener
import id.ac.unimal.one.platform.KeystoreManager
import id.ac.unimal.one.ui.components.EmptyState
import id.ac.unimal.one.ui.components.ErrorBanner
import id.ac.unimal.one.ui.components.HttpWarningBanner
import id.ac.unimal.one.ui.components.HttpWarningDialog
import id.ac.unimal.one.ui.components.InfoBanner
import id.ac.unimal.one.ui.theme.tabularTextStyle
import id.ac.unimal.one.ui.viewmodel.PortalViewModel
import id.ac.unimal.one.ui.viewmodel.SelectorKind
import id.ac.unimal.one.ui.webview.HardenedCampusWebView
import id.ac.unimal.one.ui.webview.printWebView
import org.json.JSONObject
import java.util.Locale

private const val PORTAL_URL = "https://portal.unimal.ac.id"

private val TAB_LABELS = listOf(
    R.string.portal_tab_schedule,
    R.string.portal_tab_krs,
    R.string.portal_tab_khs,
    R.string.portal_tab_transcript,
    R.string.portal_tab_web,
)

/** Grup 3 — Portal: Jadwal | KRS | KHS | Transkrip | Mode Web (BAB 6.3). */
@Composable
fun PortalScreen(portalVm: PortalViewModel, store: StateStore) {
    val context = LocalContext.current
    val locale = Locale.getDefault()
    var selectedTab by remember { mutableIntStateOf(0) }
    var showHttpDialog by remember { mutableStateOf(false) }
    var pendingAfterAck by remember { mutableStateOf<(() -> Unit)?>(null) }
    var unlocked by remember { mutableStateOf(false) }
    var showWeb by remember { mutableStateOf(false) }
    var webViewRef by remember { mutableStateOf<WebView?>(null) }
    var confirmPurge by remember { mutableStateOf(false) }

    var nativeUsername by remember { mutableStateOf("") }
    var nativePassword by remember { mutableStateOf("") }

    var credUsername by remember { mutableStateOf("") }
    var credPassword by remember { mutableStateOf("") }
    var credSavedMessage by remember { mutableStateOf(false) }

    val keystore = remember { KeystoreManager(context) }

    LaunchedEffect(Unit) { portalVm.load() }

    fun gated(action: () -> Unit) {
        if (HttpWarningGate.shouldWarn(portalVm.isInsecureHttp)) {
            pendingAfterAck = action
            showHttpDialog = true
        } else {
            action()
        }
    }

    val importLauncher = rememberLauncherForActivityResult(
        ActivityResultContracts.OpenDocument(),
    ) { uri ->
        if (uri != null) {
            val text = runCatching {
                context.contentResolver.openInputStream(uri)?.bufferedReader()?.readText()
            }.getOrNull()
            if (!text.isNullOrBlank()) {
                portalVm.importProfile(text)
            }
        }
    }

    Column(modifier = Modifier.fillMaxSize()) {
        Text(
            text = stringResource(R.string.nav_portal),
            style = MaterialTheme.typography.headlineMedium,
            modifier = Modifier.padding(start = 16.dp, top = 16.dp, end = 16.dp),
        )
        if (portalVm.isInsecureHttp) {
            HttpWarningBanner(modifier = Modifier.padding(horizontal = 16.dp, vertical = 8.dp))
        }
        portalVm.errorCode?.let { code ->
            ErrorBanner(code = code, modifier = Modifier.padding(horizontal = 16.dp))
        }

        ScrollableTabRow(selectedTabIndex = selectedTab) {
            TAB_LABELS.forEachIndexed { index, labelRes ->
                Tab(
                    selected = selectedTab == index,
                    onClick = {
                        val restrictedTab = index == 2 || index == 3
                        if (restrictedTab && store.appLockBiometric && !unlocked) {
                            val activity = context as? FragmentActivity
                            if (activity != null && BiometricGate.isAvailable(context)) {
                                BiometricGate.authenticate(
                                    activity = activity,
                                    title = context.getString(R.string.challenge_biometric_title),
                                    subtitle = context.getString(R.string.challenge_biometric_subtitle),
                                    negativeButtonText = context.getString(R.string.action_cancel),
                                    onSuccess = {
                                        unlocked = true
                                        selectedTab = index
                                    },
                                    onError = { },
                                )
                                return@Tab
                            }
                        }
                        selectedTab = index
                    },
                    text = { Text(stringResource(labelRes)) },
                    icon = {
                        if ((index == 2 || index == 3) && store.appLockBiometric && !unlocked) {
                            Icon(imageVector = Icons.Filled.Lock, contentDescription = null)
                        }
                    },
                )
            }
        }

        when (selectedTab) {
            0 -> ScheduleTab(portalVm)
            1 -> KrsTab(portalVm)
            2 -> {
                if (store.appLockBiometric && !unlocked) {
                    LockedCard()
                } else {
                    KhsTab(portalVm, locale)
                }
            }
            3 -> {
                if (store.appLockBiometric && !unlocked) {
                    LockedCard()
                } else {
                    TranscriptTab(portalVm)
                }
            }
            else -> {
                // Mode Web
                LazyColumn(
                    modifier = Modifier.fillMaxSize(),
                    verticalArrangement = Arrangement.spacedBy(12.dp),
                ) {
                    item {
                        Column(modifier = Modifier.padding(16.dp)) {
                            if (portalVm.selectorKind != SelectorKind.VERIFIED) {
                                InfoBanner(R.string.portal_modeweb_status)
                            }
                            Text(
                                text = stringResource(R.string.portal_unverified_card),
                                style = MaterialTheme.typography.bodyMedium,
                                modifier = Modifier.padding(top = 8.dp),
                            )
                            Row(
                                modifier = Modifier.padding(top = 12.dp),
                                horizontalArrangement = Arrangement.spacedBy(8.dp),
                            ) {
                                Button(
                                    onClick = {
                                        gated { showWeb = true }
                                    },
                                ) {
                                    Text(stringResource(R.string.portal_web_open))
                                }
                                Button(
                                    onClick = {
                                        gated { DocOpener.openUrl(context, PORTAL_URL) }
                                    },
                                ) {
                                    Text(stringResource(R.string.portal_web_browser))
                                }
                            }
                            if (showWeb) {
                                Button(
                                    onClick = {
                                        webViewRef?.let { printWebView(context, it) }
                                    },
                                    modifier = Modifier.padding(top = 8.dp),
                                ) {
                                    Text(stringResource(R.string.portal_web_print))
                                }
                            }
                        }
                    }

                    item {
                        // Login native: hanya bila profil selektor bisa-parse (engine juga
                        // menolak E_SELECTORS_NOT_VERIFIED). Password tidak disimpan.
                        Card(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(horizontal = 16.dp),
                            colors = CardDefaults.cardColors(
                                containerColor = MaterialTheme.colorScheme.surfaceContainerLow,
                            ),
                        ) {
                            Column(modifier = Modifier.padding(16.dp)) {
                                Text(
                                    text = stringResource(R.string.portal_native_title),
                                    style = MaterialTheme.typography.titleMedium,
                                )
                                Text(
                                    text = stringResource(R.string.portal_native_body),
                                    style = MaterialTheme.typography.bodyMedium,
                                    modifier = Modifier.padding(top = 8.dp),
                                )
                                if (portalVm.selectorKind == SelectorKind.UNVERIFIED) {
                                    Text(
                                        text = stringResource(R.string.portal_native_unverified),
                                        style = MaterialTheme.typography.bodySmall,
                                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                                        modifier = Modifier.padding(top = 8.dp),
                                    )
                                }
                                OutlinedTextField(
                                    value = nativeUsername,
                                    onValueChange = { nativeUsername = it },
                                    label = { Text(stringResource(R.string.portal_username)) },
                                    modifier = Modifier
                                        .fillMaxWidth()
                                        .padding(top = 12.dp),
                                    singleLine = true,
                                )
                                OutlinedTextField(
                                    value = nativePassword,
                                    onValueChange = { nativePassword = it },
                                    label = { Text(stringResource(R.string.portal_password)) },
                                    modifier = Modifier
                                        .fillMaxWidth()
                                        .padding(top = 8.dp),
                                    singleLine = true,
                                    visualTransformation = PasswordVisualTransformation(),
                                )
                                Row(
                                    modifier = Modifier.padding(top = 12.dp),
                                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                                ) {
                                    Button(
                                        onClick = {
                                            gated {
                                                portalVm.loginAndSync(nativeUsername, nativePassword)
                                            }
                                        },
                                        enabled = !portalVm.loginBusy &&
                                            portalVm.selectorKind != SelectorKind.UNVERIFIED &&
                                            nativeUsername.isNotBlank() &&
                                            nativePassword.isNotEmpty(),
                                    ) {
                                        Text(
                                            stringResource(
                                                if (portalVm.loginBusy) {
                                                    R.string.portal_native_syncing
                                                } else {
                                                    R.string.portal_native_login
                                                },
                                            ),
                                        )
                                    }
                                    TextButton(onClick = { portalVm.logout() }) {
                                        Text(stringResource(R.string.portal_logout))
                                    }
                                }
                                TextButton(
                                    onClick = {
                                        keystore.loadCredentials()?.let { saved ->
                                            nativeUsername = saved.first
                                            nativePassword = saved.second
                                        }
                                    },
                                ) {
                                    Text(stringResource(R.string.cred_autofill))
                                }
                                TextButton(onClick = { portalVm.probeTransport() }) {
                                    Text(stringResource(R.string.portal_probe))
                                }
                                portalVm.transportReport?.let { report ->
                                    val probeTextRes = when {
                                        report.kind == PortalTransportKind.HTTPS ->
                                            R.string.portal_probe_https
                                        report.kind == PortalTransportKind.HTTP_ONLY && report.tlsFailure ->
                                            R.string.portal_probe_tls
                                        report.kind == PortalTransportKind.HTTP_ONLY ->
                                            R.string.portal_probe_http
                                        report.kind == PortalTransportKind.UNREACHABLE ->
                                            R.string.portal_probe_unreachable
                                        else -> R.string.portal_probe_unknown
                                    }
                                    Text(
                                        text = stringResource(probeTextRes),
                                        style = MaterialTheme.typography.bodySmall,
                                        color = if (report.isInsecureHttp) {
                                            MaterialTheme.colorScheme.error
                                        } else {
                                            MaterialTheme.colorScheme.onSurfaceVariant
                                        },
                                        modifier = Modifier.padding(top = 8.dp),
                                    )
                                }
                                portalVm.loginSummary?.let { summary ->
                                    Text(
                                        text = stringResource(
                                            R.string.portal_native_summary,
                                            summary.snapshotsWritten,
                                            summary.gradeChanges,
                                        ),
                                        style = MaterialTheme.typography.bodySmall.merge(tabularTextStyle),
                                        color = MaterialTheme.colorScheme.primary,
                                        modifier = Modifier.padding(top = 8.dp),
                                    )
                                }
                            }
                        }
                    }

                    if (showWeb) {
                        item {
                            HardenedCampusWebView(
                                url = PORTAL_URL,
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .height(560.dp)
                                    .padding(horizontal = 8.dp),
                                onWebViewReady = { webViewRef = it },
                            )
                        }
                        item {
                            // Kredensial opsional Keystore + autofill setelah klik eksplisit.
                            Card(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .padding(horizontal = 16.dp),
                                colors = CardDefaults.cardColors(
                                    containerColor = MaterialTheme.colorScheme.surfaceContainerLow,
                                ),
                            ) {
                                Column(modifier = Modifier.padding(16.dp)) {
                                    Text(
                                        text = stringResource(R.string.portal_credentials_title),
                                        style = MaterialTheme.typography.titleMedium,
                                    )
                                    OutlinedTextField(
                                        value = credUsername,
                                        onValueChange = { credUsername = it },
                                        label = { Text(stringResource(R.string.portal_username)) },
                                        modifier = Modifier
                                            .fillMaxWidth()
                                            .padding(top = 12.dp),
                                        singleLine = true,
                                    )
                                    OutlinedTextField(
                                        value = credPassword,
                                        onValueChange = { credPassword = it },
                                        label = { Text(stringResource(R.string.portal_password)) },
                                        modifier = Modifier
                                            .fillMaxWidth()
                                            .padding(top = 8.dp),
                                        singleLine = true,
                                    )
                                    Row(
                                        modifier = Modifier.padding(top = 12.dp),
                                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                                    ) {
                                        Button(
                                            onClick = {
                                                gated {
                                                    keystore.saveCredentials(credUsername, credPassword)
                                                    credSavedMessage = true
                                                }
                                            },
                                        ) {
                                            Text(stringResource(R.string.cred_save))
                                        }
                                        Button(
                                            onClick = {
                                                val saved = keystore.loadCredentials()
                                                if (saved != null) {
                                                    credUsername = saved.first
                                                    credPassword = saved.second
                                                    autofillWebView(webViewRef, saved.first, saved.second)
                                                }
                                            },
                                        ) {
                                            Text(stringResource(R.string.cred_autofill))
                                        }
                                    }
                                    if (credSavedMessage) {
                                        Text(
                                            text = stringResource(R.string.cred_saved),
                                            style = MaterialTheme.typography.bodySmall,
                                            modifier = Modifier.padding(top = 8.dp),
                                        )
                                    }
                                    TextButton(
                                        onClick = {
                                            keystore.deleteCredentials()
                                            credPassword = ""
                                            credSavedMessage = false
                                        },
                                    ) {
                                        Text(stringResource(R.string.cred_delete))
                                    }
                                }
                            }
                        }
                    }

                    item {
                        Card(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(horizontal = 16.dp),
                            colors = CardDefaults.cardColors(
                                containerColor = MaterialTheme.colorScheme.surfaceContainerLow,
                            ),
                        ) {
                            Column(modifier = Modifier.padding(16.dp)) {
                                Text(
                                    text = stringResource(R.string.portal_import_profile),
                                    style = MaterialTheme.typography.titleMedium,
                                )
                                Button(
                                    onClick = {
                                        importLauncher.launch(arrayOf("text/plain", "*/*"))
                                    },
                                    modifier = Modifier.padding(top = 8.dp),
                                ) {
                                    Text(stringResource(R.string.portal_import_profile))
                                }
                                portalVm.importResult?.let { result ->
                                    Text(
                                        text = result,
                                        style = MaterialTheme.typography.bodySmall.merge(tabularTextStyle),
                                        modifier = Modifier.padding(top = 8.dp),
                                    )
                                }
                                Text(
                                    text = stringResource(R.string.portal_snapshots),
                                    style = MaterialTheme.typography.titleMedium,
                                    modifier = Modifier.padding(top = 16.dp),
                                )
                                if (portalVm.snapshots.isEmpty()) {
                                    Text(
                                        text = stringResource(R.string.portal_no_data),
                                        style = MaterialTheme.typography.bodyMedium,
                                        modifier = Modifier.padding(top = 8.dp),
                                    )
                                }
                                portalVm.snapshots.forEach { snap ->
                                    val source = if (snap.sourceIsHttps) "HTTPS" else "HTTP"
                                    Text(
                                        text = "${snap.kind} • ${Formatters.formatEpochMs(snap.fetchedAtMs, locale)} • $source • ${snap.parserMode}",
                                        style = MaterialTheme.typography.bodySmall.merge(tabularTextStyle),
                                        modifier = Modifier.padding(top = 4.dp),
                                    )
                                }
                                TextButton(
                                    onClick = { confirmPurge = true },
                                    modifier = Modifier.padding(top = 16.dp),
                                ) {
                                    Text(stringResource(R.string.portal_purge))
                                }
                            }
                        }
                    }

                    item {
                        Text(
                            text = stringResource(R.string.app_unofficial_long),
                            style = MaterialTheme.typography.bodySmall,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                            modifier = Modifier.padding(horizontal = 16.dp, vertical = 16.dp),
                        )
                    }
                }
            }
        }
    }

    if (showHttpDialog) {
        HttpWarningDialog(
            onAcknowledge = {
                HttpWarningGate.acknowledge()
                showHttpDialog = false
                pendingAfterAck?.invoke()
                pendingAfterAck = null
            },
            onCancel = {
                showHttpDialog = false
                pendingAfterAck = null
            },
        )
    }

    if (confirmPurge) {
        AlertDialog(
            onDismissRequest = { confirmPurge = false },
            title = { Text(stringResource(R.string.portal_purge)) },
            text = { Text(stringResource(R.string.portal_purge_confirm)) },
            confirmButton = {
                TextButton(
                    onClick = {
                        confirmPurge = false
                        portalVm.purge { }
                    },
                ) {
                    Text(stringResource(R.string.confirm_yes))
                }
            },
            dismissButton = {
                TextButton(onClick = { confirmPurge = false }) {
                    Text(stringResource(R.string.action_cancel))
                }
            },
        )
    }
}

private fun autofillWebView(webView: WebView?, username: String, password: String) {
    val view = webView ?: return
    val userJson = JSONObject.quote(username)
    val passJson = JSONObject.quote(password)
    val js = """
        (function(){
          var u=document.querySelector('input[type="text"],input:not([type="password"]):not([type="hidden"]):not([type="checkbox"]):not([type="radio"]):not([type="submit"]):not([type="button"])');
          var p=document.querySelector('input[type="password"]');
          if(u){u.focus();u.value=$userJson;u.dispatchEvent(new Event('input',{bubbles:true}));u.dispatchEvent(new Event('change',{bubbles:true}));}
          if(p){p.focus();p.value=$passJson;p.dispatchEvent(new Event('input',{bubbles:true}));p.dispatchEvent(new Event('change',{bubbles:true}));}
        })();
    """.trimIndent()
    view.evaluateJavascript(js, null)
}

@Composable
private fun LockedCard() {
    Card(
        modifier = Modifier
            .fillMaxWidth()
            .padding(16.dp),
        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainerLow),
    ) {
        Column(
            modifier = Modifier.padding(24.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            Icon(
                imageVector = Icons.Filled.Lock,
                contentDescription = null,
                tint = MaterialTheme.colorScheme.onSurfaceVariant,
            )
            Text(
                text = stringResource(R.string.challenge_locked),
                style = MaterialTheme.typography.bodyMedium,
                modifier = Modifier.padding(top = 12.dp),
            )
        }
    }
}

@Composable
private fun ScheduleTab(portalVm: PortalViewModel) {
    if (portalVm.entries.isEmpty()) {
        Column(modifier = Modifier.padding(16.dp)) {
            EmptyState(R.string.portal_no_data)
            InfoBanner(R.string.portal_unverified_card, modifier = Modifier.padding(top = 12.dp))
        }
        return
    }
    LazyColumn(
        modifier = Modifier.fillMaxSize(),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        if (portalVm.conflicts.isNotEmpty()) {
            item {
                Card(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 16.dp, vertical = 8.dp),
                    colors = CardDefaults.cardColors(
                        containerColor = MaterialTheme.colorScheme.errorContainer,
                    ),
                ) {
                    Column(modifier = Modifier.padding(16.dp)) {
                        Text(
                            text = stringResource(R.string.home_conflicts),
                            style = MaterialTheme.typography.titleMedium,
                            color = MaterialTheme.colorScheme.onErrorContainer,
                        )
                        portalVm.conflicts.forEach { conflict ->
                            Text(
                                text = "${conflict.day}: ${conflict.firstCourse} ↔ ${conflict.secondCourse}",
                                style = MaterialTheme.typography.bodyMedium,
                                color = MaterialTheme.colorScheme.onErrorContainer,
                            )
                        }
                    }
                }
            }
        }
        DAY_ORDER.forEach { day ->
            val dayEntries = portalVm.entries.filter { it.day.equals(day, ignoreCase = true) }
            if (dayEntries.isNotEmpty()) {
                item {
                    Text(
                        text = day.replaceFirstChar { it.titlecase() },
                        style = MaterialTheme.typography.titleMedium,
                        modifier = Modifier.padding(start = 16.dp, top = 12.dp),
                    )
                }
                items(dayEntries, key = { "${it.courseName}-${it.startMinute}" }) { entry ->
                    ScheduleRow(entry)
                }
            }
        }
    }
}

@Composable
private fun ScheduleRow(entry: ScheduleEntry) {
    Card(
        modifier = Modifier
            .fillMaxWidth()
            .padding(horizontal = 16.dp),
        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainerLow),
    ) {
        Column(modifier = Modifier.padding(16.dp)) {
            Text(
                text = "${Formatters.formatMinutes(entry.startMinute)} – ${Formatters.formatMinutes(entry.endMinute)} • ${entry.courseName}",
                style = MaterialTheme.typography.titleMedium.merge(tabularTextStyle),
            )
            val sub = listOfNotNull(entry.room, entry.lecturer).joinToString(" • ")
            if (sub.isNotEmpty()) {
                Text(
                    text = sub,
                    style = MaterialTheme.typography.bodyMedium,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
        }
    }
}

@Composable
private fun KrsTab(portalVm: PortalViewModel) {
    if (portalVm.krsCourses.isEmpty()) {
        Column(modifier = Modifier.padding(16.dp)) {
            EmptyState(R.string.portal_no_data)
            InfoBanner(R.string.portal_unverified_card, modifier = Modifier.padding(top = 12.dp))
        }
        return
    }
    val totalSks = portalVm.krsCourses.sumOf { it.sks }
    LazyColumn(
        modifier = Modifier.fillMaxSize(),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        items(portalVm.krsCourses, key = { it.code + it.name }) { course ->
            Card(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 16.dp),
                colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainerLow),
            ) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(16.dp),
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    Column(modifier = Modifier.weight(1f)) {
                        Text(text = course.name, style = MaterialTheme.typography.bodyLarge)
                        Text(
                            text = listOfNotNull(course.code.takeIf { it.isNotBlank() }, course.classLabel, course.status)
                                .joinToString(" • "),
                            style = MaterialTheme.typography.bodySmall.merge(tabularTextStyle),
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                    }
                    Text(
                        text = "${course.sks} ${stringResource(R.string.gpa_sks)}",
                        style = MaterialTheme.typography.bodyLarge.merge(tabularTextStyle),
                    )
                }
            }
        }
        item {
            Text(
                text = "${stringResource(R.string.gpa_total_sks)}: $totalSks ${stringResource(R.string.gpa_sks)}",
                style = MaterialTheme.typography.titleMedium.merge(tabularTextStyle),
                modifier = Modifier.padding(16.dp),
            )
        }
    }
}

@Composable
private fun KhsTab(portalVm: PortalViewModel, locale: Locale) {
    LazyColumn(
        modifier = Modifier.fillMaxSize(),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        if (portalVm.khsCourses.isEmpty()) {
            item {
                Column(modifier = Modifier.padding(16.dp)) {
                    EmptyState(R.string.portal_no_data)
                    InfoBanner(R.string.portal_unverified_card, modifier = Modifier.padding(top = 12.dp))
                }
            }
        }
        portalVm.khsIps?.let { ips ->
            item {
                Card(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 16.dp, vertical = 8.dp),
                    colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.primaryContainer),
                ) {
                    Text(
                        text = "${stringResource(R.string.gpa_ips)}: ${Formatters.formatGpa(ips, locale)}",
                        style = MaterialTheme.typography.headlineSmall.merge(tabularTextStyle),
                        modifier = Modifier.padding(16.dp),
                    )
                }
            }
        }
        items(portalVm.khsCourses, key = { it.code + it.name }) { course ->
            Card(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 16.dp),
                colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainerLow),
            ) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(16.dp),
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    Column(modifier = Modifier.weight(1f)) {
                        Text(text = course.name, style = MaterialTheme.typography.bodyLarge)
                        Text(
                            text = course.code,
                            style = MaterialTheme.typography.bodySmall.merge(tabularTextStyle),
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                    }
                    Column(horizontalAlignment = Alignment.End) {
                        Text(
                            text = course.gradeLetter,
                            style = MaterialTheme.typography.titleMedium.merge(tabularTextStyle),
                        )
                        Text(
                            text = "${course.sks} ${stringResource(R.string.gpa_sks)}",
                            style = MaterialTheme.typography.bodySmall.merge(tabularTextStyle),
                        )
                    }
                }
            }
        }
        if (portalVm.gradeEvents.isNotEmpty()) {
            item {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 16.dp, vertical = 8.dp),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text(
                        text = stringResource(R.string.portal_grade_events),
                        style = MaterialTheme.typography.titleMedium,
                    )
                    TextButton(onClick = { portalVm.markGradeEventsRead() }) {
                        Text(stringResource(R.string.portal_mark_read))
                    }
                }
            }
            items(portalVm.gradeEvents, key = { it.id }) { event ->
                Text(
                    text = "${event.semesterLabel} — ${event.courseName} (${event.courseCode}): ${event.oldGrade ?: "—"} → ${event.newGrade}",
                    style = MaterialTheme.typography.bodyMedium.merge(tabularTextStyle),
                    modifier = Modifier.padding(horizontal = 16.dp, vertical = 4.dp),
                )
            }
        }
    }
}

@Composable
private fun TranscriptTab(portalVm: PortalViewModel) {
    if (portalVm.transcriptCourses.isEmpty()) {
        Column(modifier = Modifier.padding(16.dp)) {
            EmptyState(R.string.portal_no_data)
            InfoBanner(R.string.portal_unverified_card, modifier = Modifier.padding(top = 12.dp))
        }
        return
    }
    LazyColumn(
        modifier = Modifier.fillMaxSize(),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        items(portalVm.transcriptCourses, key = { it.code + it.name }) { course ->
            Card(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 16.dp),
                colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainerLow),
            ) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(16.dp),
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    Column(modifier = Modifier.weight(1f)) {
                        Text(text = course.name, style = MaterialTheme.typography.bodyLarge)
                        Text(
                            text = course.code,
                            style = MaterialTheme.typography.bodySmall.merge(tabularTextStyle),
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                    }
                    Text(
                        text = course.gradeLetter,
                        style = MaterialTheme.typography.titleMedium.merge(tabularTextStyle),
                    )
                }
            }
        }
    }
}
