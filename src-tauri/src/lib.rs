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

pub struct AppState {
    settings: Mutex<Settings>,
    engine: Mutex<Engine>,
    db: Mutex<stats::Stats>,
    dir: PathBuf,
    /// SQLite row of the reminder on screen, completed when the user acts.
    session: Mutex<Option<i64>>,
    reminder: Mutex<Option<Reminder>>,
    tray_state: Mutex<&'static str>,
    tip: AtomicUsize,
    /// Local calendar day the stats window was last told about.
    last_day: Mutex<String>,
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

    let (effects, snapshot, credited) = {
        let mut engine = lock(&state.engine);
        let effects = engine.tick(Instant::now(), idle::idle_seconds());
        let credited = engine.take_credited();
        (effects, engine.snapshot(), credited)
    };
    lock(&state.db).add_active_secs(credited);

    // Midnight rollover: the stats window must repaint even if nobody was at the
    // keyboard, so yesterday's column becomes final and today starts at zero.
    let today = chrono::Local::now().date_naive().to_string();
    let day_changed = {
        let mut last = lock(&state.last_day);
        if *last == today {
            false
        } else {
            *last = today;
            true
        }
    };
    if day_changed || (credited > 0 && snapshot.active_sec % 60 == 0) {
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

/// Drives the popup from the snapshot every tick. A card the OS hid, or a show
/// that failed once, is retried instead of staying lost until the app restarts.
fn sync_popup(app: &AppHandle, state: &AppState, settings: &Settings, snapshot: &Snapshot) {
    // Deferring a reminder keeps it armed; it appears as soon as the blocker ends.
    let allowed = settings.inside_work_hours()
        && !(settings.do_not_disturb_fullscreen && idle::fullscreen_foreground());

    if snapshot.popup && allowed {
        if let Some(reminder) = lock(&state.reminder).clone() {
            // Only announce a real transition: the popup chimes on `timer:remind`.
            if windows::show_popup(app, &settings.popup_corner) {
                let _ = app.emit("timer:remind", reminder);
            }
        }
        return;
    }

    if !snapshot.popup {
        *lock(&state.reminder) = None;
        lock(&state.session).take();
    }
    windows::hide_popup(app);
}

fn record_session(state: &AppState, settings: &Settings, kind: RemindKind, snapshot: &Snapshot) {
    let mode = match kind {
        // An eye break during focus is a reminder, not a completed pomodoro cycle.
        RemindKind::Work if snapshot.eye_break => "reminder",
        RemindKind::Work => settings.mode.as_str(),
        RemindKind::Break => "pomodoro",
        RemindKind::Resume => return,
    };
    let id = lock(&state.db).record_reminder(mode, snapshot.active_sec);
    if let Some(id) = id {
        lock(&state.session).replace(id);
    }
}

fn complete_session(state: &AppState) {
    if let Some(id) = lock(&state.session).take() {
        lock(&state.db).complete(id);
    }
}

fn update_tray(app: &AppHandle, state: &AppState, snapshot: &Snapshot, settings: &Settings) {
    let icon = if snapshot.popup {
        "reminding"
    } else if snapshot.state == "paused" {
        "paused"
    } else {
        "working"
    };
    let mut current = lock(&state.tray_state);
    if *current != icon {
        *current = icon;
        tray::set_state(app, icon);
    }
    drop(current);

    let vi = settings.language == "vi";
    let clock = mmss(snapshot.remaining_sec);
    let text = match snapshot.state {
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
    };
    tray::set_tooltip(app, &format!("BreakBuddy — {text}"));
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
    windows::hide_popup(app);
}

pub fn pause_for(app: &AppHandle, minutes: Option<u64>) {
    let state = app.state::<AppState>();
    let until = match minutes {
        Some(m) => Instant::now() + Duration::from_secs(m.clamp(1, 24 * 60) * 60),
        None => Instant::now() + until_tomorrow(),
    };
    lock(&state.engine).pause(Some(until));
    windows::hide_popup(app);
}

pub fn resume(app: &AppHandle) {
    lock(&app.state::<AppState>().engine).resume();
}

fn until_tomorrow() -> Duration {
    use chrono::{Local, TimeZone};
    let now = Local::now();
    let midnight = (now + chrono::Duration::days(1))
        .date_naive()
        .and_hms_opt(0, 0, 0)
        .unwrap_or_else(|| now.naive_local());
    let target = Local.from_local_datetime(&midnight).single().unwrap_or(now);
    (target - now).to_std().unwrap_or(Duration::from_secs(3600))
}

// ---- IPC commands -----------------------------------------------------------

#[tauri::command]
fn complete_break(app: AppHandle) {
    finish(&app);
}

#[tauri::command]
fn snooze(app: AppHandle, state: State<'_, AppState>, minutes: u64) {
    lock(&state.engine).snooze(Instant::now(), minutes.clamp(1, 24 * 60));
    windows::hide_popup(&app);
}

#[tauri::command]
fn pause(app: AppHandle, minutes: Option<u64>) {
    pause_for(&app, minutes);
}

#[tauri::command]
fn resume_timer(app: AppHandle) {
    resume(&app);
}

#[tauri::command]
fn get_settings(state: State<'_, AppState>) -> Settings {
    lock(&state.settings).clone()
}

#[tauri::command]
fn update_settings(app: AppHandle, state: State<'_, AppState>, patch: serde_json::Value) -> Settings {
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
    next
}

#[tauri::command]
fn get_stats(state: State<'_, AppState>) -> Result<stats::StatsPayload, String> {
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
fn open_settings(app: AppHandle) {
    windows::open_settings(&app);
}

#[tauri::command]
fn open_stats(app: AppHandle) {
    windows::open_stats(&app);
}

#[tauri::command]
fn quit(app: AppHandle) {
    app.exit(0);
}

fn apply_autostart(app: &AppHandle, enabled: bool) {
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
            if let Some(win) = app.get_webview_window(windows::SETTINGS_LABEL) {
                let _ = win.show();
                let _ = win.set_focus();
            }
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
            quit
        ])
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

            app.manage(AppState {
                settings: Mutex::new(settings.clone()),
                engine: Mutex::new(engine),
                db: Mutex::new(db),
                dir,
                session: Mutex::new(None),
                reminder: Mutex::new(None),
                tray_state: Mutex::new("working"),
                tip: AtomicUsize::new(0),
                last_day: Mutex::new(chrono::Local::now().date_naive().to_string()),
            });

            tray::init(&handle, &settings.language)?;
            apply_autostart(&handle, settings.autostart);
            if let Err(err) = handle.global_shortcut().register(SHORTCUT) {
                eprintln!("global shortcut: {err}");
            }
            spawn_ticker(handle);
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("BreakBuddy failed to start");
}

