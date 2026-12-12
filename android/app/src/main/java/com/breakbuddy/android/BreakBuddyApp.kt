package com.breakbuddy.android

import android.app.Application
import com.breakbuddy.android.data.SettingsRepository
import com.breakbuddy.android.notify.NotificationHelper

class BreakBuddyApp : Application() {
    val settingsRepository: SettingsRepository by lazy { SettingsRepository(this) }

    override fun onCreate() {
        super.onCreate()
        NotificationHelper.ensureChannels(this)
    }
}
