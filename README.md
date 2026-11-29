# BreakBuddy

**A small always-on desktop app that counts your active screen time and nudges you to
look away — the 20-20-20 way.**

Windows 10/11 and macOS 12+ · Tauri 2 · React · Rust

The timer runs in the Rust core, so it keeps counting with every window closed. Only
OS idle seconds are read — no keylogging, no screenshots, no network calls.

Product spec: [BreakBuddy_SPEC.md](./BreakBuddy_SPEC.md).

---

## Why 20-20-20

Staring at a screen for hours is not going to ruin your eyes, but it does make them
uncomfortable. The American Academy of Ophthalmology puts it plainly: digital eye strain
"affects people of all ages," and the usual signs are blurred vision, aching, dryness and
tearing. One measurable cause is blink rate — people normally blink about 15 times a
minute, but drop to roughly **5 to 7 times a minute** at a screen.

The widely taught countermeasure is the **20-20-20 rule**:

> Every **20 minutes**, look at something **20 feet** (6 m) away for at least **20 seconds**.

The American Optometric Association recommends exactly this — "take a 20-second break to
view something 20 feet away every 20 minutes" — and adds a longer rest of 15 minutes
after two hours of continuous use. BreakBuddy defaults to that 20-minute interval, and
the break tips it shows are the practical half of the advice: blink, look into the
distance, drop your shoulders, drink water.

**One honest caveat.** The rule is clinical guidance, not settled science. A 2023 study
in *Optometry and Vision Science* (Johnson & Rosenfield) put 30 people through a
40-minute reading task with breaks every 5, 10, 20 or 40 minutes and found **no
significant effect** of scheduled breaks on reported symptoms, reading speed or accuracy.
That is one small, short study against decades of clinical practice — it does not mean
the habit is useless, but it does mean you should not treat a timer as treatment. If your
eyes are consistently red, blurry, watery, light-sensitive or painful, see an eye doctor.

Sources are listed at the end of this file.

---

## Features

**Reminder mode (default)**
- Counts active use; pauses when you are idle for 2 minutes, when the screen locks or
  the machine sleeps; resets after 5+ minutes away (a natural break).
- After 20 active minutes a 320×192 card appears in a screen corner with a rotating
  break tip. It never auto-dismisses and never takes keyboard focus.
- `Done` resets the timer and starts counting again. Optional "remind me in 5 min".
- Unacknowledged card: soft chime + one gentle shake, repeated at most every 5 minutes.

**Pomodoro mode (optional)**
- Focus → "start break" prompt → break countdown → "back to work" prompt.
- Progress ring and cycle dots; every Nth focus session gets the long break.
- The 20-minute reminder keeps running during focus by default, on top of the pomodoro
  cycle; turn it off in Settings → Pomodoro if you only want focus sessions.

**Around the timer**
- Tray icon reflects counting / paused / reminding, with tooltip and menu
  (Pause 30 min · 1 hour · until tomorrow · Resume · Settings · Stats · Quit).
- Autostart at login, work-hours window, defer reminders while a fullscreen app is up.
- Daily stats and a 7-day chart: reminders, breaks taken, active time, pomodoro cycles,
  consecutive-day streak.
- English / Vietnamese, light / dark / system theme. Changes apply instantly.

## Requirements

| Platform | Needs |
|---|---|
| Windows 10/11 | Rust 1.85+, MSVC Build Tools (C++ workload), WebView2 runtime, Node 20+ |
| macOS 12+ | Rust 1.85+, Xcode command line tools, Node 20+ |

## Quick start

```bash
npm install
npm run tauri dev        # runs the app (tray only, no main window)
```

Build installers (`.msi` + NSIS `.exe` on Windows, `.dmg` / `.app` on macOS):

```bash
npm run tauri build
# Windows: src-tauri/target/release/bundle/{msi,nsis}/
```

Run the test suite:

```bash
cd src-tauri && cargo test       # engine state machine, settings merge, stats
npm run build                    # tsc + vite production build
```

## How it works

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
   ├─ popup/        reminder card (Done / Snooze / Start break)
   ├─ settings/     General · Reminders · Pomodoro · Appearance
   └─ stats/        today cards, 7-day bars, streak
