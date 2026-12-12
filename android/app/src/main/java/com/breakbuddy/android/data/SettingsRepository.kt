package com.breakbuddy.android.data

import android.content.Context
import androidx.datastore.core.DataStore
import androidx.datastore.preferences.core.Preferences
import androidx.datastore.preferences.core.booleanPreferencesKey
import androidx.datastore.preferences.core.edit
import androidx.datastore.preferences.core.intPreferencesKey
import androidx.datastore.preferences.core.stringPreferencesKey
import androidx.datastore.preferences.preferencesDataStore
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.map

private val Context.settingsDataStore: DataStore<Preferences> by preferencesDataStore(name = "breakbuddy_settings")

class SettingsRepository(private val context: Context) {

    val settingsFlow: Flow<Settings> = context.settingsDataStore.data.map { prefs ->
        Settings(
            workMinutes = prefs[KEY_WORK_MINUTES] ?: 20,
            naturalBreakSec = prefs[KEY_NATURAL_BREAK_SEC] ?: 300,
            snoozeEnabled = prefs[KEY_SNOOZE_ENABLED] ?: true,
            snoozeMinutes = prefs[KEY_SNOOZE_MINUTES] ?: 5,
            sound = prefs[KEY_SOUND] ?: true,
            vibration = prefs[KEY_VIBRATION] ?: true,
            autostart = prefs[KEY_AUTOSTART] ?: true,
            workHoursEnabled = prefs[KEY_WORK_HOURS_ENABLED] ?: false,
            workHoursStart = prefs[KEY_WORK_HOURS_START] ?: "09:00",
            workHoursEnd = prefs[KEY_WORK_HOURS_END] ?: "18:00",
            language = prefs[KEY_LANGUAGE] ?: "system",
            theme = prefs[KEY_THEME] ?: "system",
        ).sanitized()
    }

    suspend fun current(): Settings = settingsFlow.first()

    suspend fun update(transform: (Settings) -> Settings) {
        context.settingsDataStore.edit { prefs ->
            val current = Settings(
                workMinutes = prefs[KEY_WORK_MINUTES] ?: 20,
                naturalBreakSec = prefs[KEY_NATURAL_BREAK_SEC] ?: 300,
                snoozeEnabled = prefs[KEY_SNOOZE_ENABLED] ?: true,
                snoozeMinutes = prefs[KEY_SNOOZE_MINUTES] ?: 5,
                sound = prefs[KEY_SOUND] ?: true,
                vibration = prefs[KEY_VIBRATION] ?: true,
                autostart = prefs[KEY_AUTOSTART] ?: true,
                workHoursEnabled = prefs[KEY_WORK_HOURS_ENABLED] ?: false,
                workHoursStart = prefs[KEY_WORK_HOURS_START] ?: "09:00",
                workHoursEnd = prefs[KEY_WORK_HOURS_END] ?: "18:00",
                language = prefs[KEY_LANGUAGE] ?: "system",
                theme = prefs[KEY_THEME] ?: "system",
            )
            val next = transform(current).sanitized()
            prefs[KEY_WORK_MINUTES] = next.workMinutes
            prefs[KEY_NATURAL_BREAK_SEC] = next.naturalBreakSec
            prefs[KEY_SNOOZE_ENABLED] = next.snoozeEnabled
            prefs[KEY_SNOOZE_MINUTES] = next.snoozeMinutes
            prefs[KEY_SOUND] = next.sound
            prefs[KEY_VIBRATION] = next.vibration
            prefs[KEY_AUTOSTART] = next.autostart
            prefs[KEY_WORK_HOURS_ENABLED] = next.workHoursEnabled
            prefs[KEY_WORK_HOURS_START] = next.workHoursStart
            prefs[KEY_WORK_HOURS_END] = next.workHoursEnd
            prefs[KEY_LANGUAGE] = next.language
            prefs[KEY_THEME] = next.theme
        }
    }

    private companion object {
        val KEY_WORK_MINUTES = intPreferencesKey("work_minutes")
        val KEY_NATURAL_BREAK_SEC = intPreferencesKey("natural_break_sec")
        val KEY_SNOOZE_ENABLED = booleanPreferencesKey("snooze_enabled")
        val KEY_SNOOZE_MINUTES = intPreferencesKey("snooze_minutes")
        val KEY_SOUND = booleanPreferencesKey("sound")
        val KEY_VIBRATION = booleanPreferencesKey("vibration")
        val KEY_AUTOSTART = booleanPreferencesKey("autostart")
        val KEY_WORK_HOURS_ENABLED = booleanPreferencesKey("work_hours_enabled")
        val KEY_WORK_HOURS_START = stringPreferencesKey("work_hours_start")
        val KEY_WORK_HOURS_END = stringPreferencesKey("work_hours_end")
        val KEY_LANGUAGE = stringPreferencesKey("language")
        val KEY_THEME = stringPreferencesKey("theme")
    }
}
