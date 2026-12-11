//! Window management: one no-focus companion/reminder window (compact pixel
//! pet or expanded speech-bubble card) plus the settings and stats windows.

use serde::Serialize;
use std::collections::HashSet;
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};
use tauri::{
    AppHandle, Emitter, LogicalSize, Manager, Monitor, PhysicalPosition, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};

pub const POPUP_LABEL: &str = "popup";
pub const SETTINGS_LABEL: &str = "settings";
pub const STATS_LABEL: &str = "stats";

const PET_W: f64 = 148.0;
const PET_H: f64 = 152.0;
const CARD_W: f64 = 320.0;
const CARD_H: f64 = 296.0;
const MARGIN: f64 = 16.0;
const PET_EDGE_MARGIN: f64 = 0.0;
const WALK_STEP_MS: u64 = 16;
const STAND_UP_MS: u64 = 180;

#[derive(Clone, Copy, PartialEq, Eq)]
enum PopupMode {
    Hidden,
    Pet,
    Card,
}

#[derive(Clone, Serialize)]
struct PetWalk {
    walking: bool,
    dir: i8,
}

struct PopupController {
    mode: PopupMode,
    walking: bool,
    walk_gen: u64,
    dir: i8,
    pet_x: Option<i32>,
    pet_y: Option<i32>,
    next_walk_at: Instant,
    last_companion: String,
    last_corner: String,
    rng: u64,
    opening: HashSet<String>,
}

impl PopupController {
    fn new() -> Self {
        Self {
            mode: PopupMode::Hidden,
            walking: false,
            walk_gen: 0,
            dir: 1,
            pet_x: None,
            pet_y: None,
            // First stroll begins shortly after launch so the user notices the pet.
            next_walk_at: Instant::now() + Duration::from_secs(8),
            last_companion: String::new(),
            last_corner: String::new(),
            rng: 0x9E37_79B9_7F4A_7C15,
            opening: HashSet::new(),
        }
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng = x;
        x
    }

    fn next_pause(&mut self) -> Duration {
        Duration::from_secs(25 + (self.next_u64() % 21))
    }
}

static CTRL: LazyLock<Mutex<PopupController>> = LazyLock::new(|| Mutex::new(PopupController::new()));

fn lock_ctrl() -> std::sync::MutexGuard<'static, PopupController> {
    CTRL.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn emit_walk(app: &AppHandle, walking: bool, dir: i8) {
    let _ = app.emit("pet:walk", PetWalk { walking, dir });
}

