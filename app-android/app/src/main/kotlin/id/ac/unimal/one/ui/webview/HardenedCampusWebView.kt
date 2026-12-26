package id.ac.unimal.one.ui.webview

import android.app.Activity
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.print.PrintAttributes
import android.print.PrintManager
import android.webkit.ValueCallback
import android.webkit.WebChromeClient
import android.webkit.WebResourceRequest
import android.webkit.WebSettings
import android.webkit.WebView
import android.webkit.WebViewClient
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.viewinterop.AndroidView

/**
 * Allowlist host kampus (fungsi murni tanpa android.net.Uri agar dapat
 * diuji di JVM). Hanya `*.unimal.ac.id` (termasuk apex) via http/https.
 * Tautan keluar diarahkan ke browser eksternal — tidak pernah WebView.
 */
object CampusAllowlist {

    fun hostOf(url: String?): String? {
        if (url.isNullOrBlank()) return null
        val trimmed = url.trim()
        val schemeEnd = trimmed.indexOf("://")
        if (schemeEnd < 0) return null
        val scheme = trimmed.substring(0, schemeEnd).lowercase()
        if (scheme != "http" && scheme != "https") return null
        val afterScheme = trimmed.substring(schemeEnd + 3)
        val authorityEnd = afterScheme.indexOfAny(charArrayOf('/', '?', '#'))
        val authority = if (authorityEnd < 0) afterScheme else afterScheme.substring(0, authorityEnd)
        val hostPort = authority.substringAfterLast('@')
        val host = hostPort.substringBefore(':').trim().lowercase()
        return host.ifEmpty { null }
    }

    fun isAllowedCampusUrl(url: String?): Boolean {
        val host = hostOf(url) ?: return false
        return host == "unimal.ac.id" || host.endsWith(".unimal.ac.id")
    }

    fun isPortalUrl(url: String?): Boolean = hostOf(url) == "portal.unimal.ac.id"
}

/** Mencetak WebView saat ini ke PDF/print (tombol Cetak/Simpan PDF Mode Web). */
fun printWebView(context: Context, webView: WebView) {
    val printManager = context.getSystemService(Context.PRINT_SERVICE) as? PrintManager ?: return
    val adapter = webView.createPrintDocumentAdapter(webView.title ?: "Portal")
    val jobName = "${webView.title ?: "Portal"} Document"
    printManager.print(
        jobName,
        adapter,
        PrintAttributes.Builder().setMediaSize(PrintAttributes.MediaSize.ISO_A4).build(),
    )
}

/**
 * WebView Portal/RAMA yang diperkeras (ADR-0101, UI-HC-11):
 * - `allowFileAccess=false`, `allowContentAccess=false` (kecuali file chooser),
 * - tanpa `addJavascriptInterface`,
 * - mixed content tidak pernah diizinkan,
 * - navigasi luar `*.unimal.ac.id` -> browser eksternal,
 * - JavaScript hanya berguna di host allowlist (portal legacy membutuhkannya),
 * - CSS mobile diinjeksi pada host Portal allowlist setelah halaman selesai,
 * - file chooser unggah RAMA via `onShowFileChooser` + launcher aktivitas.
 */
