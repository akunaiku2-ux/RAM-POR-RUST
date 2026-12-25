package id.ac.unimal.one.ui.screens

import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Refresh
import androidx.compose.material.icons.filled.Search
import androidx.compose.material.icons.filled.Star
import androidx.compose.material.icons.filled.StarBorder
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.RadioButton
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
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.ui.unit.dp
import id.ac.unimal.one.R
import id.ac.unimal.one.core.Formatters
import id.ac.unimal.one.ui.components.EmptyState
import id.ac.unimal.one.ui.components.ErrorBanner
import id.ac.unimal.one.ui.components.MiniBadge
import id.ac.unimal.one.ui.components.WavySyncIndicator
import id.ac.unimal.one.ui.theme.tabularTextStyle
import id.ac.unimal.one.ui.viewmodel.AppViewModel
import id.ac.unimal.one.ui.viewmodel.RamaViewModel
import java.util.Locale

private enum class FilterDialog { NONE, PRODI, LEVEL, YEAR }

/** Grup 4 — RAMA offline search (BAB 6.4). */
@Composable
fun RamaScreen(ramaVm: RamaViewModel, appVm: AppViewModel, onOpenDetail: (String) -> Unit) {
    val locale = Locale.getDefault()
    var dialog by remember { mutableStateOf(FilterDialog.NONE) }
    var showSyncDialog by remember { mutableStateOf(false) }

    LaunchedEffect(Unit) {
        ramaVm.loadDepartments()
        ramaVm.refreshBookmarkedIds()
        ramaVm.search(reset = true)
    }

    Column(modifier = Modifier.fillMaxSize()) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(start = 16.dp, end = 8.dp, top = 16.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(
                text = stringResource(R.string.nav_rama),
                style = MaterialTheme.typography.headlineMedium,
                modifier = Modifier.weight(1f),
            )
            IconButton(
                onClick = {
                    val next = ramaVm.filters.copy(bookmarksOnly = !ramaVm.filters.bookmarksOnly)
                    ramaVm.setFilters(next)
                    ramaVm.search(reset = true)
                },
            ) {
                Icon(
                    imageVector = if (ramaVm.filters.bookmarksOnly) Icons.Filled.Star else Icons.Filled.StarBorder,
                    contentDescription = stringResource(R.string.rama_bookmarks),
                    tint = if (ramaVm.filters.bookmarksOnly) {
                        MaterialTheme.colorScheme.primary
                    } else {
                        MaterialTheme.colorScheme.onSurfaceVariant
                    },
                )
            }
            IconButton(onClick = { showSyncDialog = true }) {
                Icon(
                    imageVector = Icons.Filled.Refresh,
                    contentDescription = stringResource(R.string.rama_sync_title),
                )
            }
        }

        OutlinedTextField(
            value = ramaVm.filters.query,
            onValueChange = { ramaVm.setFilters(ramaVm.filters.copy(query = it)) },
            placeholder = { Text(stringResource(R.string.rama_search_hint)) },
            leadingIcon = {
                Icon(imageVector = Icons.Filled.Search, contentDescription = null)
            },
            singleLine = true,
            keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search),
            keyboardActions = KeyboardActions(onSearch = { ramaVm.search(reset = true) }),
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 16.dp, vertical = 8.dp),
        )

        // Baris chip filter (horizontal scroll)
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .horizontalScroll(rememberScrollState())
                .padding(horizontal = 16.dp),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            FilterChip(
                selected = ramaVm.filters.publishedOnly,
                onClick = {
                    ramaVm.setFilters(
                        ramaVm.filters.copy(publishedOnly = !ramaVm.filters.publishedOnly),
                    )
                    ramaVm.search(reset = true)
                },
                label = { Text(stringResource(R.string.rama_published_only)) },
            )
            FilterChip(
                selected = ramaVm.filters.level != null,
                onClick = { dialog = FilterDialog.LEVEL },
                label = {
                    Text(
                        ramaVm.filters.level
                            ?: "${stringResource(R.string.rama_filter_level)}: ${stringResource(R.string.rama_all)}",
                    )
                },
            )
            FilterChip(
                selected = ramaVm.filters.prodiCode != null,
                onClick = { dialog = FilterDialog.PRODI },
                label = {
                    val code = ramaVm.filters.prodiCode
                    val label = if (code == null) {
                        "${stringResource(R.string.rama_filter_prodi)}: ${stringResource(R.string.rama_all)}"
                    } else {
                        ramaVm.departments.firstOrNull { it.code == code }
                            ?.let { "${it.displayName} (${it.code})" } ?: code
                    }
                    Text(label, maxLines = 1, overflow = TextOverflow.Ellipsis)
                },
            )
            FilterChip(
                selected = ramaVm.filters.yearFromText.isNotBlank() || ramaVm.filters.yearToText.isNotBlank(),
                onClick = { dialog = FilterDialog.YEAR },
                label = { Text(stringResource(R.string.rama_filter_year)) },
            )
            FilterChip(
                selected = ramaVm.filters.fullTextOnly,
                onClick = {
                    ramaVm.setFilters(
                        ramaVm.filters.copy(fullTextOnly = !ramaVm.filters.fullTextOnly),
                    )
                    ramaVm.search(reset = true)
                },
                label = { Text(stringResource(R.string.rama_fulltext_only)) },
            )
            FilterChip(
                selected = false,
                onClick = {
                    ramaVm.setFilters(id.ac.unimal.one.ui.viewmodel.RamaFilterState())
                    ramaVm.search(reset = true)
                },
                label = { Text(stringResource(R.string.action_clear)) },
            )
        }

        val foundText = if (ramaVm.filters.bookmarksOnly) {
            "${stringResource(R.string.rama_bookmarks)}: ${Formatters.groupInt(ramaVm.bookmarkRecords.size.toLong(), locale)}"
        } else {
            "${stringResource(R.string.rama_found)} ${Formatters.groupInt(ramaVm.total, locale)} ${stringResource(R.string.rama_works)}"
        }
        Text(
            text = foundText,
            style = MaterialTheme.typography.bodyMedium.merge(tabularTextStyle),
            color = MaterialTheme.colorScheme.onSurfaceVariant,
            modifier = Modifier.padding(horizontal = 16.dp, vertical = 8.dp),
        )

        ramaVm.errorCode?.let { code ->
            ErrorBanner(code = code, modifier = Modifier.padding(horizontal = 16.dp))
        }

        if (ramaVm.loading && ramaVm.hits.isEmpty() && ramaVm.bookmarkRecords.isEmpty()) {
            WavySyncIndicator(modifier = Modifier.padding(16.dp))
        }

        LazyColumn(
            modifier = Modifier.weight(1f),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            if (ramaVm.filters.bookmarksOnly) {
                if (ramaVm.bookmarkRecords.isEmpty()) {
                    item { EmptyState(R.string.rama_no_results, modifier = Modifier.padding(16.dp)) }
                }
                items(
                    items = ramaVm.bookmarkRecords,
                    key = { it.oaiIdentifier },
                ) { record ->
                    RamaRecordCard(
                        title = record.titleClean,
                        level = record.qualificationLevel,
                        tier = record.tier,
                        meta = listOfNotNull(
                            record.pubYear?.let { Formatters.groupInt(it.toLong(), locale) },
                            record.prodiName,
                            record.authors.firstOrNull()?.display,
                        ).joinToString(" • "),
                        bookmarked = record.isBookmarked,
                        onClick = {
                            ramaVm.loadDetail(record.oaiIdentifier)
                            onOpenDetail(record.oaiIdentifier)
                        },
                        onToggleBookmark = { ramaVm.toggleBookmark(record.oaiIdentifier) },
                    )
                }
            } else {
                if (ramaVm.hits.isEmpty() && !ramaVm.loading) {
                    item { EmptyState(R.string.rama_no_results, modifier = Modifier.padding(16.dp)) }
                }
                items(ramaVm.hits, key = { it.oaiIdentifier }) { hit ->
                    RamaRecordCard(
                        title = hit.titleClean,
                        level = null,
                        tier = null,
                        meta = listOfNotNull(
                            hit.pubYear?.let { Formatters.groupInt(it.toLong(), locale) },
                            hit.prodiName,
                        ).joinToString(" • "),
                        bookmarked = hit.oaiIdentifier in ramaVm.bookmarkedIds,
                        onClick = {
                            ramaVm.loadDetail(hit.oaiIdentifier)
                            onOpenDetail(hit.oaiIdentifier)
                        },
                        onToggleBookmark = { ramaVm.toggleBookmark(hit.oaiIdentifier) },
                    )
                }
                if (ramaVm.hasMore) {
                    item {
                        Button(
                            onClick = { ramaVm.search(reset = false) },
                            modifier = Modifier.padding(16.dp),
                        ) {
                            Text(stringResource(R.string.action_load_more))
                        }
                    }
                }
            }
        }
    }

    when (dialog) {
        FilterDialog.PRODI -> ProdiDialog(
            departments = ramaVm.departments,
            selectedCode = ramaVm.filters.prodiCode,
            onDismiss = { dialog = FilterDialog.NONE },
            onSelect = { code ->
                ramaVm.setFilters(ramaVm.filters.copy(prodiCode = code))
                dialog = FilterDialog.NONE
                ramaVm.search(reset = true)
            },
        )
        FilterDialog.LEVEL -> LevelDialog(
            selected = ramaVm.filters.level,
            onDismiss = { dialog = FilterDialog.NONE },
            onSelect = { level ->
                ramaVm.setFilters(ramaVm.filters.copy(level = level))
                dialog = FilterDialog.NONE
                ramaVm.search(reset = true)
            },
        )
        FilterDialog.YEAR -> YearDialog(
            fromText = ramaVm.filters.yearFromText,
            toText = ramaVm.filters.yearToText,
            onDismiss = { dialog = FilterDialog.NONE },
            onApply = { from, to ->
                ramaVm.setFilters(
                    ramaVm.filters.copy(yearFromText = from, yearToText = to),
                )
                dialog = FilterDialog.NONE
                ramaVm.search(reset = true)
            },
        )
        FilterDialog.NONE -> Unit
    }

    if (showSyncDialog) {
        RamaSyncDialog(
            onDismiss = { showSyncDialog = false },
            onStart = { mode -> appVm.startSync(mode) { ramaVm.setFilters(ramaVm.filters) } },
            onPause = { appVm.pauseSync() },
            onSets = { ramaVm.startSetsSync() },
        )
    }
}

