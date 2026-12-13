<div align="center">

<img src=".github/banner.png" alt="BreakBuddy — every 20 minutes, look 20 feet away for 20 seconds" width="100%">

**A quiet 20-20-20 eye-break reminder with a pixel cat companion.**

Windows 10/11 · Android 8.0+ · 100% Offline

[English](README.md) · [Tiếng Việt](README.vi.md)

</div>

---

Every **20 minutes** of active screen time, BreakBuddy reminds you to look **20 feet (6 m)** away for **20 seconds**.

### Download

Get the latest builds from [Releases](https://github.com/khanv02/eyes-20-reminder/releases):

- **Windows 10/11:** Run portable **`BreakBuddy.exe`** anywhere, or install via **`BreakBuddy_0.1.0_x64-setup.exe`** / **`.msi`**. Starts in the system tray at login.
- **Android 8.0+:** Install **`BreakBuddy-0.1.0-android.apk`**, open it once, and allow **Notifications** (Android 13+).

### Features

- **Real screen-time only:** Pauses when idle, locked, or asleep; resets after a natural 5-minute break.
- **Pixel cat (Windows, optional):** Ginger cat that strolls your screen edge, stays in a corner, or hides (`Stroll` / `Corner` / `Off`), sleeps when paused, and stays on top without stealing focus.
- **Pomodoro & Stats (Windows):** Optional Pomodoro cycles plus daily break stats and streak.
- **Android Pop Cat alerts:** Standard heads-up notification with **Done ✓** and **+5 min** (`0%` off-screen CPU, no overlay or network permissions).
- **Private & bilingual:** 100% offline, no account or tracking, **English / Tiếng Việt**, **Light / Dark / System**.

### Controls (Windows)

| Action | Result |
|---|---|
| **Left-click cat** | Pet for hearts & purr |
| **Drag cat** | Move anywhere on screen |
| **Right-click cat (`M2`)** | Status, Settings, Stats, Pause, Reset position, Hide, Quit |
| **`Ctrl + Shift + B`** | Mark break **Done ✓** from anywhere |

### Quick Notes

- **Games (Windows):** Keep **Settings → Reminders → Defer during fullscreen apps** off (default) and use **Borderless Windowed** mode if you want the cat over games.
- **Android battery:** On Xiaomi / Oppo / Samsung, open **Battery settings** inside the app and set **Unrestricted** if background reminders stop.
- **Reset data (Windows):** Quit BreakBuddy and delete `%APPDATA%\com.breakbuddy.app`.

*BreakBuddy is a wellness reminder, not a medical device.*

<details>
<summary>Build from source</summary>

```bash
# Desktop (Node 20+, Rust 1.85+)
npm install && npm run tauri build

# Android (JDK 17/21, Android SDK 35)
cd android && ./gradlew :app:testDebugUnitTest :app:assembleRelease
```

</details>
