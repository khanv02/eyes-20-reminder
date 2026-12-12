package com.breakbuddy.android.engine

enum class EngineState {
    WORKING,
    PAUSED_SCREEN_OFF,
    PAUSED_MANUAL,
    OUTSIDE_WORK_HOURS,
    REMINDING,
    SNOOZED,
}

sealed interface EngineEffect {
    data class ShowReminder(val tipKey: String) : EngineEffect
    data class Nudge(val tipKey: String) : EngineEffect
    data object DismissReminder : EngineEffect
}

data class EngineSnapshot(
    val state: EngineState,
    val activeSec: Long,
    val remainingSec: Long,
    val progress: Float,
    val tipKey: String?,
)

/**
 * Pure Kotlin state machine for screen-on active time tracking.
 *
 * Uses monotonic millisecond timestamps (e.g. `SystemClock.elapsedRealtime()`)
 * and keeps zero Android dependencies so every transition can be unit-tested on the JVM.
 */
class TimerEngine(
    private var config: EngineConfig = EngineConfig(),
    initialElapsedMs: Long = 0L,
) {
    private var state: EngineState = EngineState.WORKING
    private var activeSec: Long = 0L
    private var lastTickMs: Long? = initialElapsedMs
    private var screenOffAtMs: Long? = null
    private var manualPauseUntilMs: Long? = null
    private var snoozeUntilMs: Long? = null
    private var remindedAtMs: Long? = null
    private var lastNudgeAtMs: Long? = null
    private var currentTip: String? = null
    private var tipIndex: Int = 0

    fun updateConfig(newConfig: EngineConfig) {
        config = newConfig
    }

    fun onScreenOff(nowElapsedMs: Long) {
        if (screenOffAtMs == null) {
            screenOffAtMs = nowElapsedMs
        }
        lastTickMs = null
        if (state == EngineState.WORKING) {
            state = EngineState.PAUSED_SCREEN_OFF
        }
    }

    /**
     * Checks whether an ongoing screen-off period has exceeded [EngineConfig.naturalBreakSec].
     * Used if a background alarm checks whether a sticky reminder can auto-dismiss while the phone rests.
     */
    fun checkScreenOffNaturalBreak(nowElapsedMs: Long): List<EngineEffect> {
        val offAt = screenOffAtMs ?: return emptyList()
        val awaySec = ((nowElapsedMs - offAt) / 1000L).coerceAtLeast(0L)
        if (awaySec < config.naturalBreakSec) return emptyList()

        val effects = mutableListOf<EngineEffect>()
        activeSec = 0L
        if (state == EngineState.REMINDING || state == EngineState.SNOOZED) {
            clearReminderFields()
            effects += EngineEffect.DismissReminder
        }
        if (state != EngineState.PAUSED_MANUAL) {
            state = EngineState.PAUSED_SCREEN_OFF
        }
        return effects
    }

    fun onTick(
        nowElapsedMs: Long,
        isUnlocked: Boolean,
        insideWorkHours: Boolean,
    ): List<EngineEffect> {
        val effects = mutableListOf<EngineEffect>()

        // 1. Expire timed manual pauses (e.g. 30m, 1h, until tomorrow).
        val pauseUntil = manualPauseUntilMs
        if (state == EngineState.PAUSED_MANUAL && pauseUntil != null && nowElapsedMs >= pauseUntil) {
            manualPauseUntilMs = null
            state = if (!isUnlocked) {
                EngineState.PAUSED_SCREEN_OFF
            } else if (!insideWorkHours) {
                EngineState.OUTSIDE_WORK_HOURS
            } else {
                EngineState.WORKING
            }
            lastTickMs = nowElapsedMs
        }

        // 2. Screen OFF or locked: suspend counting immediately.
        if (!isUnlocked) {
            if (screenOffAtMs == null) {
                screenOffAtMs = nowElapsedMs
            }
            lastTickMs = null
            if (state == EngineState.WORKING) {
                state = EngineState.PAUSED_SCREEN_OFF
            }
            return effects
        }

        // 3. Reconcile screen-off duration on unlock.
        val offAt = screenOffAtMs
        if (offAt != null) {
            screenOffAtMs = null
            val awayMs = (nowElapsedMs - offAt).coerceAtLeast(0L)
            val awaySec = awayMs / 1000L
            if (awaySec >= config.naturalBreakSec) {
                activeSec = 0L
                if (state == EngineState.REMINDING || state == EngineState.SNOOZED) {
                    clearReminderFields()
                    effects += EngineEffect.DismissReminder
                }
                if (state != EngineState.PAUSED_MANUAL) {
                    state = if (insideWorkHours) EngineState.WORKING else EngineState.OUTSIDE_WORK_HOURS
                }
            } else {
                // Freeze snooze/nudge deadlines during short screen-off periods so they
                // only count unlocked screen-on time.
                if (state == EngineState.SNOOZED) {
                    snoozeUntilMs = snoozeUntilMs?.plus(awayMs)
                } else if (state == EngineState.REMINDING) {
                    remindedAtMs = remindedAtMs?.plus(awayMs)
                    lastNudgeAtMs = lastNudgeAtMs?.plus(awayMs)
                } else if (state == EngineState.PAUSED_SCREEN_OFF) {
                    state = if (insideWorkHours) EngineState.WORKING else EngineState.OUTSIDE_WORK_HOURS
                }
            }
            lastTickMs = nowElapsedMs
            if (state != EngineState.SNOOZED && state != EngineState.REMINDING) {
                return effects
            }
        }

        // 4. Manual pause freezes everything else while active.
        if (state == EngineState.PAUSED_MANUAL) {
            return effects
        }

        // 5. Work-hours gate: suppress reminders outside configured window.
        if (!insideWorkHours) {
            if (state == EngineState.REMINDING || state == EngineState.SNOOZED) {
                clearReminderFields()
                activeSec = 0L
                effects += EngineEffect.DismissReminder
            }
            state = EngineState.OUTSIDE_WORK_HOURS
            lastTickMs = nowElapsedMs
            return effects
        }

        if (state == EngineState.OUTSIDE_WORK_HOURS || state == EngineState.PAUSED_SCREEN_OFF) {
            state = EngineState.WORKING
            lastTickMs = nowElapsedMs
            return effects
        }

        // 6. Active unlocked screen-on counting / snooze / nudge.
        when (state) {
            EngineState.WORKING -> {
                val prev = lastTickMs
                val deltaSec = if (prev == null) {
                    lastTickMs = nowElapsedMs
                    1L
                } else {
                    val rawSec = (nowElapsedMs - prev).coerceAtLeast(0L) / 1000L
                    if (rawSec > MAX_TICK_DELTA_SEC) {
                        lastTickMs = nowElapsedMs
                        MAX_TICK_DELTA_SEC
                    } else {
                        // Preserve sub-second remainder so OS timer jitter never drifts slow.
                        lastTickMs = prev + rawSec * 1000L
                        rawSec
                    }
                }
                activeSec += deltaSec
                if (activeSec >= config.workSec) {
                    triggerReminder(nowElapsedMs, effects)
                }
            }

            EngineState.SNOOZED -> {
                lastTickMs = nowElapsedMs
                val until = snoozeUntilMs
                if (until != null && nowElapsedMs >= until) {
                    snoozeUntilMs = null
                    triggerReminder(nowElapsedMs, effects)
                }
            }

            EngineState.REMINDING -> {
                lastTickMs = nowElapsedMs
                val remindedAt = remindedAtMs
                if (remindedAt != null) {
                    val sinceRemind = nowElapsedMs - remindedAt
                    val sinceLastNudge = lastNudgeAtMs?.let { nowElapsedMs - it } ?: Long.MAX_VALUE
                    if (sinceRemind >= NUDGE_FIRST_MS && sinceLastNudge >= NUDGE_REPEAT_MS) {
                        lastNudgeAtMs = nowElapsedMs
                        effects += EngineEffect.Nudge(currentTip ?: TIPS[0])
                    }
                }
            }

            EngineState.PAUSED_SCREEN_OFF,
            EngineState.PAUSED_MANUAL,
            EngineState.OUTSIDE_WORK_HOURS -> Unit
        }

        return effects
    }

    fun completeBreak(nowElapsedMs: Long, isUnlocked: Boolean = true, insideWorkHours: Boolean = true): List<EngineEffect> {
        val hadReminder = state == EngineState.REMINDING || state == EngineState.SNOOZED
        clearReminderFields()
        activeSec = 0L
        lastTickMs = nowElapsedMs
        state = if (!isUnlocked) {
            EngineState.PAUSED_SCREEN_OFF
        } else if (!insideWorkHours) {
            EngineState.OUTSIDE_WORK_HOURS
        } else {
            EngineState.WORKING
        }
        return if (hadReminder) listOf(EngineEffect.DismissReminder) else emptyList()
    }

    fun snooze(nowElapsedMs: Long): List<EngineEffect> {
        if (!config.snoozeEnabled || state != EngineState.REMINDING) return emptyList()
        state = EngineState.SNOOZED
        snoozeUntilMs = nowElapsedMs + config.snoozeSec * 1000L
        remindedAtMs = null
        lastNudgeAtMs = null
        return listOf(EngineEffect.DismissReminder)
    }

    fun pauseManual(nowElapsedMs: Long, durationMs: Long?): List<EngineEffect> {
        val effects = mutableListOf<EngineEffect>()
        if (state == EngineState.REMINDING || state == EngineState.SNOOZED) {
            clearReminderFields()
            activeSec = 0L
            effects += EngineEffect.DismissReminder
        }
        state = EngineState.PAUSED_MANUAL
        manualPauseUntilMs = durationMs?.let { nowElapsedMs + it.coerceAtLeast(1_000L) }
        lastTickMs = null
        return effects
    }

    fun resumeManual(nowElapsedMs: Long, isUnlocked: Boolean, insideWorkHours: Boolean) {
        if (state != EngineState.PAUSED_MANUAL) return
        manualPauseUntilMs = null
        lastTickMs = nowElapsedMs
        state = if (!isUnlocked) {
            EngineState.PAUSED_SCREEN_OFF
        } else if (!insideWorkHours) {
            EngineState.OUTSIDE_WORK_HOURS
        } else {
            EngineState.WORKING
        }
    }

    fun snapshot(nowElapsedMs: Long = 0L): EngineSnapshot {
        val remaining = when (state) {
            EngineState.REMINDING -> 0L
            EngineState.SNOOZED -> snoozeUntilMs?.let { ((it - nowElapsedMs).coerceAtLeast(0L) + 999L) / 1000L } ?: 0L
            else -> (config.workSec - activeSec).coerceAtLeast(0L)
        }
        val progress = when (state) {
            EngineState.REMINDING -> 1f
            EngineState.SNOOZED -> 1f
            else -> if (config.workSec <= 0L) 0f else (activeSec.toFloat() / config.workSec.toFloat()).coerceIn(0f, 1f)
        }
        return EngineSnapshot(
            state = state,
            activeSec = activeSec,
            remainingSec = remaining,
            progress = progress,
            tipKey = currentTip,
        )
    }

    private fun triggerReminder(nowElapsedMs: Long, effects: MutableList<EngineEffect>) {
        state = EngineState.REMINDING
        val tip = currentTip ?: TIPS[tipIndex % TIPS.size].also { tipIndex++ }
        currentTip = tip
        remindedAtMs = nowElapsedMs
        lastNudgeAtMs = null
        effects += EngineEffect.ShowReminder(tip)
    }

    private fun clearReminderFields() {
        snoozeUntilMs = null
        remindedAtMs = null
        lastNudgeAtMs = null
        currentTip = null
    }

    companion object {
        val TIPS = listOf("lookAway", "stretch", "water", "shoulders")
        const val NUDGE_FIRST_MS = 120_000L
        const val NUDGE_REPEAT_MS = 300_000L
        const val MAX_TICK_DELTA_SEC = 5L
    }
}