/// Synchronizes the single popup window between Hidden, compact Pet, and Card.
/// Returns `true` only when transitioning into `Card` so callers emit `timer:remind` once.
pub fn sync_companion(
    app: &AppHandle,
    show_card: bool,
    companion: &str,
    corner: &str,
    allow_pet: bool,
    can_roam: bool,
) -> bool {
    let norm_companion = match companion {
        "off" => "off",
        "corner" => "corner",
        _ => "roam",
    };

    if show_card {
        let Some(win) = ensure_popup(app) else { return false };
        let visible = window_visible(&win);
        let (stop_dir, pet_x) = {
            let mut ctrl = lock_ctrl();
            if ctrl.mode == PopupMode::Card && visible {
                return false;
            }
            let stop_dir = cancel_walk(&mut ctrl);
            (stop_dir, ctrl.pet_x)
        };
        if let Some(dir) = stop_dir {
            emit_walk(app, false, dir);
        }

        let _ = win.set_size(LogicalSize::new(CARD_W, CARD_H));
        if let Some(monitor) = target_monitor(app) {
            let (x, y) = card_position(&monitor, corner, norm_companion, pet_x);
            let _ = win.set_position(PhysicalPosition::new(x, y));
        }
        let _ = win.set_always_on_top(true);
        if !present(&win) {
            return false;
        }
        lock_ctrl().mode = PopupMode::Card;
        return true;
    }

    if !allow_pet || norm_companion == "off" {
        hide_popup(app);
        return false;
    }

    let Some(win) = ensure_popup(app) else { return false };
    let visible = window_visible(&win);
    let mut ctrl = lock_ctrl();
    let need_layout = ctrl.mode != PopupMode::Pet
        || !visible
        || ctrl.last_companion != norm_companion
        || (norm_companion == "corner" && ctrl.last_corner != corner);

    if need_layout {
        let stop_dir = cancel_walk(&mut ctrl);
        let saved_x = ctrl.pet_x;
        let saved_y = ctrl.pet_y;
        ctrl.last_companion = norm_companion.to_string();
        ctrl.last_corner = corner.to_string();
        drop(ctrl);

        if let Some(dir) = stop_dir {
            emit_walk(app, false, dir);
        }

        let _ = win.set_size(LogicalSize::new(PET_W, PET_H));
        let mut placed = None;
        let monitor = if norm_companion == "roam" {
            pet_monitor(app, saved_x, saved_y)
        } else {
            target_monitor(app)
        };
        if let Some(monitor) = monitor {
            let (x, y) = pet_position(&monitor, corner, norm_companion, saved_x);
            let _ = win.set_position(PhysicalPosition::new(x, y));
            placed = Some((x, y));
        }
        let _ = win.set_always_on_top(true);
        if present(&win) {
            let mut ctrl = lock_ctrl();
            ctrl.mode = PopupMode::Pet;
            if let Some((x, y)) = placed {
                ctrl.pet_x = Some(x);
                ctrl.pet_y = Some(y);
            }
        }
        return false;
    }

    if norm_companion == "roam" {
        if !can_roam {
            let stop_dir = cancel_walk(&mut ctrl);
            drop(ctrl);
            if let Some(dir) = stop_dir {
                emit_walk(app, false, dir);
            }
        } else if !ctrl.walking && Instant::now() >= ctrl.next_walk_at {
            maybe_start_walk(app, ctrl);
        }
    } else {
        let stop_dir = cancel_walk(&mut ctrl);
        drop(ctrl);
        if let Some(dir) = stop_dir {
            emit_walk(app, false, dir);
        }
    }

    false
}

/// Whether the expanded reminder card is currently visible on screen.
pub fn popup_visible(app: &AppHandle) -> bool {
    let mode = lock_ctrl().mode;
    mode == PopupMode::Card
        && app
            .get_webview_window(POPUP_LABEL)
            .is_some_and(|win| window_visible(&win))
}

/// Stops any active stroll immediately (e.g. when the user pets the cat) and
/// resets the cooldown so it stays put for a moment.
pub fn pause_walk(app: &AppHandle) {
    let stop_dir = {
        let mut ctrl = lock_ctrl();
        let dir = cancel_walk(&mut ctrl);
        ctrl.next_walk_at = Instant::now() + ctrl.next_pause();
        dir
    };
    if let Some(dir) = stop_dir {
        emit_walk(app, false, dir);
    }
}

pub fn hide_popup(app: &AppHandle) {
    let stop_dir = {
        let mut ctrl = lock_ctrl();
        let dir = cancel_walk(&mut ctrl);
        ctrl.mode = PopupMode::Hidden;
        dir
    };
    if let Some(dir) = stop_dir {
        emit_walk(app, false, dir);
    }
    let Some(win) = app.get_webview_window(POPUP_LABEL) else { return };
    if !window_visible(&win) {
        return;
    }
    #[cfg(windows)]
    {
        // Shown with raw ShowWindow (SW_SHOWNOACTIVATE), so hide the same way:
        // Tauri still believes the window is hidden and its hide() is a no-op.
        use windows_sys::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_HIDE};
        if let Ok(hwnd) = win.hwnd() {
            unsafe { ShowWindow(hwnd.0, SW_HIDE) };
            return;
        }
    }
    let _ = win.hide();
}

fn cancel_walk(ctrl: &mut PopupController) -> Option<i8> {
    if ctrl.walking {
        ctrl.walk_gen = ctrl.walk_gen.wrapping_add(1);
        ctrl.walking = false;
        ctrl.next_walk_at = Instant::now() + ctrl.next_pause();
        Some(ctrl.dir)
    } else {
        None
    }
}

