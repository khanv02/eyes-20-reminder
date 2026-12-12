package com.breakbuddy.android.engine

data class EngineConfig(
    val workSec: Long = 20L * 60L,
    val naturalBreakSec: Long = 5L * 60L,
    val snoozeEnabled: Boolean = true,
    val snoozeSec: Long = 5L * 60L,
)
