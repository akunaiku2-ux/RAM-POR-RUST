package id.ac.unimal.one.ui.viewmodel

import android.app.Application
import android.content.Context
import android.net.Uri
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.lifecycle.viewModelScope
import id.ac.unimal.one.core.AdvisorSummary
import id.ac.unimal.one.core.Department
import id.ac.unimal.one.core.RamaRecord
import id.ac.unimal.one.core.SearchFilters
import id.ac.unimal.one.core.SearchHit
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch

/** State filter RAMA (BAB 6.4). Reducer murni: [buildFilters]. */
data class RamaFilterState(
    val query: String = "",
    val prodiCode: String? = null,
    val level: String? = null,
    val publishedOnly: Boolean = true,
    val yearFromText: String = "",
    val yearToText: String = "",
    val fullTextOnly: Boolean = false,
    val bookmarksOnly: Boolean = false,
)

object RamaFilters {
    /** Memetakan state UI ke filter engine (teruji unit). */
    fun buildFilters(state: RamaFilterState): SearchFilters = SearchFilters(
        status = if (state.publishedOnly) "published" else null,
        prodiCode = state.prodiCode,
        qualificationLevel = state.level,
        yearFrom = state.yearFromText.trim().toIntOrNull(),
        yearTo = state.yearToText.trim().toIntOrNull(),
        fullTextOnly = state.fullTextOnly,
    )
}

class RamaViewModel(app: Application) : GatewayViewModel(app) {

    var filters by mutableStateOf(RamaFilterState())
        private set
    var hits by mutableStateOf<List<SearchHit>>(emptyList())
        private set
    var total by mutableStateOf(0L)
        private set
    var hasMore by mutableStateOf(false)
        private set
    var loading by mutableStateOf(false)
        private set
    var errorCode by mutableStateOf<String?>(null)
        private set
    var departments by mutableStateOf<List<Department>>(emptyList())
        private set
    var bookmarkRecords by mutableStateOf<List<RamaRecord>>(emptyList())
        private set
    var bookmarkedIds by mutableStateOf<Set<String>>(emptySet())
        private set
    var detail by mutableStateOf<RamaRecord?>(null)
        private set
    var detailLoading by mutableStateOf(false)
        private set
    var advisorSummary by mutableStateOf<AdvisorSummary?>(null)
        private set

    private val _downloadFinishedIds = MutableStateFlow<Set<Long>>(emptySet())
    val downloadFinishedIds: StateFlow<Set<Long>> = _downloadFinishedIds.asStateFlow()

    init {
        viewModelScope.launch {
            gateway.events.collect { event ->
                if (event.code == "E_DOWNLOAD_FINISHED") {
                    val current = detail ?: return@collect
                    loadDetail(current.oaiIdentifier)
                }
            }
        }
    }

    fun updateFilters(newFilters: RamaFilterState) {
        filters = newFilters
    }

    fun loadDepartments() {
        viewModelScope.launch {
            runCatching { departments = gateway.departments() }
        }
    }

    fun applyAdvisorQuery(displayName: String) {
        filters = filters.copy(
            query = displayName,
            bookmarksOnly = false,
        )
        search(reset = true)
    }

    fun search(reset: Boolean = true) {
        viewModelScope.launch {
            loading = true
            try {
                if (filters.bookmarksOnly) {
                    val offset = if (reset) 0 else bookmarkRecords.size
                    val records = gateway.listBookmarks(100, offset)
                    bookmarkRecords = if (reset) records else bookmarkRecords + records
                    bookmarkedIds = bookmarkRecords.map { it.oaiIdentifier }.toSet()
                } else {
                    val offset = if (reset) 0 else hits.size
                    val page = gateway.searchRama(
                        query = filters.query,
                        filters = RamaFilters.buildFilters(filters),
                        limit = 50,
                        offset = offset,
                    )
                    hits = if (reset) page.items else hits + page.items
                    total = page.total
                    hasMore = page.hasMore
                }
                errorCode = null
            } catch (e: Exception) {
                errorCode = codeOf(e)
            } finally {
                loading = false
            }
        }
    }

