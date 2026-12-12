# BreakBuddy Android Native — Product & Technical Specification

> Audience: coding agents and Android developers implementing the mobile companion.
> Platform: Android 8.0+ (API 26+, targetSdk 35). Spec version: 1.0
> Companion desktop spec: [BreakBuddy_SPEC.md](BreakBuddy_SPEC.md)

## 1. Summary

BreakBuddy Android is a lightweight, offline-only Android app that tracks **unlocked screen-on time** in the background and fires a standard **Heads-up Notification** with a pixel-art **Pop Cat** icon after **20 minutes** of continuous phone use. The reminder stays pinned until the user taps **Done** (or **+5 min** snooze), or puts the phone down long enough for a natural break (default 5 minutes with the screen off).

### Goals

- **Zero-friction reminder:** Uses standard Android notifications with direct action buttons (`Done` / `+5 min`) — no floating overlay permission (`SYSTEM_ALERT_WINDOW`) and no special accessibility/usage-stats permissions.
- **Battery-friendly:** Runs a lightweight `ForegroundService` only when active; suspends tick work immediately when the screen turns off so background CPU stays near 0%.
- **Reliable across screen off & reboot:** Uses a monotonic clock (`SystemClock.elapsedRealtime()`) and resumes automatically on device boot (`BOOT_COMPLETED`).
- **Private & offline:** Reads screen interactive/lock state only. Zero network calls, zero `INTERNET` permission, zero analytics.

### Non-Goals (v1)

- Pomodoro mode (focus/short/long cycles).
- 7-day Stats screen, SQLite/Room session database, streaks.
- Floating screen-overlay cat / Messenger-style bubble (`SYSTEM_ALERT_WINDOW`).
- Home screen widgets or Quick Settings tile.
- Cloud sync, accounts, or desktop-to-phone pairing.

---

## 2. Tech Stack & Permissions

| Layer | Choice | Notes |
|---|---|---|
| Language | **Kotlin** (2.x) | Standard Android native |
| UI | **Jetpack Compose + Material 3** | Single clean screen; light/dark/system theme |
| Build system | **Gradle Kotlin DSL** (`.kts`) | Project root at `android/` inside this repo |
| SDK levels | `minSdk = 26` (Android 8.0), `targetSdk = 35` (Android 15) | Notification channels supported natively from API 26 |
| Persistence | **Jetpack DataStore (Preferences)** | Typed settings + tiny runtime checkpoint (optional pause/active survival) |
| Concurrency | **Kotlin Coroutines & `StateFlow`** | Drives 1 Hz UI/notification updates only while screen is ON & unlocked |
| Background engine | **Android `ForegroundService`** (`specialUse`) | Keeps screen-on timer alive without OEM premature kills |
| Monotonic clock | `SystemClock.elapsedRealtime()` | Immune to wall-clock / timezone changes; injectable `() -> Long` in unit tests |
| Unit testing | **JUnit 4/5** + `kotlinx-coroutines-test` | Pure-JVM tests for `TimerEngine` state machine & edge cases |

### Android Manifest Permissions (Minimal)

| Permission | Why needed |
|---|---|
| `android.permission.POST_NOTIFICATIONS` | Required on Android 13+ (API 33+) to show status & reminder notifications |
| `android.permission.FOREGROUND_SERVICE` | Required for the lightweight timer foreground service |
| `android.permission.FOREGROUND_SERVICE_SPECIAL_USE` | Required on Android 14+ (API 34+) with `<property android:name="android.app.PROPERTY_SPECIAL_USE_FGS_SUBTYPE" .../>` |
| `android.permission.RECEIVE_BOOT_COMPLETED` | Restore timer service automatically when device boots (when `autostart = true`) |
| `android.permission.VIBRATE` | Optional gentle vibration on reminder and rate-limited nudge |

**Explicitly forbidden permissions (v1):** `INTERNET`, `SYSTEM_ALERT_WINDOW`, `PACKAGE_USAGE_STATS`, `ACCESS_FINE_LOCATION`, `READ_PHONE_STATE`.

---

## 3. Architecture & Package Layout (`android/`)

