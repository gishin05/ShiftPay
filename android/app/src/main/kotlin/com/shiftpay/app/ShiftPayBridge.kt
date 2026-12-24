package com.shiftpay.app

import android.content.Context
import android.os.Handler
import android.os.Looper
import android.webkit.JavascriptInterface
import org.json.JSONObject
import java.util.TimeZone

object ShiftPayNative {
    init {
        System.loadLibrary("shiftpay_jni")
    }

    external fun nativeInit(filesDir: String): Boolean
    external fun nativeDispatch(requestJson: String): String
}

object ShiftSyncNotifier {
    private val mainHandler = Handler(Looper.getMainLooper())
    @Volatile
    private var listener: (() -> Unit)? = null
    @Volatile
    private var updateListener: (() -> Unit)? = null

    fun setListener(cb: (() -> Unit)?) {
        listener = cb
    }

    fun setUpdateListener(cb: (() -> Unit)?) {
        updateListener = cb
    }

    fun notifyUi() {
        val cb = listener ?: return
        if (Looper.myLooper() == Looper.getMainLooper()) {
            cb()
        } else {
            mainHandler.post { listener?.invoke() }
        }
    }

    fun notifyUpdateUi() {
        val cb = updateListener ?: return
        if (Looper.myLooper() == Looper.getMainLooper()) {
            cb()
        } else {
            mainHandler.post { updateListener?.invoke() }
        }
    }
}

data class ActiveShiftSnapshot(
    val id: String,
    val profileName: String,
    val clockInDisplay: String,
    val status: String,
    val onBreakIsPaid: Boolean?,
    val workedSeconds: Long,
    val activeBreakSeconds: Long,
    val overtimeSeconds: Long,
    val isOvernight: Boolean,
    val formattedLivePay: String
)

data class CompletedShiftBrief(
    val profileName: String,
    val workedSeconds: Long,
    val formattedTotalPay: String
)

object ShiftPayEngineClient {
    @Volatile
    private var initialized = false

    fun ensureInitialized(context: Context): Boolean {
        if (initialized) return true
        val ok = ShiftPayNative.nativeInit(context.applicationContext.filesDir.absolutePath)
        if (ok) initialized = true
        return ok
    }

    private fun tzOffsetMins(): Int {
        return TimeZone.getDefault().getOffset(System.currentTimeMillis()) / 60_000
    }

    fun getActiveShift(context: Context): ActiveShiftSnapshot? {
        if (!ensureInitialized(context)) return null
        val req = JSONObject().apply {
            put("type", "GetBootstrap")
            put("payload", JSONObject().put("tz_offset_mins", tzOffsetMins()))
        }
        val respJson = ShiftPayNative.nativeDispatch(req.toString())
        return parseActiveShift(respJson)
    }

    fun performStartBreak(context: Context, isPaid: Boolean): ActiveShiftSnapshot? {
        if (!ensureInitialized(context)) return null
        val req = JSONObject().apply {
            put("type", "StartBreak")
            put(
                "payload",
                JSONObject()
                    .put("is_paid", isPaid)
                    .put("tz_offset_mins", tzOffsetMins())
            )
        }
        val respJson = ShiftPayNative.nativeDispatch(req.toString())
        return parseActiveShift(respJson)
    }

    fun performEndBreak(context: Context): ActiveShiftSnapshot? {
        if (!ensureInitialized(context)) return null
        val req = JSONObject().apply {
            put("type", "EndBreak")
            put("payload", JSONObject().put("tz_offset_mins", tzOffsetMins()))
        }
        val respJson = ShiftPayNative.nativeDispatch(req.toString())
        return parseActiveShift(respJson)
    }

    fun performClockOut(context: Context): CompletedShiftBrief? {
        if (!ensureInitialized(context)) return null
        val req = JSONObject().apply {
            put("type", "ClockOut")
            put(
                "payload",
                JSONObject()
                    .put("notes", JSONObject.NULL)
                    .put("tz_offset_mins", tzOffsetMins())
            )
        }
        val respJson = ShiftPayNative.nativeDispatch(req.toString())
        return parseLatestCompletedShift(respJson)
    }

