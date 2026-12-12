package com.breakbuddy.android.ui

import android.app.TimePickerDialog
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.provider.Settings as AndroidSettings
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.SegmentedButton
import androidx.compose.material3.SegmentedButtonDefaults
import androidx.compose.material3.SingleChoiceSegmentedButtonRow
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import com.breakbuddy.android.R
import com.breakbuddy.android.data.Settings
import com.breakbuddy.android.data.WorkHours
import java.util.Locale

@Composable
fun SettingsSection(
    loc: Context,
    hostContext: Context,
    settings: Settings,
    onUpdate: ((Settings) -> Settings) -> Unit,
) {
    Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
        SettingsCard(title = loc.getString(R.string.settings_reminders)) {
            StepperRow(
                label = loc.getString(R.string.settings_work_minutes),
                valueText = loc.getString(R.string.unit_min, settings.workMinutes),
                onMinus = { onUpdate { it.copy(workMinutes = (it.workMinutes - 5).coerceAtLeast(1)) } },
                onPlus = { onUpdate { it.copy(workMinutes = (it.workMinutes + 5).coerceAtMost(180)) } },
            )
            HorizontalDivider(color = MaterialTheme.colorScheme.outline.copy(alpha = 0.25f))
            StepperRow(
                label = loc.getString(R.string.settings_natural_break),
                valueText = loc.getString(R.string.unit_sec, settings.naturalBreakSec),
                onMinus = { onUpdate { it.copy(naturalBreakSec = (it.naturalBreakSec - 60).coerceAtLeast(30)) } },
                onPlus = { onUpdate { it.copy(naturalBreakSec = (it.naturalBreakSec + 60).coerceAtMost(3600)) } },
            )
            HorizontalDivider(color = MaterialTheme.colorScheme.outline.copy(alpha = 0.25f))
            SwitchSettingRow(
                label = loc.getString(R.string.settings_snooze),
                checked = settings.snoozeEnabled,
                onCheckedChange = { v -> onUpdate { it.copy(snoozeEnabled = v) } },
            )
            if (settings.snoozeEnabled) {
                HorizontalDivider(color = MaterialTheme.colorScheme.outline.copy(alpha = 0.25f))
                StepperRow(
                    label = loc.getString(R.string.settings_snooze_minutes),
                    valueText = loc.getString(R.string.unit_min, settings.snoozeMinutes),
                    onMinus = { onUpdate { it.copy(snoozeMinutes = (it.snoozeMinutes - 1).coerceAtLeast(1)) } },
                    onPlus = { onUpdate { it.copy(snoozeMinutes = (it.snoozeMinutes + 1).coerceAtMost(60)) } },
                )
            }
            HorizontalDivider(color = MaterialTheme.colorScheme.outline.copy(alpha = 0.25f))
            SwitchSettingRow(
                label = loc.getString(R.string.settings_sound),
                checked = settings.sound,
                onCheckedChange = { v -> onUpdate { it.copy(sound = v) } },
            )
            HorizontalDivider(color = MaterialTheme.colorScheme.outline.copy(alpha = 0.25f))
            SwitchSettingRow(
                label = loc.getString(R.string.settings_vibration),
                checked = settings.vibration,
                onCheckedChange = { v -> onUpdate { it.copy(vibration = v) } },
            )
        }

        SettingsCard(title = loc.getString(R.string.settings_schedule)) {
            SwitchSettingRow(
                label = loc.getString(R.string.settings_autostart),
                checked = settings.autostart,
                onCheckedChange = { v -> onUpdate { it.copy(autostart = v) } },
            )
            HorizontalDivider(color = MaterialTheme.colorScheme.outline.copy(alpha = 0.25f))
            SwitchSettingRow(
                label = loc.getString(R.string.settings_work_hours),
                checked = settings.workHoursEnabled,
                onCheckedChange = { v -> onUpdate { it.copy(workHoursEnabled = v) } },
            )
            if (settings.workHoursEnabled) {
                HorizontalDivider(color = MaterialTheme.colorScheme.outline.copy(alpha = 0.25f))
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(vertical = 8.dp),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text(
                        text = "${loc.getString(R.string.settings_start)} – ${loc.getString(R.string.settings_end)}",
                        style = MaterialTheme.typography.bodyMedium,
                    )
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        OutlinedButton(onClick = {
                            pickTime(hostContext, settings.workHoursStart) { hhmm ->
                                onUpdate { it.copy(workHoursStart = hhmm) }
                            }
                        }) {
                            Text(settings.workHoursStart)
                        }
                        OutlinedButton(onClick = {
                            pickTime(hostContext, settings.workHoursEnd) { hhmm ->
                                onUpdate { it.copy(workHoursEnd = hhmm) }
                            }
                        }) {
                            Text(settings.workHoursEnd)
                        }
                    }
                }
            }
        }

        SettingsCard(title = loc.getString(R.string.settings_appearance)) {
            ChoiceRow(
                label = loc.getString(R.string.settings_theme),
                options = listOf(
                    "system" to loc.getString(R.string.theme_system),
                    "light" to loc.getString(R.string.theme_light),
                    "dark" to loc.getString(R.string.theme_dark),
                ),
                selected = settings.theme,
                onSelect = { t -> onUpdate { it.copy(theme = t) } },
            )
            HorizontalDivider(color = MaterialTheme.colorScheme.outline.copy(alpha = 0.25f))
            ChoiceRow(
                label = loc.getString(R.string.settings_language),
                options = listOf(
                    "system" to loc.getString(R.string.lang_system),
                    "en" to loc.getString(R.string.lang_en),
                    "vi" to loc.getString(R.string.lang_vi),
                ),
                selected = settings.language,
                onSelect = { l -> onUpdate { it.copy(language = l) } },
            )
            HorizontalDivider(color = MaterialTheme.colorScheme.outline.copy(alpha = 0.25f))
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(vertical = 10.dp),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Column(modifier = Modifier.weight(1f).padding(end = 8.dp)) {
                    Text(
                        text = loc.getString(R.string.settings_battery_title),
                        style = MaterialTheme.typography.bodyMedium,
                    )
                    Text(
                        text = loc.getString(R.string.settings_battery_desc),
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
                OutlinedButton(onClick = { openBatterySettings(hostContext) }) {
                    Text(loc.getString(R.string.settings_battery_open))
                }
            }
        }

        Text(
            text = loc.getString(R.string.settings_instant),
            style = MaterialTheme.typography.bodySmall,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
            modifier = Modifier.padding(horizontal = 4.dp),
        )
    }
}

