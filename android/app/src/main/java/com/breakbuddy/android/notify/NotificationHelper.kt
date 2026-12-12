package com.breakbuddy.android.notify

import android.Manifest
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.graphics.Bitmap
import android.graphics.Canvas
import android.media.AudioAttributes
import android.media.RingtoneManager
import android.os.Build
import androidx.core.app.NotificationCompat
import androidx.core.content.ContextCompat
import com.breakbuddy.android.R
import com.breakbuddy.android.data.Settings
import com.breakbuddy.android.engine.EngineSnapshot
import com.breakbuddy.android.engine.EngineState
import com.breakbuddy.android.service.NotificationActionReceiver
import com.breakbuddy.android.ui.MainActivity

object NotificationHelper {
    const val ID_STATUS = 1001
    const val ID_REMINDER = 1002
    const val ID_TEST_REMINDER = 1003

    private const val CHANNEL_STATUS = "timer_status"
    private const val CHANNEL_REMIND_SOUND_VIBE = "reminder_sound_vibe"
    private const val CHANNEL_REMIND_SOUND = "reminder_sound"
    private const val CHANNEL_REMIND_VIBE = "reminder_vibe"
    private const val CHANNEL_REMIND_SILENT = "reminder_silent"

    private val VIBE_PATTERN = longArrayOf(0L, 180L, 100L, 180L)

    @Volatile
    private var cachedPopCatBitmap: Bitmap? = null