    fun refreshBookmarkedIds() {
        viewModelScope.launch {
            runCatching {
                val records = gateway.listBookmarks(100, 0)
                bookmarkedIds = records.map { it.oaiIdentifier }.toSet()
                if (filters.bookmarksOnly) bookmarkRecords = records
            }
        }
    }

    fun loadDetail(oaiIdentifier: String) {
        viewModelScope.launch {
            detailLoading = true
            try {
                val record = gateway.recordDetail(oaiIdentifier)
                detail = record
                bookmarkedIds = if (record.isBookmarked) {
                    bookmarkedIds + record.oaiIdentifier
                } else {
                    bookmarkedIds - record.oaiIdentifier
                }
                errorCode = null
            } catch (e: Exception) {
                errorCode = codeOf(e)
            } finally {
                detailLoading = false
            }
        }
    }

    fun toggleBookmark(oaiIdentifier: String) {
        viewModelScope.launch {
            runCatching {
                val now = gateway.toggleBookmark(oaiIdentifier)
                bookmarkedIds = if (now) bookmarkedIds + oaiIdentifier else bookmarkedIds - oaiIdentifier
                detail?.let { current ->
                    if (current.oaiIdentifier == oaiIdentifier) {
                        detail = current.copy(isBookmarked = now)
                    }
                }
                if (filters.bookmarksOnly) search(reset = true)
            }.onFailure { errorCode = codeOf(it) }
        }
    }

    fun loadAdvisorByDisplay(displayName: String) {
        viewModelScope.launch {
            runCatching {
                val summaries = gateway.advisors(true)
                advisorSummary = summaries.firstOrNull { summary ->
                    summary.advisorKey == displayName ||
                        summary.displayNames.any { it == displayName }
                }
            }.onFailure { errorCode = codeOf(it) }
        }
    }

    fun syncSets() {
        viewModelScope.launch {
            runCatching { gateway.syncRamaSets() }
                .onFailure { errorCode = codeOf(it) }
        }
    }

    /**
     * Unduh lampiran sampai selesai (API kanonik awaitable core v1.2.0+).
     * Pembatalan oleh pengguna (E_CANCELLED) bukan galat global: status
     * lampiran kembali ke tombol unduh lewat event stream.
     */
    fun downloadAttachment(attachmentId: Long) {
        viewModelScope.launch {
            runCatching { gateway.downloadAttachment(attachmentId) }
                .onSuccess {
                    _downloadFinishedIds.value = _downloadFinishedIds.value + attachmentId
                    detail?.let { current -> loadDetail(current.oaiIdentifier) }
                }
                .onFailure { error ->
                    if (codeOf(error) != "E_CANCELLED") errorCode = codeOf(error)
                }
        }
    }

    fun cancelDownload(attachmentId: Long) {
        viewModelScope.launch {
            runCatching { gateway.cancelDownload(attachmentId) }
        }
    }

    /** Ekspor ke URI SAF; kepemilikan FD berpindah ke Rust (detachFd). */
    fun exportToUri(context: Context, uri: Uri, ids: List<String>, format: String, onDone: (String?) -> Unit) {
        viewModelScope.launch {
            runCatching {
                val pfd = checkNotNull(context.contentResolver.openFileDescriptor(uri, "w"))
                val fd = pfd.detachFd()
                gateway.exportRecordsToFd(ids, format, fd)
            }.onSuccess { onDone(null) }
                .onFailure { onDone(codeOf(it)) }
        }
    }

    fun copyAttachmentToUri(context: Context, uri: Uri, attachmentId: Long, onDone: (String?) -> Unit) {
        viewModelScope.launch {
            runCatching {
                val pfd = checkNotNull(context.contentResolver.openFileDescriptor(uri, "w"))
                val fd = pfd.detachFd()
                gateway.copyAttachmentToFd(attachmentId, fd)
            }.onSuccess { onDone(null) }
                .onFailure { onDone(codeOf(it)) }
        }
    }
}
