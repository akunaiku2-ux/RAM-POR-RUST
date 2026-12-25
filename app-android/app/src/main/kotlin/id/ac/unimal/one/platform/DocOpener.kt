package id.ac.unimal.one.platform

import android.content.Context
import android.content.Intent
import android.net.Uri
import androidx.core.content.FileProvider
import java.io.File

/**
 * Membuka dokumen cache engine (PDF/DOCX) lewat FileProvider dan URL
 * eksternal di browser/Custom Tab sistem. Tidak ada WebView untuk
 * tautan di luar allowlist kampus (ADR-0101).
 */
object DocOpener {

    fun mimeForExtension(extension: String): String = when (extension.lowercase()) {
        "pdf" -> "application/pdf"
        "docx" -> "application/vnd.openxmlformats-officedocument.wordprocessingml.document"
        "doc" -> "application/msword"
        "ris" -> "text/plain"
        "bib" -> "text/plain"
        "csv" -> "text/csv"
        else -> "*/*"
    }

    fun openDocument(context: Context, file: File): Boolean {
        val mime = mimeForExtension(file.extension)
        val uri: Uri = FileProvider.getUriForFile(
            context,
            "${context.packageName}.fileprovider",
            file,
        )
        val intent = Intent(Intent.ACTION_VIEW).apply {
            setDataAndType(uri, mime)
            addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
            addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        }
        return runCatching {
            context.startActivity(intent)
            true
        }.getOrDefault(false)
    }

    fun openUrl(context: Context, url: String): Boolean {
        val intent = Intent(Intent.ACTION_VIEW, Uri.parse(url)).apply {
            addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        }
        return runCatching {
            context.startActivity(intent)
            true
        }.getOrDefault(false)
    }
}