```text
┌─────────────────────────── BreakBuddy Android App ───────────────────────────┐
│ Service & Receivers (owns ALL timing logic, runs independently of Activity)  │
│   ├─ BreakBuddyService      ForegroundService: 1 Hz loop ONLY while unlocked │
│   ├─ ScreenStateReceiver    SCREEN_ON / USER_PRESENT / SCREEN_OFF events     │
│   ├─ NotificationActionReceiver  Handles "Done", "+5m", "Pause", "Resume"    │
│   ├─ BootReceiver           Starts service after BOOT_COMPLETED if enabled   │
│   ├─ TimerEngine            Pure Kotlin state machine (unit-tested in JVM)   │
│   ├─ SettingsRepository     DataStore Preferences (settings + work hours)    │
│   └─ NotificationHelper     Channels, Pop Cat small/large icons, actions     │
│                                  ▲ StateFlow / Intent ▼                      │
│ Compose UI (MainActivity — opened on demand from launcher or notification)   │
│   ├─ MainScreen             Pop Cat SVG preview, live timer, Pause/Resume    │
│   ├─ PermissionCard         Android 13+ notification & OEM battery prompts   │
│   └─ SettingsSection        Instant-apply toggles, work-hours & durations    │
└──────────────────────────────────────────────────────────────────────────────┘
```

### Project Layout

```text
android/
├─ build.gradle.kts
├─ settings.gradle.kts
├─ gradle.properties
└─ app/
   ├─ build.gradle.kts
   └─ src/
      ├─ main/
      │  ├─ AndroidManifest.xml
      │  ├─ java/com/breakbuddy/android/
      │  │  ├─ BreakBuddyApp.kt
      │  │  ├─ engine/
      │  │  │  ├─ TimerEngine.kt
      │  │  │  └─ EngineConfig.kt
      │  │  ├─ data/
      │  │  │  ├─ Settings.kt
      │  │  │  └─ SettingsRepository.kt
      │  │  ├─ notify/
      │  │  │  └─ NotificationHelper.kt
      │  │  ├─ service/
      │  │  │  ├─ BreakBuddyService.kt
      │  │  │  ├─ ScreenStateReceiver.kt
      │  │  │  ├─ NotificationActionReceiver.kt
      │  │  │  └─ BootReceiver.kt
      │  │  └─ ui/
      │  │     ├─ MainActivity.kt
      │  │     ├─ MainViewModel.kt
      │  │     ├─ MainScreen.kt
      │  │     ├─ SettingsSection.kt
      │  │     └─ Theme.kt
      │  └─ res/
      │     ├─ drawable/
      │     │  ├─ ic_popcat_remind.xml      # Full-color 40x40 pixel Pop Cat VectorDrawable
      │     │  └─ ic_stat_popcat.xml        # Monochrome 24dp status-bar Pop Cat VectorDrawable
      │     ├─ mipmap-anydpi-v26/
      │     │  └─ ic_launcher.xml           # Adaptive launcher icon
      │     ├─ values/strings.xml           # English default strings
      │     └─ values-vi/strings.xml        # Vietnamese strings
      └─ test/java/com/breakbuddy/android/
         ├─ engine/TimerEngineTest.kt
         └─ data/SettingsTest.kt
```

---

## 4. Functional Requirements

### 4.1 Screen-On Active Timer

| ID | Requirement |
|---|---|
| F1 | Timer service starts when the user opens the app (and on boot if `autostart = true`). |
| F2 | Timer advances **only while the screen is interactive and unlocked** (`PowerManager.isInteractive && !KeyguardManager.isKeyguardLocked`) and inside configured `workHours`. |
| F3 | When the screen turns OFF or locks (`ACTION_SCREEN_OFF`), counting **pauses immediately** and records `screenOffAtElapsedMs`. No 1 Hz loop runs while the screen is OFF. |
| F4 | When the screen unlocks again (`ACTION_USER_PRESENT` / `ACTION_SCREEN_ON` when unlocked), compute `awaySec = (nowMs - screenOffAtElapsedMs) / 1000`. If `awaySec >= naturalBreakSec` (default `300`), reset `activeSec = 0` and clear any active reminder/snooze. |
| F5 | When `activeSec >= workMinutes * 60` (default `20 * 60 = 1200`), transition to `Reminding`, pick the next rotating break tip (`lookAway`, `stretch`, `water`, `shoulders`), and post the Pop Cat reminder notification. |
| F6 | Manual pause (`30 min`, `1 hour`, or `until tomorrow`) freezes counting until resumed or expiry; resuming after an active reminder resets `activeSec = 0`. |

