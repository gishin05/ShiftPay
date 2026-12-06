package com.shiftpay.app

import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.provider.Settings
import androidx.core.content.FileProvider
import androidx.core.content.pm.PackageInfoCompat
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.io.FileOutputStream
import java.net.HttpURLConnection
import java.net.URL
import java.util.concurrent.Executors

data class ApkAssetCandidate(
    val name: String,
    val downloadUrl: String,
    val sizeBytes: Long
)

object AppUpdateManager {
    const val GITHUB_REPO = "gishin05/ShiftPay"
    const val GITHUB_REPO_URL = "https://github.com/gishin05/ShiftPay"
    const val GITHUB_RELEASES_URL = "https://github.com/gishin05/ShiftPay/releases"
    const val LATEST_RELEASE_API = "https://api.github.com/repos/gishin05/ShiftPay/releases/latest"
    const val DEVELOPER_NAME = "Xezar"

    private const val UPDATES_SUBDIR = "updates"
    private const val UPDATE_APK_FILENAME = "ShiftPay-update.apk"
    private const val UPDATE_PART_FILENAME = "ShiftPay-update.apk.part"

    private val executor by lazy { Executors.newSingleThreadExecutor() }
    private val mainHandler by lazy { Handler(Looper.getMainLooper()) }

    private data class UpdateSnapshot(
        val stage: String = "idle",
        val currentVersion: String = "",
        val latestVersion: String = "",
        val releaseNotes: String = "",
        val releaseUrl: String = GITHUB_RELEASES_URL,
        val apkSizeBytes: Long = 0L,
        val downloadProgress: Int = 0,
        val message: String = "Tap to check GitHub Releases for updates."
    ) {
        fun toJson(): String = JSONObject().apply {
            put("stage", stage)
            put("current_version", currentVersion)
            put("latest_version", latestVersion)
            put("release_notes", releaseNotes)
            put("release_url", releaseUrl)
            put("apk_size_bytes", apkSizeBytes)
            put("download_progress", downloadProgress)
            put("message", message)
        }.toString()
    }

    @Volatile
    private var state = UpdateSnapshot()

    @Volatile
    private var pendingDownloadUrl: String = ""

    @Volatile
    private var pendingInstallAfterPermission: Boolean = false

    fun parseSemverParts(raw: String): List<Int> {
        val cleaned = raw.trim()
            .removePrefix("v")
            .removePrefix("V")
            .substringBefore('-')
            .substringBefore('+')
            .trim()
        if (cleaned.isEmpty()) return listOf(0)
        return cleaned.split('.').map { it.toIntOrNull() ?: 0 }
    }

    fun isRemoteNewer(currentVersion: String, remoteTag: String): Boolean {
        val cur = parseSemverParts(currentVersion)
        val rem = parseSemverParts(remoteTag)
        val maxLen = maxOf(cur.size, rem.size)
        for (i in 0 until maxLen) {
            val c = cur.getOrElse(i) { 0 }
            val r = rem.getOrElse(i) { 0 }
            if (r != c) return r > c
        }
        return false
    }

    fun selectBestApkAsset(
        assets: List<ApkAssetCandidate>,
        supportedAbis: List<String>
    ): ApkAssetCandidate? {
        val apks = assets.filter { it.name.lowercase().endsWith(".apk") && it.downloadUrl.isNotBlank() }
        if (apks.isEmpty()) return null
        for (abi in supportedAbis) {
            val needle = abi.lowercase()
            val match = apks.firstOrNull { it.name.lowercase().contains(needle) }
            if (match != null) return match
        }
        return apks.first()
    }

    private fun readPackageVersion(context: Context): Pair<String, Long> {
        return runCatching {
            val pkgInfo = context.packageManager.getPackageInfo(context.packageName, 0)
            val versionName = (pkgInfo.versionName ?: "0.3.2").removePrefix("v").removePrefix("V")
            val versionCode = PackageInfoCompat.getLongVersionCode(pkgInfo)
            versionName to versionCode
        }.getOrDefault("0.3.2" to 5L)
    }

    private fun ensureCurrentVersion(context: Context): String {
        val existing = state.currentVersion
        if (existing.isNotBlank()) return existing
        val (versionName, _) = readPackageVersion(context)
        state = state.copy(currentVersion = versionName)
        return versionName
    }

    private fun updatesDir(context: Context): File {
        return File(context.cacheDir, UPDATES_SUBDIR).apply { mkdirs() }
    }

    private fun apkFile(context: Context): File {
        return File(updatesDir(context), UPDATE_APK_FILENAME)
    }

    private fun updateState(newState: UpdateSnapshot) {
        state = newState
        ShiftSyncNotifier.notifyUpdateUi()
    }

    fun getAppInfoJson(context: Context): String {
        val (versionName, versionCode) = readPackageVersion(context)
        return JSONObject().apply {
            put("version_name", versionName)
            put("version_code", versionCode)
            put("developer", DEVELOPER_NAME)
            put("github_url", GITHUB_REPO_URL)
            put("releases_url", GITHUB_RELEASES_URL)
            put("is_android", true)
        }.toString()
    }

