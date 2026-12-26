package id.ac.unimal.one.ui.screens

import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.ArrowBack
import androidx.compose.material.icons.filled.MoreVert
import androidx.compose.material.icons.filled.Star
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import id.ac.unimal.one.R
import id.ac.unimal.one.core.DownloadState
import id.ac.unimal.one.core.Formatters
import id.ac.unimal.one.core.RamaAttachment
import id.ac.unimal.one.platform.DocOpener
import id.ac.unimal.one.ui.components.EmptyState
import id.ac.unimal.one.ui.components.ErrorBanner
import id.ac.unimal.one.ui.components.MiniBadge
import id.ac.unimal.one.ui.components.WavySyncIndicator
import id.ac.unimal.one.ui.theme.tabularTextStyle
import id.ac.unimal.one.ui.viewmodel.AppViewModel
import id.ac.unimal.one.ui.viewmodel.RamaViewModel
import java.io.File
import java.util.Locale

private fun categoryLabelRes(category: String): Int = when (category) {
    "cover" -> R.string.att_category_cover
    "abstract" -> R.string.att_category_abstract
    "chapter_1" -> R.string.att_category_chapter1
    "references" -> R.string.att_category_references
    "full_text" -> R.string.att_category_fulltext
    "guide" -> R.string.att_category_guide
    else -> R.string.att_category_other
}