### 4.2 Pop Cat Reminder & Ongoing Status Notifications

| ID | Requirement |
|---|---|
| N1 | Two distinct `NotificationChannel`s created on app startup: `timer_status` (`IMPORTANCE_LOW`, silent, no badge, no sound/vibration) and `reminder_alert` (`IMPORTANCE_HIGH`, heads-up banner, sound + vibration). |
| N2 | Ongoing status notification (`id = 1001`, channel `timer_status`) uses `ic_stat_popcat` (`24dp` monochrome), shows remaining time (e.g. `Break in 14:20` / `Paused` / `Outside work hours`) and a single toggle action (`Pause 30m` or `Resume`), and opens `MainActivity` on tap. |
| N3 | Reminder notification (`id = 1002`, channel `reminder_alert`) displays: **small icon** `ic_stat_popcat`, **large icon** rendered from `ic_popcat_remind` (`96×96 px` crisp nearest-neighbor bitmap), title (`You've been looking at your phone for 20 minutes`), body (rotating tip), and action buttons: primary **`Done`** and secondary **`+5 min`** (when `snoozeEnabled = true`). |
| N4 | Reminder notification is **sticky** (`setOngoing(true)`, `setAutoCancel(false)`) so swiping it away does not silently drop an unacknowledged break. |
| N5 | Tapping **`Done`** broadcasts to `NotificationActionReceiver`, cancels notification `1002`, resets `activeSec = 0`, and returns engine to `Working`. |
| N6 | Tapping **`+5 min`** broadcasts to `NotificationActionReceiver`, cancels notification `1002`, enters `Snoozed` for `snoozeMinutes` (default 5 min), and re-posts the reminder when elapsed (while unlocked/screen-on). |
| N7 | **Rate-limited nudge:** While `Reminding` and screen stays ON & unlocked, if unacknowledged after **2 minutes**, re-alert gently (sound/vibration per settings) and repeat at most every **5 minutes** (`setOnlyAlertOnce(false)` only on nudge triggers; status updates never re-alert). |
| N8 | **Natural-break auto-dismiss:** If the user turns the screen OFF for `>= naturalBreakSec` (e.g. locks phone and puts it down for 5 minutes) while `Reminding` or `Snoozed`, cancel notification `1002` automatically and reset `activeSec = 0`. |

### 4.3 Settings & Work Hours

| ID | Requirement |
|---|---|
| S1 | All settings changes apply immediately via `SettingsRepository` (`DataStore`) without a Save button, updating `BreakBuddyService` via reactive `Flow`. |
| S2 | `workHours` (`null` or `start..end` `HH:mm`): outside work hours, notifications do not fire, the ongoing notification shows `Outside work hours`, and active time does not trigger reminders. Supports overnight windows (`start > end`) and full-day (`start == end`). |
| S3 | Android 13+ (`API >= 33`): if `POST_NOTIFICATIONS` is not granted, `MainScreen` shows an inline permission banner with a one-tap request button (or deep link to App Notification Settings if permanently denied). |

### 4.4 Boot & Lifecycle

| ID | Requirement |
|---|---|
| B1 | `BootReceiver` listens for `android.intent.action.BOOT_COMPLETED` and `android.intent.action.MY_PACKAGE_REPLACED`. If `autostart == true`, starts `BreakBuddyService` via `startForegroundService()`. |
| B2 | `BreakBuddyService` returns `START_STICKY` so the OS restarts it if reclaimed under extreme memory pressure. |

---

## 5. State Machine & Edge Cases

```mermaid
stateDiagram-v2
    [*] --> Working: service starts (unlocked & in workHours)
    Working --> PausedScreenOff: screen off / locked
    PausedScreenOff --> Working: unlocked & away < naturalBreakSec
    PausedScreenOff --> Working: unlocked & away >= naturalBreakSec (reset active = 0)
    Working --> PausedManual: user taps Pause (30m / 1h / tomorrow)
    PausedManual --> Working: user taps Resume or pause expires
    Working --> OutsideWorkHours: outside workHours window
    OutsideWorkHours --> Working: inside workHours window (reset if away >= naturalBreakSec)
    Working --> Reminding: activeSec >= workMinutes * 60
    Reminding --> Working: tap Done (reset active = 0)
    Reminding --> Snoozed: tap +5 min
    Reminding --> Working: screen off >= naturalBreakSec (auto-dismiss & reset)
    Snoozed --> Reminding: snooze elapsed (screen unlocked)
    Snoozed --> Working: screen off >= naturalBreakSec (reset)
```

