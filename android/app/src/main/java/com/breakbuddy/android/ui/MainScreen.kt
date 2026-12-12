package com.breakbuddy.android.ui

import android.content.Context
import android.content.Intent
import android.net.Uri
import android.provider.Settings as AndroidSettings
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.breakbuddy.android.R
import com.breakbuddy.android.data.Settings
import com.breakbuddy.android.engine.EngineSnapshot
import com.breakbuddy.android.engine.EngineState
import com.breakbuddy.android.notify.LocaleHelper

@Composable
fun MainScreen(
    settings: Settings,
    snapshot: EngineSnapshot,
    hasNotificationPermission: Boolean,
    onRequestPermission: () -> Unit,
    onDone: () -> Unit,
    onSnooze: () -> Unit,
    onPause30: () -> Unit,
    onPause60: () -> Unit,
    onPauseTomorrow: () -> Unit,
    onResume: () -> Unit,
    onTestNotification: () -> Unit,
    onUpdateSettings: ((Settings) -> Settings) -> Unit,
) {
    val hostContext = LocalContext.current
    val loc = remember(hostContext, settings.language) {
        LocaleHelper.localizedContext(hostContext, settings.language)
    }

    Scaffold(
        containerColor = MaterialTheme.colorScheme.background,
    ) { innerPadding ->
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(innerPadding)
                .verticalScroll(rememberScrollState())
                .padding(horizontal = 16.dp, vertical = 14.dp),
            verticalArrangement = Arrangement.spacedBy(14.dp),
        ) {
            if (!hasNotificationPermission) {
                PermissionCard(
                    loc = loc,
                    hostContext = hostContext,
                    onRequest = onRequestPermission,
                )
            }

            HeroStatusCard(
                loc = loc,
                settings = settings,
                snapshot = snapshot,
                onDone = onDone,
                onSnooze = onSnooze,
                onPause30 = onPause30,
                onPause60 = onPause60,
                onPauseTomorrow = onPauseTomorrow,
                onResume = onResume,
                onTestNotification = onTestNotification,
            )

            SettingsSection(
                loc = loc,
                hostContext = hostContext,
                settings = settings,
                onUpdate = onUpdateSettings,
            )

            Spacer(modifier = Modifier.height(12.dp))
        }
    }
}

@Composable
private fun PermissionCard(
    loc: Context,
    hostContext: Context,
    onRequest: () -> Unit,
) {
    Card(
        shape = RoundedCornerShape(16.dp),
        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.primaryContainer),
        modifier = Modifier.fillMaxWidth(),
    ) {
        Column(
            modifier = Modifier.padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Text(
                text = loc.getString(R.string.perm_notify_title),
                style = MaterialTheme.typography.titleMedium,
                fontWeight = FontWeight.SemiBold,
                color = MaterialTheme.colorScheme.onPrimaryContainer,
            )
            Text(
                text = loc.getString(R.string.perm_notify_body),
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onPrimaryContainer,
            )
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                Button(onClick = onRequest) {
                    Text(loc.getString(R.string.perm_notify_grant))
                }
                OutlinedButton(onClick = {
                    val intent = Intent(AndroidSettings.ACTION_APP_NOTIFICATION_SETTINGS).apply {
                        putExtra(AndroidSettings.EXTRA_APP_PACKAGE, hostContext.packageName)
                    }
                    runCatching { hostContext.startActivity(intent) }.onFailure {
                        val details = Intent(
                            AndroidSettings.ACTION_APPLICATION_DETAILS_SETTINGS,
                            Uri.fromParts("package", hostContext.packageName, null),
                        )
                        runCatching { hostContext.startActivity(details) }
                    }
                }) {
                    Text(loc.getString(R.string.perm_notify_settings))
                }
            }
        }
    }
}

