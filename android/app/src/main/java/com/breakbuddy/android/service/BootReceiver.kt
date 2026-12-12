package com.breakbuddy.android.service

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import com.breakbuddy.android.BreakBuddyApp
import com.breakbuddy.android.notify.NotificationHelper
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch

class BootReceiver : BroadcastReceiver() {

    override fun onReceive(context: Context, intent: Intent) {
        val action = intent.action ?: return
        if (action != Intent.ACTION_BOOT_COMPLETED && action != Intent.ACTION_MY_PACKAGE_REPLACED) {
            return
        }

        val pendingResult = goAsync()
        val appContext = context.applicationContext
        CoroutineScope(Dispatchers.IO).launch {
            try {
                val app = appContext as? BreakBuddyApp ?: return@launch
                val settings = app.settingsRepository.current()
                if (settings.autostart && NotificationHelper.hasNotificationPermission(appContext)) {
                    BreakBuddyService.start(appContext)
                }
            } finally {
                pendingResult.finish()
            }
        }
    }
}
