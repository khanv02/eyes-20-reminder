package com.breakbuddy.android.notify

import android.content.Context
import android.content.res.Configuration
import java.util.Locale

object LocaleHelper {
    fun localizedContext(base: Context, language: String): Context {
        val locale = when (language) {
            "en" -> Locale.ENGLISH
            "vi" -> Locale("vi")
            else -> return base
        }
        val config = Configuration(base.resources.configuration)
        config.setLocale(locale)
        return base.createConfigurationContext(config)
    }

    fun formatMmSs(totalSec: Long): String {
        val safe = totalSec.coerceAtLeast(0L)
        val m = safe / 60L
        val s = safe % 60L
        return String.format(Locale.US, "%02d:%02d", m, s)
    }
}