### Engine Tick Logic (Pseudocode)

```kotlin
// Called every 1s ONLY while screen is ON + unlocked; also reconciled on SCREEN_OFF / USER_PRESENT.
fun onTick(nowElapsedMs: Long, isUnlocked: Boolean, insideWorkHours: Boolean): List<Effect> {
    // 1. Check manual pause expiry
    // 2. If !isUnlocked -> record screenOffAtMs if unset, return empty
    // 3. On unlock transition -> compute awaySec = (nowElapsedMs - screenOffAtMs) / 1000
    //    if awaySec >= config.naturalBreakSec -> reset activeSec = 0, cancel Reminding/Snoozed
    // 4. If !insideWorkHours -> state = OutsideWorkHours; if Reminding/Snoozed dismiss & reset
    // 5. If state == Working -> increment activeSec by bounded delta (1..5s)
    //    if activeSec >= config.workSec -> state = Reminding, emit Effect.ShowReminder
    // 6. If state == Snoozed && nowElapsedMs >= snoozeUntilMs -> state = Reminding, emit Effect.ShowReminder
    // 7. If state == Reminding && unacknowledged >= 120s && sinceLastNudge >= 300s -> emit Effect.Nudge
}
```

### Edge Cases

- **Screen-off power saving:** When `ACTION_SCREEN_OFF` arrives, `BreakBuddyService` cancels its coroutine ticker job immediately and records `screenOffAtElapsedMs` (and schedules a one-shot `AlarmManager` or evaluates elapsed off-time when `ACTION_SCREEN_ON` / `ACTION_USER_PRESENT` fires). Note: evaluating `awaySec` on `ACTION_USER_PRESENT` uses zero wakeups while the phone sits in a pocket, and optionally scheduling a single non-exact check if `Reminding` was active lets the sticky reminder clear right after `naturalBreakSec` even before the user wakes the phone.
- **Doze / Deep Sleep:** Because `SystemClock.elapsedRealtime()` includes deep sleep, `awaySec` after waking the phone from Doze is exact and automatically triggers `naturalBreakSec` reset.
- **Manual pause during `Reminding` / `Snoozed`:** Clears the active reminder notification and resets `activeSec = 0` so resuming later never re-fires immediately.
- **Pause until tomorrow:** Uses `LocalDate.now().plusDays(1).atStartOfDay(ZoneId.systemDefault())` converted to monotonic offset via wall-clock delta clamped to `[1 min, 24h]`, matching desktop `duration_until_tomorrow`.
- **No double reminder on rapid unlock/lock:** `BreakBuddyService` registers `ScreenStateReceiver` dynamically for `SCREEN_ON`, `SCREEN_OFF`, and `USER_PRESENT`, and reconciles against `PowerManager.isInteractive && !KeyguardManager.isKeyguardLocked` to stay idempotent.
- **OEM Battery Optimization:** On Xiaomi (MIUI/HyperOS), Oppo/Realme (ColorOS), Vivo, or Samsung, aggressive battery savers may kill background services. The Settings screen provides an optional, honest **"Battery optimization / Keep running smoothly"** row opening `Settings.ACTION_IGNORE_BATTERY_OPTIMIZATION_SETTINGS` (no forced dialog loops).

---

## 6. Pop Cat Pixel SVG & Icon Spec

Two source-of-truth SVG files live in [`docs/android/`](docs/android/):

| File | Grid | Purpose | Android Resource |
|---|---|---|---|
| [popcat-remind.svg](docs/android/popcat-remind.svg) | `40×40` | Full-color pixel Pop Cat faithful to reference (cocoa-brown/white fur, pink inner ears & nose, squinting eyes, wide shaded "O" mouth) | `res/drawable/ic_popcat_remind.xml` (used in `Notification.Builder.setLargeIcon()` as a crisp `120×120` nearest-neighbor `Bitmap`, in Compose UI, and as adaptive launcher foreground) |
| [popcat-status.svg](docs/android/popcat-status.svg) | `24×24` | Pure `#FFFFFF` silhouette with transparent cutouts for squinting eyes and open "O" mouth | `res/drawable/ic_stat_popcat.xml` (monochrome `24dp` vector used for `Notification.Builder.setSmallIcon()`) |

