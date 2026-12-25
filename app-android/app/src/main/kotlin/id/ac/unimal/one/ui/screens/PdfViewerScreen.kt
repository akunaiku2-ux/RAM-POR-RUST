package id.ac.unimal.one.ui.screens

import android.graphics.Bitmap
import android.graphics.pdf.PdfRenderer
import android.os.ParcelFileDescriptor
import androidx.compose.foundation.Image
import androidx.compose.foundation.gestures.rememberTransformableState
import androidx.compose.foundation.gestures.transformable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.ArrowBack
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import id.ac.unimal.one.R
import id.ac.unimal.one.ui.components.WavySyncIndicator
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import java.io.File

/**
 * Pembaca PDF native (`PdfRenderer`) untuk lampiran cache engine.
 * Halaman dirender di IO; cubit untuk membatalkan zoom memakai
 * `transformable` (skala grafik saja, tanpa mengubah state dokumen).
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun PdfViewerScreen(path: String, onBack: () -> Unit) {
    var pageBitmaps by remember { mutableStateOf<List<Bitmap>>(emptyList()) }
    var error by remember { mutableStateOf(false) }
    var rendererRef by remember { mutableStateOf<PdfRenderer?>(null) }
    var pfdRef by remember { mutableStateOf<ParcelFileDescriptor?>(null) }

    val loadState = produceState(initialValue = Unit, key1 = path) {
        error = false
        pageBitmaps = emptyList()
        withContext(Dispatchers.IO) {
            runCatching {
                val file = File(path)
                val pfd = ParcelFileDescriptor.open(file, ParcelFileDescriptor.MODE_READ_ONLY)
                val renderer = PdfRenderer(pfd)
                pfdRef = pfd
                rendererRef = renderer
                val bitmaps = mutableListOf<Bitmap>()
                val targetWidth = 1080
                for (i in 0 until renderer.pageCount) {
                    val page = renderer.openPage(i)
                    val scale = targetWidth.toFloat() / page.width.coerceAtLeast(1)
                    val bitmap = Bitmap.createBitmap(
                        targetWidth,
                        (page.height * scale).toInt().coerceAtLeast(1),
                        Bitmap.Config.ARGB_8888,
                    )
                    page.render(
                        bitmap,
                        null,
                        null,
                        PdfRenderer.Page.RENDER_MODE_FOR_DISPLAY,
                    )
                    page.close()
                    bitmaps += bitmap
                }
                bitmaps
            }.onSuccess { pageBitmaps = it }
                .onFailure { error = true }
        }
    }
    @Suppress("UNUSED_EXPRESSION")
    loadState.value

    DisposableEffect(path) {
        onDispose {
            pageBitmaps.forEach { bitmap -> runCatching { bitmap.recycle() } }
            runCatching { rendererRef?.close() }
            runCatching { pfdRef?.close() }
        }
    }

    var zoom by remember { mutableFloatStateOf(1f) }
    val transformState = rememberTransformableState { zoomChange, _, _ ->
        zoom = (zoom * zoomChange).coerceIn(0.5f, 4f)
    }

    Scaffold(
        topBar = {
            TopAppBar(
                title = { Text(stringResource(R.string.pdf_title)) },
                navigationIcon = {
                    IconButton(onClick = onBack) {
                        Icon(
                            imageVector = Icons.Filled.ArrowBack,
                            contentDescription = stringResource(R.string.action_back),
                        )
                    }
                },
            )
        },
    ) { innerPadding ->
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(innerPadding),
        ) {
            when {
                error -> Text(
                    text = stringResource(R.string.error_E_PARSE),
                    style = androidx.compose.material3.MaterialTheme.typography.bodyMedium,
                    modifier = Modifier.padding(16.dp),
                )
                pageBitmaps.isEmpty() -> WavySyncIndicator(modifier = Modifier.padding(16.dp))
                else -> {
                    Text(
                        text = "${stringResource(R.string.pdf_page)}: 1/${pageBitmaps.size}",
                        style = androidx.compose.material3.MaterialTheme.typography.bodySmall,
                        modifier = Modifier.padding(horizontal = 16.dp, vertical = 8.dp),
                    )
                    Column(
                        modifier = Modifier
                            .fillMaxSize()
                            .verticalScroll(rememberScrollState())
                            .transformable(transformState),
                        verticalArrangement = Arrangement.spacedBy(12.dp),
                    ) {
                        pageBitmaps.forEachIndexed { index, bitmap ->
                            Column(modifier = Modifier.padding(horizontal = 12.dp)) {
                                Text(
                                    text = "${stringResource(R.string.pdf_page)} ${index + 1}",
                                    style = androidx.compose.material3.MaterialTheme.typography.labelSmall,
                                    modifier = Modifier.padding(bottom = 4.dp),
                                )
                                Image(
                                    bitmap = bitmap.asImageBitmap(),
                                    contentDescription = "${stringResource(R.string.pdf_page)} ${index + 1}",
                                    modifier = Modifier
                                        .fillMaxWidth()
                                        .graphicsLayer(
                                            scaleX = zoom,
                                            scaleY = zoom,
                                        ),
                                )
                            }
                        }
                    }
                }
            }
        }
    }
}
