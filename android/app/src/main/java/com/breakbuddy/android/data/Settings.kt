package com.breakbuddy.android.data

import com.breakbuddy.android.engine.EngineConfig
import java.time.Duration
import java.time.LocalTime
import java.time.ZonedDateTime
import java.time.format.DateTimeFormatter

data class WorkHours(
    val start: String = "09:00",
    val end: String = "18:00",
) {
    fun contains(now: LocalTime = LocalTime.now()): Boolean {
        val s = parseTime(start) ?: return true
        val e = parseTime(end) ?: return true
        return when {
            s == e -> true // start == end represents a full 24h window
            s.isBefore(e) -> !now.isBefore(s) && !now.isAfter(e)
            else -> !now.isBefore(s) || !now.isAfter(e) // crosses midnight
        }
    }

    companion object {
        private val FMT: DateTimeFormatter = DateTimeFormatter.ofPattern("HH:mm")

        fun parseTime(raw: String): LocalTime? =
            runCatching { LocalTime.parse(raw.trim(), FMT) }.getOrNull()
    }
}

data class Settings(
    val workMinutes: Int = 20,
    val naturalBreakSec: Int = 300,
    val snoozeEnabled: Boolean = true,
    val snoozeMinutes: Int = 5,
    val sound: Boolean = true,
    val vibration: Boolean = true,
    val autostart: Boolean = true,
    val workHoursEnabled: Boolean = false,
    val workHoursStart: String = "09:00",
    val workHoursEnd: String = "18:00",
    val language: String = "system", // "system" | "en" | "vi"
    val theme: String = "system", // "system" | "light" | "dark"
) {
    fun sanitized(): Settings = copy(
        workMinutes = workMinutes.coerceIn(1, 180),
        naturalBreakSec = naturalBreakSec.coerceIn(30, 3600),
        snoozeMinutes = snoozeMinutes.coerceIn(1, 60),
        language = if (language in setOf("system", "en", "vi")) language else "system",
        theme = if (theme in setOf("system", "light", "dark")) theme else "system",
    )

    fun toEngineConfig(): EngineConfig {
        val clean = sanitized()
        return EngineConfig(
            workSec = clean.workMinutes * 60L,
            naturalBreakSec = clean.naturalBreakSec.toLong(),
            snoozeEnabled = clean.snoozeEnabled,
            snoozeSec = clean.snoozeMinutes * 60L,
        )
    }

    fun insideWorkHours(now: LocalTime = LocalTime.now()): Boolean =
        if (!workHoursEnabled) true else WorkHours(workHoursStart, workHoursEnd).contains(now)

    companion object {
        fun durationUntilTomorrowMs(now: ZonedDateTime = ZonedDateTime.now()): Long {
            val tomorrowStart = now.toLocalDate().plusDays(1).atStartOfDay(now.zone)
            val ms = Duration.between(now, tomorrowStart).toMillis()
            return ms.coerceIn(60_000L, 24L * 3600L * 1000L)
        }
    }
}
