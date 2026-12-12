package com.breakbuddy.android.data

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import java.time.LocalTime
import java.time.ZoneId
import java.time.ZonedDateTime

class SettingsTest {

    @Test
    fun sanitizesOutOfRangeValues() {
        val raw = Settings(
            workMinutes = 999,
            naturalBreakSec = 5,
            snoozeMinutes = 0,
            language = "fr",
            theme = "neon",
        ).sanitized()

        assertEquals(180, raw.workMinutes)
        assertEquals(30, raw.naturalBreakSec)
        assertEquals(1, raw.snoozeMinutes)
        assertEquals("system", raw.language)
        assertEquals("system", raw.theme)
    }

    @Test
    fun workHoursHandlesNormalOvernightAndFullDay() {
        val daytime = WorkHours("09:00", "18:00")
        assertTrue(daytime.contains(LocalTime.of(9, 0)))
        assertTrue(daytime.contains(LocalTime.of(12, 30)))
        assertFalse(daytime.contains(LocalTime.of(22, 0)))

        val overnight = WorkHours("22:00", "06:00")
        assertTrue(overnight.contains(LocalTime.of(23, 30)))
        assertTrue(overnight.contains(LocalTime.of(2, 0)))
        assertFalse(overnight.contains(LocalTime.of(14, 0)))

        val fullDay = WorkHours("00:00", "00:00")
        assertTrue(fullDay.contains(LocalTime.of(15, 0)))
    }

    @Test
    fun durationUntilTomorrowCalculatesExactCalendarMidnight() {
        val zone = ZoneId.of("Asia/Ho_Chi_Minh")
        val noon = ZonedDateTime.of(2026, 6, 15, 12, 0, 0, 0, zone)
        assertEquals(12L * 3600L * 1000L, Settings.durationUntilTomorrowMs(noon))

        val late = ZonedDateTime.of(2026, 6, 15, 23, 30, 0, 0, zone)
        assertEquals(30L * 60L * 1000L, Settings.durationUntilTomorrowMs(late))
    }
}
