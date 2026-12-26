package id.ac.unimal.one.ui.screens

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.rememberScrollState
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ExposedDropdownMenu
import androidx.compose.material3.ExposedDropdownMenuAnchorType
import androidx.compose.material3.ExposedDropdownMenuBox
import androidx.compose.material3.ExposedDropdownMenuDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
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
import id.ac.unimal.one.core.GPA_GRADES
import id.ac.unimal.one.core.GPA_POLICIES
import id.ac.unimal.one.core.GPA_PRESETS
import id.ac.unimal.one.core.GpaInputError
import id.ac.unimal.one.core.GpaRowUi
import id.ac.unimal.one.platform.DocOpener
import id.ac.unimal.one.ui.components.ErrorBanner
import id.ac.unimal.one.ui.components.SectionCard
import id.ac.unimal.one.ui.theme.tabularTextStyle
import id.ac.unimal.one.ui.viewmodel.AppViewModel
import id.ac.unimal.one.ui.viewmodel.ToolsViewModel
import java.util.Locale

/** Grup 5 — Akademik: kalkulator IPK sementara + skenario, Target IPS, Direktori, Cache (BAB 6.5). */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun AcademicToolsScreen(toolsVm: ToolsViewModel, appVm: AppViewModel) {
    val context = LocalContext.current
    val locale = Locale.getDefault()
    var scenarioLabel by remember { mutableStateOf("") }
    var showSaveDialog by remember { mutableStateOf(false) }
    var showClearCacheDialog by remember { mutableStateOf(false) }
    var clearIncludeBookmarked by remember { mutableStateOf(false) }

    androidx.compose.runtime.LaunchedEffect(Unit) { toolsVm.load() }

    LazyColumn(
        modifier = Modifier
            .fillMaxSize()
            .padding(horizontal = 16.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        item {
            Text(
                text = stringResource(R.string.nav_tools),
                style = MaterialTheme.typography.headlineMedium,
                modifier = Modifier.padding(top = 16.dp),
            )
        }
        toolsVm.errorCode?.let { code ->
            item { ErrorBanner(code = code) }
        }

        // Kalkulator IPK
        item {
            SectionCard(title = stringResource(R.string.gpa_title)) {
                Column(modifier = Modifier.padding(16.dp)) {
                    Text(
                        text = stringResource(R.string.gpa_simulation_note),
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                    Row(
                        modifier = Modifier.padding(top = 12.dp),
                        horizontalArrangement = Arrangement.spacedBy(12.dp),
                    ) {
                        ChoiceDropdown(
                            label = stringResource(R.string.gpa_preset_label),
                            options = GPA_PRESETS,
                            selectedIndex = toolsVm.presetIndex,
                            onSelect = { toolsVm.updatePresetIndex(it) },
                            modifier = Modifier.weight(1f),
                        )
                        ChoiceDropdown(
                            label = stringResource(R.string.gpa_policy_label),
                            options = GPA_POLICIES,
                            selectedIndex = toolsVm.policyIndex,
                            onSelect = { toolsVm.updatePolicyIndex(it) },
                            modifier = Modifier.weight(1f),
                        )
                    }
                }
            }
        }

        itemsIndexed(toolsVm.rows, key = { index, _ -> "gpa-row-$index" }) { index, row ->
            GpaRowEditor(
                row = row,
                index = index,
                onChange = { toolsVm.updateRow(index, it) },
                onRemove = { toolsVm.removeRow(index) },
            )
        }

        item {
            Column(modifier = Modifier.padding(bottom = 8.dp)) {
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    Button(onClick = { toolsVm.addRow() }) {
                        Text(stringResource(R.string.gpa_add_course))
                    }
                    Button(
                        onClick = {
                            toolsVm.compute { result ->
                                appVm.rememberGpaResult(
                                    result.ipk,
                                    result.totalSks,
                                )
                            }
                        },
                    ) {
                        Text(stringResource(R.string.gpa_compute))
                    }
                }
                toolsVm.gpaError?.let { error ->
                    val text = when (error) {
                        is GpaInputError.SksOutOfRange ->
                            "${stringResource(R.string.gpa_sks_error)} (${error.value})"
                        is GpaInputError.GradeRequired ->
                            "${stringResource(R.string.gpa_grade_required)} (${error.rowIndex + 1})"
                        is GpaInputError.NameRequired ->
                            "${stringResource(R.string.gpa_name_required)} (${error.rowIndex + 1})"
                        is GpaInputError.NoCourses -> stringResource(R.string.gpa_no_courses)
                        is GpaInputError.CoursesTooMany -> stringResource(R.string.gpa_too_many)
                    }
                    Text(
                        text = text,
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.error,
                        modifier = Modifier.padding(top = 8.dp),
                    )
                }
                toolsVm.gpaResult?.let { result ->
                    Card(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(top = 12.dp),
                        colors = CardDefaults.cardColors(
                            containerColor = MaterialTheme.colorScheme.primaryContainer,
                        ),
                    ) {
                        Column(modifier = Modifier.padding(16.dp)) {
                            Text(
                                text = "${stringResource(R.string.gpa_ipk)}: ${Formatters.formatGpa(result.ipk, locale)}",
                                style = MaterialTheme.typography.headlineSmall.merge(tabularTextStyle),
                            )
                            Text(
                                text = "${stringResource(R.string.gpa_weighted_points)}: ${result.weightedPoints.toInt()} • " +
                                    "${stringResource(R.string.gpa_passed_sks)}: ${Formatters.groupInt(result.totalSksLulus, locale)} • " +
                                    "${stringResource(R.string.gpa_total_sks)}: ${Formatters.groupInt(result.totalSks, locale)}",
                                style = MaterialTheme.typography.bodyMedium.merge(tabularTextStyle),
                            )
                            Text(
                                text = stringResource(R.string.gpa_simulation_note),
                                style = MaterialTheme.typography.bodySmall,
                            )
                            Button(
                                onClick = { showSaveDialog = true },
                                modifier = Modifier.padding(top = 8.dp),
                            ) {
                                Text(stringResource(R.string.gpa_save_scenario))
                            }
                        }
                    }
                }
            }
        }

        if (toolsVm.scenarios.isNotEmpty()) {
            item {
                Text(
                    text = stringResource(R.string.gpa_scenarios_title),
                    style = MaterialTheme.typography.titleMedium,
                )
            }
            items(toolsVm.scenarios, key = { it.id }) { scenario ->
                Card(
                    modifier = Modifier.fillMaxWidth(),
                    colors = CardDefaults.cardColors(
                        containerColor = MaterialTheme.colorScheme.surfaceContainerLow,
                    ),
                ) {
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(12.dp),
                        horizontalArrangement = Arrangement.SpaceBetween,
                    ) {
                        Column(modifier = Modifier.weight(1f)) {
                            Text(text = scenario.label, style = MaterialTheme.typography.bodyLarge)
                            Text(
                                text = Formatters.formatEpochMs(scenario.updatedAtMs, locale),
                                style = MaterialTheme.typography.bodySmall.merge(tabularTextStyle),
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                            )
                        }
                        TextButton(onClick = { toolsVm.loadScenario(scenario) }) {
                            Text(stringResource(R.string.gpa_load_scenario))
                        }
                        TextButton(onClick = { toolsVm.deleteScenario(scenario.id) }) {
                            Text(stringResource(R.string.action_delete))
                        }
                    }
                }
            }
        }

        // Target IPS
        item {
            SectionCard(title = stringResource(R.string.target_title)) {
                Column(modifier = Modifier.padding(16.dp)) {
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        TargetField(
                            label = stringResource(R.string.target_current_sks),
                            value = toolsVm.targetCurrentSks,
                            onValueChange = { toolsVm.targetCurrentSks = it },
                            modifier = Modifier.weight(1f),
                        )
                        TargetField(
                            label = stringResource(R.string.target_current_gpa),
                            value = toolsVm.targetCurrentGpa,
                            onValueChange = { toolsVm.targetCurrentGpa = it },
                            modifier = Modifier.weight(1f),
                        )
                    }
                    Row(
                        modifier = Modifier.padding(top = 8.dp),
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        TargetField(
                            label = stringResource(R.string.target_remaining_sks),
                            value = toolsVm.targetRemainingSks,
                            onValueChange = { toolsVm.targetRemainingSks = it },
                            modifier = Modifier.weight(1f),
                        )
                        TargetField(
                            label = stringResource(R.string.target_gpa),
                            value = toolsVm.targetGpa,
                            onValueChange = { toolsVm.targetGpa = it },
                            modifier = Modifier.weight(1f),
                        )
                    }
                    if (toolsVm.targetError) {
                        Text(
                            text = stringResource(R.string.target_error),
                            style = MaterialTheme.typography.bodyMedium,
                            color = MaterialTheme.colorScheme.error,
                            modifier = Modifier.padding(top = 8.dp),
                        )
                    }
                    toolsVm.targetResult?.let { result ->
                        Text(
                            text = if (result.targetReachable) {
                                "${stringResource(R.string.target_needed_prefix)} ${Formatters.formatGpa(result.requiredIpsMin ?: 0.0, locale)}"
                            } else {
                                stringResource(R.string.target_impossible)
                            },
                            style = MaterialTheme.typography.bodyLarge.merge(tabularTextStyle),
                            modifier = Modifier.padding(top = 12.dp),
                        )
                    }
                    Button(
                        onClick = { toolsVm.computeTarget() },
                        modifier = Modifier.padding(top = 12.dp),
                    ) {
                        Text(stringResource(R.string.target_compute))
                    }
                }
            }
        }

        // Direktori
        item {
            Text(
                text = stringResource(R.string.directory_title),
                style = MaterialTheme.typography.titleLarge,
                modifier = Modifier.padding(top = 8.dp),
            )
        }
        if (toolsVm.directory.isEmpty()) {
            item { Text(stringResource(R.string.directory_empty)) }
        }
        items(toolsVm.directory, key = { it.url }) { link ->
            Card(
                modifier = Modifier.fillMaxWidth(),
                colors = CardDefaults.cardColors(
                    containerColor = MaterialTheme.colorScheme.surfaceContainerLow,
                ),
            ) {
                Column(modifier = Modifier.padding(16.dp)) {
                    Text(text = link.label, style = MaterialTheme.typography.titleSmall)
                    Text(
                        text = link.url,
                        style = MaterialTheme.typography.bodySmall.merge(tabularTextStyle),
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                    val isHttp = link.url.startsWith("http://", ignoreCase = true)
                    Button(
                        onClick = {
                            if (isHttp) {
                                toolsVm.requestOpenLink(link)
                            } else {
                                DocOpener.openUrl(context, link.url)
                            }
                        },
                        modifier = Modifier.padding(top = 8.dp),
                    ) {
                        Text(stringResource(R.string.directory_open))
                    }
                    if (isHttp) {
                        Text(
                            text = stringResource(R.string.http_warning_title),
                            style = MaterialTheme.typography.bodySmall,
                            color = MaterialTheme.colorScheme.error,
                            modifier = Modifier.padding(top = 4.dp),
                        )
                    }
                }
            }
        }

        // Cache
        item {
            SectionCard(title = stringResource(R.string.cache_title)) {
                Column(modifier = Modifier.padding(16.dp)) {
                    val cache = toolsVm.cache
                    if (cache != null) {
                        Text(
                            text = "${stringResource(R.string.cache_total)}: ${Formatters.formatBytes(cache.totalBytes, locale)}",
                            style = MaterialTheme.typography.bodyMedium.merge(tabularTextStyle),
                        )
                        Text(
                            text = "• ${Formatters.groupInt(cache.fileCount, locale)} ${stringResource(R.string.cache_files)}",
                            style = MaterialTheme.typography.bodySmall.merge(tabularTextStyle),
                        )
                    } else {
                        Text(stringResource(R.string.cache_total))
                    }
                    toolsVm.cacheFreedBytes?.let { freed ->
                        Text(
                            text = "${stringResource(R.string.cache_freed)}: ${Formatters.formatBytes(freed, locale)}",
                            style = MaterialTheme.typography.bodyMedium.merge(tabularTextStyle),
                            modifier = Modifier.padding(top = 8.dp),
                        )
                    }
                    Button(
                        onClick = { showClearCacheDialog = true },
                        modifier = Modifier.padding(top = 12.dp),
                    ) {
                        Text(stringResource(R.string.cache_clear))
                    }
                }
            }
        }
    }

    toolsVm.pendingHttpLink?.let { link ->
        id.ac.unimal.one.ui.components.HttpWarningDialog(
            onAcknowledge = {
                toolsVm.dismissPendingLink()
                DocOpener.openUrl(context, link.url)
            },
            onCancel = { toolsVm.dismissPendingLink() },
        )
    }

    if (showSaveDialog) {
        AlertDialog(
            onDismissRequest = { showSaveDialog = false },
            title = { Text(stringResource(R.string.gpa_save_scenario)) },
            text = {
                OutlinedTextField(
                    value = scenarioLabel,
                    onValueChange = { scenarioLabel = it },
                    label = { Text(stringResource(R.string.gpa_scenario_label)) },
                    singleLine = true,
                )
            },
            confirmButton = {
                TextButton(
                    onClick = {
                        toolsVm.saveScenario(scenarioLabel)
                        scenarioLabel = ""
                        showSaveDialog = false
                    },
                ) {
                    Text(stringResource(R.string.action_save))
                }
            },
            dismissButton = {
                TextButton(onClick = { showSaveDialog = false }) {
                    Text(stringResource(R.string.action_cancel))
                }
            },
        )
    }

    if (showClearCacheDialog) {
        AlertDialog(
            onDismissRequest = { showClearCacheDialog = false },
            title = { Text(stringResource(R.string.cache_clear)) },
            text = {
                Column {
                    Text(stringResource(R.string.cache_clear_confirm))
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(top = 12.dp),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Text(stringResource(R.string.cache_include_bookmarked))
                        Switch(
                            checked = clearIncludeBookmarked,
                            onCheckedChange = { clearIncludeBookmarked = it },
                        )
                    }
                }
            },
            confirmButton = {
                TextButton(
                    onClick = {
                        toolsVm.clearCache(clearIncludeBookmarked)
                        showClearCacheDialog = false
                    },
                ) {
                    Text(stringResource(R.string.action_clear))
                }
            },
            dismissButton = {
                TextButton(onClick = { showClearCacheDialog = false }) {
                    Text(stringResource(R.string.action_cancel))
                }
            },
        )
    }
}

