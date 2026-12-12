//! BreakBuddy core: 1 Hz tick loop, IPC commands, tray wiring.
//!
//! The timer lives here, never in the frontend, so it keeps running with no
//! window open.

mod engine;
mod idle;
mod settings;
mod stats;
mod tray;
mod windows;

use engine::{Effect, Engine, RemindKind, Snapshot};
use serde::Serialize;
use settings::Settings;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_autostart::MacosLauncher;

const SHORTCUT: &str = "CommandOrControl+Shift+B";
const USAGE_FLUSH_SECS: u64 = 60;

pub struct AppState {
    settings: Mutex<Settings>,
    engine: Mutex<Engine>,
    db: Mutex<stats::Stats>,
    dir: PathBuf,
    /// SQLite row of the reminder on screen (or snoozed), completed when the user acts.
    session: Mutex<Option<i64>>,
    reminder: Mutex<Option<Reminder>>,
    tray_state: Mutex<&'static str>,
    tray_tooltip: Mutex<String>,
    tip: AtomicUsize,
    /// Local calendar day the stats window was last told about.
    last_day: Mutex<String>,
    /// Unflushed active seconds `(YYYY-MM-DD, secs)` batched to avoid 1 Hz disk fsyncs.
    pending_usage: Mutex<(String, u64)>,
}

#[derive(Clone, Serialize)]
struct Reminder {
    kind: &'static str,
    tip: &'static str,
}

const TIPS: [&str; 4] = ["lookAway", "stretch", "water", "shoulders"];

/// A panic in one holder must not brick every later `lock()`. The data is plain
/// timer state, so recovering the guard is safe.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn flush_usage(state: &AppState) -> bool {
    let (date, secs) = {
        let mut pending = lock(&state.pending_usage);
        let secs = std::mem::take(&mut pending.1);
        (pending.0.clone(), secs)
    };
    if secs == 0 {
        return false;
    }
    lock(&state.db).add_active_secs_on(&date, secs);
    true
}

fn spawn_ticker(app: AppHandle) {
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_secs(1));
        // A single bad tick must never stop every future reminder.
        let tick = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| tick(&app)));
        if tick.is_err() {
            eprintln!("tick failed; continuing");
        }
    });
}

fn tick(app: &AppHandle) {
    let state = app.state::<AppState>();
    let settings = lock(&state.settings).clone();
    let allow_reminders = settings.inside_work_hours();

    let (effects, snapshot, credited) = {
        let mut engine = lock(&state.engine);
        let effects = engine.tick(Instant::now(), idle::idle_seconds(), allow_reminders);
        let credited = engine.take_credited();
        (effects, engine.snapshot(), credited)
    };

    // Midnight rollover: the stats window must repaint even if nobody was at the
    // keyboard, so yesterday's column becomes final and today starts at zero.
    let today = chrono::Local::now().date_naive().to_string();
    let day_changed = {
        let mut last = lock(&state.last_day);
        if *last == today {
            false
        } else {
            *last = today.clone();
            true
        }
    };

    let mut flushed = false;
    if credited > 0 || day_changed {
        let batch = {
            let mut pending = lock(&state.pending_usage);
            if pending.0 != today {
                let prev = std::mem::replace(&mut *pending, (today.clone(), credited));
                Some(prev)
            } else {
                pending.1 += credited;
                if pending.1 >= USAGE_FLUSH_SECS || day_changed {
                    let secs = std::mem::take(&mut pending.1);
                    Some((pending.0.clone(), secs))
                } else {
                    None
                }
            }
        };
        if let Some((date, secs)) = batch {
            if secs > 0 {
                lock(&state.db).add_active_secs_on(&date, secs);
                flushed = true;
            }
        }
    }
    if day_changed || flushed {
        let _ = app.emit("stats:changed", ());
    }

    for effect in effects {
        match effect {
            Effect::Show(kind) => {
                // Arm the popup first: a slow/failed stats write must not delay it.
                let tip = TIPS[state.tip.fetch_add(1, Ordering::Relaxed) % TIPS.len()];
                *lock(&state.reminder) = Some(Reminder { kind: kind.as_str(), tip });
                record_session(&state, &settings, kind, &snapshot);
            }
            Effect::Nudge => {
                // A popup deferred by fullscreen/work hours must not chime from nowhere.
                if windows::popup_visible(app) {
                    let _ = app.emit("timer:nudge", ());
                }
            }
        }
    }

    sync_popup(app, &state, &settings, &snapshot);
    let _ = app.emit("timer:tick", &snapshot);
    update_tray(app, &state, &snapshot, &settings);
}