fn maybe_start_walk(app: &AppHandle, mut ctrl: std::sync::MutexGuard<'static, PopupController>) {
    let Some(monitor) = pet_monitor(app, ctrl.pet_x, ctrl.pet_y) else { return };
    let scale = monitor.scale_factor();
    let area = monitor.work_area();
    let w = (PET_W * scale).round() as i32;
    let h = (PET_H * scale).round() as i32;
    let margin = (MARGIN * scale).round() as i32;
    let left = area.position.x + margin;
    let right = (area.position.x + area.size.width as i32 - w - margin).max(left);
    let y = area.position.y + area.size.height as i32 - h - (PET_EDGE_MARGIN * scale).round() as i32;

    let cur_x = ctrl.pet_x.unwrap_or(right).clamp(left, right);
    let min_step = (120.0 * scale).round() as i32;
    let max_step = (420.0 * scale).round() as i32;
    let avail_left = cur_x - left;
    let avail_right = right - cur_x;

    let dir: i8 = match (avail_left >= min_step, avail_right >= min_step) {
        (true, true) => if ctrl.next_u64() & 1 == 0 { -1 } else { 1 },
        (true, false) => -1,
        (false, true) => 1,
        (false, false) => {
            ctrl.next_walk_at = Instant::now() + ctrl.next_pause();
            return;
        }
    };

    let avail = if dir < 0 { avail_left } else { avail_right }.min(max_step);
    let span = (avail - min_step).max(0) as u64 + 1;
    let dist = min_step + (ctrl.next_u64() % span) as i32;
    let target_x = (cur_x + i32::from(dir) * dist).clamp(left, right);
    if target_x == cur_x {
        ctrl.next_walk_at = Instant::now() + ctrl.next_pause();
        return;
    }

    ctrl.walk_gen = ctrl.walk_gen.wrapping_add(1);
    let walk_id = ctrl.walk_gen;
    ctrl.walking = true;
    ctrl.dir = dir;
    ctrl.pet_x = Some(cur_x);
    ctrl.pet_y = Some(y);
    drop(ctrl);

    emit_walk(app, true, dir);

    let app_handle = app.clone();
    let dist_logical = f64::from((target_x - cur_x).abs()) / scale;
    let total_dur = Duration::from_secs_f64((dist_logical / 72.0).clamp(1.6, 5.5));
    std::thread::spawn(move || {
        // Brief stand-up pause so the cat stretches before gliding horizontally.
        let stand_start = Instant::now();
        while stand_start.elapsed() < Duration::from_millis(STAND_UP_MS) {
            std::thread::sleep(Duration::from_millis(WALK_STEP_MS));
            let c = lock_ctrl();
            if c.walk_gen != walk_id || c.mode != PopupMode::Pet || !c.walking {
                return;
            }
        }

        let move_start = Instant::now();
        let mut last_x = cur_x;
        loop {
            std::thread::sleep(Duration::from_millis(WALK_STEP_MS));
            let t = (move_start.elapsed().as_secs_f64() / total_dur.as_secs_f64()).min(1.0);
            let eased = 0.5 - 0.5 * (std::f64::consts::PI * t).cos();
            let next_x = (f64::from(cur_x) + f64::from(target_x - cur_x) * eased).round() as i32;

            {
                let mut c = lock_ctrl();
                if c.walk_gen != walk_id || c.mode != PopupMode::Pet || !c.walking {
                    break;
                }
                c.pet_x = Some(next_x);
                c.pet_y = Some(y);
            }

            if next_x != last_x {
                if let Some(win) = app_handle.get_webview_window(POPUP_LABEL) {
                    let _ = win.set_position(PhysicalPosition::new(next_x, y));
                    last_x = next_x;
                } else {
                    lock_ctrl().walking = false;
                    break;
                }
            }

            if t >= 1.0 {
                let finished = {
                    let mut c = lock_ctrl();
                    if c.walk_gen == walk_id && c.walking {
                        c.walking = false;
                        c.next_walk_at = Instant::now() + c.next_pause();
                        true
                    } else {
                        false
                    }
                };
                if finished {
                    emit_walk(&app_handle, false, dir);
                }
                break;
            }
        }
    });
}

