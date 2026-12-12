package com.breakbuddy.android.ui

import android.app.Application
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import com.breakbuddy.android.BreakBuddyApp
import com.breakbuddy.android.data.Settings
import com.breakbuddy.android.engine.EngineSnapshot
import com.breakbuddy.android.service.BreakBuddyService
import com.breakbuddy.android.service.NotificationActionReceiver
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.launch

class MainViewModel(application: Application) : AndroidViewModel(application) {
    private val app = application as BreakBuddyApp
    private val repo = app.settingsRepository

    val settings: StateFlow<Settings> = repo.settingsFlow.stateIn(
        scope = viewModelScope,
        started = SharingStarted.WhileSubscribed(5_000L),
        initialValue = Settings(),
    )

    val snapshot: StateFlow<EngineSnapshot> = BreakBuddyService.uiState

    fun updateSettings(transform: (Settings) -> Settings) {
        viewModelScope.launch {
            repo.update(transform)
        }
    }

    fun done() = BreakBuddyService.dispatchAction(app, NotificationActionReceiver.ACTION_DONE)
    fun snooze() = BreakBuddyService.dispatchAction(app, NotificationActionReceiver.ACTION_SNOOZE)
    fun pause30() = BreakBuddyService.dispatchAction(app, NotificationActionReceiver.ACTION_PAUSE_30)
    fun pause60() = BreakBuddyService.dispatchAction(app, BreakBuddyService.ACTION_PAUSE_60)
    fun pauseTomorrow() = BreakBuddyService.dispatchAction(app, BreakBuddyService.ACTION_PAUSE_TOMORROW)
    fun resume() = BreakBuddyService.dispatchAction(app, NotificationActionReceiver.ACTION_RESUME)
    fun testReminder() = BreakBuddyService.dispatchAction(app, BreakBuddyService.ACTION_TEST_REMINDER)
}
