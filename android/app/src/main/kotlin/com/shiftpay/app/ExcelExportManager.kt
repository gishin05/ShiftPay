package com.shiftpay.app

import android.content.Context
import android.content.Intent
import android.net.Uri
import android.util.Base64
import android.widget.Toast
import androidx.activity.result.ActivityResultLauncher
import androidx.core.content.FileProvider
import java.io.File
import java.lang.ref.WeakReference

object ExcelExportManager {
    private const val XLSX_MIME =
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"

    @Volatile
    private var pendingBytes: ByteArray? = null

    @Volatile
    private var activityRef: WeakReference<MainActivity>? = null

    @Volatile
    private var createDocumentLauncher: ActivityResultLauncher<String>? = null

    fun attach(activity: MainActivity, launcher: ActivityResultLauncher<String>) {
        activityRef = WeakReference(activity)
        createDocumentLauncher = launcher
    }

    fun detach() {
        activityRef = null
        createDocumentLauncher = null
    }

    fun saveExcel(context: Context, filename: String, base64Content: String) {
        val bytes = runCatching { Base64.decode(base64Content, Base64.DEFAULT) }.getOrNull()
        if (bytes == null || bytes.isEmpty()) {
            Toast.makeText(context, "Failed to decode Excel file", Toast.LENGTH_SHORT).show()
            return
        }
        val launcher = createDocumentLauncher
        if (launcher == null) {
            // Fallback to share sheet if activity launcher is unavailable
            shareExcel(context, filename, base64Content)
            return
        }
        pendingBytes = bytes
        launcher.launch(filename.ifBlank { "ShiftPay-Paycheck.xlsx" })
    }

    fun onDocumentPicked(context: Context, uri: Uri?) {
        val bytes = pendingBytes
        pendingBytes = null
        if (uri == null || bytes == null) return
        val ok = runCatching {
            context.contentResolver.openOutputStream(uri)?.use { out ->
                out.write(bytes)
                out.flush()
            } ?: error("Null output stream")
        }.isSuccess
        val msg = if (ok) "Excel slip saved" else "Could not save Excel slip"
        Toast.makeText(context, msg, Toast.LENGTH_SHORT).show()
    }

    fun shareExcel(context: Context, filename: String, base64Content: String) {
        val bytes = runCatching { Base64.decode(base64Content, Base64.DEFAULT) }.getOrNull()
        if (bytes == null || bytes.isEmpty()) {
            Toast.makeText(context, "Failed to decode Excel file", Toast.LENGTH_SHORT).show()
            return
        }
        runCatching {
            val dir = File(context.cacheDir, "exports").apply { mkdirs() }
            val safeName = filename.ifBlank { "ShiftPay-Paycheck.xlsx" }.replace("/", "_")
            val file = File(dir, safeName)
            file.writeBytes(bytes)
            val uri = FileProvider.getUriForFile(
                context,
                "${context.packageName}.fileprovider",
                file
            )
            val shareIntent = Intent(Intent.ACTION_SEND).apply {
                type = XLSX_MIME
                putExtra(Intent.EXTRA_STREAM, uri)
                putExtra(Intent.EXTRA_SUBJECT, safeName)
                addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
            }
            val chooser = Intent.createChooser(shareIntent, "Share Paycheck Excel").apply {
                addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
            }
            val host = activityRef?.get()
            if (host != null) {
                host.startActivity(chooser)
            } else {
                context.startActivity(chooser)
            }
        }.onFailure {
            Toast.makeText(context, "Could not share Excel file", Toast.LENGTH_SHORT).show()
        }
    }
}