@Composable
private fun TargetField(
    label: String,
    value: String,
    onValueChange: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    OutlinedTextField(
        value = value,
        onValueChange = onValueChange,
        label = { Text(label) },
        singleLine = true,
        modifier = modifier,
    )
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun ChoiceDropdown(
    label: String,
    options: List<String>,
    selectedIndex: Int,
    onSelect: (Int) -> Unit,
    modifier: Modifier = Modifier,
) {
    var expanded by remember { mutableStateOf(false) }
    ExposedDropdownMenuBox(
        expanded = expanded,
        onExpandedChange = { expanded = it },
        modifier = modifier,
    ) {
        OutlinedTextField(
            value = options.getOrNull(selectedIndex) ?: options.firstOrNull().orEmpty(),
            onValueChange = {},
            readOnly = true,
            label = { Text(label) },
            trailingIcon = { ExposedDropdownMenuDefaults.TrailingIcon(expanded = expanded) },
            modifier = Modifier
                .menuAnchor(ExposedDropdownMenuAnchorType.PrimaryNotEditable)
                .fillMaxWidth(),
        )
        ExposedDropdownMenu(expanded = expanded, onDismissRequest = { expanded = false }) {
            options.forEachIndexed { index, labelText ->
                DropdownMenuItem(
                    text = { Text(labelText) },
                    onClick = {
                        onSelect(index)
                        expanded = false
                    },
                )
            }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun GpaRowEditor(
    row: GpaRowUi,
    index: Int,
    onChange: (GpaRowUi) -> Unit,
    onRemove: () -> Unit,
) {
    var gradeExpanded by remember { mutableStateOf(false) }
    Card(
        modifier = Modifier.fillMaxWidth(),
        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainerLow),
    ) {
        Column(modifier = Modifier.padding(12.dp)) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                OutlinedTextField(
                    value = row.name,
                    onValueChange = { onChange(row.copy(name = it)) },
                    label = { Text(stringResource(R.string.gpa_name)) },
                    singleLine = true,
                    modifier = Modifier.weight(1.4f),
                )
                OutlinedTextField(
                    value = row.code,
                    onValueChange = { onChange(row.copy(code = it)) },
                    label = { Text(stringResource(R.string.gpa_code)) },
                    singleLine = true,
                    modifier = Modifier.weight(1f),
                )
                OutlinedTextField(
                    value = row.sksText,
                    onValueChange = { onChange(row.copy(sksText = it)) },
                    label = { Text(stringResource(R.string.gpa_sks)) },
                    singleLine = true,
                    modifier = Modifier.weight(0.8f),
                )
            }
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(top = 8.dp)
                    .horizontalScroll(rememberScrollState()),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                ExposedDropdownMenuBox(
                    expanded = gradeExpanded,
                    onExpandedChange = { gradeExpanded = it },
                ) {
                    OutlinedTextField(
                        value = row.grade.ifBlank { stringResource(R.string.gpa_grade) },
                        onValueChange = {},
                        readOnly = true,
                        label = { Text(stringResource(R.string.gpa_grade)) },
                        trailingIcon = { ExposedDropdownMenuDefaults.TrailingIcon(expanded = gradeExpanded) },
                        modifier = Modifier
                            .menuAnchor(ExposedDropdownMenuAnchorType.PrimaryNotEditable)
                            .fillMaxWidth(0.45f),
                    )
                    ExposedDropdownMenu(expanded = gradeExpanded, onDismissRequest = { gradeExpanded = false }) {
                        GPA_GRADES.forEach { grade ->
                            DropdownMenuItem(
                                text = { Text(grade) },
                                onClick = {
                                    onChange(row.copy(grade = grade))
                                    gradeExpanded = false
                                },
                            )
                        }
                    }
                }
                TextButton(onClick = onRemove) {
                    Text(stringResource(R.string.action_delete))
                }
            }
        }
    }
}