/** Detail karya RAMA: pembimbing interaktif, lampiran PDF/DOCX, ekspor SAF (BAB 6.4). */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun RamaDetailScreen(
    detailId: String?,
    onEnsureDetail: (String) -> Unit,
    ramaVm: RamaViewModel,
    appVm: AppViewModel,
    onBack: () -> Unit,
    onOpenPdf: (String) -> Unit,
    onAdvisor: (String) -> Unit,
) {
    val context = LocalContext.current
    val locale = Locale.getDefault()
    val record = ramaVm.detail
    val syncState by appVm.syncState.collectAsState()
    var exportMenuOpen by remember { mutableStateOf(false) }
    var pendingExportFormat by remember { mutableStateOf<String?>(null) }
    var exportDone by remember { mutableStateOf(false) }

    LaunchedEffect(detailId) {
        if (detailId != null && ramaVm.detail?.oaiIdentifier != detailId) {
            onEnsureDetail(detailId)
        }
    }

    val exportLauncher = rememberLauncherForActivityResult(
        ActivityResultContracts.CreateDocument("application/octet-stream"),
    ) { uri ->
        val format = pendingExportFormat
        pendingExportFormat = null
        if (uri != null && format != null && record != null) {
            ramaVm.exportToUri(context, uri, listOf(record.oaiIdentifier), format) { error ->
                if (error == null) exportDone = true
            }
        }
    }

    Scaffold(
        topBar = {
            TopAppBar(
                title = { Text(stringResource(R.string.rama_details)) },
                navigationIcon = {
                    IconButton(onClick = onBack) {
                        Icon(
                            imageVector = Icons.Filled.ArrowBack,
                            contentDescription = stringResource(R.string.action_back),
                        )
                    }
                },
                actions = {
                    if (record != null) {
                        IconButton(onClick = { ramaVm.toggleBookmark(record.oaiIdentifier) }) {
                            Icon(
                                imageVector = if (record.isBookmarked) Icons.Filled.Star else Icons.Filled.Star,
                                contentDescription = stringResource(R.string.rama_bookmarks),
                                tint = if (record.isBookmarked) {
                                    MaterialTheme.colorScheme.primary
                                } else {
                                    MaterialTheme.colorScheme.onSurfaceVariant
                                },
                            )
                        }
                        IconButton(onClick = { exportMenuOpen = true }) {
                            Icon(
                                imageVector = Icons.Filled.MoreVert,
                                contentDescription = stringResource(R.string.export_title),
                            )
                        }
                    }
                },
            )
        },
    ) { innerPadding ->
        LazyColumn(
            modifier = Modifier
                .fillMaxSize()
                .padding(innerPadding)
                .padding(horizontal = 16.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            ramaVm.errorCode?.let { code ->
                item { ErrorBanner(code = code) }
            }
            if (exportDone) {
                item {
                    Text(
                        text = stringResource(R.string.export_done),
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.primary,
                    )
                }
            }

            if (record == null) {
                item {
                    if (ramaVm.detailLoading) {
                        WavySyncIndicator()
                    } else {
                        EmptyState(R.string.empty_generic)
                    }
                }
            } else {
                item {
                    Column {
                        Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                            record.qualificationLevel?.let { MiniBadge(text = it) }
                            val tierLabel = when (record.tier) {
                                "full_pdf" -> stringResource(R.string.rama_tier_full)
                                "partial" -> stringResource(R.string.rama_tier_partial)
                                else -> stringResource(R.string.rama_tier_meta)
                            }
                            MiniBadge(text = tierLabel)
                            MiniBadge(text = record.source)
                        }
                        if (record.titleIsOcrNoisy) {
                            Text(
                                text = stringResource(R.string.rama_ocr_warning),
                                style = MaterialTheme.typography.bodySmall,
                                color = MaterialTheme.colorScheme.tertiary,
                                modifier = Modifier.padding(top = 8.dp),
                            )
                        }
                        Text(
                            text = record.titleClean.ifBlank { record.titleRaw },
                            style = MaterialTheme.typography.headlineSmall,
                            modifier = Modifier.padding(top = 12.dp),
                        )
                        val meta = listOfNotNull(
                            record.pubYear?.let { Formatters.groupInt(it.toLong(), locale) },
                            record.qualificationName,
                            record.prodiName?.let { name ->
                                record.prodiCode?.let { code -> "$name ($code)" } ?: name
                            },
                        ).joinToString(" • ")
                        if (meta.isNotEmpty()) {
                            Text(
                                text = meta,
                                style = MaterialTheme.typography.bodyMedium.merge(tabularTextStyle),
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                                modifier = Modifier.padding(top = 8.dp),
                            )
                        }
                        if (record.authors.isNotEmpty()) {
                            Text(
                                text = "${stringResource(R.string.rama_authors)}: " +
                                    record.authors.joinToString(", ") { it.display },
                                style = MaterialTheme.typography.bodyMedium,
                                modifier = Modifier.padding(top = 8.dp),
                            )
                        }
                    }
                }

                if (record.advisors.isNotEmpty()) {
                    item {
                        Card(
                            modifier = Modifier.fillMaxWidth(),
                            colors = CardDefaults.cardColors(
                                containerColor = MaterialTheme.colorScheme.surfaceContainerLow,
                            ),
                        ) {
                            Column(modifier = Modifier.padding(16.dp)) {
                                Text(
                                    text = stringResource(R.string.rama_advisors),
                                    style = MaterialTheme.typography.titleMedium,
                                )
                                Row(
                                    modifier = Modifier.padding(top = 8.dp),
                                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                                ) {
                                    record.advisors.forEach { advisor ->
                                        Button(
                                            onClick = {
                                                ramaVm.loadAdvisorByDisplay(advisor.display)
                                            },
                                        ) {
                                            Text(advisor.display)
                                        }
                                    }
                                }
                                ramaVm.advisorSummary?.let { summary ->
                                    Text(
                                        text = "${summary.displayNames.joinToString(", ")} — " +
                                            "${stringResource(R.string.rama_advisor_works_label)}: " +
                                            Formatters.groupInt(summary.thesisCount, locale),
                                        style = MaterialTheme.typography.bodyMedium.merge(tabularTextStyle),
                                        modifier = Modifier.padding(top = 12.dp),
                                    )
                                    if (summary.coverageNote.isNotBlank()) {
                                        Text(
                                            text = summary.coverageNote,
                                            style = MaterialTheme.typography.bodySmall,
                                            modifier = Modifier.padding(top = 4.dp),
                                        )
                                    }
                                    summary.topKeywords.take(8).forEach { kw ->
                                        Text(
                                            text = "• ${kw.keyword} (${Formatters.groupInt(kw.count, locale)})",
                                            style = MaterialTheme.typography.bodySmall.merge(tabularTextStyle),
                                        )
                                    }
                                    TextButton(
                                        onClick = {
                                            val first = record.advisors.firstOrNull()
                                            if (first != null) onAdvisor(first.display)
                                        },
                                    ) {
                                        Text(stringResource(R.string.rama_advisor_works_label))
                                    }
                                }
                            }
                        }
                    }
                }

                item {
                    Card(
                        modifier = Modifier.fillMaxWidth(),
                        colors = CardDefaults.cardColors(
                            containerColor = MaterialTheme.colorScheme.surfaceContainerLow,
                        ),
                    ) {
                        Column(modifier = Modifier.padding(16.dp)) {
                            Text(
                                text = stringResource(R.string.rama_abstract),
                                style = MaterialTheme.typography.titleMedium,
                            )
                            val abstractText = record.abstractClean?.takeIf { it.isNotBlank() }
                                ?: record.abstractRaw?.takeIf { it.isNotBlank() }
                            Text(
                                text = abstractText ?: stringResource(R.string.rama_no_abstract),
                                style = MaterialTheme.typography.bodyMedium,
                                modifier = Modifier.padding(top = 8.dp),
                            )
                            if (record.subjects.isNotEmpty()) {
                                Text(
                                    text = stringResource(R.string.rama_subjects),
                                    style = MaterialTheme.typography.titleSmall,
                                    modifier = Modifier.padding(top = 16.dp),
                                )
                                Text(
                                    text = record.subjects.joinToString(" • ") { subject ->
                                        listOf(subject.code, subject.label)
                                            .filter { it.isNotBlank() }
                                            .joinToString(" — ")
                                    },
                                    style = MaterialTheme.typography.bodySmall,
                                    modifier = Modifier.padding(top = 4.dp),
                                )
                            }
                        }
                    }
                }

                item {
                    Text(
                        text = stringResource(R.string.rama_attachments),
                        style = MaterialTheme.typography.titleMedium,
                    )
                }
                items(record.attachments, key = { it.id?.toString() ?: it.fileName + it.url }) { att ->
                    AttachmentRow(
                        att = att,
                        downloadState = att.id?.let { syncState.downloads[it] },
                        onDownload = { att.id?.let { ramaVm.downloadAttachment(it) } },
                        onCancel = { att.id?.let { ramaVm.cancelDownload(it) } },
                        onOpenPdf = { path -> onOpenPdf(path) },
                        onOpenDoc = { path ->
                            DocOpener.openDocument(context, File(path))
                        },
                    )
                }

                item {
                    Column(modifier = Modifier.padding(bottom = 32.dp)) {
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            Button(onClick = { ramaVm.toggleBookmark(record.oaiIdentifier) }) {
                                Text(
                                    stringResource(
                                        if (record.isBookmarked) R.string.bookmark_remove else R.string.bookmark_add,
                                    ),
                                )
                            }
                            if (exportMenuOpen) {
                                ExportMenu(
                                    onDismiss = { exportMenuOpen = false },
                                    onFormat = { format ->
                                        exportMenuOpen = false
                                        pendingExportFormat = format
                                        val ext = when (format) {
                                            "bibtex" -> "bib"
                                            "csv" -> "csv"
                                            else -> "ris"
                                        }
                                        exportLauncher.launch("unimal-one-export.$ext")
                                    },
                                )
                            }
                        }
                        record.eprintUrl?.let { url ->
                            TextButton(
                                onClick = { DocOpener.openUrl(context, url) },
                                modifier = Modifier.padding(top = 8.dp),
                            ) {
                                Text(stringResource(R.string.rama_source_original))
                            }
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun ExportMenu(onDismiss: () -> Unit, onFormat: (String) -> Unit) {
    DropdownMenu(expanded = true, onDismissRequest = onDismiss) {
        DropdownMenuItem(
            text = { Text(stringResource(R.string.export_ris)) },
            onClick = { onFormat("ris") },
        )
        DropdownMenuItem(
            text = { Text(stringResource(R.string.export_bib)) },
            onClick = { onFormat("bibtex") },
        )
        DropdownMenuItem(
            text = { Text(stringResource(R.string.export_csv)) },
            onClick = { onFormat("csv") },
        )
    }
}

@Composable
private fun AttachmentRow(
    att: RamaAttachment,
    downloadState: DownloadState?,
    onDownload: () -> Unit,
    onCancel: () -> Unit,
    onOpenPdf: (String) -> Unit,
    onOpenDoc: (String) -> Unit,
) {
    val context = LocalContext.current
    val locale = Locale.getDefault()
    val isPublic = att.accessRights == "public"
    val ext = att.extension.lowercase()
    Card(
        modifier = Modifier.fillMaxWidth(),
        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainerLow),
    ) {
        Column(modifier = Modifier.padding(16.dp)) {
            Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                MiniBadge(text = stringResource(categoryLabelRes(att.category)))
                MiniBadge(text = ext.uppercase())
                MiniBadge(
                    text = stringResource(if (isPublic) R.string.att_public else R.string.att_restricted),
                )
            }
            Text(
                text = att.fileName,
                style = MaterialTheme.typography.bodyLarge,
                modifier = Modifier.padding(top = 8.dp),
            )
            att.localSizeBytes?.let { size ->
                Text(
                    text = Formatters.formatBytes(size, locale),
                    style = MaterialTheme.typography.bodySmall.merge(tabularTextStyle),
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
            Row(
                modifier = Modifier.padding(top = 8.dp),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                val localPath = att.localPath
                val donePath = (downloadState as? DownloadState.Done)?.localPath
                val effectivePath = localPath ?: donePath
                if (effectivePath != null) {
                    if (ext == "pdf") {
                        Button(onClick = { onOpenPdf(effectivePath) }) {
                            Text(stringResource(R.string.att_open_pdf))
                        }
                    } else {
                        Button(onClick = { onOpenDoc(effectivePath) }) {
                            Text(stringResource(R.string.att_open_doc))
                        }
                    }
                } else if (downloadState is DownloadState.Running) {
                    WavySyncIndicator()
                    Text(
                        text = stringResource(R.string.att_downloading),
                        style = MaterialTheme.typography.bodyMedium,
                    )
                    TextButton(onClick = onCancel) {
                        Text(stringResource(R.string.action_cancel))
                    }
                } else if (isPublic) {
                    Button(onClick = onDownload) {
                        Text(stringResource(R.string.att_download))
                    }
                }
                TextButton(onClick = { DocOpener.openUrl(context, att.url) }) {
                    Text(stringResource(R.string.att_open_external))
                }
            }
            if (downloadState is DownloadState.Failed) {
                ErrorBanner(code = downloadState.code, modifier = Modifier.padding(top = 8.dp))
            }
        }
    }
}