    private fun parseActiveShift(respJson: String): ActiveShiftSnapshot? {
        val root = runCatching { JSONObject(respJson) }.getOrNull() ?: return null
        if (root.optString("status") != "Bootstrap") return null
        val data = root.optJSONObject("data") ?: return null
        val active = data.optJSONObject("active_shift") ?: return null
        val onBreakIsPaid = if (active.isNull("on_break_is_paid")) {
            null
        } else {
            active.optBoolean("on_break_is_paid")
        }
        return ActiveShiftSnapshot(
            id = active.optString("id"),
            profileName = active.optString("profile_name"),
            clockInDisplay = active.optString("clock_in_local_display"),
            status = active.optString("status"),
            onBreakIsPaid = onBreakIsPaid,
            workedSeconds = active.optLong("worked_seconds", 0L),
            activeBreakSeconds = active.optLong("active_break_seconds", 0L),
            overtimeSeconds = active.optLong("overtime_seconds", 0L),
            isOvernight = active.optBoolean("is_overnight", false),
            formattedLivePay = active.optString("formatted_live_pay")
        )
    }

    private fun parseLatestCompletedShift(respJson: String): CompletedShiftBrief? {
        val root = runCatching { JSONObject(respJson) }.getOrNull() ?: return null
        if (root.optString("status") != "Bootstrap") return null
        val data = root.optJSONObject("data") ?: return null
        val recent = data.optJSONArray("recent_shifts") ?: return null
        if (recent.length() == 0) return null
        val latest = recent.optJSONObject(0) ?: return null
        return CompletedShiftBrief(
            profileName = latest.optString("profile_name"),
            workedSeconds = latest.optLong("worked_seconds", 0L),
            formattedTotalPay = latest.optString("formatted_total_pay")
        )
    }
}

class ShiftPayJsBridge(private val appContext: Context) {
    private val mainHandler = Handler(Looper.getMainLooper())

    @JavascriptInterface
    fun dispatch(requestJson: String): String {
        val resp = ShiftPayNative.nativeDispatch(requestJson)
        val reqType = runCatching { JSONObject(requestJson).optString("type") }.getOrDefault("")
        if (reqType in MUTATING_SHIFT_TYPES) {
            mainHandler.post {
                ShiftTrackingService.sync(appContext)
            }
        }
        return resp
    }

    @JavascriptInterface
    fun getAppInfo(): String = AppUpdateManager.getAppInfoJson(appContext)

    @JavascriptInterface
    fun getUpdateState(): String = AppUpdateManager.getStateJson(appContext)

    @JavascriptInterface
    fun checkForUpdates(): String = AppUpdateManager.checkForUpdates(appContext)

    @JavascriptInterface
    fun downloadAndInstallUpdate(): String = AppUpdateManager.downloadAndInstall(appContext)

    @JavascriptInterface
    fun installUpdate(): String = AppUpdateManager.installDownloadedApk(appContext)

    @JavascriptInterface
    fun openExternalUrl(url: String) {
        mainHandler.post {
            AppUpdateManager.openExternalUrl(appContext, url)
        }
    }

    @JavascriptInterface
    fun saveExcelFile(filename: String, base64Content: String) {
        mainHandler.post {
            ExcelExportManager.saveExcel(appContext, filename, base64Content)
        }
    }

    @JavascriptInterface
    fun shareExcelFile(filename: String, base64Content: String) {
        mainHandler.post {
            ExcelExportManager.shareExcel(appContext, filename, base64Content)
        }
    }

    companion object {
        private val MUTATING_SHIFT_TYPES = setOf(
            "ClockIn",
            "StartBreak",
            "EndBreak",
            "ClockOut",
            "CancelActiveShift",
            "GetBootstrap"
        )
    }
}