**Android icon rules:**
- `setSmallIcon(R.drawable.ic_stat_popcat)` **must** remain strictly monochrome (`#FFFFFF` on transparent) because Android status bars mask RGB channels to alpha-only; using a colored icon there turns into a solid white square.
- When converting `ic_popcat_remind.xml` to a `Bitmap` for `setLargeIcon()`, draw onto a `96×96` (or `128×128`) ARGB_8888 `Canvas` with `isFilterBitmap = false` / `isAntiAlias = false` so pixel edges remain razor-sharp.

---

## 7. Data Model (`DataStore Preferences`)

| Key | Type | Default | Clamping / Notes |
|---|---|---|---|
| `work_minutes` | `Int` | `20` | `1..180` |
| `natural_break_sec` | `Int` | `300` | `30..3600` (5 min default screen-off reset) |
| `snooze_enabled` | `Boolean` | `true` | Shows `+5 min` action on reminder |
| `snooze_minutes` | `Int` | `5` | `1..60` |
| `sound` | `Boolean` | `true` | Uses default notification sound on `reminder_alert` |
| `vibration` | `Boolean` | `true` | Gentle vibration pattern on reminder & nudge |
| `autostart` | `Boolean` | `true` | Controls `BootReceiver` startup behavior |
| `work_hours_enabled` | `Boolean` | `false` | Enables `work_hours_start..work_hours_end` |
| `work_hours_start` | `String` | `"09:00"` | `HH:mm` |
| `work_hours_end` | `String` | `"18:00"` | `HH:mm` |
| `language` | `String` | `"system"` | `"system"` \| `"en"` \| `"vi"` |
| `theme` | `String` | `"system"` | `"system"` \| `"light"` \| `"dark"` |

---

## 8. UI / UX Spec (Single Compose Screen)

- **Top Hero Card:**
  - Crisp `96×96` Pop Cat pixel illustration (`ic_popcat_remind`) with current status badge (`Counting` / `Paused` / `Time for a break!` / `Outside work hours`).
  - Large tabular countdown (`14:20` remaining) and a clean linear progress bar.
  - Primary quick buttons: **Pause 30m / Resume** (plus overflow/menu for `Pause 1h`, `Pause until tomorrow`), and **Done ✓** (visible when `Reminding` or `Snoozed`) + **Test Pop Cat notification** button so the user can preview the notification immediately.
- **Permission & Reliability Banner (conditional):**
  - Shown at top if `POST_NOTIFICATIONS` is denied on Android 13+ (one-tap **Grant permission**).
  - Subtle tip row under Settings for **Allow background running (Battery settings)**.
- **Settings Cards (instant apply):**
  - **Reminders:** Break every (`20` min), Reset after screen off (`5` min / `300` sec), Snooze toggle + minutes (`5` min), Sound toggle, Vibration toggle.
  - **Schedule & Startup:** Launch on boot (`autostart`), Work hours toggle + `Start` / `End` time pickers.
  - **Appearance:** Theme (`System` / `Light` / `Dark`), Language (`System` / `English` / `Tiếng Việt`).
- **Accessibility & Contrast:** Material 3 dynamic/emerald sage palette (`#10B981` primary accent matching desktop BreakBuddy), minimum 48dp touch targets, `contentDescription` on Pop Cat art.

---

## 9. Non-Functional Requirements

- **Background RAM:** < ~30 MB PSS while `BreakBuddyService` is running with `MainActivity` closed.
- **Background CPU:** ~0% while screen is OFF (tick coroutine suspended); negligible (< 0.1%) while screen is ON.
- **APK Size:** Release APK < ~8 MB (R8 minify + shrinkResources enabled).
- **Reliability:** Zero drift across Doze, screen lock/unlock, timezone/clock change (`SystemClock.elapsedRealtime()`).
- **Privacy:** 100% offline, zero `INTERNET` permission, zero telemetry.

---

## 10. Step-by-Step Implementation Plan (Ordered Tasks)

### Milestone 1 — Project Scaffold & Pure Kotlin Engine

