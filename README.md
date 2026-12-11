<div align="center">

<img src="docs/banner.png" alt="BreakBuddy — every 20 minutes, look 20 feet away for 20 seconds" width="100%">

**A quiet desktop pixel cat that protects your eyes.**

Windows 10/11 · macOS 12+ · Tauri 2 · Rust · React · v0.1.0

[English](#english) · [Tiếng Việt](#tiếng-việt)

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

## English

**Jump to:** [Why 20-20-20](#why-20-20-20) · [Features](#features) · [Install](#install) · [Build](#build-from-source) · [How it works](#how-it-works) · [Settings](#settings) · [Privacy](#data-and-privacy) · [Troubleshooting](#troubleshooting)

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

| Platform | File | Installs to |
|---|---|---|
| Windows 10/11 | `BreakBuddy_0.1.0_x64-setup.exe` (NSIS) | `%LOCALAPPDATA%\BreakBuddy` |
| Windows 10/11 | `BreakBuddy_0.1.0_x64_en-US.msi` | Program Files |
| macOS 12+ | `.dmg` | `/Applications` |

The app starts in the tray with no window. Open **Settings** from the tray menu to pick
your reminder interval, corner, language and theme.

**Autostart.** On by default. It registers a per-user entry under
`HKCU\Software\Microsoft\Windows\CurrentVersion\Run` (Windows) or a LaunchAgent (macOS)
pointing at the installed executable. Toggle it off in Settings → General to remove the
entry. If you move or reinstall the app, open it once from the new location so the entry
is rewritten.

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
   ├─ popup/        pixel cat companion, pixel VFX overlay, reminder speech bubble
   ├─ pixelfx/      pixel particle effects (pet hearts, reminder sparkles, sleep Zzz)
   ├─ settings/     General · Reminders · Pomodoro · Appearance
   └─ stats/        today cards, 7-day bars, streak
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
| UI → Rust | `open_settings`, `open_stats`, `pet_cat`, `drag_pet`, `end_drag_pet` | — |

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
├─ src/                     React UI
│  ├─ popup/Popup.tsx       companion animations & pixel speech-bubble reminder card
│  ├─ popup/PixelFxOverlay.tsx pixel canvas overlay for hearts, sparkles & sleep Zzz
│  ├─ pixelfx/              procedural pixel effects adapted from patch-gg/pixelfx
│  ├─ settings/Settings.tsx settings sections, instant apply
│  ├─ stats/Stats.tsx       today cards, 7-day chart, streak
│  ├─ store.ts              Zustand store + Tauri event subscriptions
│  └─ i18n/{en,vi}.json     all UI strings
├─ src-tauri/
│  ├─ src/main.rs           binary entry
│  ├─ src/lib.rs            1 Hz tick loop, IPC commands, tray/autostart wiring
│  ├─ src/engine.rs         timer state machine + unit tests
│  ├─ src/idle.rs           platform idle / fullscreen helpers
│  ├─ src/windows.rs        popup placement, smooth roaming, and window management
│  ├─ src/tray.rs           tray icon states and menu
│  ├─ src/settings.rs       settings load/save/patch
│  ├─ src/stats.rs          SQLite stats and streak
│  ├─ icons/                app + tray icons (working / paused / reminding)
│  ├─ capabilities/         minimal Tauri permissions for the three windows
│  └─ tauri.conf.json       no startup window; windows are created on demand
├─ public/
│  ├─ mascots/              12 customisable 32×32 ginger tabby SVG sprites
│  └─ chime.wav             soft two-tone chime
├─ docs/banner.png          the banner at the top of this file
├─ installers/              prebuilt Windows installers (NSIS + MSI)
└─ BreakBuddy_SPEC.md       product and technical specification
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

---

## Tiếng Việt

**Mục lục:** [Vì sao 20-20-20](#vì-sao-20-20-20) · [Tính năng](#tính-năng) · [Cài đặt](#tải-và-cài-đặt) · [Tự build](#tự-build-từ-mã-nguồn) · [Cách hoạt động](#cách-hoạt-động) · [Tuỳ chọn](#tuỳ-chọn) · [Quyền riêng tư](#dữ-liệu-và-quyền-riêng-tư) · [Xử lý sự cố](#xử-lý-sự-cố)

### Ứng dụng này là gì

BreakBuddy đếm thời gian bạn thật sự ngồi trước màn hình — không phải thời gian máy tính
bật — rồi nhắc bạn nhìn ra xa trước khi mắt bắt đầu mỏi. App nằm trong khay hệ thống,
không cướp focus và chạy hoàn toàn ngoại tuyến.

Bộ đếm nằm trong lõi Rust nên vẫn tiếp tục chạy dù bạn đóng hết cửa sổ.

> **Cố ý làm nhỏ.** App chỉ làm một việc: nhắc bạn cho mắt nghỉ. Đây không phải thiết bị
> y tế, không chẩn đoán và không chữa bệnh.

### Vì sao 20-20-20

Nhìn màn hình nhiều giờ không làm hỏng mắt, nhưng chắc chắn làm mắt khó chịu. American
Academy of Ophthalmology nói thẳng: mỏi mắt số (digital eye strain) "gặp ở mọi lứa tuổi",
với các dấu hiệu quen thuộc là mờ mắt, nhức, khô và chảy nước mắt. Một nguyên nhân đo được
là tần suất chớp mắt — bình thường khoảng 15 lần/phút, nhưng trước màn hình chỉ còn
**5–7 lần/phút**.

Cách xử lý được dạy phổ biến là **quy tắc 20-20-20**:

> Cứ **20 phút**, nhìn một vật cách **6 m (20 feet)** trong ít nhất **20 giây**.

American Optometric Association khuyến nghị đúng như vậy, và thêm một lần nghỉ dài 15 phút
sau hai giờ dùng liên tục. BreakBuddy mặc định chu kỳ 20 phút, còn các gợi ý nghỉ chính là
phần thực hành của lời khuyên: chớp mắt, nhìn xa, thả lỏng vai, uống nước.

**Một lưu ý thẳng thắn.** Quy tắc này là hướng dẫn lâm sàng, chưa phải chân lý đã ngã ngũ.
Nghiên cứu năm 2023 trên *Optometry and Vision Science* (Johnson & Rosenfield) cho 30 người
đọc liên tục 40 phút với các lần nghỉ cách nhau 5, 10, 20 hoặc 40 phút và thấy nghỉ theo
lịch **không tạo khác biệt có ý nghĩa** về triệu chứng, tốc độ đọc hay độ chính xác. Đó là
một nghiên cứu nhỏ, ngắn, đối lại nhiều thập kỷ thực hành lâm sàng — thói quen vẫn hợp lý,
nhưng đừng coi chiếc đồng hồ nhắc là cách chữa bệnh. Nếu mắt bạn thường xuyên đỏ, mờ, chảy
nước, sợ ánh sáng hoặc đau, hãy đi khám mắt.

Nguồn đầy đủ: [Tài liệu tham khảo](#tài-liệu-tham-khảo).

### Tính năng

**Chế độ nhắc nhở (mặc định)**

- Chỉ tính thời gian dùng thật: tạm dừng sau 2 phút không thao tác, khi khoá màn hình hoặc
  máy ngủ, và đặt lại sau khi rời máy 5 phút trở lên (một lần nghỉ tự nhiên).
- Sau 20 phút dùng thật, một thẻ bóng thoại pixel 320×296 hiện ngay trên chú mèo (hoặc
  ở góc màn hình bạn chọn) kèm gợi ý nghỉ luân phiên. Thẻ không tự tắt và không nhận
  focus bàn phím.
- `Đã nghỉ` đặt lại bộ đếm và bắt đầu chu kỳ mới. Có tuỳ chọn "nhắc lại sau 5 phút".
- Thẻ chưa được xác nhận sẽ có tiếng chuông nhẹ và một lần rung nhẹ, lặp tối đa mỗi 5 phút.

**Mèo đồng hành trên màn hình (tuỳ chọn)**

- Bộ sprite mèo mướp cam `32×32` phong cách Stardew (hiển thị sắc nét `96×96`) đi dạo
  dọc mép dưới màn hình (`Đi dạo`), ngồi cố định (`Cố định góc`) hoặc tắt (`Tắt`).
- Mèo đứng dậy mượt mà và đi dạo 4 khung hình giữa các lần nhắc, rồi cuộn tròn ngủ kèm
  chữ `Z` pixel nhẹ nhàng khi tạm dừng hoặc ngoài giờ làm việc.
- Bấm vào mèo bất cứ lúc nào để dừng bước, hiện bong bóng `"meow meow!"`, tim pixel và
  tiếng rừ nhẹ khi đang bật âm thanh.

**Chế độ Pomodoro (tuỳ chọn)**

- Tập trung → nhắc "bắt đầu nghỉ" → đếm ngược giờ nghỉ → nhắc "quay lại làm việc".
- Vòng tiến trình và các chấm chu kỳ; cứ mỗi N phiên tập trung sẽ tới lần nghỉ dài.
- Mặc định nhắc 20 phút vẫn chạy song song khi đang tập trung; tắt ở
  Cài đặt → Pomodoro nếu chỉ muốn theo phiên tập trung.

**Xung quanh bộ đếm**

- Icon khay phản ánh đang đếm / tạm dừng / đang nhắc, kèm tooltip và menu
  (Đã nghỉ xong · Tạm dừng 30 phút · 1 giờ · đến mai · Tiếp tục · Cài đặt · Thống kê · Thoát).
- Khởi động cùng máy, giới hạn khung giờ làm việc, hoãn nhắc khi có ứng dụng toàn màn hình.
- Chỉ chạy một bản: mở lại chỉ đưa cửa sổ Cài đặt lên.
- Thống kê hằng ngày và biểu đồ 7 ngày: số lần nhắc, số lần đã nghỉ, thời gian dùng máy, số
  vòng pomodoro và chuỗi ngày liên tiếp.
- Tiếng Anh / Tiếng Việt, giao diện sáng / tối / theo hệ thống, áp dụng ngay.
- Phím tắt toàn cục `Ctrl/Cmd+Shift+B` để xác nhận đã nghỉ.

### Tải và cài đặt

Tải bộ cài phù hợp từ [Releases](https://github.com/khanv02/eyes-20-reminder/releases):

| Nền tảng | Tệp | Cài vào |
|---|---|---|
| Windows 10/11 | `BreakBuddy_0.1.0_x64-setup.exe` (NSIS) | `%LOCALAPPDATA%\BreakBuddy` |
| Windows 10/11 | `BreakBuddy_0.1.0_x64_en-US.msi` | Program Files |
| macOS 12+ | `.dmg` | `/Applications` |

App khởi động trong khay, không mở cửa sổ nào. Mở **Cài đặt** từ menu khay để chọn chu kỳ
nhắc, góc hiển thị, ngôn ngữ và giao diện.

**Khởi động cùng máy.** Mặc định bật. App ghi một mục cho người dùng hiện tại trong
`HKCU\Software\Microsoft\Windows\CurrentVersion\Run` (Windows) hoặc LaunchAgent (macOS),
trỏ tới tệp thực thi đã cài. Tắt trong Cài đặt → Chung để xoá mục này. Nếu bạn di chuyển
hoặc cài lại app, hãy mở app một lần từ vị trí mới để mục khởi động được ghi lại.

### Tự build từ mã nguồn

**Yêu cầu**

| Nền tảng | Cần có |
|---|---|
| Windows 10/11 | Rust 1.85+, MSVC Build Tools (workload C++), WebView2 runtime, Node 20+ |
| macOS 12+ | Rust 1.85+, Xcode command line tools, Node 20+ |

**Chạy thử**

```bash
npm install
npm run tauri dev        # chỉ chạy trong khay, không có cửa sổ chính
```

**Đóng gói bộ cài** — tạo `.msi` + NSIS `.exe` trên Windows, `.dmg` / `.app` trên macOS:

```bash
npm run tauri build
# Kết quả trên Windows: src-tauri/target/release/bundle/{msi,nsis}/
```

**Kiểm thử**

```bash
cd src-tauri && cargo test   # máy trạng thái engine, gộp cài đặt, thống kê
npm run build                # tsc + vite build bản production
```

### Cách hoạt động

```
Ứng dụng Tauri
├─ Lõi Rust (giữ toàn bộ phần đếm giờ)
│  ├─ idle.rs       số giây nhàn rỗi của OS (GetLastInputInfo / CGEventSource…), kiểm tra toàn màn hình
│  ├─ engine.rs     máy trạng thái: Working · Paused · Reminding · Snoozed · Focus · Break…
│  ├─ windows.rs    đặt popup trên màn hình chứa con trỏ, cửa sổ cài đặt/thống kê
│  ├─ tray.rs       icon trạng thái, tooltip, menu
│  ├─ settings.rs   tệp cài đặt JSON, gộp bản vá lồng nhau
│  └─ stats.rs      phiên trong SQLite, tổng hợp 7 ngày, chuỗi ngày
└─ Giao diện React (webview)
   ├─ popup/        mèo đồng hành, hiệu ứng pixel và thẻ bóng thoại nhắc nghỉ
   ├─ pixelfx/      hiệu ứng hạt pixel (tim khi vuốt ve, tia sáng nhắc nghỉ, Zzz ngủ)
   ├─ settings/     Chung · Nhắc nhở · Pomodoro · Giao diện
   └─ stats/        thẻ hôm nay, biểu đồ 7 ngày, chuỗi ngày
```

Lõi chạy tick mỗi giây bằng `Instant` đơn điệu, không dùng giờ hệ thống, nên việc máy ngủ/thức
hay đổi giờ không thể làm sai bộ đếm. Mỗi tick chỉ cộng tối đa 5 giây, và khoảng trống dài hơn
ngưỡng nghỉ tự nhiên được tính là thời gian rời máy. Popup được đồng bộ từ snapshot mỗi giây,
nên chỉ có một nguồn sự thật cho những gì hiển thị trên màn hình.

#### Hợp đồng IPC

| Chiều | Tên | Dữ liệu |
|---|---|---|
| Rust → UI | `timer:tick` | `{ state, activeSec, remainingSec, progress, cycle, cycles, popup, eyeBreak, outsideWorkHours }` |
| Rust → UI | `timer:remind` | `{ kind: "work" \| "break" \| "resume", tip }` |
| Rust → UI | `timer:nudge` | — (popup rung, phát lại chuông) |
| Rust → UI | `pet:walk` | `{ walking, dir }` (điều khiển mèo đi dạo) |
| Rust → UI | `settings:changed` | toàn bộ object cài đặt |
| Rust → UI | `stats:changed` | — (cửa sổ thống kê tải lại) |
| UI → Rust | `complete_break` (hành động chính: bắt đầu nghỉ khi được nhắc, ngược lại là Đã nghỉ), `snooze`, `pause`, `resume_timer` | xem đặc tả §6 |
| UI → Rust | `get_settings`, `update_settings`, `get_stats`, `get_snapshot`, `get_reminder` | — |
| UI → Rust | `open_settings`, `open_stats`, `pet_cat`, `drag_pet`, `end_drag_pet` | — |

#### Phím tắt

| Phím tắt | Hành động |
|---|---|
| `Ctrl/Cmd+Shift+B` | Đã nghỉ (xác nhận lời nhắc / kết thúc giờ nghỉ) |

Popup được tạo với `WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW`, nên có thể bấm chuột nhưng không
bao giờ nhận focus bàn phím. Vì thế đường bàn phím là phím tắt toàn cục, không phải `Enter`.

### Tuỳ chọn

Lưu dạng JSON tại `%APPDATA%\com.breakbuddy.app\settings.json` (Windows) hoặc
`~/Library/Application Support/com.breakbuddy.app/settings.json` (macOS). Tệp thiếu khoá được
gộp với giá trị mặc định, nên tệp cũ hoặc sửa tay vẫn dùng được.

| Khoá | Mặc định | Ý nghĩa |
|---|---|---|
| `mode` | `reminder` | `reminder` hoặc `pomodoro` |
| `workMinutes` | `20` | Số phút dùng thật trước khi nhắc |
| `idleThresholdSec` | `120` | Số giây nhàn rỗi trước khi tạm dừng |
| `naturalBreakSec` | `300` | Số giây rời máy được tính là đã nghỉ và đặt lại bộ đếm |
| `popupCorner` | `bottom-right` | `top-left`, `top-right`, `bottom-left`, `bottom-right` |
| `sound` | `true` | Phát chuông khi nhắc |
| `snoozeEnabled` / `snoozeMinutes` | `true` / `5` | Nút "Nhắc lại sau …" |
| `pomodoro` | `{focus:25, short:5, long:15, cycles:4}` | Thời lượng pomodoro |
| `reminderWithPomodoro` | `true` | Vẫn nhắc 20 phút trong phiên tập trung |
| `autostart` | `true` | Khởi động cùng máy |
| `theme` | `system` | `light`, `dark`, `system` |
| `language` | `en` | `en`, `vi` |
| `workHours` | `null` | `{start:"09:00", end:"18:00"}`; chỉ nhắc trong khoảng này |
| `doNotDisturbFullscreen` | `true` | Hoãn nhắc khi ứng dụng toàn màn hình đang bật |
| `companion` | `"roam"` | `"roam"`, `"corner"`, hoặc `"off"` cho mèo pixel trên màn hình |
| `petAnchor` | `null` | `{xRatio, bottomOffset}` vị trí mèo tự kéo trên màn hình |

### Dữ liệu và quyền riêng tư

- Cài đặt: tệp JSON ở trên. Thống kê: `breakbuddy.db` (SQLite) trong cùng thư mục dữ liệu
  của app. Cả hai được tạo ở lần chạy đầu tiên.
- Chỉ đọc số giây nhàn rỗi của OS và vị trí con trỏ (để chọn màn hình).
- Không ghi phím gõ, không chụp màn hình, không đọc tiêu đề cửa sổ, không gọi mạng, không
  telemetry.
- Gỡ cài đặt sẽ để lại hai tệp này; xoá cả thư mục nếu muốn đặt lại mọi thứ.

### Xử lý sự cố

- **Sau 20 phút không thấy popup** — xem tooltip ở khay. Bộ đếm tạm dừng khi bạn không thao
  tác, khi ngoài `workHours`, khi bị tạm dừng từ menu khay, hoặc khi
  `doNotDisturbFullscreen` đang bật và có ứng dụng toàn màn hình đang focus.
- **Popup hiện sai màn hình** — popup đi theo màn hình chứa con trỏ chuột tại thời điểm nó
  xuất hiện.
- **Khởi động cùng máy không hoạt động** — bật/tắt `Khởi động cùng máy` trong Cài đặt một
  lần; mục khởi động sẽ được ghi lại ở lần thay đổi cài đặt kế tiếp.
- **Đặt lại mọi thứ** — thoát app rồi xoá `%APPDATA%\com.breakbuddy.app` (Windows) hoặc thư
  mục dữ liệu tương đương.

### Cấu trúc dự án

```
.
├─ src/                     giao diện React
│  ├─ popup/Popup.tsx       hoạt ảnh mèo đồng hành & thẻ bóng thoại nhắc nghỉ
│  ├─ popup/PixelFxOverlay.tsx canvas hiệu ứng pixel (tim, tia sáng & Zzz khi ngủ)
│  ├─ pixelfx/              hiệu ứng hạt pixel tuỳ biến từ patch-gg/pixelfx
│  ├─ settings/Settings.tsx các mục cài đặt, áp dụng ngay
│  ├─ stats/Stats.tsx       thẻ hôm nay, biểu đồ 7 ngày, chuỗi ngày
│  ├─ store.ts              store Zustand + đăng ký sự kiện Tauri
│  └─ i18n/{en,vi}.json     toàn bộ chuỗi giao diện
├─ src-tauri/
│  ├─ src/main.rs           điểm vào của binary
│  ├─ src/lib.rs            vòng tick 1 Hz, lệnh IPC, nối tray/autostart
│  ├─ src/engine.rs         máy trạng thái bộ đếm + unit test
│  ├─ src/idle.rs           helper nhàn rỗi / toàn màn hình theo nền tảng
│  ├─ src/windows.rs        đặt popup, mèo đi dạo mượt và quản lý cửa sổ
│  ├─ src/tray.rs           trạng thái icon khay và menu
│  ├─ src/settings.rs       đọc/lưu/gộp cài đặt
│  ├─ src/stats.rs          thống kê SQLite và chuỗi ngày
│  ├─ icons/                icon app + icon khay (working / paused / reminding)
│  ├─ capabilities/         quyền Tauri tối thiểu cho ba cửa sổ
│  └─ tauri.conf.json       không mở cửa sổ khi khởi động; cửa sổ tạo khi cần
├─ public/
│  ├─ mascots/              12 sprite mèo mướp SVG 32×32 có thể thay thế
│  └─ chime.wav             tiếng chuông hai nốt nhẹ
├─ docs/banner.png          banner ở đầu tệp này
├─ installers/              bộ cài Windows đóng gói sẵn (NSIS + MSI)
└─ BreakBuddy_SPEC.md       đặc tả sản phẩm và kỹ thuật
```

### Khác biệt có chủ đích so với đặc tả

- Đặc tả để `mode` loại trừ nhau; ở đây lời nhắc 20 phút vẫn chạy trong phiên tập trung
  (`reminderWithPomodoro`, mặc định bật, có thể tắt). Lần nghỉ mắt không đặt lại thời gian
  tập trung và được lưu là phiên `reminder`, không phải một vòng pomodoro.
- Cài đặt dùng một store JSON nhỏ viết bằng Rust và thống kê dùng `rusqlite` thay cho
  `tauri-plugin-store` / `tauri-plugin-sql`. Toàn bộ logic đếm giờ và CSDL nằm trong Rust,
  nên webview không cần quyền truy cập CSDL.
- i18n dùng bộ nạp từ điển ~20 dòng thay cho i18next (bớt một phụ thuộc).
- Không có auto-updater; đặc tả xếp mục này là tuỳ chọn / v1.1.
- Nhận diện nhàn rỗi trên macOS đã viết nhưng chưa build hay kiểm thử trên macOS trong kho
  mã này. Nhận diện chia sẻ màn hình (không có trong đặc tả) chưa được làm.

### Tài liệu tham khảo

- American Academy of Ophthalmology — [Computers, Digital Devices, and Eye Strain](https://www.aao.org/eye-health/tips-prevention/computer-usage). Tần suất chớp mắt, triệu chứng, khoảng cách và tư thế màn hình, chói loá.
- American Optometric Association — [Computer vision syndrome (Digital eye strain)](https://www.aoa.org/healthy-eyes/eye-and-vision-conditions/computer-vision-syndrome). Quy tắc 20-20-20, nghỉ giữa giờ, ergonomics.
- Johnson S, Rosenfield M. [20-20-20 Rule: Are These Numbers Justified?](https://doi.org/10.1097/opx.0000000000001971) *Optometry and Vision Science*, 2023. Nghiên cứu cho kết quả phủ định đã nêu ở trên.
- Pucker AD, Kerr AM, Sanderson JA, Lievens C. [Digital Eye Strain: Updated Perspectives](https://doi.org/10.2147/opto.s412382) *Clinical Optometry*, 2024. Tổng quan về tỷ lệ mắc, triệu chứng và các can thiệp được nghiên cứu nhiều nhất.

Các tổ chức trên không bảo trợ hay liên kết với dự án này.


