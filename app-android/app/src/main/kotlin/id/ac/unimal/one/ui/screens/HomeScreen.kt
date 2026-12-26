package id.ac.unimal.one.ui.screens

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Refresh
import androidx.compose.material3.Button
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import id.ac.unimal.one.R
import id.ac.unimal.one.core.Formatters
import id.ac.unimal.one.platform.DocOpener
import id.ac.unimal.one.ui.components.ErrorBanner
import id.ac.unimal.one.ui.components.SectionCard
import id.ac.unimal.one.ui.components.WavySyncIndicator
import id.ac.unimal.one.ui.theme.tabularTextStyle
import id.ac.unimal.one.ui.viewmodel.AppViewModel
import id.ac.unimal.one.ui.viewmodel.HomeViewModel
import id.ac.unimal.one.ui.viewmodel.SelectorKind
import id.ac.unimal.one.ui.viewmodel.SelectorStatus
import java.util.Locale

/** Grup 2 — Beranda Akademik (BAB 6.2): kelas berikutnya, IPK, arsip RAMA, status Portal, pintasan. */
@Composable
fun HomeScreen(
    homeVm: HomeViewModel,
    appVm: AppViewModel,
    onOpenPortal: () -> Unit,
    onOpenRama: () -> Unit,
    onOpenTools: () -> Unit,
) {
    val context = LocalContext.current
    val locale = Locale.getDefault()
    val syncState by appVm.syncState.collectAsState()

    var loadedOnce by androidx.compose.runtime.remember {
        androidx.compose.runtime.mutableStateOf(false)
    }
    LaunchedEffect(Unit) {
        if (!loadedOnce) {
            loadedOnce = true
            homeVm.load()
        }
    }

    LazyColumn(
        modifier = Modifier
            .fillMaxSize()
            .padding(horizontal = 16.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        item {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(top = 16.dp),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(
                    text = stringResource(R.string.app_name),
                    style = MaterialTheme.typography.headlineMedium,
                )
                Row {
                    if (syncState.running) {
                        WavySyncIndicator(modifier = Modifier.padding(end = 8.dp))
                    }
                    IconButton(onClick = { homeVm.load() }) {
                        Icon(
                            imageVector = Icons.Filled.Refresh,
                            contentDescription = stringResource(R.string.action_refresh),
                        )
                    }
                }
            }
            Text(
                text = stringResource(R.string.app_tagline),
                style = MaterialTheme.typography.bodyMedium,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }

        homeVm.errorCode?.let { code ->
            item { ErrorBanner(code = code) }
        }

        // Kelas berikutnya (WIB)
        item {
            SectionCard(title = stringResource(R.string.home_next_class)) {
                val next = homeVm.nextClass
                val entry = next?.ongoing ?: next?.next
                if (entry == null) {
                    Text(
                        text = stringResource(R.string.home_no_class),
                        style = MaterialTheme.typography.bodyMedium,
                        modifier = Modifier.padding(16.dp),
                    )
                    TextButton(onClick = onOpenPortal, modifier = Modifier.padding(horizontal = 8.dp)) {
                        Text(stringResource(R.string.home_open_schedule))
                    }
                } else {
                    Column(modifier = Modifier.padding(16.dp)) {
                        Text(
                            text = "${entry.day} • ${Formatters.formatMinutes(entry.startMinute)} – ${Formatters.formatMinutes(entry.endMinute)}",
                            style = MaterialTheme.typography.titleMedium.merge(tabularTextStyle),
                        )
                        Text(text = entry.courseName, style = MaterialTheme.typography.bodyLarge)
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
                if (homeVm.conflictCount > 0) {
                    Text(
                        text = "${stringResource(R.string.home_conflicts)}: ${Formatters.groupInt(homeVm.conflictCount.toLong(), locale)}",
                        style = MaterialTheme.typography.bodyMedium.merge(tabularTextStyle),
                        color = MaterialTheme.colorScheme.error,
                        modifier = Modifier.padding(horizontal = 16.dp, vertical = 8.dp),
                    )
                }
            }
        }

        // IPK sementara + Arsip RAMA (dua kartu berdampingan)
        item {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                SectionCard(modifier = Modifier.weight(1f), title = stringResource(R.string.home_tentative_gpa)) {
                    Column(modifier = Modifier.padding(16.dp)) {
                        val ipk = appVm.lastGpaIpk
                        if (ipk != null) {
                            Text(
                                text = Formatters.formatGpa(ipk, locale),
                                style = MaterialTheme.typography.headlineMedium.merge(tabularTextStyle),
                            )
                            appVm.lastGpaTotalSks?.let { sks ->
                                Text(
                                    text = "${Formatters.groupInt(sks, locale)} ${stringResource(R.string.gpa_sks)}",
                                    style = MaterialTheme.typography.bodyMedium.merge(tabularTextStyle),
                                )
                            }
                        } else {
                            Text("—", style = MaterialTheme.typography.headlineMedium)
                        }
                        Text(
                            text = stringResource(R.string.home_simulation_note),
                            style = MaterialTheme.typography.bodySmall,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                    }
                }
                SectionCard(modifier = Modifier.weight(1f), title = stringResource(R.string.home_rama_archive)) {
                    Column(modifier = Modifier.padding(16.dp)) {
                        val indexed = homeVm.syncStatus?.recordsTotalIndexed ?: 0L
                        Text(
                            text = "${Formatters.groupInt(indexed, locale)} ${stringResource(R.string.rama_works)}",
                            style = MaterialTheme.typography.titleMedium.merge(tabularTextStyle),
                        )
                        Text(
                            text = "${stringResource(R.string.rama_bookmarks)}: ${Formatters.groupInt(homeVm.bookmarkCount.toLong(), locale)}",
                            style = MaterialTheme.typography.bodyMedium.merge(tabularTextStyle),
                        )
                        homeVm.syncStatus?.lastSyncAtMs?.let { ms ->
                            Text(
                                text = "${stringResource(R.string.rama_last_sync)}: ${Formatters.formatEpochMs(ms, locale)}",
                                style = MaterialTheme.typography.bodySmall.merge(tabularTextStyle),
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                            )
                        }
                    }
                }
            }
        }

        // Statistik katalog RAMA nyata dari engine (get_rama_statistics)
        homeVm.ramaStatistics?.let { stats ->
            item {
                SectionCard(title = stringResource(R.string.home_rama_stats)) {
                    Column(modifier = Modifier.padding(16.dp)) {
                        Text(
                            text = "${stringResource(R.string.home_stats_records)}: ${Formatters.groupInt(stats.recordsLive, locale)}",
                            style = MaterialTheme.typography.bodyMedium.merge(tabularTextStyle),
                        )
                        Text(
                            text = "${stringResource(R.string.home_stats_downloaded)}: ${Formatters.groupInt(stats.attachmentsDownloaded, locale)} / ${Formatters.groupInt(stats.attachmentsTotal, locale)}",
                            style = MaterialTheme.typography.bodyMedium.merge(tabularTextStyle),
                            modifier = Modifier.padding(top = 4.dp),
                        )
                        Text(
                            text = "${stringResource(R.string.home_stats_database)}: ${Formatters.formatBytes(stats.databaseBytes, locale)}",
                            style = MaterialTheme.typography.bodyMedium.merge(tabularTextStyle),
                            modifier = Modifier.padding(top = 4.dp),
                        )
                    }
                }
            }
        }

        // Status Portal
        item {
            SectionCard(title = stringResource(R.string.home_portal_status)) {
                Column(modifier = Modifier.padding(16.dp)) {
                    val selectorText = when (SelectorStatus.fromRaw(homeVm.selectorRaw)) {
                        SelectorKind.VERIFIED -> stringResource(R.string.portal_selector_verified)
                        SelectorKind.IMPORTED -> stringResource(R.string.portal_selector_imported)
                        SelectorKind.UNVERIFIED -> stringResource(R.string.portal_modeweb_status)
                    }
                    Text(text = selectorText, style = MaterialTheme.typography.bodyMedium)
                    if (homeVm.unreadGradeCount > 0) {
                        Text(
                            text = "${stringResource(R.string.home_grade_changes)} (${Formatters.groupInt(homeVm.unreadGradeCount.toLong(), locale)})",
                            style = MaterialTheme.typography.bodyMedium.merge(tabularTextStyle),
                            color = MaterialTheme.colorScheme.primary,
                        )
                    }
                    Button(onClick = onOpenPortal, modifier = Modifier.padding(top = 8.dp)) {
                        Text(stringResource(R.string.nav_portal))
                    }
                }
            }
        }

        // Aksi cepat
        item {
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                Button(onClick = { appVm.startSync("incremental") { homeVm.load() } }) {
                    Text(stringResource(R.string.home_sync_now))
                }
                Button(onClick = onOpenRama) {
                    Text(stringResource(R.string.nav_rama))
                }
                Button(onClick = onOpenTools) {
                    Text(stringResource(R.string.home_tentative_gpa))
                }
            }
            Text(
                text = stringResource(R.string.home_quick_links),
                style = MaterialTheme.typography.titleMedium,
                modifier = Modifier.padding(top = 16.dp, bottom = 8.dp),
            )
            // Pintasan direktori dimuat di tab Akademik; di sini tombol buka Portal Web cepat.
            TextButton(onClick = onOpenPortal) {
                Text(stringResource(R.string.portal_web_open))
            }
            TextButton(
                onClick = {
                    DocOpener.openUrl(context, "https://rama.unimal.ac.id")
                },
            ) {
                Text(stringResource(R.string.rama_source_original))
            }
        }

        item {
            Text(
                text = stringResource(R.string.app_unofficial_long),
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                modifier = Modifier.padding(bottom = 24.dp),
            )
        }
    }
}