@Composable
private fun RamaRecordCard(
    title: String,
    level: String?,
    tier: String?,
    meta: String,
    bookmarked: Boolean,
    onClick: () -> Unit,
    onToggleBookmark: () -> Unit,
) {
    Card(
        modifier = Modifier
            .fillMaxWidth()
            .padding(horizontal = 16.dp),
        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainerLow),
        onClick = onClick,
    ) {
        Column(modifier = Modifier.padding(16.dp)) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.Top,
            ) {
                Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    level?.let { MiniBadge(text = it) }
                    tier?.let { tierValue ->
                        val label = when (tierValue) {
                            "full_pdf" -> stringResource(R.string.rama_tier_full)
                            "partial" -> stringResource(R.string.rama_tier_partial)
                            else -> stringResource(R.string.rama_tier_meta)
                        }
                        MiniBadge(text = label)
                    }
                }
                IconButton(onClick = onToggleBookmark) {
                    Icon(
                        imageVector = if (bookmarked) Icons.Filled.Star else Icons.Filled.StarBorder,
                        contentDescription = stringResource(R.string.rama_bookmarks),
                        tint = if (bookmarked) {
                            MaterialTheme.colorScheme.primary
                        } else {
                            MaterialTheme.colorScheme.onSurfaceVariant
                        },
                    )
                }
            }
            Text(
                text = title,
                style = MaterialTheme.typography.titleSmall,
                maxLines = 3,
                overflow = TextOverflow.Ellipsis,
            )
            if (meta.isNotEmpty()) {
                Text(
                    text = meta,
                    style = MaterialTheme.typography.bodySmall.merge(tabularTextStyle),
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    maxLines = 2,
                    overflow = TextOverflow.Ellipsis,
                    modifier = Modifier.padding(top = 4.dp),
                )
            }
        }
    }
}