@Composable
private fun SettingsCard(
    title: String,
    content: @Composable ColumnScope.() -> Unit,
) {
    Card(
        shape = RoundedCornerShape(16.dp),
        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
        border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline.copy(alpha = 0.45f)),
        modifier = Modifier.fillMaxWidth(),
    ) {
        Column(modifier = Modifier.padding(horizontal = 16.dp, vertical = 12.dp)) {
            Text(
                text = title.uppercase(),
                style = MaterialTheme.typography.labelMedium,
                fontWeight = FontWeight.SemiBold,
                color = MaterialTheme.colorScheme.primary,
                modifier = Modifier.padding(bottom = 4.dp),
            )
            content()
        }
    }
}

@Composable
private fun SwitchSettingRow(
    label: String,
    checked: Boolean,
    onCheckedChange: (Boolean) -> Unit,
) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .padding(vertical = 6.dp),
        horizontalArrangement = Arrangement.SpaceBetween,
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(
            text = label,
            style = MaterialTheme.typography.bodyMedium,
            modifier = Modifier.weight(1f).padding(end = 12.dp),
        )
        Switch(checked = checked, onCheckedChange = onCheckedChange)
    }
}

@Composable
private fun StepperRow(
    label: String,
    valueText: String,
    onMinus: () -> Unit,
    onPlus: () -> Unit,
) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .padding(vertical = 4.dp),
        horizontalArrangement = Arrangement.SpaceBetween,
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(
            text = label,
            style = MaterialTheme.typography.bodyMedium,
            modifier = Modifier.weight(1f).padding(end = 8.dp),
        )
        Row(verticalAlignment = Alignment.CenterVertically) {
            TextButton(onClick = onMinus) { Text("−", fontWeight = FontWeight.Bold) }
            Text(
                text = valueText,
                style = MaterialTheme.typography.bodyMedium,
                fontWeight = FontWeight.SemiBold,
            )
            TextButton(onClick = onPlus) { Text("+", fontWeight = FontWeight.Bold) }
        }
    }
}

@Composable
private fun ChoiceRow(
    label: String,
    options: List<Pair<String, String>>,
    selected: String,
    onSelect: (String) -> Unit,
) {
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .padding(vertical = 8.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        Text(text = label, style = MaterialTheme.typography.bodyMedium)
        SingleChoiceSegmentedButtonRow(modifier = Modifier.fillMaxWidth()) {
            options.forEachIndexed { index, (value, title) ->
                SegmentedButton(
                    shape = SegmentedButtonDefaults.itemShape(index = index, count = options.size),
                    selected = selected == value,
                    onClick = { onSelect(value) },
                ) {
                    Text(title, maxLines = 1)
                }
            }
        }
    }
}

private fun pickTime(context: Context, initial: String, onPicked: (String) -> Unit) {
    val parsed = WorkHours.parseTime(initial)
    val hour = parsed?.hour ?: 9
    val min = parsed?.minute ?: 0
    TimePickerDialog(
        context,
        { _, h, m -> onPicked(String.format(Locale.US, "%02d:%02d", h, m)) },
        hour,
        min,
        true,
    ).show()
}

private fun openBatterySettings(context: Context) {
    val specific = Intent(AndroidSettings.ACTION_IGNORE_BATTERY_OPTIMIZATION_SETTINGS)
    val fallback = Intent(
        AndroidSettings.ACTION_APPLICATION_DETAILS_SETTINGS,
        Uri.fromParts("package", context.packageName, null),
    )
    runCatching { context.startActivity(specific) }.onFailure {
        runCatching { context.startActivity(fallback) }
    }
}
