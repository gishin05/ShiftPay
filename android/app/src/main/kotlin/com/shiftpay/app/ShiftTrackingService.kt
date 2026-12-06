package com.shiftpay.app

import android.app.AlarmManager
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.os.Build
import android.os.Handler
import android.os.IBinder
import android.os.Looper
import android.os.SystemClock
import androidx.core.app.NotificationCompat
import androidx.core.app.ServiceCompat
import androidx.core.content.ContextCompat

class ShiftTrackingService : Service() {
    private val handler = Handler(Looper.getMainLooper())
    private val refreshRunnable = object : Runnable {
        override fun run() {
            val active = ShiftPayEngineClient.getActiveShift(this@ShiftTrackingService)
            if (active != null) {
                promoteForeground(active)
                handler.postDelayed(this, REFRESH_INTERVAL_MS)
            } else {
                stopForegroundAndSelf()
            }
        }
    }

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onCreate() {
        super.onCreate()
        ensureChannels()
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        ensureChannels()
        val action = intent?.action ?: ACTION_SYNC

        when (action) {
            ACTION_START_UNPAID_BREAK -> {
                val updated = ShiftPayEngineClient.performStartBreak(this, false)
                ShiftSyncNotifier.notifyUi()
                handleStateUpdate(updated)
            }
            ACTION_START_PAID_BREAK -> {
                val updated = ShiftPayEngineClient.performStartBreak(this, true)
                ShiftSyncNotifier.notifyUi()
                handleStateUpdate(updated)
            }
            ACTION_END_BREAK -> {
                val updated = ShiftPayEngineClient.performEndBreak(this)
                ShiftSyncNotifier.notifyUi()
                handleStateUpdate(updated)
            }
            ACTION_CLOCK_OUT -> {
                val saved = ShiftPayEngineClient.performClockOut(this)
                ShiftSyncNotifier.notifyUi()
                if (saved != null) {
                    postShiftSavedNotification(saved)
                }
                stopForegroundAndSelf()
            }
            else -> {
                val active = ShiftPayEngineClient.getActiveShift(this)
                handleStateUpdate(active)
            }
        }

        return START_STICKY
    }

    override fun onTaskRemoved(rootIntent: Intent?) {
        super.onTaskRemoved(rootIntent)
        val active = ShiftPayEngineClient.getActiveShift(this)
        if (active != null) {
            promoteForeground(active)
            scheduleWatchdogSync(this)
        } else {
            stopForegroundAndSelf()
        }
    }

    override fun onDestroy() {
        handler.removeCallbacks(refreshRunnable)
        super.onDestroy()
    }

    private fun handleStateUpdate(active: ActiveShiftSnapshot?) {
        handler.removeCallbacks(refreshRunnable)
        if (active != null) {
            promoteForeground(active)
            handler.postDelayed(refreshRunnable, REFRESH_INTERVAL_MS)
        } else {
            stopForegroundAndSelf()
        }
    }

