package com.breakbuddy.android.service

import android.app.AlarmManager
import android.app.KeyguardManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.content.pm.ServiceInfo
import android.os.Build
import android.os.IBinder
import android.os.PowerManager
import android.os.SystemClock
import androidx.core.content.ContextCompat
import com.breakbuddy.android.BreakBuddyApp
import com.breakbuddy.android.data.Settings
import com.breakbuddy.android.engine.EngineEffect
import com.breakbuddy.android.engine.EngineSnapshot
import com.breakbuddy.android.engine.EngineState
import com.breakbuddy.android.engine.TimerEngine
import com.breakbuddy.android.notify.NotificationHelper
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch

class BreakBuddyService : Service() {

    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)
    private lateinit var engine: TimerEngine
    private var settings: Settings = Settings()
    private var tickerJob: Job? = null
    private var screenReceiver: ScreenStateReceiver? = null
    private var lastNotificationSec: Long = -1L
    private var lastNotificationState: EngineState? = null
    private var lastNotificationLang: String = ""

    override fun onCreate() {
        super.onCreate()
        engine = TimerEngine(initialElapsedMs = SystemClock.elapsedRealtime())
        NotificationHelper.ensureChannels(this)

        val app = applicationContext as BreakBuddyApp
        scope.launch {
            app.settingsRepository.settingsFlow.collect { next ->
                settings = next
                engine.updateConfig(next.toEngineConfig())
                publishState(forceNotification = true)
            }
        }

        registerScreenReceiver()
        startInForeground()
        reconcileScreenState()
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        startInForeground()
        when (intent?.action) {
            NotificationActionReceiver.ACTION_DONE -> {
                val effects = engine.completeBreak(
                    nowElapsedMs = SystemClock.elapsedRealtime(),
                    isUnlocked = isDeviceUnlocked(),
                    insideWorkHours = settings.insideWorkHours(),
                )
                handleEffects(effects)
                reconcileScreenState()
            }

            NotificationActionReceiver.ACTION_SNOOZE -> {
                val effects = engine.snooze(SystemClock.elapsedRealtime())
                handleEffects(effects)
                reconcileScreenState()
            }

            NotificationActionReceiver.ACTION_PAUSE_30 -> pauseManual(30L * 60_000L)
            ACTION_PAUSE_60 -> pauseManual(60L * 60_000L)
            ACTION_PAUSE_TOMORROW -> pauseManual(Settings.durationUntilTomorrowMs())

            NotificationActionReceiver.ACTION_RESUME -> {
                engine.resumeManual(
                    nowElapsedMs = SystemClock.elapsedRealtime(),
                    isUnlocked = isDeviceUnlocked(),
                    insideWorkHours = settings.insideWorkHours(),
                )
                reconcileScreenState()
            }

            ACTION_TEST_REMINDER -> {
                NotificationHelper.showReminderNotification(
                    context = this,
                    tipKey = "lookAway",
                    settings = settings,
                    isNudge = false,
                )
            }

            ACTION_CHECK_SCREEN_OFF_BREAK -> {
                val effects = engine.checkScreenOffNaturalBreak(SystemClock.elapsedRealtime())
                handleEffects(effects)
                publishState(forceNotification = true)
            }

            else -> reconcileScreenState()
        }
        return START_STICKY
    }

    override fun onDestroy() {
        cancelScreenOffBreakAlarm()
        tickerJob?.cancel()
        screenReceiver?.let {
            runCatching { unregisterReceiver(it) }
            screenReceiver = null
        }
        scope.cancel()
        super.onDestroy()
    }

    override fun onBind(intent: Intent?): IBinder? = null

    private fun startInForeground() {
        val snap = engine.snapshot(SystemClock.elapsedRealtime())
        val notification = NotificationHelper.buildStatusNotification(this, snap, settings)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) {
            startForeground(
                NotificationHelper.ID_STATUS,
                notification,
                ServiceInfo.FOREGROUND_SERVICE_TYPE_SPECIAL_USE,
            )
        } else {
            startForeground(NotificationHelper.ID_STATUS, notification)
        }
    }

    private fun registerScreenReceiver() {
        val receiver = ScreenStateReceiver(
            onScreenOff = {
                tickerJob?.cancel()
                tickerJob = null
                val now = SystemClock.elapsedRealtime()
                engine.onScreenOff(now)
                val snap = engine.snapshot(now)
                if (snap.state == EngineState.REMINDING || snap.state == EngineState.SNOOZED) {
                    scheduleScreenOffBreakAlarm()
                }
                publishState(forceNotification = true)
            },
            onScreenUnlockedOrOn = {
                cancelScreenOffBreakAlarm()
                reconcileScreenState()
            },
        )
        val filter = IntentFilter().apply {
            addAction(Intent.ACTION_SCREEN_ON)
            addAction(Intent.ACTION_SCREEN_OFF)
            addAction(Intent.ACTION_USER_PRESENT)
        }
        ContextCompat.registerReceiver(this, receiver, filter, ContextCompat.RECEIVER_NOT_EXPORTED)
        screenReceiver = receiver
    }

    private fun pauseManual(durationMs: Long) {
        cancelScreenOffBreakAlarm()
        val effects = engine.pauseManual(SystemClock.elapsedRealtime(), durationMs)
        handleEffects(effects)
        publishState(forceNotification = true)
    }

    private fun reconcileScreenState() {
        val unlocked = isDeviceUnlocked()
        val now = SystemClock.elapsedRealtime()
        val effects = engine.onTick(now, unlocked, settings.insideWorkHours())
        handleEffects(effects)
        publishState(forceNotification = true)

        if (unlocked) {
            ensureTickerRunning()
        } else {
            tickerJob?.cancel()
            tickerJob = null
        }
    }

    private fun ensureTickerRunning() {
        if (tickerJob?.isActive == true) return
        tickerJob = scope.launch {
            while (isActive) {
                delay(1_000L)
                val unlocked = isDeviceUnlocked()
                val now = SystemClock.elapsedRealtime()
                val effects = engine.onTick(now, unlocked, settings.insideWorkHours())
                handleEffects(effects)
                publishState(forceNotification = false)
                if (!unlocked) {
                    break
                }
            }
        }
    }

    private fun handleEffects(effects: List<EngineEffect>) {
        for (effect in effects) {
            when (effect) {
                is EngineEffect.ShowReminder -> {
                    NotificationHelper.showReminderNotification(
                        context = this,
                        tipKey = effect.tipKey,
                        settings = settings,
                        isNudge = false,
                    )
                }

                is EngineEffect.Nudge -> {
                    NotificationHelper.showReminderNotification(
                        context = this,
                        tipKey = effect.tipKey,
                        settings = settings,
                        isNudge = true,
                    )
                }

                EngineEffect.DismissReminder -> {
                    NotificationHelper.dismissReminder(this)
                }
            }
        }
    }

    private fun publishState(forceNotification: Boolean) {
        val snap = engine.snapshot(SystemClock.elapsedRealtime())
        _uiState.value = snap

        val changed = forceNotification ||
            snap.remainingSec != lastNotificationSec ||
            snap.state != lastNotificationState ||
            settings.language != lastNotificationLang

        if (changed) {
            lastNotificationSec = snap.remainingSec
            lastNotificationState = snap.state
            lastNotificationLang = settings.language
            NotificationHelper.updateStatusNotification(this, snap, settings)
        }
    }

    private fun isDeviceUnlocked(): Boolean {
        val pm = getSystemService(PowerManager::class.java)
        val km = getSystemService(KeyguardManager::class.java)
        val interactive = pm?.isInteractive ?: true
        val locked = km?.isKeyguardLocked ?: false
        return interactive && !locked
    }

    private fun scheduleScreenOffBreakAlarm() {
        val am = getSystemService(AlarmManager::class.java) ?: return
        val triggerAt = SystemClock.elapsedRealtime() + settings.naturalBreakSec * 1000L + 1_000L
        am.set(
            AlarmManager.ELAPSED_REALTIME,
            triggerAt,
            screenOffAlarmPendingIntent(),
        )
    }

    private fun cancelScreenOffBreakAlarm() {
        val am = getSystemService(AlarmManager::class.java) ?: return
        am.cancel(screenOffAlarmPendingIntent())
    }

    private fun screenOffAlarmPendingIntent(): PendingIntent {
        val intent = Intent(this, BreakBuddyService::class.java).apply {
            action = ACTION_CHECK_SCREEN_OFF_BREAK
        }
        return PendingIntent.getService(
            this,
            401,
            intent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
    }

    companion object {
        const val ACTION_PAUSE_60 = "com.breakbuddy.android.ACTION_PAUSE_60"
        const val ACTION_PAUSE_TOMORROW = "com.breakbuddy.android.ACTION_PAUSE_TOMORROW"
        const val ACTION_TEST_REMINDER = "com.breakbuddy.android.ACTION_TEST_REMINDER"
        private const val ACTION_CHECK_SCREEN_OFF_BREAK = "com.breakbuddy.android.ACTION_CHECK_SCREEN_OFF_BREAK"

        private val _uiState = MutableStateFlow(EngineSnapshot(EngineState.WORKING, 0L, 1200L, 0f, null))
        val uiState: StateFlow<EngineSnapshot> = _uiState.asStateFlow()

        fun start(context: Context) {
            val intent = Intent(context, BreakBuddyService::class.java)
            ContextCompat.startForegroundService(context, intent)
        }

        fun dispatchAction(context: Context, action: String) {
            val intent = Intent(context, BreakBuddyService::class.java).apply {
                this.action = action
            }
            ContextCompat.startForegroundService(context, intent)
        }
    }
}
