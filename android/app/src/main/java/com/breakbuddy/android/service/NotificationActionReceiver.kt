package com.breakbuddy.android.service

import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent

import com.breakbuddy.android.notify.NotificationHelper

class NotificationActionReceiver : BroadcastReceiver() {

    override fun onReceive(context: Context, intent: Intent) {
        val action = intent.action ?: return
        val appContext = context.applicationContext
        when (action) {
            ACTION_DISMISS_TEST -> NotificationHelper.dismissTestReminder(appContext)
            ACTION_CHECK_SCREEN_OFF_BREAK -> {
                if (BreakBuddyService.isRunning) {
                    BreakBuddyService.dispatchAction(appContext, action)
                } else {
                    NotificationHelper.dismissReminder(appContext)
                }
            }
            else -> BreakBuddyService.dispatchAction(appContext, action)
        }
    }

    companion object {
        const val ACTION_DONE = "com.breakbuddy.android.ACTION_DONE"
        const val ACTION_SNOOZE = "com.breakbuddy.android.ACTION_SNOOZE"
        const val ACTION_PAUSE_30 = "com.breakbuddy.android.ACTION_PAUSE_30"
        const val ACTION_RESUME = "com.breakbuddy.android.ACTION_RESUME"
        const val ACTION_DISMISS_TEST = "com.breakbuddy.android.ACTION_DISMISS_TEST"
        const val ACTION_CHECK_SCREEN_OFF_BREAK = "com.breakbuddy.android.ACTION_CHECK_SCREEN_OFF_BREAK"

        fun pendingIntent(context: Context, action: String, requestCode: Int): PendingIntent {
            val intent = Intent(context, NotificationActionReceiver::class.java).apply {
                this.action = action
            }
            return PendingIntent.getBroadcast(
                context,
                requestCode,
                intent,
                PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
            )
        }
    }
}