    fun hasNotificationPermission(context: Context): Boolean {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU) return true
        return ContextCompat.checkSelfPermission(
            context,
            Manifest.permission.POST_NOTIFICATIONS,
        ) == PackageManager.PERMISSION_GRANTED
    }

    fun ensureChannels(context: Context, language: String = "system") {
        val nm = context.getSystemService(NotificationManager::class.java) ?: return
        val localized = LocaleHelper.localizedContext(context, language)

        val statusChannel = NotificationChannel(
            CHANNEL_STATUS,
            localized.getString(R.string.channel_status_name),
            NotificationManager.IMPORTANCE_LOW,
        ).apply {
            description = localized.getString(R.string.channel_status_desc)
            setShowBadge(false)
            enableVibration(false)
            setSound(null, null)
        }

        val remindDesc = localized.getString(R.string.channel_remind_desc)
        val defaultSound = RingtoneManager.getDefaultUri(RingtoneManager.TYPE_NOTIFICATION)
        val audioAttrs = AudioAttributes.Builder()
            .setUsage(AudioAttributes.USAGE_NOTIFICATION)
            .setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION)
            .build()

        fun remindChannel(id: String, nameRes: Int, sound: Boolean, vibe: Boolean) =
            NotificationChannel(id, localized.getString(nameRes), NotificationManager.IMPORTANCE_HIGH).apply {
                description = remindDesc
                setShowBadge(true)
                if (sound) {
                    setSound(defaultSound, audioAttrs)
                } else {
                    setSound(null, null)
                }
                enableVibration(vibe)
                if (vibe) {
                    vibrationPattern = VIBE_PATTERN
                }
            }

        nm.createNotificationChannels(
            listOf(
                statusChannel,
                remindChannel(CHANNEL_REMIND_SOUND_VIBE, R.string.channel_remind_sound_vibe, sound = true, vibe = true),
                remindChannel(CHANNEL_REMIND_SOUND, R.string.channel_remind_sound, sound = true, vibe = false),
                remindChannel(CHANNEL_REMIND_VIBE, R.string.channel_remind_vibe, sound = false, vibe = true),
                remindChannel(CHANNEL_REMIND_SILENT, R.string.channel_remind_silent, sound = false, vibe = false),
            ),
        )
    }

    fun statusText(
        loc: Context,
        snapshot: EngineSnapshot,
        showSeconds: Boolean = true,
    ): String = when (snapshot.state) {
        EngineState.REMINDING -> loc.getString(R.string.status_reminding)
        EngineState.PAUSED_MANUAL -> loc.getString(R.string.status_paused)
        EngineState.PAUSED_SCREEN_OFF -> loc.getString(R.string.status_paused_screen_off)
        EngineState.OUTSIDE_WORK_HOURS -> loc.getString(R.string.status_outside_hours)
        EngineState.SNOOZED -> if (showSeconds) {
            loc.getString(R.string.status_snoozed, LocaleHelper.formatMmSs(snapshot.remainingSec))
        } else {
            val mins = ((snapshot.remainingSec + 59L) / 60L).coerceAtLeast(1L)
            loc.getString(R.string.status_snoozed_min, mins)
        }
        EngineState.WORKING -> if (showSeconds) {
            loc.getString(R.string.status_working, LocaleHelper.formatMmSs(snapshot.remainingSec))
        } else {
            val mins = ((snapshot.remainingSec + 59L) / 60L).coerceAtLeast(1L)
            loc.getString(R.string.status_working_min, mins)
        }
    }

    fun buildStatusNotification(
        context: Context,
        snapshot: EngineSnapshot,
        settings: Settings,
    ): Notification {
        val loc = LocaleHelper.localizedContext(context, settings.language)
        val text = statusText(loc, snapshot, showSeconds = false)

        val actionLabel: String
        val actionIntent: PendingIntent
        if (snapshot.state == EngineState.PAUSED_MANUAL) {
            actionLabel = loc.getString(R.string.action_resume)
            actionIntent = NotificationActionReceiver.pendingIntent(
                context,
                NotificationActionReceiver.ACTION_RESUME,
                201,
            )
        } else {
            actionLabel = loc.getString(R.string.action_pause_30)
            actionIntent = NotificationActionReceiver.pendingIntent(
                context,
                NotificationActionReceiver.ACTION_PAUSE_30,
                202,
            )
        }

        return NotificationCompat.Builder(context, CHANNEL_STATUS)
            .setSmallIcon(R.drawable.ic_stat_popcat)
            .setContentTitle(loc.getString(R.string.app_name))
            .setContentText(text)
            .setOngoing(true)
            .setSilent(true)
            .setOnlyAlertOnce(true)
            .setCategory(NotificationCompat.CATEGORY_SERVICE)
            .setContentIntent(openAppPendingIntent(context))
            .addAction(0, actionLabel, actionIntent)
            .build()
    }

    fun showReminderNotification(
        context: Context,
        tipKey: String,
        settings: Settings,
        isNudge: Boolean,
        isTest: Boolean = false,
    ) {
        if (!hasNotificationPermission(context)) return
        ensureChannels(context, settings.language)

        val loc = LocaleHelper.localizedContext(context, settings.language)
        val channelId = when {
            settings.sound && settings.vibration -> CHANNEL_REMIND_SOUND_VIBE
            settings.sound -> CHANNEL_REMIND_SOUND
            settings.vibration -> CHANNEL_REMIND_VIBE
            else -> CHANNEL_REMIND_SILENT
        }

        val title = loc.getString(R.string.remind_title, settings.workMinutes)
        val body = tipText(loc, tipKey)

        val doneIntent = NotificationActionReceiver.pendingIntent(
            context,
            if (isTest) NotificationActionReceiver.ACTION_DISMISS_TEST else NotificationActionReceiver.ACTION_DONE,
            if (isTest) 303 else 301,
        )

        val builder = NotificationCompat.Builder(context, channelId)
            .setSmallIcon(R.drawable.ic_stat_popcat)
            .setLargeIcon(popCatBitmap(context))
            .setContentTitle(title)
            .setContentText(body)
            .setStyle(NotificationCompat.BigTextStyle().bigText(body))
            .setPriority(NotificationCompat.PRIORITY_HIGH)
            .setCategory(NotificationCompat.CATEGORY_REMINDER)
            .setOngoing(!isTest)
            .setAutoCancel(isTest)
            .setOnlyAlertOnce(false)
            .setContentIntent(openAppPendingIntent(context))
            .addAction(0, loc.getString(R.string.remind_done), doneIntent)

        if (settings.snoozeEnabled) {
            val snoozeIntent = NotificationActionReceiver.pendingIntent(
                context,
                if (isTest) NotificationActionReceiver.ACTION_DISMISS_TEST else NotificationActionReceiver.ACTION_SNOOZE,
                if (isTest) 304 else 302,
            )
            builder.addAction(
                0,
                loc.getString(R.string.remind_snooze, settings.snoozeMinutes),
                snoozeIntent,
            )
        }

        val nm = context.getSystemService(NotificationManager::class.java) ?: return
        val notifyId = if (isTest) ID_TEST_REMINDER else ID_REMINDER
        if (isNudge || isTest) {
            // Cancel before re-posting so Android plays the chime/vibration cleanly.
            nm.cancel(notifyId)
        }
        try {
            nm.notify(notifyId, builder.build())
        } catch (_: SecurityException) {
            // Permission may have been revoked between check and notify.
        }
    }

    fun dismissReminder(context: Context) {
        context.getSystemService(NotificationManager::class.java)?.cancel(ID_REMINDER)
    }

    fun dismissTestReminder(context: Context) {
        context.getSystemService(NotificationManager::class.java)?.cancel(ID_TEST_REMINDER)
    }

    fun updateStatusNotification(
        context: Context,
        snapshot: EngineSnapshot,
        settings: Settings,
    ) {
        if (!hasNotificationPermission(context)) return
        val nm = context.getSystemService(NotificationManager::class.java) ?: return
        try {
            nm.notify(ID_STATUS, buildStatusNotification(context, snapshot, settings))
        } catch (_: SecurityException) {
        }
    }

    fun tipText(loc: Context, tipKey: String): String = when (tipKey) {
        "stretch" -> loc.getString(R.string.tip_stretch)
        "water" -> loc.getString(R.string.tip_water)
        "shoulders" -> loc.getString(R.string.tip_shoulders)
        else -> loc.getString(R.string.tip_look_away)
    }

    private fun popCatBitmap(context: Context): Bitmap? {
        cachedPopCatBitmap?.let { return it }
        val drawable = ContextCompat.getDrawable(context, R.drawable.ic_popcat_remind) ?: return null
        // 120x120 is an exact 3x integer multiple of the 40x40 pixel Pop Cat grid.
        val size = 120
        val bmp = Bitmap.createBitmap(size, size, Bitmap.Config.ARGB_8888)
        val canvas = Canvas(bmp)
        drawable.setBounds(0, 0, size, size)
        drawable.draw(canvas)
        cachedPopCatBitmap = bmp
        return bmp
    }

    private fun openAppPendingIntent(context: Context): PendingIntent {
        val intent = Intent(context, MainActivity::class.java).apply {
            flags = Intent.FLAG_ACTIVITY_SINGLE_TOP or Intent.FLAG_ACTIVITY_CLEAR_TOP
        }
        return PendingIntent.getActivity(
            context,
            100,
            intent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
    }
}
