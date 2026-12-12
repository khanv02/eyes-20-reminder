<div align="center">

<img src=".github/banner.png" alt="BreakBuddy — every 20 minutes, look 20 feet away for 20 seconds" width="100%">

**A quiet desktop pixel cat that protects your eyes.**

Windows 10/11 · macOS 12+ · Tauri 2 · Rust · React · v0.1.0

[English](README.md) · [Tiếng Việt](README.vi.md)

</div>

---

> **20 minutes** of real screen time → look **20 feet (6 m)** away for **20 seconds**.
> Tray-only, local-only, optional desktop pixel cat, no account.

| Aspect | Detail |
|---|---|
| Default rhythm | 20 active minutes → 20-second eye break |
| Runs as | System tray app + optional pixel cat overlay |
| Companion modes | `Stroll` (roams bottom edge), `Corner`, or `Off` |
| Platforms | Windows 10/11, macOS 12+ |
| Storage | Settings JSON + stats SQLite, both on this machine |
| Network | None — no account, no telemetry |

---

**Jump to:** [Why 20-20-20](#why-20-20-20) · [Features](#features) · [Install](#install) · [Start at login](#start-at-login) · [Build](#build-from-source) · [How it works](#how-it-works) · [Settings](#settings) · [Privacy](#data-and-privacy) · [Troubleshooting](#troubleshooting)

### What it is

BreakBuddy counts the time you actually spend at the screen — not the time the computer
is on — and nudges you to look away before your eyes start complaining. It sits in the
tray, never steals focus, and works offline.

The timer lives in the Rust core, so it keeps counting with every window closed.

> **Small on purpose.** It does one thing: remind you to rest your eyes. It is not a
> medical device and does not diagnose or treat anything.

### Why 20-20-20

Hours at a screen will not ruin your eyes, but they do make them uncomfortable. The
American Academy of Ophthalmology puts it plainly: digital eye strain "affects people of
all ages," and the usual signs are blurred vision, aching, dryness and tearing. One
measurable cause is blink rate — people normally blink about 15 times a minute, but drop
to roughly **5 to 7 times a minute** at a screen.

The widely taught countermeasure is the **20-20-20 rule**:

> Every **20 minutes**, look at something **20 feet** (6 m) away for at least **20 seconds**.

The American Optometric Association recommends exactly this, and adds a longer 15-minute
rest after two hours of continuous use. BreakBuddy defaults to the 20-minute interval, and
its break tips are the practical half of the advice: blink, look into the distance, drop
your shoulders, drink water.

**One honest caveat.** The rule is clinical guidance, not settled science. A 2023 study in
*Optometry and Vision Science* (Johnson & Rosenfield) put 30 people through a 40-minute
reading task with breaks every 5, 10, 20 or 40 minutes and found **no significant effect**
of scheduled breaks on reported symptoms, reading speed or accuracy. That is one small,
short study against decades of clinical practice — the habit is still reasonable, but a
timer is not a treatment. If your eyes are consistently red, blurry, watery,
light-sensitive or painful, see an eye doctor.

Full citations: [References](#references).

### Features

**Reminder mode (default)**

- Counts active use only: pauses after 2 minutes idle, when the screen locks or the
  machine sleeps, and resets after 5+ minutes away (a natural break).
- After 20 active minutes a 320×296 pixel speech-bubble card appears above the
  companion (or in your chosen screen corner) with a rotating break tip. It never
  auto-dismisses and never takes keyboard focus.
- `Done` resets the timer and starts counting again. Optional "remind me in 5 min".
- An unacknowledged card gets a soft chime and one gentle shake, at most every 5 minutes.

**Desktop cat companion (optional)**

- A `32×32` Stardew-style ginger tabby sprite (displayed crisp at `96×96`) sits along
  the bottom edge of your screen (`Stroll`), stays docked (`Corner`), or hides (`Off`).
- Smoothly stands up and strolls horizontally along the taskbar edge between reminders,
  and curls up sleeping with calm pixel `Z`s when paused or outside work hours.
- Click the cat anytime to pause its walk, see a miniature `"meow meow!"` bubble and
  pixel hearts, and hear a soft purr when sound is on.

**Pomodoro mode (optional)**

- Focus → "start break" prompt → break countdown → "back to work" prompt.
- Progress ring and cycle dots; every Nth focus session earns the long break.
- The 20-minute reminder keeps running during focus by default; turn it off in
  Settings → Pomodoro if you only want focus sessions.

**Around the timer**

- Tray icon reflects counting / paused / reminding, with tooltip and menu
  (Done · Pause 30 min · 1 hour · until tomorrow · Resume · Settings · Stats · Quit).
- Autostart at login, a work-hours window, and deferred reminders while a fullscreen app
  is in front.
- Single instance: launching again just brings Settings back.
- Daily stats and a 7-day chart: reminders, breaks taken, active time, pomodoro cycles and
  a consecutive-day streak.
- English / Vietnamese, light / dark / system theme, applied instantly.
- Global shortcut `Ctrl/Cmd+Shift+B` acknowledges the reminder.

### Install

Grab the installer for your platform from
[Releases](https://github.com/khanv02/eyes-20-reminder/releases):

| Platform | File | Installs to / Runs from |
|---|---|---|
| Windows 10/11 | `BreakBuddy.exe` (standalone) | Portable — keep in any permanent folder and run directly |
| Windows 10/11 | `BreakBuddy_0.1.0_x64-setup.exe` (NSIS) | `%LOCALAPPDATA%\BreakBuddy` |
| Windows 10/11 | `BreakBuddy_0.1.0_x64_en-US.msi` | Program Files |
| macOS 12+ | `.dmg` | `/Applications` |
| Android 8.0+ | `BreakBuddy-0.1.0-android.apk` | Sideload APK (standard Pop Cat notifications, zero overlay/network permissions) |

The app starts in the tray with no window. Open **Settings** from the tray menu to pick
your reminder interval, corner, language and theme.

### Start at login

1. **In-app setting (recommended):** Click the BreakBuddy tray icon → **Settings → General → Launch at login** (enabled by default). BreakBuddy automatically registers a per-user startup entry in `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` (Windows) or a LaunchAgent (macOS) pointing to the release executable.
   - Note: Dev/debug builds (`npm run tauri dev`) intentionally skip OS autostart registration so they never overwrite your release startup entry or open offline without Vite.
2. **Using standalone `BreakBuddy.exe` or moving folders:** Keep `BreakBuddy.exe` in a permanent folder (not `Temp`) and launch it once from that location — its startup entry automatically updates to the new path.
3. **Verify or enable manually on Windows:**
   - Open **Task Manager** (`Ctrl+Shift+Esc`) → **Startup apps**, and confirm **BreakBuddy** is **Enabled**.
   - Manual fallback: press `Win+R`, enter `shell:startup`, and place a shortcut to `BreakBuddy.exe` inside that folder.

### Build from source

**Requirements**

| Platform | Needs |
|---|---|
| Windows 10/11 | Rust 1.85+, MSVC Build Tools (C++ workload), WebView2 runtime, Node 20+ |
| macOS 12+ | Rust 1.85+, Xcode command line tools, Node 20+ |

**Run it**

```bash
npm install
npm run tauri dev        # tray only, no main window
```

**Build installers** — produces `.msi` + NSIS `.exe` on Windows, `.dmg` / `.app` on macOS:

```bash
npm run tauri build
# Windows output: src-tauri/target/release/bundle/{msi,nsis}/
```

**Test**

```bash
cd src-tauri && cargo test   # engine state machine, settings merge, stats
npm run build                # tsc + vite production build
```

**Android Native (`android/`)** — see [BreakBuddy_Android_SPEC.md](BreakBuddy_Android_SPEC.md) (requires JDK 17/21 and Android SDK 35):

```bash
cd android
./gradlew :app:testDebugUnitTest :app:assembleRelease
# APK output: android/app/build/outputs/apk/release/app-release.apk
```

### How it works

```
Tauri app
├─ Rust core (owns all timing)
│  ├─ idle.rs       OS idle seconds (GetLastInputInfo / CGEventSource…), fullscreen check
│  ├─ engine.rs     state machine: Working · Paused · Reminding · Snoozed · Focus · Break…
│  ├─ windows.rs    popup placement on the cursor's monitor, settings/stats windows
│  ├─ tray.rs       state icon, tooltip, menu
│  ├─ settings.rs   JSON settings file, deep patch merge
│  └─ stats.rs      SQLite sessions, 7-day summary, streak
└─ React frontend (webviews)
   ├─ views/Popup   pixel cat companion, pixel VFX overlay, reminder speech bubble
   ├─ lib/pixelfx   pixel particle effects (pet hearts, reminder sparkles, sleep Zzz)
   ├─ views/Settings General · Reminders · Pomodoro · Appearance
   └─ views/Stats   today cards, 7-day bars, streak
```

The core ticks once per second using a monotonic `Instant`, never wall-clock time, so
sleep/wake and clock changes cannot corrupt the count. A single tick credits at most 5
seconds, and any gap longer than the natural-break threshold counts as time away. The
popup is driven from the per-second snapshot, so there is one source of truth for what
should be on screen.

#### IPC contract

| Direction | Name | Payload |
|---|---|---|
| Rust → UI | `timer:tick` | `{ state, activeSec, remainingSec, progress, cycle, cycles, popup, eyeBreak, outsideWorkHours }` |
| Rust → UI | `timer:remind` | `{ kind: "work" \| "break" \| "resume", tip }` |
| Rust → UI | `timer:nudge` | — (popup shakes, chime replays) |
| Rust → UI | `pet:walk` | `{ walking, dir }` (roaming companion animation) |
| Rust → UI | `settings:changed` | full settings object |
| Rust → UI | `stats:changed` | — (stats window reloads) |
| UI → Rust | `complete_break` (primary: starts the break when prompted, otherwise Done), `snooze`, `pause`, `resume_timer` | see spec §6 |
| UI → Rust | `get_settings`, `update_settings`, `get_stats`, `get_snapshot`, `get_reminder` | — |
| UI → Rust | `open_settings`, `open_stats`, `pet_cat`, `open_pet_menu`, `drag_pet`, `end_drag_pet` | — |

#### Keyboard shortcut

| Shortcut | Action |
|---|---|
| `Ctrl/Cmd+Shift+B` | Done (acknowledge the reminder / return from a break) |

The popup is created with `WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW`, so it can be clicked but
never takes keyboard focus. That is why the global shortcut, not `Enter`, is the keyboard
path.

### Settings

Stored as JSON in `%APPDATA%\com.breakbuddy.app\settings.json` (Windows) or
`~/Library/Application Support/com.breakbuddy.app/settings.json` (macOS). Partial files
are merged with defaults, so an older or hand-edited file keeps working.

| Key | Default | Meaning |
|---|---|---|
| `mode` | `reminder` | `reminder` or `pomodoro` |
| `workMinutes` | `20` | Active minutes before a reminder |
| `idleThresholdSec` | `120` | Idle seconds before the timer pauses |
| `naturalBreakSec` | `300` | Away seconds that count as a break and reset the timer |
| `popupCorner` | `bottom-right` | `top-left`, `top-right`, `bottom-left`, `bottom-right` |
| `sound` | `true` | Chime on reminder |
| `snoozeEnabled` / `snoozeMinutes` | `true` / `5` | "Remind me in …" button |
| `pomodoro` | `{focus:25, short:5, long:15, cycles:4}` | Pomodoro timings |
| `reminderWithPomodoro` | `true` | Keep the 20-minute reminder during focus sessions |
| `autostart` | `true` | Launch at login |
| `theme` | `system` | `light`, `dark`, `system` |
| `language` | `en` | `en`, `vi` |
| `workHours` | `null` | `{start:"09:00", end:"18:00"}`; reminders only inside |
| `doNotDisturbFullscreen` | `true` | Defer reminders while a fullscreen app is active |
| `companion` | `"roam"` | `"roam"`, `"corner"`, or `"off"` desktop pixel cat |
| `petAnchor` | `null` | `{xRatio, bottomOffset}` custom dragged screen perch |

### Data and privacy

- Settings: the JSON file above. Stats: `breakbuddy.db` (SQLite) in the same app data
  folder. Both are created on first launch.
- Only OS idle seconds and the cursor position (to choose a monitor) are read.
- No keystrokes, screenshots, window titles, network calls or telemetry.
- Uninstalling leaves those two files behind; delete the folder to reset everything.

### Troubleshooting

- **No popup after 20 minutes** — check the tray tooltip. The timer pauses while you are
  idle, outside `workHours`, while paused from the tray, or when
  `doNotDisturbFullscreen` is on and a fullscreen app has focus.
- **Popup appears on the wrong screen** — it follows the monitor under the mouse cursor
  at the moment it is shown.
- **Autostart not working** — toggle `Launch at login` in Settings once; the entry is
  rewritten on the next settings change.
- **Reset everything** — quit the app and delete `%APPDATA%\com.breakbuddy.app`
  (Windows) or the equivalent app data folder.

### Project layout

```
.
├─ src/                        React UI
│  ├─ main.tsx                 webview entry
│  ├─ App.tsx                  window router (popup / settings / stats)
│  ├─ store.ts                 Zustand store + Tauri event subscriptions
│  ├─ index.css                Tailwind theme, pixel bubble & companion animations
│  ├─ views/Popup.tsx          companion animations & pixel speech-bubble reminder card
│  ├─ views/PixelFxOverlay.tsx pixel canvas overlay for hearts, sparkles & sleep Zzz
│  ├─ views/Settings.tsx       settings sections, instant apply
│  ├─ views/Stats.tsx          today cards, 7-day chart, streak
│  ├─ lib/pixelfx/             procedural pixel effects adapted from patch-gg/pixelfx
│  └─ lib/i18n/{en,vi}.json    all UI strings
├─ src-tauri/
│  ├─ src/main.rs              binary entry
│  ├─ src/lib.rs               1 Hz tick loop, IPC commands, tray/autostart wiring
│  ├─ src/engine.rs            timer state machine + unit tests
│  ├─ src/idle.rs              platform idle / fullscreen helpers
│  ├─ src/windows.rs           popup placement, smooth roaming, and window management
│  ├─ src/tray.rs              tray icon states and menu
│  ├─ src/settings.rs          settings load/save/patch
│  ├─ src/stats.rs             SQLite stats and streak
│  ├─ icons/                   app + tray icons (working / paused / reminding)
│  ├─ capabilities/            minimal Tauri permissions for the three windows
│  └─ tauri.conf.json          no startup window; windows are created on demand
├─ public/
│  ├─ mascots/                 16 customisable 32×32 ginger tabby SVG sprites
│  └─ chime.wav                soft two-tone chime
├─ .github/banner.png          the banner at the top of this file
├─ installers/                 prebuilt Windows installers (NSIS + MSI)
├─ README.md                   English (this file)
├─ README.vi.md                Tiếng Việt
└─ BreakBuddy_SPEC.md          product and technical specification
```

### Deliberate deviations from the spec

- The spec makes `mode` either/or; here the 20-minute reminder also runs during pomodoro
  focus (`reminderWithPomodoro`, default on, can be switched off). An eye break never
  resets focus time and is stored as a `reminder` session, not a pomodoro cycle.
- Settings use a small Rust JSON store and stats use `rusqlite` instead of
  `tauri-plugin-store` / `tauri-plugin-sql`. All timer and DB logic stays in Rust, so the
  webviews need no database permission.
- i18n uses a ~20-line dictionary loader instead of i18next (one less dependency).
- No auto-updater; the spec marks it as optional / v1.1.
- macOS idle detection is implemented but has not been built or tested on macOS in this
  repository. Screenshare detection (not in the spec) is not implemented.

### References

- American Academy of Ophthalmology — [Computers, Digital Devices, and Eye Strain](https://www.aao.org/eye-health/tips-prevention/computer-usage). Blink rate, symptoms, screen distance and positioning, glare.
- American Optometric Association — [Computer vision syndrome (Digital eye strain)](https://www.aoa.org/healthy-eyes/eye-and-vision-conditions/computer-vision-syndrome). The 20-20-20 rule, rest breaks, ergonomics.
- Johnson S, Rosenfield M. [20-20-20 Rule: Are These Numbers Justified?](https://doi.org/10.1097/opx.0000000000001971) *Optometry and Vision Science*, 2023. The negative-result study cited above.
- Pucker AD, Kerr AM, Sanderson JA, Lievens C. [Digital Eye Strain: Updated Perspectives](https://doi.org/10.2147/opto.s412382) *Clinical Optometry*, 2024. Review of prevalence, symptoms and the most-studied interventions.

None of these organisations endorse or are affiliated with this project.

### Agent conventions

- Skills live in **`.agents/skills/`** as one shared copy that every agent reads
  (`caveman`, `build`, `check`, `spec`, `ponytail`, …). Do not add per-agent copies or
  symlinks such as `.claude/skills` or `.cursor/skills`.
- Add a skill with `npx skills add <owner/repo@skill>`; it installs into the universal
  `.agents/skills` path — delete any per-agent symlink it creates.
- `BreakBuddy_SPEC.md` is the source of truth for behavior; `caveman` governs spec
  wording, `ponytail` governs code (smallest complete change, YAGNI).