```

The core ticks once per second using a monotonic `Instant`, never wall-clock time, so
sleep/wake and clock changes cannot corrupt the count. A gap longer than the natural
break threshold is treated as time away.

**IPC contract**

| Direction | Name | Payload |
|---|---|---|
| Rust → UI | `timer:tick` | `{ state, activeSec, remainingSec, progress, cycle, cycles, popup }` |
| Rust → UI | `timer:remind` | `{ kind: "work" \| "break" \| "resume", tip }` |
| Rust → UI | `timer:nudge` | — (popup shakes, chime replays) |
| Rust → UI | `settings:changed` | full settings object |
| Rust → UI | `stats:changed` | — (stats window reloads) |
| UI → Rust | `complete_break`, `start_break`, `snooze`, `pause`, `resume_timer` | see spec §6 |
| UI → Rust | `get_settings`, `update_settings`, `get_stats`, `get_snapshot`, `get_reminder` | |
| UI → Rust | `open_settings`, `open_stats`, `quit` | |

## Settings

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

## Data and privacy

- Settings: JSON file above. Stats: `breakbuddy.db` (SQLite) in the same app data folder.
- Only OS idle seconds and the cursor position (for monitor choice) are read.
- No keystrokes, screenshots, window titles, network calls or telemetry.
- Uninstalling leaves those two files behind; delete the folder to reset everything.

## Keyboard shortcuts

| Shortcut | Action |
|---|---|
| `Ctrl/Cmd+Shift+B` | Done (acknowledge the reminder / return from break) |

The popup is created with `WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW`, so it can be clicked
but never takes keyboard focus. That is why the global shortcut, not `Enter`, is the
keyboard path.


## Project structure

```
.
├─ src/                     React UI
│  ├─ popup/Popup.tsx       reminder card with progress ring and cycle dots
│  ├─ settings/Settings.tsx settings sections, instant apply
│  ├─ stats/Stats.tsx       today cards, 7-day chart, streak
│  ├─ store.ts              Zustand store + Tauri event subscriptions
│  └─ i18n/{en,vi}.json     all UI strings
├─ src-tauri/
│  ├─ src/main.rs           binary entry
│  ├─ src/lib.rs            1 Hz tick loop, IPC commands, tray/autostart wiring
│  ├─ src/engine.rs         timer state machine + unit tests
│  ├─ src/idle.rs           platform idle / fullscreen helpers
│  ├─ src/windows.rs        popup placement and window management
│  ├─ src/tray.rs           tray icon states and menu
│  ├─ src/settings.rs       settings load/save/patch
│  ├─ src/stats.rs          SQLite stats and streak
│  ├─ capabilities/         minimal Tauri permissions for the three windows
│  └─ tauri.conf.json       no startup window; windows are created on demand
├─ public/chime.wav         soft two-tone chime
└─ BreakBuddy_SPEC.md       product and technical specification
```

## Troubleshooting

- **No popup after 20 minutes** — check the tray tooltip. The timer pauses while you are
  idle, outside `workHours`, while paused from the tray, or when
  `doNotDisturbFullscreen` is on and a fullscreen app has focus.
- **Popup appears on the wrong screen** — it follows the monitor under the mouse cursor
  at the moment it is shown.
- **Reset everything** — quit the app and delete `%APPDATA%\com.breakbuddy.app`
  (Windows) or the equivalent app data folder.
- **Autostart not working** — toggle `Launch at login` in Settings once; the app
  registers itself on the next settings change.

## Deliberate deviations from the spec

- The spec makes `mode` either/or; here the 20-minute reminder also runs during pomodoro
  focus (`reminderWithPomodoro`, default on, can be switched off). An eye break never
  resets focus time and is stored as a `reminder` session, not a pomodoro cycle.
- Settings use a small Rust JSON store and stats use `rusqlite` instead of
  `tauri-plugin-store` / `tauri-plugin-sql`. All timer and DB logic stays in Rust and the
  webviews need no database permission.
- i18n uses a ~20-line dictionary loader instead of i18next (one less dependency).
- No auto-updater; the spec marks it as optional / v1.1.
- macOS idle detection is implemented but has not been built or tested on macOS in this
  repository. Screenshare detection (not in the spec) is not implemented.

## References

- American Academy of Ophthalmology — [Computers, Digital Devices, and Eye Strain](https://www.aao.org/eye-health/tips-prevention/computer-usage). Blink rate, symptoms, screen distance and positioning, glare.
- American Optometric Association — [Computer vision syndrome (Digital eye strain)](https://www.aoa.org/healthy-eyes/eye-and-vision-conditions/computer-vision-syndrome). The 20-20-20 rule, rest breaks, ergonomics.
- Johnson S, Rosenfield M. [20-20-20 Rule: Are These Numbers Justified?](https://doi.org/10.1097/opx.0000000000001971) *Optometry and Vision Science*, 2023. The negative-result study cited above.
- Pucker AD, Kerr AM, Sanderson JA, Lievens C. [Digital Eye Strain: Updated Perspectives](https://doi.org/10.2147/opto.s412382) *Clinical Optometry*, 2024. Review of prevalence, symptoms and the most-studied interventions (environment, artificial tears, blinking exercises, near-work breaks).

None of these organisations endorse or are affiliated with this project.

## Agent conventions

- Skills live in **`.agents/skills/`** as one shared copy that every agent reads
  (`caveman`, `build`, `check`, `spec`, `ponytail`, …). Do not add per-agent copies or
  symlinks such as `.claude/skills` or `.cursor/skills`.
- Add a skill with `npx skills add <owner/repo@skill>`; it installs into the universal
  `.agents/skills` path — delete any per-agent symlink it creates.
- `BreakBuddy_SPEC.md` is the source of truth for behavior; `caveman` governs spec
  wording, `ponytail` governs code (smallest complete change, YAGNI).