    fun getStateJson(context: Context): String {
        ensureCurrentVersion(context)
        return state.toJson()
    }

    fun checkForUpdates(context: Context): String {
        val currentVer = ensureCurrentVersion(context)
        val currentStage = state.stage
        if (currentStage == "checking" || currentStage == "downloading") {
            return state.toJson()
        }

        val appContext = context.applicationContext
        updateState(
            state.copy(
                stage = "checking",
                currentVersion = currentVer,
                message = "Checking GitHub Releases..."
            )
        )

        executor.execute {
            runCatching {
                val conn = (URL(LATEST_RELEASE_API).openConnection() as HttpURLConnection).apply {
                    requestMethod = "GET"
                    connectTimeout = 12_000
                    readTimeout = 20_000
                    setRequestProperty("Accept", "application/vnd.github+json")
                    setRequestProperty("User-Agent", "ShiftPay-Android/$currentVer")
                }
                try {
                    val code = conn.responseCode
                    if (code == HttpURLConnection.HTTP_NOT_FOUND) {
                        updateState(
                            state.copy(
                                stage = "up_to_date",
                                currentVersion = currentVer,
                                latestVersion = currentVer,
                                releaseNotes = "",
                                releaseUrl = GITHUB_RELEASES_URL,
                                apkSizeBytes = 0L,
                                downloadProgress = 0,
                                message = "You're on the latest version (v$currentVer)."
                            )
                        )
                        return@execute
                    }
                    if (code !in 200..299) {
                        throw IllegalStateException("GitHub API returned HTTP $code")
                    }

                    val bodyText = conn.inputStream.bufferedReader().use { it.readText() }
                    val json = JSONObject(bodyText)
                    val tagName = json.optString("tag_name")
                    val cleanTag = tagName.trim().removePrefix("v").removePrefix("V")
                    val htmlUrl = json.optString("html_url", GITHUB_RELEASES_URL)
                    val notes = json.optString("body", "").trim()

                    val assetsJson = json.optJSONArray("assets") ?: JSONArray()
                    val candidates = buildList {
                        for (i in 0 until assetsJson.length()) {
                            val item = assetsJson.optJSONObject(i) ?: continue
                            add(
                                ApkAssetCandidate(
                                    name = item.optString("name"),
                                    downloadUrl = item.optString("browser_download_url"),
                                    sizeBytes = item.optLong("size", 0L)
                                )
                            )
                        }
                    }

                    val bestAsset = selectBestApkAsset(candidates, Build.SUPPORTED_ABIS.toList())
                    if (cleanTag.isNotEmpty() && isRemoteNewer(currentVer, tagName) && bestAsset != null) {
                        pendingDownloadUrl = bestAsset.downloadUrl
                        updateState(
                            state.copy(
                                stage = "available",
                                currentVersion = currentVer,
                                latestVersion = cleanTag,
                                releaseNotes = notes,
                                releaseUrl = htmlUrl,
                                apkSizeBytes = bestAsset.sizeBytes,
                                downloadProgress = 0,
                                message = "Version v$cleanTag is ready to download."
                            )
                        )
                    } else {
                        pendingDownloadUrl = ""
                        updateState(
                            state.copy(
                                stage = "up_to_date",
                                currentVersion = currentVer,
                                latestVersion = cleanTag.ifEmpty { currentVer },
                                releaseNotes = notes,
                                releaseUrl = htmlUrl,
                                apkSizeBytes = 0L,
                                downloadProgress = 0,
                                message = "You're on the latest version (v$currentVer)."
                            )
                        )
                    }
                } finally {
                    conn.disconnect()
                }
            }.onFailure {
                updateState(
                    state.copy(
                        stage = "error",
                        currentVersion = currentVer,
                        message = "Couldn't check for updates. Check your internet connection and try again."
                    )
                )
            }
        }

        return state.toJson()
    }