fn sync_popup(app: &AppHandle, state: &AppState, settings: &Settings, snapshot: &Snapshot) {
    let fullscreen = settings.do_not_disturb_fullscreen && idle::fullscreen_foreground();
    let show_card = snapshot.popup && settings.inside_work_hours() && !fullscreen;
    let allow_pet = !fullscreen;
    let can_roam = !snapshot.outside_work_hours && matches!(snapshot.state, "working" | "focus");

    if !snapshot.popup && snapshot.state != "snoozed" {
        *lock(&state.reminder) = None;
        lock(&state.session).take();
    }

    if windows::sync_companion(
        app,
        show_card,
        &settings.companion,
        &settings.popup_corner,
        allow_pet,
        can_roam,
        settings.pet_anchor.as_ref(),
    ) {
        if let Some(reminder) = lock(&state.reminder).clone() {
            // Only announce a real transition into Card mode: the popup chimes on `timer:remind`.
            let _ = app.emit("timer:remind", reminder);
        }
    }
}

fn refresh_ui(app: &AppHandle) {
    let state = app.state::<AppState>();
    let settings = lock(&state.settings).clone();
    let snapshot = lock(&state.engine).snapshot();
    sync_popup(app, &state, &settings, &snapshot);
    let _ = app.emit("timer:tick", &snapshot);
    update_tray(app, &state, &snapshot, &settings);
}

fn record_session(state: &AppState, settings: &Settings, kind: RemindKind, snapshot: &Snapshot) {
    if lock(&state.session).is_some() {
        return;
    }
    let mode = match kind {
        // An eye break during focus is a reminder, not a completed pomodoro cycle.
        RemindKind::Work if snapshot.eye_break => "reminder",
        RemindKind::Work => settings.mode.as_str(),
        RemindKind::Break => "pomodoro",
        RemindKind::Resume => return,
    };
    flush_usage(state);
    let id = lock(&state.db).record_reminder(mode, snapshot.active_sec);
    if let Some(id) = id {
        lock(&state.session).replace(id);
    }
}

fn complete_session(state: &AppState) {
    flush_usage(state);
    if let Some(id) = lock(&state.session).take() {
        lock(&state.db).complete(id);
    }
}

fn status_text(snapshot: &Snapshot, language: &str) -> String {
    let vi = language == "vi";
    let clock = mmss(snapshot.remaining_sec);
    if !snapshot.popup && snapshot.outside_work_hours && snapshot.state != "paused" {
        if vi { "Ngoài giờ làm việc".to_string() } else { "Outside work hours".to_string() }
    } else {
        match snapshot.state {
            "reminding" | "breakPrompt" | "resumePrompt" => {
                if vi { "Đến giờ nghỉ ✨" } else { "Time for a break ✨" }.to_string()
            }
            "snoozed" => {
                if vi { format!("Nhắc lại sau {clock}") } else { format!("Reminding again in {clock}") }
            }
            "break" => {
                if vi { format!("Đang nghỉ {clock}") } else { format!("On a break {clock}") }
            }
            "paused" => if vi { "Đang tạm dừng".to_string() } else { "Paused".to_string() },
            _ => {
                if vi { format!("Nghỉ sau {clock}") } else { format!("Break in {clock}") }
            }
        }
    }
}

fn update_tray(app: &AppHandle, state: &AppState, snapshot: &Snapshot, settings: &Settings) {
    let icon = if snapshot.popup {
        "reminding"
    } else if snapshot.state == "paused" || snapshot.outside_work_hours {
        "paused"
    } else {
        "working"
    };
    let changed = {
        let mut current = lock(&state.tray_state);
        if *current != icon {
            *current = icon;
            true
        } else {
            false
        }
    };
    if changed {
        tray::set_state(app, icon);
    }

    let text = status_text(snapshot, &settings.language);
    let tooltip = format!("BreakBuddy — {text}");
    let tooltip_changed = {
        let mut last = lock(&state.tray_tooltip);
        if *last != tooltip {
            *last = tooltip.clone();
            true
        } else {
            false
        }
    };
    if tooltip_changed {
        tray::set_tooltip(app, &tooltip);
    }
}

fn mmss(secs: u64) -> String {
    format!("{:02}:{:02}", secs / 60, secs % 60)
}


// ---- actions shared by IPC, tray menu and global shortcut -------------------

/// The one primary action: start the break when prompted, otherwise Done.
pub fn finish(app: &AppHandle) {
    let state = app.state::<AppState>();
    if lock(&state.engine).primary_action(Instant::now()) {
        complete_session(&state);
        let _ = app.emit("stats:changed", ());
    }
    refresh_ui(app);
}