@Composable
private fun ProdiDialog(
    departments: List<id.ac.unimal.one.core.Department>,
    selectedCode: String?,
    onDismiss: () -> Unit,
    onSelect: (String?) -> Unit,
) {
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(stringResource(R.string.rama_filter_prodi)) },
        text = {
            LazyColumn(modifier = Modifier.fillMaxWidth()) {
                item {
                    RadioRow(
                        label = stringResource(R.string.rama_all),
                        selected = selectedCode == null,
                        onClick = { onSelect(null) },
                    )
                }
                items(departments, key = { it.code }) { dept ->
                    RadioRow(
                        label = "${dept.displayName} (${dept.code})",
                        selected = selectedCode == dept.code,
                        onClick = { onSelect(dept.code) },
                    )
                }
            }
        },
        confirmButton = { TextButton(onClick = onDismiss) { Text(stringResource(R.string.action_close)) } },
    )
}

@Composable
private fun LevelDialog(
    selected: String?,
    onDismiss: () -> Unit,
    onSelect: (String?) -> Unit,
) {
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(stringResource(R.string.rama_filter_level)) },
        text = {
            Column {
                RadioRow(
                    label = stringResource(R.string.rama_all),
                    selected = selected == null,
                    onClick = { onSelect(null) },
                )
                for (level in listOf("D3", "S1", "S2", "S3")) {
                    RadioRow(label = level, selected = selected == level, onClick = { onSelect(level) })
                }
            }
        },
        confirmButton = { TextButton(onClick = onDismiss) { Text(stringResource(R.string.action_close)) } },
    )
}