    fun downloadAndInstall(context: Context): String {
        val currentVer = ensureCurrentVersion(context)
        val appContext = context.applicationContext
        val targetApk = apkFile(appContext)

        if ((state.stage == "downloaded" || state.stage == "permission_needed") && targetApk.exists()) {
            return installDownloadedApk(appContext)
        }
        if (state.stage == "downloading") {
            return state.toJson()
        }

        val url = pendingDownloadUrl
        if (url.isBlank()) {
            updateState(
                state.copy(
                    stage = "error",
                    currentVersion = currentVer,
                    message = "No update download URL available. Check for updates again."
                )
            )
            return state.toJson()
        }

        updateState(
            state.copy(
                stage = "downloading",
                currentVersion = currentVer,
                downloadProgress = 0,
                message = "Downloading update..."
            )
        )

        executor.execute {
            val partFile = File(updatesDir(appContext), UPDATE_PART_FILENAME)
            runCatching {
                if (partFile.exists()) partFile.delete()
                val conn = openFollowingRedirects(url, "ShiftPay-Android/$currentVer")
                try {
                    val code = conn.responseCode
                    if (code !in 200..299) {
                        throw IllegalStateException("Download failed with HTTP $code")
                    }
                    val totalBytes = conn.contentLengthLong.takeIf { it > 0L } ?: state.apkSizeBytes
                    var downloaded = 0L
                    var lastProgress = -1
                    var lastNotifyAt = 0L
                    val buf = ByteArray(16 * 1024)

                    conn.inputStream.use { input ->
                        FileOutputStream(partFile).use { output ->
                            while (true) {
                                val read = input.read(buf)
                                if (read <= 0) break
                                output.write(buf, 0, read)
                                downloaded += read
                                if (totalBytes > 0L) {
                                    val pct = ((downloaded * 100L) / totalBytes).toInt().coerceIn(0, 99)
                                    val now = System.currentTimeMillis()
                                    if (pct > lastProgress && now - lastNotifyAt >= 150L) {
                                        lastProgress = pct
                                        lastNotifyAt = now
                                        updateState(
                                            state.copy(
                                                stage = "downloading",
                                                downloadProgress = pct,
                                                message = "Downloading update... $pct%"
                                            )
                                        )
                                    }
                                }
                            }
                        }
                    }

                    val archiveInfo = appContext.packageManager.getPackageArchiveInfo(partFile.absolutePath, 0)
                    if (archiveInfo == null || archiveInfo.packageName != appContext.packageName) {
                        partFile.delete()
                        updateState(
                            state.copy(
                                stage = "error",
                                downloadProgress = 0,
                                message = "Downloaded APK failed package verification."
                            )
                        )
                        return@execute
                    }

                    if (targetApk.exists()) targetApk.delete()
                    if (!partFile.renameTo(targetApk)) {
                        partFile.copyTo(targetApk, overwrite = true)
                        partFile.delete()
                    }

                    updateState(
                        state.copy(
                            stage = "downloaded",
                            downloadProgress = 100,
                            message = "Update downloaded. Ready to install."
                        )
                    )
                    mainHandler.post { installDownloadedApk(appContext) }
                } finally {
                    conn.disconnect()
                }
            }.onFailure {
                if (partFile.exists()) partFile.delete()
                updateState(
                    state.copy(
                        stage = "error",
                        downloadProgress = 0,
                        message = "Download failed. Check your connection and try again."
                    )
                )
            }
        }

        return state.toJson()
    }

    fun installDownloadedApk(context: Context): String {
        val appContext = context.applicationContext
        val file = apkFile(appContext)
        if (!file.exists()) {
            updateState(
                state.copy(
                    stage = "error",
                    downloadProgress = 0,
                    message = "Update package not found. Please download again."
                )
            )
            return state.toJson()
        }

        if (!appContext.packageManager.canRequestPackageInstalls()) {
            pendingInstallAfterPermission = true
            updateState(
                state.copy(
                    stage = "permission_needed",
                    downloadProgress = 100,
                    message = "Allow 'Install unknown apps' for ShiftPay — installation will start automatically when you return."
                )
            )
            val permIntent = Intent(
                Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES,
                Uri.parse("package:${appContext.packageName}")
            ).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
            appContext.startActivity(permIntent)
            return state.toJson()
        }

        pendingInstallAfterPermission = false
        val uri = FileProvider.getUriForFile(
            appContext,
            "${appContext.packageName}.fileprovider",
            file
        )
        updateState(
            state.copy(
                stage = "installing",
                downloadProgress = 100,
                message = "Opening Android package installer..."
            )
        )
        val installIntent = Intent(Intent.ACTION_VIEW).apply {
            setDataAndType(uri, "application/vnd.android.package-archive")
            addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_GRANT_READ_URI_PERMISSION)
        }
        appContext.startActivity(installIntent)
        return state.toJson()
    }

    fun onAppResumed(context: Context) {
        val appContext = context.applicationContext
        if (pendingInstallAfterPermission &&
            appContext.packageManager.canRequestPackageInstalls() &&
            apkFile(appContext).exists()
        ) {
            installDownloadedApk(appContext)
        }
    }

    fun openExternalUrl(context: Context, url: String) {
        if (!url.startsWith(GITHUB_REPO_URL)) return
        val intent = Intent(Intent.ACTION_VIEW, Uri.parse(url))
            .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        context.applicationContext.startActivity(intent)
    }

    private fun openFollowingRedirects(initialUrl: String, userAgent: String): HttpURLConnection {
        var currentUrl = initialUrl
        for (hop in 0 until 5) {
            val conn = (URL(currentUrl).openConnection() as HttpURLConnection).apply {
                instanceFollowRedirects = false
                requestMethod = "GET"
                connectTimeout = 12_000
                readTimeout = 30_000
                setRequestProperty("User-Agent", userAgent)
            }
            val code = conn.responseCode
            if (code in 301..303 || code == 307 || code == 308) {
                val location = conn.getHeaderField("Location")
                conn.disconnect()
                if (location.isNullOrBlank()) {
                    throw IllegalStateException("Redirect missing Location header")
                }
                currentUrl = URL(URL(currentUrl), location).toString()
                continue
            }
            return conn
        }
        throw IllegalStateException("Too many redirects while downloading update")
    }
}
