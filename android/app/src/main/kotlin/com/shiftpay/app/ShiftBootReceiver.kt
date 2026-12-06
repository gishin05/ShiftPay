package com.shiftpay.app

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent

class ShiftBootReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent?) {
        val action = intent?.action ?: return
        if (action == Intent.ACTION_BOOT_COMPLETED || action == Intent.ACTION_MY_PACKAGE_REPLACED) {
            ShiftTrackingService.sync(context.applicationContext)
        }
    }
}