| Task | Title | Objective & Deliverables | Depends On | Verification |
|---|---|---|---|---|
| **T1** | Scaffold Gradle + Android app (`android/`) | Create `android/settings.gradle.kts`, root `build.gradle.kts`, `app/build.gradle.kts` (Kotlin, Compose BOM, Material 3, DataStore Preferences, JUnit), `AndroidManifest.xml`, `BreakBuddyApp.kt`. | — | `./gradlew :app:assembleDebug` compiles clean empty Compose shell. |
| **T2** | Implement `TimerEngine` & unit tests | Pure Kotlin `TimerEngine` + `EngineConfig` + `EngineSnapshot` + `EngineEffect` with injectable `clockMs: () -> Long` implementing §4.1 and §5 (Working, screen-off pause, natural-break reset, Reminding, Snoozed, 2m/5m nudge rate limit, manual pause, work-hours boundary). | T1 | `./gradlew :app:testDebugUnitTest` passes all `TimerEngineTest` state & edge-case tests. |
| **T3** | Implement `Settings` & `SettingsRepository` | `Settings` data class with safe clamping + `SettingsRepository` backed by DataStore `Preferences` + `WorkHours` (`insideWorkHours` including midnight-crossing & `start == end`) + unit tests. | T1 | `./gradlew :app:testDebugUnitTest` passes `SettingsTest`. |

### Milestone 2 — Pop Cat Icons, Notifications & Foreground Service

| Task | Title | Objective & Deliverables | Depends On | Verification |
|---|---|---|---|---|
| **T4** | Convert Pop Cat SVGs to Android drawables & strings | Import [popcat-remind.svg](docs/android/popcat-remind.svg) → `res/drawable/ic_popcat_remind.xml`, [popcat-status.svg](docs/android/popcat-status.svg) → `res/drawable/ic_stat_popcat.xml`, adaptive launcher icon, and EN/VI `strings.xml` + `values-vi/strings.xml`. | T1 | `./gradlew :app:mergeDebugResources` succeeds with zero vector/XML warnings. |
| **T5** | Build `NotificationHelper` & `NotificationActionReceiver` | Create `timer_status` (`LOW`) and `reminder_alert` (`HIGH`) channels; render `ic_popcat_remind` to `96×96` crisp `Bitmap` for `setLargeIcon`; build sticky Pop Cat reminder notification with `Done` and `+5 min` `PendingIntent`s + status notification with `Pause` / `Resume`; handle actions in `NotificationActionReceiver`. | T3, T4 | Manual/instrumentation check: triggering test reminder renders Pop Cat icon, `Done` cancels & resets, `+5 min` snoozes. |
| **T6** | Build `BreakBuddyService` & `ScreenStateReceiver` | `ForegroundService` (`specialUse`, `START_STICKY`) owning `TimerEngine` + `StateFlow<UiState>`; register `ScreenStateReceiver` for `SCREEN_ON`, `SCREEN_OFF`, `USER_PRESENT`; run 1 Hz loop **only** while interactive & unlocked; cancel loop on `SCREEN_OFF` and reconcile `awaySec` on unlock; cancel sticky reminder if screen off ≥ `naturalBreakSec`. | T2, T3, T5 | Manual/emulator test: screen OFF stops ticks; screen OFF ≥ configured `naturalBreakSec` resets timer & dismisses active reminder. |
| **T7** | Implement `BootReceiver` | Listen for `BOOT_COMPLETED` and `MY_PACKAGE_REPLACED`; check `autostart` from `SettingsRepository` and start `BreakBuddyService` via `startForegroundService()`. | T3, T6 | `adb shell am broadcast -a android.intent.action.BOOT_COMPLETED` (or device reboot) starts ongoing notification when `autostart = true`. |

### Milestone 3 — Jetpack Compose UI, Localization & Release Build

