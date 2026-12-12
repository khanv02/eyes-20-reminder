package com.breakbuddy.android.ui

import android.Manifest
import android.os.Build
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts
import androidx.activity.viewModels
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import com.breakbuddy.android.notify.NotificationHelper
import com.breakbuddy.android.service.BreakBuddyService

class MainActivity : ComponentActivity() {

    private val viewModel: MainViewModel by viewModels()
    private var hasNotifyPermission by mutableStateOf(false)

    private val permissionLauncher = registerForActivityResult(
        ActivityResultContracts.RequestPermission(),
    ) { granted ->
        hasNotifyPermission = granted || NotificationHelper.hasNotificationPermission(this)
        if (hasNotifyPermission) {
            BreakBuddyService.start(this)
        }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        refreshPermissionAndService()

        setContent {
            val settings by viewModel.settings.collectAsState()
            val snapshot by viewModel.snapshot.collectAsState()

            BreakBuddyTheme(themeMode = settings.theme) {
                MainScreen(
                    settings = settings,
                    snapshot = snapshot,
                    hasNotificationPermission = hasNotifyPermission,
                    onRequestPermission = { requestNotificationPermission() },
                    onDone = viewModel::done,
                    onSnooze = viewModel::snooze,
                    onPause30 = viewModel::pause30,
                    onPause60 = viewModel::pause60,
                    onPauseTomorrow = viewModel::pauseTomorrow,
                    onResume = viewModel::resume,
                    onTestNotification = {
                        if (hasNotifyPermission) {
                            viewModel.testReminder()
                        } else {
                            requestNotificationPermission()
                        }
                    },
                    onUpdateSettings = viewModel::updateSettings,
                )
            }
        }
    }

    override fun onResume() {
        super.onResume()
        refreshPermissionAndService()
    }

    private fun refreshPermissionAndService() {
        hasNotifyPermission = NotificationHelper.hasNotificationPermission(this)
        if (hasNotifyPermission) {
            BreakBuddyService.start(this)
        }
    }

    private fun requestNotificationPermission() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            permissionLauncher.launch(Manifest.permission.POST_NOTIFICATIONS)
        }
    }
}