@Composable
private fun HeroStatusCard(
    loc: Context,
    settings: Settings,
    snapshot: EngineSnapshot,
    onDone: () -> Unit,
    onSnooze: () -> Unit,
    onPause30: () -> Unit,
    onPause60: () -> Unit,
    onPauseTomorrow: () -> Unit,
    onResume: () -> Unit,
    onTestNotification: () -> Unit,
) {
    val clock = LocaleHelper.formatMmSs(snapshot.remainingSec)
    val statusLabel = when (snapshot.state) {
        EngineState.REMINDING -> loc.getString(R.string.status_reminding)
        EngineState.PAUSED_MANUAL -> loc.getString(R.string.status_paused)
        EngineState.PAUSED_SCREEN_OFF -> loc.getString(R.string.status_paused_screen_off)
        EngineState.OUTSIDE_WORK_HOURS -> loc.getString(R.string.status_outside_hours)
        EngineState.SNOOZED -> loc.getString(R.string.status_snoozed, clock)
        EngineState.WORKING -> loc.getString(R.string.status_working, clock)
    }

    var pauseMenuOpen by remember { mutableStateOf(false) }

    Card(
        shape = RoundedCornerShape(20.dp),
        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
        border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline.copy(alpha = 0.45f)),
        modifier = Modifier.fillMaxWidth(),
    ) {
        Column(
            modifier = Modifier.padding(18.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(14.dp),
            ) {
                Surface(
                    shape = RoundedCornerShape(16.dp),
                    color = MaterialTheme.colorScheme.primaryContainer.copy(alpha = 0.65f),
                    modifier = Modifier.size(84.dp),
                ) {
                    Box(contentAlignment = Alignment.Center) {
                        Image(
                            painter = painterResource(id = R.drawable.ic_popcat_remind),
                            contentDescription = "Pop Cat",
                            modifier = Modifier.size(68.dp),
                        )
                    }
                }

                Column(
                    modifier = Modifier.weight(1f),
                    verticalArrangement = Arrangement.spacedBy(4.dp),
                ) {
                    Text(
                        text = loc.getString(R.string.app_name),
                        style = MaterialTheme.typography.titleLarge,
                        fontWeight = FontWeight.Bold,
                    )
                    Text(
                        text = statusLabel,
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.primary,
                        fontWeight = FontWeight.Medium,
                    )
                    Text(
                        text = clock,
                        fontSize = 32.sp,
                        fontWeight = FontWeight.Bold,
                        color = MaterialTheme.colorScheme.onSurface,
                    )
                }
            }

            LinearProgressIndicator(
                progress = { snapshot.progress },
                modifier = Modifier
                    .fillMaxWidth()
                    .height(8.dp)
                    .clip(RoundedCornerShape(4.dp)),
            )

            if (snapshot.state == EngineState.REMINDING || snapshot.state == EngineState.SNOOZED) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    Button(
                        onClick = onDone,
                        modifier = Modifier.weight(1f),
                    ) {
                        Text(loc.getString(R.string.remind_done))
                    }
                    if (snapshot.state == EngineState.REMINDING && settings.snoozeEnabled) {
                        OutlinedButton(onClick = onSnooze) {
                            Text(loc.getString(R.string.remind_snooze, settings.snoozeMinutes))
                        }
                    }
                }
            }

            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                if (snapshot.state == EngineState.PAUSED_MANUAL) {
                    Button(onClick = onResume, modifier = Modifier.weight(1f)) {
                        Text(loc.getString(R.string.action_resume))
                    }
                } else {
                    Box(modifier = Modifier.weight(1f)) {
                        OutlinedButton(
                            onClick = { pauseMenuOpen = true },
                            modifier = Modifier.fillMaxWidth(),
                        ) {
                            Text(loc.getString(R.string.action_pause_30))
                        }
                        DropdownMenu(
                            expanded = pauseMenuOpen,
                            onDismissRequest = { pauseMenuOpen = false },
                        ) {
                            DropdownMenuItem(
                                text = { Text(loc.getString(R.string.action_pause_30)) },
                                onClick = {
                                    pauseMenuOpen = false
                                    onPause30()
                                },
                            )
                            DropdownMenuItem(
                                text = { Text(loc.getString(R.string.action_pause_60)) },
                                onClick = {
                                    pauseMenuOpen = false
                                    onPause60()
                                },
                            )
                            DropdownMenuItem(
                                text = { Text(loc.getString(R.string.action_pause_tomorrow)) },
                                onClick = {
                                    pauseMenuOpen = false
                                    onPauseTomorrow()
                                },
                            )
                        }
                    }
                }

                TextButton(onClick = onTestNotification) {
                    Text(loc.getString(R.string.action_test_notify))
                }
            }
        }
    }
}
