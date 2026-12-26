package id.ac.unimal.one.ui.viewmodel

import android.app.Application
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.lifecycle.viewModelScope
import id.ac.unimal.one.core.CacheBreakdown
import id.ac.unimal.one.core.CampusLink
import id.ac.unimal.one.core.GPA_POLICIES
import id.ac.unimal.one.core.GPA_PRESETS
import id.ac.unimal.one.core.GpaCourse
import id.ac.unimal.one.core.GpaInput
import id.ac.unimal.one.core.GpaInputError
import id.ac.unimal.one.core.GpaInputErrorException
import id.ac.unimal.one.core.GpaResult
import id.ac.unimal.one.core.GpaRowUi
import id.ac.unimal.one.core.GpaScenario
import id.ac.unimal.one.core.TargetIpsResult
import kotlinx.coroutines.launch

/** Kalkulator IPK, Direktori resmi, dan Cache (Grup 5). */
class ToolsViewModel(app: Application) : GatewayViewModel(app) {

    var rows by mutableStateOf<List<GpaRowUi>>(listOf(GpaRowUi()))
        private set
    var presetIndex by mutableStateOf(0)
        private set
    var policyIndex by mutableStateOf(0)
        private set
    var gpaResult by mutableStateOf<GpaResult?>(null)
        private set
    var gpaError by mutableStateOf<GpaInputError?>(null)
        private set

    var targetCurrentSks by mutableStateOf("80")
    var targetCurrentGpa by mutableStateOf("3.20")
    var targetRemainingSks by mutableStateOf("20")
    var targetGpa by mutableStateOf("3.50")
    var targetResult by mutableStateOf<TargetIpsResult?>(null)
        private set
    var targetError by mutableStateOf(false)
        private set

    var scenarios by mutableStateOf<List<GpaScenario>>(emptyList())
        private set
    var directory by mutableStateOf<List<CampusLink>>(emptyList())
        private set
    var cache by mutableStateOf<CacheBreakdown?>(null)
        private set
    var cacheQuotaBytes by mutableStateOf(1073741824L)
        private set
    var cacheFreedBytes by mutableStateOf<Long?>(null)
        private set
    var errorCode by mutableStateOf<String?>(null)
        private set

    /** Tautan HTTP yang menunggu konfirmasi dialog peringatan. */
    var pendingHttpLink by mutableStateOf<id.ac.unimal.one.core.CampusLink?>(null)
        private set

    fun requestOpenLink(link: id.ac.unimal.one.core.CampusLink) {
        pendingHttpLink = link
    }

    fun dismissPendingLink() {
        pendingHttpLink = null
    }

    fun load() {
        viewModelScope.launch {
            runCatching {
                directory = gateway.directory()
                scenarios = gateway.scenarios()
                cache = gateway.cacheBreakdown()
                val settings = gateway.settings()
                cacheQuotaBytes = settings.ramaPdfCacheQuotaBytes
                val presetIdx = GPA_PRESETS.indexOf(settings.gpaScalePreset)
                if (presetIdx >= 0) presetIndex = presetIdx
                errorCode = null
            }.onFailure { errorCode = codeOf(it) }
        }
    }

    fun updateRow(index: Int, row: GpaRowUi) {
        rows = rows.mapIndexed { i, current -> if (i == index) row else current }
    }

    fun addRow() {
        rows = rows + GpaRowUi()
    }

    fun removeRow(index: Int) {
        if (rows.size <= 1) {
            rows = listOf(GpaRowUi())
        } else {
            rows = rows.filterIndexed { i, _ -> i != index }
        }
    }

    fun updatePresetIndex(index: Int) { presetIndex = index }
    fun updatePolicyIndex(index: Int) { policyIndex = index }

    fun compute(onComputed: ((GpaResult) -> Unit)? = null) {
        val validated = GpaInput.rowsToCourses(rows)
        if (validated.isFailure) {
            gpaError = (validated.exceptionOrNull() as? GpaInputErrorException)?.error
            gpaResult = null
            return
        }
        val courses = validated.getOrThrow()
        viewModelScope.launch {
            runCatching {
                val value = gateway.computeGpa(
                    courses,
                    GPA_PRESETS[presetIndex.coerceIn(0, GPA_PRESETS.lastIndex)],
                    GPA_POLICIES[policyIndex.coerceIn(0, GPA_POLICIES.lastIndex)],
                )
                gpaResult = value
                gpaError = null
                onComputed?.invoke(value)
            }.onFailure { errorCode = codeOf(it) }
        }
    }

    fun computeTarget() {
        val currentSks = targetCurrentSks.trim().toLongOrNull()
        val currentGpa = targetCurrentGpa.trim().replace(',', '.').toDoubleOrNull()
        val remainingSks = targetRemainingSks.trim().toLongOrNull()
        val target = targetGpa.trim().replace(',', '.').toDoubleOrNull()
        if (currentSks == null || currentGpa == null || remainingSks == null || target == null) {
            targetError = true
            targetResult = null
            return
        }
        viewModelScope.launch {
            runCatching {
                targetResult = gateway.computeTarget(currentSks, currentGpa, remainingSks, target)
                targetError = false
            }.onFailure {
                targetError = true
                errorCode = codeOf(it)
            }
        }
    }

    fun saveScenario(label: String) {
        val validated = GpaInput.rowsToCourses(rows)
        if (validated.isFailure) {
            gpaError = (validated.exceptionOrNull() as? GpaInputErrorException)?.error
            return
        }
        val courses: List<GpaCourse> = validated.getOrThrow()
        viewModelScope.launch {
            runCatching {
                val id = "scenario-${System.currentTimeMillis()}"
                gateway.saveScenario(id, label.trim(), courses)
                scenarios = gateway.scenarios()
            }.onFailure { errorCode = codeOf(it) }
        }
    }

    fun loadScenario(scenario: GpaScenario) {
        rows = scenario.courses.map { course ->
            GpaRowUi(
                name = course.name,
                code = course.code ?: "",
                sksText = course.sks.toString(),
                grade = course.gradeLetter,
                retake = course.isRetake,
            )
        }.ifEmpty { listOf(GpaRowUi()) }
    }

    fun deleteScenario(id: String) {
        viewModelScope.launch {
            runCatching {
                gateway.deleteScenario(id)
                scenarios = gateway.scenarios()
            }.onFailure { errorCode = codeOf(it) }
        }
    }

    fun clearCache(includeBookmarked: Boolean) {
        viewModelScope.launch {
            runCatching {
                cacheFreedBytes = gateway.clearCache(includeBookmarked)
                cache = gateway.cacheBreakdown()
            }.onFailure { errorCode = codeOf(it) }
        }
    }
}