    private fun promoteForeground(shift: ActiveShiftSnapshot) {
        val notification = buildActiveNotification(shift)
        val fgsType = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) {
            ServiceInfo.FOREGROUND_SERVICE_TYPE_SPECIAL_USE
        } else {
            0
        }
        ServiceCompat.startForeground(this, NOTIFICATION_ID_ACTIVE, notification, fgsType)
    }

    private fun stopForegroundAndSelf() {
        handler.removeCallbacks(refreshRunnable)
        ServiceCompat.stopForeground(this, ServiceCompat.STOP_FOREGROUND_REMOVE)
        stopSelf()
    }

    private fun buildActiveNotification(shift: ActiveShiftSnapshot): Notification {
        val openAppIntent = PendingIntent.getActivity(
            this,
            100,
            Intent(this, MainActivity::class.java).apply {
                flags = Intent.FLAG_ACTIVITY_SINGLE_TOP or Intent.FLAG_ACTIVITY_CLEAR_TOP
            },
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
        )

        val rePostIntent = servicePendingIntent(ACTION_SYNC, 101)
        val isOnBreak = shift.status == "on_break"

        val title = if (isOnBreak) {
            val kind = if (shift.onBreakIsPaid == true) "On Paid Break" else "On Unpaid Break"
            "$kind • ${shift.profileName}"
        } else {
            "On Shift • ${shift.profileName}"
        }

        val subtitle = if (isOnBreak) {
            "Worked ${formatHoursMins(shift.workedSeconds)} • Accrued ${shift.formattedLivePay}"
        } else {
            val otTag = if (shift.overtimeSeconds > 0) " • OT" else ""
            "Accrued ${shift.formattedLivePay} • In since ${shift.clockInDisplay}$otTag"
        }

        val anchorSeconds = if (isOnBreak) shift.activeBreakSeconds else shift.workedSeconds
        val chronometerBase = System.currentTimeMillis() - (anchorSeconds.coerceAtLeast(0L) * 1000L)

        val builder = NotificationCompat.Builder(this, CHANNEL_ACTIVE)
            .setSmallIcon(R.drawable.ic_stat_watch)
            .setContentTitle(title)
            .setContentText(subtitle)
            .setOngoing(true)
            .setOnlyAlertOnce(true)
            .setAutoCancel(false)
            .setShowWhen(true)
            .setUsesChronometer(true)
            .setWhen(chronometerBase)
            .setCategory(NotificationCompat.CATEGORY_STOPWATCH)
            .setVisibility(NotificationCompat.VISIBILITY_PUBLIC)
            .setForegroundServiceBehavior(NotificationCompat.FOREGROUND_SERVICE_IMMEDIATE)
            .setContentIntent(openAppIntent)
            .setDeleteIntent(rePostIntent)

        if (isOnBreak) {
            builder.addAction(
                0,
                "Resume Work",
                servicePendingIntent(ACTION_END_BREAK, 102)
            )
            builder.addAction(
                0,
                "Clock Out",
                servicePendingIntent(ACTION_CLOCK_OUT, 103)
            )
        } else {
            builder.addAction(
                0,
                "Unpaid Break",
                servicePendingIntent(ACTION_START_UNPAID_BREAK, 104)
            )
            builder.addAction(
                0,
                "Paid Break",
                servicePendingIntent(ACTION_START_PAID_BREAK, 105)
            )
            builder.addAction(
                0,
                "Clock Out",
                servicePendingIntent(ACTION_CLOCK_OUT, 103)
            )
        }

        return builder.build()
    }

    private fun postShiftSavedNotification(saved: CompletedShiftBrief) {
        val openAppIntent = PendingIntent.getActivity(
            this,
            106,
            Intent(this, MainActivity::class.java).apply {
                flags = Intent.FLAG_ACTIVITY_SINGLE_TOP or Intent.FLAG_ACTIVITY_CLEAR_TOP
            },
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
        )

        val notification = NotificationCompat.Builder(this, CHANNEL_SUMMARY)
            .setSmallIcon(R.drawable.ic_stat_watch)
            .setContentTitle("Shift Saved • ${saved.profileName}")
            .setContentText("${formatHoursMins(saved.workedSeconds)} worked • ${saved.formattedTotalPay}")
            .setAutoCancel(true)
            .setContentIntent(openAppIntent)
            .build()

        val nm = getSystemService(NotificationManager::class.java)
        nm.notify(NOTIFICATION_ID_SAVED, notification)
    }

    private fun servicePendingIntent(action: String, requestCode: Int): PendingIntent {
        val intent = Intent(this, ShiftTrackingService::class.java).apply {
            this.action = action
        }
        return PendingIntent.getService(
            this,
            requestCode,
            intent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
        )
    }

    private fun ensureChannels() {
        val nm = getSystemService(NotificationManager::class.java)
        val activeChannel = NotificationChannel(
            CHANNEL_ACTIVE,
            "Active Shift Controls",
            NotificationManager.IMPORTANCE_LOW
        ).apply {
            description = "Live shift timer and break / clock-out controls while clocked in"
            setShowBadge(false)
        }
        val summaryChannel = NotificationChannel(
            CHANNEL_SUMMARY,
            "Completed Shift Summary",
            NotificationManager.IMPORTANCE_DEFAULT
        ).apply {
            description = "Confirmation when clocking out from the notification panel"
        }
        nm.createNotificationChannel(activeChannel)
        nm.createNotificationChannel(summaryChannel)
    }

    companion object {
        private const val CHANNEL_ACTIVE = "shiftpay_active_shift"
        private const val CHANNEL_SUMMARY = "shiftpay_shift_saved"
        private const val NOTIFICATION_ID_ACTIVE = 3001
        private const val NOTIFICATION_ID_SAVED = 3002
        private const val REFRESH_INTERVAL_MS = 15_000L

        const val ACTION_SYNC = "com.shiftpay.app.action.SYNC"
        const val ACTION_START_UNPAID_BREAK = "com.shiftpay.app.action.START_UNPAID_BREAK"
        const val ACTION_START_PAID_BREAK = "com.shiftpay.app.action.START_PAID_BREAK"
        const val ACTION_END_BREAK = "com.shiftpay.app.action.END_BREAK"
        const val ACTION_CLOCK_OUT = "com.shiftpay.app.action.CLOCK_OUT"

        fun syncIntent(context: Context): Intent {
            return Intent(context, ShiftTrackingService::class.java).apply {
                action = ACTION_SYNC
            }
        }

        fun sync(context: Context) {
            val active = ShiftPayEngineClient.getActiveShift(context)
            if (active != null) {
                ContextCompat.startForegroundService(context, syncIntent(context))
            } else {
                context.stopService(Intent(context, ShiftTrackingService::class.java))
            }
        }

        private fun scheduleWatchdogSync(context: Context) {
            val am = context.getSystemService(Context.ALARM_SERVICE) as? AlarmManager ?: return
            val pi = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                PendingIntent.getForegroundService(
                    context,
                    199,
                    syncIntent(context),
                    PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
                )
            } else {
                PendingIntent.getService(
                    context,
                    199,
                    syncIntent(context),
                    PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
                )
            }
            am.set(
                AlarmManager.ELAPSED_REALTIME_WAKEUP,
                SystemClock.elapsedRealtime() + 1500L,
                pi
            )
        }

        private fun formatHoursMins(totalSeconds: Long): String {
            val s = totalSeconds.coerceAtLeast(0L)
            val h = s / 3600L
            val m = (s % 3600L) / 60L
            return String.format("%dh %02dm", h, m)
        }
    }
}