| Task | Title | Objective & Deliverables | Depends On | Verification |
|---|---|---|---|---|
| **T8** | Build `MainViewModel` & `Theme.kt` | Connect `MainActivity` to `BreakBuddyService` state / `SettingsRepository`; implement BreakBuddy emerald-sage Material 3 Light/Dark/System theme and runtime EN/VI locale helper. | T3, T6 | Unit/compile check; theme & language switch immediately in UI. |
| **T9** | Build `MainScreen.kt` (Hero + Controls + Permission banner) | Pop Cat `ic_popcat_remind` hero card, live countdown & state chip, `Done ✓` / `Pause 30m` / `1h` / `Tomorrow` / `Resume` controls, `Test Pop Cat notification` button, and Android 13+ `POST_NOTIFICATIONS` permission banner. | T4, T8 | Manual verification on Android 13+ device/emulator: permission prompt appears once, controls update notification & countdown live. |
| **T10** | Build `SettingsSection.kt` | Instant-apply cards for `workMinutes`, `naturalBreakSec`, `snoozeEnabled`/`snoozeMinutes`, `sound`, `vibration`, `autostart`, `workHours` time pickers, `theme`, `language`, and optional Battery Optimization shortcut. | T8, T9 | Changing any setting updates `DataStore` and immediately reflects in `BreakBuddyService` behavior. |
| **T11** | End-to-end verification & OEM checklist | Verify full 20-minute cycle (and fast 1-min smoke test), 2m→5m nudge, screen-off natural break auto-dismiss, boot restart, dark/light & EN/VI switching, and inspect memory footprint via Android Studio Profiler / `dumpsys meminfo`. | T7, T9, T10 | All Acceptance Criteria (§11) checked off with 0 crashes. |
| **T12** | Release APK build & docs update | Configure ProGuard/R8 (`isMinifyEnabled = true`, `isShrinkResources = true`), build signed/unsigned release APK, verify size < 8 MB, and update `README.md` / `README.vi.md` with Android install/usage instructions. | T11 | `./gradlew :app:assembleRelease` exits 0 and produces APK < 8 MB. |

---

## 11. Acceptance Criteria (MVP)

- [ ] App runs a lightweight `ForegroundService` (`BreakBuddyService`) and survives Activity close.
- [ ] While screen is ON and unlocked, active countdown advances; turning screen OFF or locking pauses immediately with 0 background ticks.
- [ ] Turning screen OFF for ≥ `naturalBreakSec` resets the timer to 0 and auto-dismisses any unacknowledged reminder notification.
- [ ] Reaching `workMinutes` shows a Heads-up Notification with monochrome Pop Cat `setSmallIcon`, crisp pixel Pop Cat `setLargeIcon`, rotating break tip, **`Done`**, and **`+5 min`** actions.
- [ ] Reminder notification stays pinned (`setOngoing(true)`); if left unacknowledged while screen stays ON, nudges after 2 min and at most every 5 min.
- [ ] Tapping **`Done`** cancels the reminder and restarts counting from 0; tapping **`+5 min`** snoozes for `snoozeMinutes`.
- [ ] Rebooting the device restarts `BreakBuddyService` automatically when `autostart = true`.
- [ ] `POST_NOTIFICATIONS` permission flow works cleanly on Android 13+ without crashes if denied.
- [ ] EN/VI and Light/Dark/System themes apply cleanly; all `TimerEngine` and `Settings` unit tests pass.

---

## 12. Risks & Mitigations

| Risk | Mitigation |
|---|---|
| OEMs (Xiaomi/Samsung/Oppo) kill `ForegroundService` | Use `ForegroundService` with ongoing notification + `START_STICKY` + optional Settings link to Battery Optimization exemption. |
| Android 14+ `ForegroundServiceStartNotAllowedException` or missing FGS type | Declare `foregroundServiceType="specialUse"` + `<property android:name="android.app.PROPERTY_SPECIAL_USE_FGS_SUBTYPE" .../>` in `AndroidManifest.xml`; start FGS from `MainActivity` or `BOOT_COMPLETED` (both exempted). |
| Status bar Pop Cat icon renders as a solid white square | Strictly use monochrome `#FFFFFF` + transparent `evenOdd` cutout vector (`ic_stat_popcat.xml`) for `setSmallIcon`, and keep full-color Pop Cat (`ic_popcat_remind.xml`) only in `setLargeIcon` & Compose UI. |
| Timer drifts or burns battery while screen is OFF | Suspend the 1 Hz coroutine loop immediately on `ACTION_SCREEN_OFF`; compute exact away duration from `SystemClock.elapsedRealtime()` on unlock. |
| Android 13+ notifications silently blocked | Detect `ContextCompat.checkSelfPermission(POST_NOTIFICATIONS)` in `MainScreen` and display an actionable permission card. |