pub fn pause_for(app: &AppHandle, minutes: Option<u64>) {
    let state = app.state::<AppState>();
    let until = match minutes {
        Some(m) => Instant::now() + Duration::from_secs(m.clamp(1, 24 * 60) * 60),
        None => Instant::now() + until_tomorrow(),
    };
    lock(&state.engine).pause(Some(until));
    refresh_ui(app);
}

pub fn resume(app: &AppHandle) {
    lock(&app.state::<AppState>().engine).resume();
    refresh_ui(app);
}

pub fn quit_app(app: &AppHandle) {
    flush_usage(&app.state::<AppState>());
    app.exit(0);
}

fn patch_companion_setting(app: &AppHandle, update: impl FnOnce(&mut Settings)) {
    let state = app.state::<AppState>();
    let next = {
        let mut settings = lock(&state.settings);
        update(&mut settings);
        settings.save(&state.dir);
        settings.clone()
    };
    let _ = app.emit("settings:changed", &next);
    refresh_ui(app);
}

pub fn reset_pet_position(app: &AppHandle) {
    patch_companion_setting(app, |s| s.pet_anchor = None);
}

pub fn hide_companion(app: &AppHandle) {
    patch_companion_setting(app, |s| s.companion = "off".into());
}

fn until_tomorrow() -> Duration {
    duration_until_tomorrow(chrono::Local::now())
}

fn duration_until_tomorrow<Tz: chrono::TimeZone>(now: chrono::DateTime<Tz>) -> Duration {
    let Some(tomorrow) = now.date_naive().succ_opt() else {
        return Duration::from_secs(3600);
    };
    let midnight = tomorrow.and_hms_opt(0, 0, 0).expect("00:00:00 is always valid");
    let target = now
        .timezone()
        .from_local_datetime(&midnight)
        .earliest()
        .or_else(|| {
            tomorrow
                .and_hms_opt(1, 0, 0)
                .and_then(|dt| now.timezone().from_local_datetime(&dt).earliest())
        })
        .unwrap_or_else(|| now.clone() + chrono::Duration::hours(24));
    (target - now).to_std().unwrap_or(Duration::from_secs(3600))
}

// ---- IPC commands -----------------------------------------------------------

#[tauri::command]
async fn complete_break(app: AppHandle) {
    finish(&app);
}

#[tauri::command]
async fn snooze(app: AppHandle, state: State<'_, AppState>, minutes: u64) -> Result<(), ()> {
    lock(&state.engine).snooze(Instant::now(), minutes.clamp(1, 24 * 60));
    refresh_ui(&app);
    Ok(())
}

#[tauri::command]
async fn pause(app: AppHandle, minutes: Option<u64>) {
    pause_for(&app, minutes);
}

#[tauri::command]
async fn resume_timer(app: AppHandle) {
    resume(&app);
}

#[tauri::command]
fn get_settings(state: State<'_, AppState>) -> Settings {
    lock(&state.settings).clone()
}

#[tauri::command]
async fn update_settings(app: AppHandle, state: State<'_, AppState>, patch: serde_json::Value) -> Result<Settings, ()> {
    let (next, language_changed) = {
        let mut settings = lock(&state.settings);
        let before = settings.language.clone();
        settings.apply_patch(patch);
        settings.save(&state.dir);
        (settings.clone(), settings.language != before)
    };
    lock(&state.engine).set_config(next.engine_config());
    apply_autostart(&app, next.autostart);
    if language_changed {
        tray::set_language(&app, &next.language);
    }
    let _ = app.emit("settings:changed", &next);
    refresh_ui(&app);
    Ok(next)
}

#[tauri::command]
fn get_stats(state: State<'_, AppState>) -> Result<stats::StatsPayload, String> {
    flush_usage(&state);
    lock(&state.db).payload().map_err(|err| err.to_string())
}

#[tauri::command]
fn get_snapshot(state: State<'_, AppState>) -> Snapshot {
    lock(&state.engine).snapshot()
}

#[tauri::command]
fn get_reminder(state: State<'_, AppState>) -> Option<Reminder> {
    lock(&state.reminder).clone()
}

#[tauri::command]
async fn open_settings(app: AppHandle) {
    windows::open_settings(&app);
}

#[tauri::command]
async fn open_stats(app: AppHandle) {
    windows::open_stats(&app);
}

#[tauri::command]
async fn pet_cat(app: AppHandle) {
    windows::pause_walk(&app);
}