fn ensure_popup(app: &AppHandle) -> Option<WebviewWindow> {
    if let Some(win) = app.get_webview_window(POPUP_LABEL) {
        return Some(win);
    }
    match build_popup(app) {
        Ok(win) => Some(win),
        Err(err) => {
            eprintln!("popup build failed: {err}");
            None
        }
    }
}

fn target_monitor(app: &AppHandle) -> Option<Monitor> {
    if let Ok(cursor) = app.cursor_position() {
        if let Ok(Some(monitor)) = app.monitor_from_point(cursor.x, cursor.y) {
            return Some(monitor);
        }
    }
    app.primary_monitor().ok().flatten()
}

fn pet_monitor(app: &AppHandle, pet_x: Option<i32>, pet_y: Option<i32>) -> Option<Monitor> {
    if let (Some(px), Some(py)) = (pet_x, pet_y) {
        if let Ok(Some(monitor)) = app.monitor_from_point(f64::from(px), f64::from(py)) {
            return Some(monitor);
        }
    }
    target_monitor(app)
}

fn bounds(monitor: &Monitor, logical_w: f64, logical_h: f64, edge_margin: f64) -> (i32, i32, i32, i32, i32) {
    let area = monitor.work_area();
    let scale = monitor.scale_factor();
    let w = (logical_w * scale).round() as i32;
    let h = (logical_h * scale).round() as i32;
    let side_margin = (MARGIN * scale).round() as i32;
    let y_margin = (edge_margin * scale).round() as i32;
    let left = area.position.x + side_margin;
    let top = area.position.y + side_margin;
    let right = (area.position.x + area.size.width as i32 - w - side_margin).max(left);
    let bottom = (area.position.y + area.size.height as i32 - h - y_margin).max(top);
    (left, top, right, bottom, w)
}

fn corner_coords(corner: &str, left: i32, top: i32, right: i32, bottom: i32) -> (i32, i32) {
    let x = if corner.ends_with("left") { left } else { right };
    let y = if corner.starts_with("top") { top } else { bottom };
    (x, y)
}

fn pet_position(monitor: &Monitor, corner: &str, companion: &str, saved_x: Option<i32>) -> (i32, i32) {
    let (left, top, right, bottom, _) = bounds(monitor, PET_W, PET_H, PET_EDGE_MARGIN);
    if companion == "corner" {
        return corner_coords(corner, left, top, right, bottom);
    }
    let area = monitor.work_area();
    let x = saved_x
        .filter(|&px| px >= area.position.x && px <= area.position.x + area.size.width as i32)
        .map(|px| px.clamp(left, right))
        .unwrap_or_else(|| corner_coords(corner, left, top, right, bottom).0);
    (x, bottom)
}

fn clamp_card_x(pet_x: i32, pet_w: i32, card_w: i32, left: i32, right: i32) -> i32 {
    (pet_x + pet_w / 2 - card_w / 2).clamp(left, right)
}

fn card_position(monitor: &Monitor, corner: &str, companion: &str, pet_x: Option<i32>) -> (i32, i32) {
    let (left, top, right, bottom, card_w) = bounds(monitor, CARD_W, CARD_H, PET_EDGE_MARGIN);
    if companion == "roam" {
        if let Some(px) = pet_x {
            let area = monitor.work_area();
            if px >= area.position.x && px <= area.position.x + area.size.width as i32 {
                let pet_w = (PET_W * monitor.scale_factor()).round() as i32;
                return (clamp_card_x(px, pet_w, card_w, left, right), bottom);
            }
        }
    }
    corner_coords(corner, left, top, right, bottom)
}

fn window_visible(win: &WebviewWindow) -> bool {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{IsIconic, IsWindowVisible};
        if let Ok(hwnd) = win.hwnd() {
            let handle = hwnd.0;
            // SAFETY: read-only queries on a window handle this app owns.
            return unsafe { IsWindowVisible(handle) != 0 && IsIconic(handle) == 0 };
        }
    }
    win.is_visible().unwrap_or(false)
}