@Composable
fun HardenedCampusWebView(
    url: String,
    modifier: Modifier = Modifier,
    onWebViewReady: ((WebView) -> Unit)? = null,
    onNavigateExternal: ((String) -> Unit)? = null,
) {
    val context = LocalContext.current
    var fileCallback by remember { mutableStateOf<ValueCallback<Array<Uri>>?>(null) }

    val fileChooserLauncher = rememberLauncherForActivityResult(
        ActivityResultContracts.StartActivityForResult(),
    ) { result ->
        val callback = fileCallback ?: return@rememberLauncherForActivityResult
        fileCallback = null
        val uris: Array<Uri>? = if (result.resultCode == Activity.RESULT_OK) {
            val data = result.data
            val clip = data?.clipData
            when {
                clip != null && clip.itemCount > 0 ->
                    Array(clip.itemCount) { clip.getItemAt(it).uri }
                data?.data != null -> arrayOf(data.data!!)
                else -> null
            }
        } else {
            null
        }
        callback.onReceiveValue(uris)
    }

    val webView = remember {
        WebView(context).apply {
            settings.apply {
                javaScriptEnabled = true
                domStorageEnabled = true
                allowFileAccess = false
                allowContentAccess = false
                allowFileAccessFromFileURLs = false
                allowUniversalAccessFromFileURLs = false
                mixedContentMode = WebSettings.MIXED_CONTENT_NEVER_ALLOW
                safeBrowsingEnabled = true
                builtInZoomControls = true
                displayZoomControls = false
                useWideViewPort = true
                loadWithOverviewMode = true
                setSupportZoom(true)
            }
            webViewClient = object : WebViewClient() {
                override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest): Boolean {
                    val target = request.url?.toString() ?: return true
                    return if (CampusAllowlist.isAllowedCampusUrl(target)) {
                        false
                    } else if (onNavigateExternal != null) {
                        onNavigateExternal.invoke(target)
                        true
                    } else {
                        runCatching {
                            context.startActivity(
                                Intent(Intent.ACTION_VIEW, Uri.parse(target)).apply {
                                    addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
                                },
                            )
                        }
                        true
                    }
                }

                override fun onPageFinished(view: WebView, finishedUrl: String?) {
                    super.onPageFinished(view, finishedUrl)
                    if (!CampusAllowlist.isPortalUrl(finishedUrl)) return
                    // CSS mobile-friendly generik untuk Portal legacy (bukan selektor data).
                    val css = """
                        (function(){
                          var m=document.querySelector('meta[name=viewport]');
                          if(!m){ m=document.createElement('meta'); m.name='viewport';
                            m.content='width=device-width, initial-scale=1'; document.head.appendChild(m); }
                          var s=document.createElement('style');
                          s.textContent='img,table,iframe{max-width:100%!important;height:auto!important;}'
                            +'body{font-size:16px;line-height:1.5;}';
                          document.head.appendChild(s);
                        })();
                    """.trimIndent()
                    view.evaluateJavascript(css, null)
                }
            }
            webChromeClient = object : WebChromeClient() {
                override fun onShowFileChooser(
                    webView: WebView,
                    filePathCallback: ValueCallback<Array<Uri>>,
                    fileChooserParams: FileChooserParams,
                ): Boolean {
                    fileCallback?.onReceiveValue(null)
                    fileCallback = filePathCallback
                    val intent = Intent(Intent.ACTION_GET_CONTENT).apply {
                        addCategory(Intent.CATEGORY_OPENABLE)
                        val types = fileChooserParams.acceptTypes
                        type = if (types.isNullOrEmpty()) "*/*" else types[0]
                        if (types != null && types.size > 1) {
                            putExtra(Intent.EXTRA_MIME_TYPES, types)
                        }
                        putExtra(Intent.EXTRA_ALLOW_MULTIPLE, fileChooserParams.mode == FileChooserParams.MODE_OPEN_MULTIPLE)
                    }
                    return runCatching {
                        fileChooserLauncher.launch(intent)
                        true
                    }.getOrDefault(false)
                }
            }
        }
    }

    var loadedUrl by remember { mutableStateOf<String?>(null) }
    DisposableEffect(url) {
        if (loadedUrl != url && CampusAllowlist.isAllowedCampusUrl(url)) {
            loadedUrl = url
            webView.loadUrl(url)
        }
        onDispose { }
    }

    AndroidView(
        factory = { webView },
        modifier = modifier,
        update = { view ->
            onWebViewReady?.invoke(view)
            if (loadedUrl != url && CampusAllowlist.isAllowedCampusUrl(url)) {
                loadedUrl = url
                view.loadUrl(url)
            }
        },
    )
}
