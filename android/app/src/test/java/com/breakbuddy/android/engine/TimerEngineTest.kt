package com.breakbuddy.android.engine

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class TimerEngineTest {

    @Test
    fun remindsAfterWorkSecondsAndResetsOnDone() {
        var now = 1_000L
        val engine = TimerEngine(EngineConfig(workSec = 5L, naturalBreakSec = 30L), initialElapsedMs = now)

        repeat(4) {
            now += 1_000L
            assertTrue(engine.onTick(now, isUnlocked = true, insideWorkHours = true).isEmpty())
        }

        now += 1_000L
        val effects = engine.onTick(now, isUnlocked = true, insideWorkHours = true)
        assertEquals(listOf(EngineEffect.ShowReminder("lookAway")), effects)
        assertEquals(EngineState.REMINDING, engine.snapshot(now).state)

        val doneEffects = engine.completeBreak(now)
        assertEquals(listOf(EngineEffect.DismissReminder), doneEffects)
        val snap = engine.snapshot(now)
        assertEquals(EngineState.WORKING, snap.state)
        assertEquals(0L, snap.activeSec)
        assertEquals(5L, snap.remainingSec)

        // Second cycle rotates tip
        repeat(4) {
            now += 1_000L
            engine.onTick(now, isUnlocked = true, insideWorkHours = true)
        }
        now += 1_000L
        val second = engine.onTick(now, isUnlocked = true, insideWorkHours = true)
        assertEquals(listOf(EngineEffect.ShowReminder("stretch")), second)
    }

    @Test
    fun screenOffPausesAndShortLockResumesWithoutReset() {
        var now = 0L
        val engine = TimerEngine(EngineConfig(workSec = 10L, naturalBreakSec = 300L), initialElapsedMs = now)

        repeat(4) {
            now += 1_000L
            engine.onTick(now, isUnlocked = true, insideWorkHours = true)
        }
        assertEquals(4L, engine.snapshot(now).activeSec)

        // Turn screen off for 60s (< 300s natural break)
        now += 1_000L
        engine.onScreenOff(now)
        assertEquals(EngineState.PAUSED_SCREEN_OFF, engine.snapshot(now).state)

        now += 60_000L
        val resumeEffects = engine.onTick(now, isUnlocked = true, insideWorkHours = true)
        assertTrue(resumeEffects.isEmpty())
        assertEquals(EngineState.WORKING, engine.snapshot(now).state)
        assertEquals(4L, engine.snapshot(now).activeSec)
    }

    @Test
    fun screenOffNaturalBreakResetsWorkingAndAutoDismissesReminder() {
        var now = 0L
        val engine = TimerEngine(EngineConfig(workSec = 3L, naturalBreakSec = 300L), initialElapsedMs = now)

        repeat(3) {
            now += 1_000L
            engine.onTick(now, isUnlocked = true, insideWorkHours = true)
        }
        assertEquals(EngineState.REMINDING, engine.snapshot(now).state)

        // User turns screen off and leaves phone for 5 minutes
        now += 1_000L
        engine.onScreenOff(now)
        now += 300_000L
        val unlockEffects = engine.onTick(now, isUnlocked = true, insideWorkHours = true)
        assertEquals(listOf(EngineEffect.DismissReminder), unlockEffects)
        assertEquals(EngineState.WORKING, engine.snapshot(now).state)
        assertEquals(0L, engine.snapshot(now).activeSec)
    }

    @Test
    fun snoozeThenReRemindAndNudgeIsRateLimited() {
        var now = 0L
        val engine = TimerEngine(
            EngineConfig(workSec = 2L, naturalBreakSec = 300L, snoozeEnabled = true, snoozeSec = 60L),
            initialElapsedMs = now,
        )

        now += 1_000L; engine.onTick(now, true, true)
        now += 1_000L; engine.onTick(now, true, true)
        assertEquals(EngineState.REMINDING, engine.snapshot(now).state)

        assertEquals(listOf(EngineEffect.DismissReminder), engine.snooze(now))
        assertEquals(EngineState.SNOOZED, engine.snapshot(now).state)

        now += 59_000L
        assertTrue(engine.onTick(now, true, true).isEmpty())

        now += 1_000L
        val reRemind = engine.onTick(now, true, true)
        assertEquals(listOf(EngineEffect.ShowReminder("lookAway")), reRemind)
        assertEquals(EngineState.REMINDING, engine.snapshot(now).state)

        // Nudge after 2 min (120s), then not before 5 min (300s)
        now += 119_000L
        assertTrue(engine.onTick(now, true, true).isEmpty())

        now += 1_000L
        assertEquals(listOf(EngineEffect.Nudge("lookAway")), engine.onTick(now, true, true))

        now += 299_000L
        assertTrue(engine.onTick(now, true, true).isEmpty())

        now += 1_000L
        assertEquals(listOf(EngineEffect.Nudge("lookAway")), engine.onTick(now, true, true))
    }

    @Test
    fun manualPauseFreezesResetsActiveReminderAndExpires() {
        var now = 0L
        val engine = TimerEngine(EngineConfig(workSec = 2L), initialElapsedMs = now)
        now += 1_000L; engine.onTick(now, true, true)
        now += 1_000L; engine.onTick(now, true, true)
        assertEquals(EngineState.REMINDING, engine.snapshot(now).state)

        val pauseEffects = engine.pauseManual(now, durationMs = 30_000L)
        assertEquals(listOf(EngineEffect.DismissReminder), pauseEffects)
        assertEquals(EngineState.PAUSED_MANUAL, engine.snapshot(now).state)
        assertEquals(0L, engine.snapshot(now).activeSec)

        now += 29_000L
        engine.onTick(now, true, true)
        assertEquals(EngineState.PAUSED_MANUAL, engine.snapshot(now).state)

        now += 1_000L
        engine.onTick(now, true, true)
        assertEquals(EngineState.WORKING, engine.snapshot(now).state)
    }

    @Test
    fun outsideWorkHoursDismissesActiveReminderAndSuppressesCounting() {
        var now = 0L
        val engine = TimerEngine(EngineConfig(workSec = 2L), initialElapsedMs = now)
        now += 1_000L; engine.onTick(now, true, true)
        now += 1_000L; engine.onTick(now, true, true)
        assertEquals(EngineState.REMINDING, engine.snapshot(now).state)

        now += 1_000L
        val exitEffects = engine.onTick(now, isUnlocked = true, insideWorkHours = false)
        assertEquals(listOf(EngineEffect.DismissReminder), exitEffects)
        assertEquals(EngineState.OUTSIDE_WORK_HOURS, engine.snapshot(now).state)
        assertEquals(0L, engine.snapshot(now).activeSec)
    }

    @Test
    fun subSecondJitterDoesNotCauseTimerDrift() {
        var now = 1_000L
        val engine = TimerEngine(EngineConfig(workSec = 5L, naturalBreakSec = 300L), initialElapsedMs = now)

        repeat(3) {
            now += 1_250L
            assertTrue(engine.onTick(now, isUnlocked = true, insideWorkHours = true).isEmpty())
        }
        now += 1_250L // 4 * 1250ms = 5000ms total
        val effects = engine.onTick(now, isUnlocked = true, insideWorkHours = true)
        assertEquals(listOf(EngineEffect.ShowReminder("lookAway")), effects)
        assertEquals(EngineState.REMINDING, engine.snapshot(now).state)
    }

    @Test
    fun shortScreenOffPausesSnoozeAndNudgeTimers() {
        var now = 0L
        val engine = TimerEngine(
            EngineConfig(workSec = 2L, naturalBreakSec = 300L, snoozeEnabled = true, snoozeSec = 60L),
            initialElapsedMs = now,
        )

        now += 1_000L; engine.onTick(now, true, true)
        now += 1_000L; engine.onTick(now, true, true)
        assertEquals(EngineState.REMINDING, engine.snapshot(now).state)

        // Snooze for 60s, then lock phone for 59s (< 300s natural break)
        engine.snooze(now)
        now += 1_000L
        engine.onScreenOff(now)
        now += 59_000L
        assertTrue(engine.onTick(now, true, true).isEmpty())
        assertEquals(EngineState.SNOOZED, engine.snapshot(now).state)

        // Still needs the remaining ~59s of screen-on snooze time
        now += 58_000L
        assertTrue(engine.onTick(now, true, true).isEmpty())
        now += 1_000L
        assertEquals(listOf(EngineEffect.ShowReminder("lookAway")), engine.onTick(now, true, true))
        assertEquals(EngineState.REMINDING, engine.snapshot(now).state)

        // Lock during REMINDING for 120s (< 300s natural break): nudge must not fire on unlock
        now += 1_000L
        engine.onScreenOff(now)
        now += 120_000L
        assertTrue(engine.onTick(now, true, true).isEmpty())

        now += 118_000L
        assertTrue(engine.onTick(now, true, true).isEmpty())
        now += 1_000L
        assertEquals(listOf(EngineEffect.Nudge("lookAway")), engine.onTick(now, true, true))
    }
}