fn present(win: &WebviewWindow) -> bool {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_SHOWNOACTIVATE};
        if let Ok(hwnd) = win.hwnd() {
            // Show without activating: the user's keyboard focus must stay put.
            unsafe { ShowWindow(hwnd.0, SW_SHOWNOACTIVATE) };
            return window_visible(win);
        }
    }
    win.show().is_ok() && window_visible(win)
}

/// Borderless tool window that never takes focus (WCAG-friendly: clicks still work).
#[cfg(windows)]
fn no_activate(win: &WebviewWindow) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetWindowLongPtrW, SetWindowLongPtrW, GWL_EXSTYLE, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
    };
    let Ok(hwnd) = win.hwnd() else { return };
    let hwnd = hwnd.0;
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let extra = (WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW) as isize;
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style | extra);
    }
}

#[cfg(not(windows))]
fn no_activate(_win: &WebviewWindow) {}

fn build_popup(app: &AppHandle) -> tauri::Result<WebviewWindow> {
    let win = WebviewWindowBuilder::new(app, POPUP_LABEL, WebviewUrl::App("index.html".into()))
        .title("BreakBuddy")
        .inner_size(PET_W, PET_H)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .focused(false)
        // Not focusable: clicks work, keyboard focus never moves away from the user's app.
        .focusable(false)
        .resizable(false)
        .visible(false)
        .build()?;
    no_activate(&win);
    Ok(win)
}

/// Opens (or focuses) a normal window for settings / stats off the calling UI thread
/// so WebView2 on Windows never deadlocks waiting for its own IPC handler.
pub fn open_window(app: &AppHandle, label: &str, title: &str, width: f64, height: f64) {
    if let Some(win) = app.get_webview_window(label) {
        let _ = win.show();
        let _ = win.unminimize();
        let _ = win.set_focus();
        return;
    }
    if !lock_ctrl().opening.insert(label.to_string()) {
        return;
    }
    let app = app.clone();
    let label = label.to_string();
    let title = title.to_string();
    tauri::async_runtime::spawn_blocking(move || {
        if let Some(win) = app.get_webview_window(&label) {
            lock_ctrl().opening.remove(&label);
            let _ = win.show();
            let _ = win.unminimize();
            let _ = win.set_focus();
            return;
        }
        let built = WebviewWindowBuilder::new(&app, &label, WebviewUrl::App("index.html".into()))
            .title(&title)
            .inner_size(width, height)
            .min_inner_size(width, height)
            .resizable(true)
            .center()
            .build();
        lock_ctrl().opening.remove(&label);
        if let Err(err) = built {
            eprintln!("{label} window failed: {err}");
        }
    });
}

pub fn open_settings(app: &AppHandle) {
    open_window(app, SETTINGS_LABEL, "BreakBuddy — Settings", 480.0, 620.0);
}

pub fn open_stats(app: &AppHandle) {
    open_window(app, STATS_LABEL, "BreakBuddy — Stats", 440.0, 520.0);
}

#[cfg(test)]
mod tests {
    use super::{clamp_card_x, corner_coords};

    #[test]
    fn card_centers_over_pet_and_clamps_including_negative_monitors() {
        // Centered within monitor bounds
        assert_eq!(clamp_card_x(800, 148, 320, 16, 1584), 714);
        // Clamped to left margin when pet is near left edge
        assert_eq!(clamp_card_x(16, 148, 320, 16, 1584), 16);
        // Clamped to right edge when pet is near right edge
        assert_eq!(clamp_card_x(1750, 148, 320, 16, 1584), 1584);
        // Secondary monitor to the left (negative physical X coordinates)
        assert_eq!(clamp_card_x(-1000, 148, 320, -1904, -336), -1086);
        assert_eq!(clamp_card_x(-1900, 148, 320, -1904, -336), -1904);
    }

    #[test]
    fn corner_coords_maps_all_four_corners() {
        assert_eq!(corner_coords("top-left", 16, 16, 1584, 800), (16, 16));
        assert_eq!(corner_coords("top-right", 16, 16, 1584, 800), (1584, 16));
        assert_eq!(corner_coords("bottom-left", 16, 16, 1584, 800), (16, 800));
        assert_eq!(corner_coords("bottom-right", 16, 16, 1584, 800), (1584, 800));
    }
}