#[tauri::command]
async fn open_pet_menu(app: AppHandle, state: State<'_, AppState>) -> Result<(), ()> {
    windows::pause_walk(&app);
    let settings = lock(&state.settings).clone();
    let snapshot = lock(&state.engine).snapshot();
    let status = status_text(&snapshot, &settings.language);
    let paused = snapshot.state == "paused";
    let Some(win) = app.get_webview_window(windows::POPUP_LABEL) else {
        return Ok(());
    };
    if let Ok(menu) = tray::pet_context_menu(
        &app,
        &settings.language,
        &status,
        snapshot.popup,
        paused,
        settings.pet_anchor.is_some(),
    ) {
        let _ = win.popup_menu(&menu);
    }
    Ok(())
}

#[tauri::command]
async fn drag_pet(app: AppHandle, dx: f64, dy: f64, start: bool) {
    windows::drag_pet(&app, dx, dy, start);
}

#[tauri::command]
async fn end_drag_pet(app: AppHandle, state: State<'_, AppState>) -> Result<Settings, ()> {
    let anchor = windows::end_drag_pet(&app);
    let next = {
        let mut settings = lock(&state.settings);
        if let Some(a) = anchor {
            settings.pet_anchor = Some(a);
            settings.save(&state.dir);
        }
        settings.clone()
    };
    let _ = app.emit("settings:changed", &next);
    Ok(next)
}

fn apply_autostart(app: &AppHandle, enabled: bool) {
    // Dev/debug binaries load from Vite's devUrl (localhost:1420); registering them for
    // OS autostart launches a broken offline window at login and overwrites release installs.
    if tauri::is_dev() || cfg!(debug_assertions) {
        return;
    }
    use tauri_plugin_autostart::ManagerExt;
    let manager = app.autolaunch();
    let result = if enabled { manager.enable() } else { manager.disable() };
    if let Err(err) = result {
        eprintln!("autostart: {err}");
    }
}


// ---- app entry --------------------------------------------------------------

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // Must be registered first: a second launch hands over to this instance.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            windows::open_settings(app);
        }))
        .plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, None))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state() == tauri_plugin_global_shortcut::ShortcutState::Pressed {
                        finish(app);
                    }
                })
                .build(),
        )
        .invoke_handler(tauri::generate_handler![
            complete_break,
            snooze,
            pause,
            resume_timer,
            get_settings,
            update_settings,
            get_stats,
            get_snapshot,
            get_reminder,
            open_settings,
            open_stats,
            pet_cat,
            open_pet_menu,
            drag_pet,
            end_drag_pet
        ])
        .on_menu_event(|app, event| {
            if let Some(id) = event.id().as_ref().strip_prefix("pet:") {
                tray::handle_menu_event(app, id);
            }
        })
        .setup(|app| {
            use tauri_plugin_global_shortcut::GlobalShortcutExt;

            let handle = app.handle().clone();
            let dir = handle.path().app_config_dir()?;
            let settings = settings::Settings::load(&dir);
            let db_path = handle.path().app_data_dir()?.join("breakbuddy.db");
            if let Some(parent) = db_path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let db = stats::Stats::open(&db_path)?;
            let engine = Engine::new(settings.engine_config(), Instant::now());
            let today = chrono::Local::now().date_naive().to_string();

            app.manage(AppState {
                settings: Mutex::new(settings.clone()),
                engine: Mutex::new(engine),
                db: Mutex::new(db),
                dir,
                session: Mutex::new(None),
                reminder: Mutex::new(None),
                tray_state: Mutex::new("working"),
                tray_tooltip: Mutex::new(String::new()),
                tip: AtomicUsize::new(0),
                last_day: Mutex::new(today.clone()),
                pending_usage: Mutex::new((today, 0)),
            });

            tray::init(&handle, &settings.language)?;
            apply_autostart(&handle, settings.autostart);
            if let Err(err) = handle.global_shortcut().register(SHORTCUT) {
                eprintln!("global shortcut: {err}");
            }
            refresh_ui(&handle);
            spawn_ticker(handle);
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("BreakBuddy failed to start");
}

#[cfg(test)]
mod tests {
    use super::duration_until_tomorrow;
    use chrono::{FixedOffset, TimeZone};

    #[test]
    fn until_tomorrow_computes_calendar_midnight() {
        let tz = FixedOffset::east_opt(7 * 3600).unwrap();

        let noon = tz.with_ymd_and_hms(2026, 6, 15, 12, 0, 0).unwrap();
        assert_eq!(duration_until_tomorrow(noon).as_secs(), 12 * 3600);

        let late = tz.with_ymd_and_hms(2026, 6, 15, 23, 30, 0).unwrap();
        assert_eq!(duration_until_tomorrow(late).as_secs(), 30 * 60);

        let early = tz.with_ymd_and_hms(2026, 6, 15, 0, 15, 0).unwrap();
        assert_eq!(duration_until_tomorrow(early).as_secs(), 23 * 3600 + 45 * 60);
    }
}