@Composable
private fun YearDialog(
    fromText: String,
    toText: String,
    onDismiss: () -> Unit,
    onApply: (String, String) -> Unit,
) {
    var from by remember { mutableStateOf(fromText) }
    var to by remember { mutableStateOf(toText) }
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(stringResource(R.string.rama_filter_year)) },
        text = {
            Column {
                OutlinedTextField(
                    value = from,
                    onValueChange = { from = it },
                    label = { Text(stringResource(R.string.rama_year_from)) },
                    singleLine = true,
                    keyboardOptions = KeyboardOptions(keyboardType = androidx.compose.ui.text.input.KeyboardType.Number),
                )
                OutlinedTextField(
                    value = to,
                    onValueChange = { to = it },
                    label = { Text(stringResource(R.string.rama_year_to)) },
                    singleLine = true,
                    keyboardOptions = KeyboardOptions(keyboardType = androidx.compose.ui.text.input.KeyboardType.Number),
                )
            }
        },
        confirmButton = {
            TextButton(onClick = { onApply(from, to) }) {
                Text(stringResource(R.string.action_apply))
            }
        },
        dismissButton = {
            TextButton(onClick = onDismiss) { Text(stringResource(R.string.action_cancel)) }
        },
    )
}

@Composable
private fun RadioRow(label: String, selected: Boolean, onClick: () -> Unit) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .padding(vertical = 4.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        RadioButton(selected = selected, onClick = onClick)
        Text(text = label, modifier = Modifier.padding(start = 8.dp))
    }
}

/** Pilihan mode sync + mulai/jeda + set list (prompt 6.4, RamaSyncSheet). */
@Composable
private fun RamaSyncDialog(
    onDismiss: () -> Unit,
    onStart: (String) -> Unit,
    onPause: () -> Unit,
    onSets: () -> Unit,
) {
    var mode by remember { mutableStateOf("incremental") }
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(stringResource(R.string.rama_sync_title)) },
        text = {
            Column {
                SyncModeRow(stringResource(R.string.sync_quick), mode == "quick_recent") { mode = "quick_recent" }
                SyncModeRow(stringResource(R.string.sync_incremental), mode == "incremental") { mode = "incremental" }
                SyncModeRow(stringResource(R.string.sync_full), mode == "full") { mode = "full" }
                Row(modifier = Modifier.padding(top = 12.dp)) {
                    TextButton(onClick = onPause) { Text(stringResource(R.string.rama_sync_pause)) }
                    TextButton(onClick = onSets) { Text(stringResource(R.string.rama_sync_sets)) }
                }
                Text(
                    text = stringResource(R.string.sync_running),
                    style = MaterialTheme.typography.bodySmall,
                    modifier = Modifier.padding(top = 8.dp),
                )
            }
        },
        confirmButton = {
            TextButton(
                onClick = {
                    onStart(mode)
                    onDismiss()
                },
            ) { Text(stringResource(R.string.rama_sync_start)) }
        },
        dismissButton = {
            TextButton(onClick = onDismiss) { Text(stringResource(R.string.action_close)) }
        },
    )
}

@Composable
private fun SyncModeRow(label: String, selected: Boolean, onSelect: () -> Unit) {
    Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.padding(vertical = 4.dp)) {
        RadioButton(selected = selected, onClick = onSelect)
        Text(text = label, modifier = Modifier.padding(start = 8.dp))
    }
}
