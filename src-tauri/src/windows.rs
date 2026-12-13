//! Window management: one no-focus companion/reminder window (compact pixel
//! pet or expanded speech-bubble card) plus the settings and stats windows.

use crate::settings::PetAnchor;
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
    dragging: bool,
    drag_origin: Option<(i32, i32)>,
    walk_gen: u64,
    dir: i8,
    pet_x: Option<i32>,
    pet_y: Option<i32>,
    next_walk_at: Instant,
    last_companion: String,
    last_corner: String,
    last_anchor: Option<PetAnchor>,
    rng: u64,
    opening: HashSet<String>,
}

impl PopupController {
    fn new() -> Self {
        Self {
            mode: PopupMode::Hidden,
            walking: false,
            dragging: false,
            drag_origin: None,
            walk_gen: 0,
            dir: 1,
            pet_x: None,
            pet_y: None,
            // First stroll begins shortly after launch so the user notices the pet.
            next_walk_at: Instant::now() + Duration::from_secs(8),
            last_companion: String::new(),
            last_corner: String::new(),
            last_anchor: None,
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
    anchor: Option<&PetAnchor>,
) -> bool {
    let norm_companion = match companion {
        "off" => "off",
        "corner" => "corner",
        _ => "roam",
    };

    if show_card {
        let Some(win) = ensure_popup(app) else { return false };
        let visible = window_visible(&win);
        let (already_card, stop_dir, pet_x, pet_y) = {
            let mut ctrl = lock_ctrl();
            if ctrl.mode == PopupMode::Card && visible {
                (true, None, None, None)
            } else {
                ctrl.dragging = false;
                ctrl.drag_origin = None;
                let stop_dir = cancel_walk(&mut ctrl);
                (false, stop_dir, ctrl.pet_x, ctrl.pet_y)
            }
        };
        if already_card {
            ensure_topmost(&win);
            return false;
        }
        if let Some(dir) = stop_dir {
            emit_walk(app, false, dir);
        }

        let _ = win.set_size(LogicalSize::new(CARD_W, CARD_H));
        let monitor = if norm_companion == "off" {
            target_monitor(app)
        } else {
            pet_monitor(app, pet_x, pet_y)
        };
        if let Some(monitor) = monitor {
            let (x, y) = card_position(&monitor, corner, norm_companion, pet_x, anchor);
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

    if lock_ctrl().dragging {
        return false;
    }

    let Some(win) = ensure_popup(app) else { return false };
    let visible = window_visible(&win);
    let mut ctrl = lock_ctrl();
    let need_layout = ctrl.mode != PopupMode::Pet
        || !visible
        || ctrl.last_companion != norm_companion
        || ctrl.last_anchor.as_ref() != anchor
        || (norm_companion == "corner" && ctrl.last_corner != corner);

    if need_layout {
        let stop_dir = cancel_walk(&mut ctrl);
        // Clear saved coordinates when the user resets to default bottom position.
        if anchor.is_none() && ctrl.last_anchor.is_some() {
            ctrl.pet_x = None;
            ctrl.pet_y = None;
        }
        let saved_x = ctrl.pet_x;
        let saved_y = ctrl.pet_y;
        ctrl.last_companion = norm_companion.to_string();
        ctrl.last_corner = corner.to_string();
        ctrl.last_anchor = anchor.cloned();
        drop(ctrl);

        if let Some(dir) = stop_dir {
            emit_walk(app, false, dir);
        }

        let _ = win.set_size(LogicalSize::new(PET_W, PET_H));
        let mut placed = None;
        let monitor = if norm_companion == "roam" || anchor.is_some() {
            pet_monitor(app, saved_x, saved_y)
        } else {
            target_monitor(app)
        };
        if let Some(monitor) = monitor {
            let (x, y) = pet_position(&monitor, corner, norm_companion, saved_x, anchor);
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

    drop(ctrl);
    ensure_topmost(&win);

    let mut ctrl = lock_ctrl();
    if norm_companion == "roam" {
        if !can_roam {
            let stop_dir = cancel_walk(&mut ctrl);
            drop(ctrl);
            if let Some(dir) = stop_dir {
                emit_walk(app, false, dir);
            }
        } else if !ctrl.walking && Instant::now() >= ctrl.next_walk_at {
            maybe_start_walk(app, ctrl, anchor);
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
        ctrl.dragging = false;
        ctrl.drag_origin = None;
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

fn maybe_start_walk(
    app: &AppHandle,
    mut ctrl: std::sync::MutexGuard<'static, PopupController>,
    anchor: Option<&PetAnchor>,
) {
    let Some(monitor) = pet_monitor(app, ctrl.pet_x, ctrl.pet_y) else { return };
    let scale = monitor.scale_factor();
    let (left, top, right, bottom, _) = bounds(&monitor, PET_W, PET_H, PET_EDGE_MARGIN);
    let y = anchor.map_or(bottom, |a| anchor_y(top, bottom, a.bottom_offset, scale));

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
    let total_dur = Duration::from_secs_f64((dist_logical / 36.0).clamp(2.5, 11.5));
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

/// Moves the compact pet window smoothly while the user drags it without stealing focus.
pub fn drag_pet(app: &AppHandle, dx: f64, dy: f64, start: bool) {
    let Some(win) = app.get_webview_window(POPUP_LABEL) else { return };
    let scale = win.scale_factor().unwrap_or(1.0);
    let need_outer = {
        let ctrl = lock_ctrl();
        if ctrl.mode != PopupMode::Pet || (!start && !ctrl.dragging) {
            return;
        }
        start && (ctrl.pet_x.is_none() || ctrl.pet_y.is_none())
    };
    let fallback_pos = if need_outer {
        win.outer_position().ok().map(|p| (p.x, p.y))
    } else {
        None
    };

    let (stop_dir, origin) = {
        let mut ctrl = lock_ctrl();
        if ctrl.mode != PopupMode::Pet || (!start && !ctrl.dragging) {
            return;
        }
        let stop_dir = cancel_walk(&mut ctrl);
        if start {
            ctrl.dragging = true;
            let orig = ctrl
                .pet_x
                .zip(ctrl.pet_y)
                .or(fallback_pos)
                .unwrap_or((0, 0));
            ctrl.drag_origin = Some(orig);
        }
        (stop_dir, ctrl.drag_origin.unwrap_or((0, 0)))
    };

    if let Some(dir) = stop_dir {
        emit_walk(app, false, dir);
    }

    let raw_x = origin.0 + (dx * scale).round() as i32;
    let raw_y = origin.1 + (dy * scale).round() as i32;
    let center_x = f64::from(raw_x) + PET_W * scale * 0.5;
    let center_y = f64::from(raw_y) + PET_H * scale * 0.5;
    let monitor = app
        .monitor_from_point(center_x, center_y)
        .ok()
        .flatten()
        .or_else(|| pet_monitor(app, Some(origin.0), Some(origin.1)));

    let (nx, ny) = if let Some(monitor) = monitor {
        let (left, top, right, bottom, _) = bounds(&monitor, PET_W, PET_H, PET_EDGE_MARGIN);
        (raw_x.clamp(left, right), raw_y.clamp(top, bottom))
    } else {
        (raw_x, raw_y)
    };

    {
        let mut ctrl = lock_ctrl();
        ctrl.pet_x = Some(nx);
        ctrl.pet_y = Some(ny);
    }
    let _ = win.set_position(PhysicalPosition::new(nx, ny));
}

/// Finalizes a user drag and returns the clamped relative `PetAnchor` to persist.
pub fn end_drag_pet(app: &AppHandle) -> Option<PetAnchor> {
    let (pet_x, pet_y) = {
        let mut ctrl = lock_ctrl();
        ctrl.dragging = false;
        ctrl.drag_origin = None;
        ctrl.next_walk_at = Instant::now() + ctrl.next_pause();
        (ctrl.pet_x, ctrl.pet_y)
    };
    let (px, py) = pet_x.zip(pet_y)?;
    let monitor = pet_monitor(app, Some(px), Some(py))?;
    let (left, _, right, bottom, _) = bounds(&monitor, PET_W, PET_H, PET_EDGE_MARGIN);
    let anchor = anchor_from_coords(px, py, left, right, bottom, monitor.scale_factor());
    lock_ctrl().last_anchor = Some(anchor.clone());
    Some(anchor)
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

fn anchor_y(top: i32, bottom: i32, bottom_offset: f64, scale: f64) -> i32 {
    (bottom - (bottom_offset.max(0.0) * scale).round() as i32).clamp(top, bottom)
}

fn anchor_x(left: i32, right: i32, x_ratio: f64) -> i32 {
    if right <= left {
        return left;
    }
    (f64::from(left) + f64::from(right - left) * x_ratio.clamp(0.0, 1.0)).round() as i32
}

fn anchor_from_coords(
    x: i32,
    y: i32,
    left: i32,
    right: i32,
    bottom: i32,
    scale: f64,
) -> PetAnchor {
    let x_ratio = if right <= left {
        0.0
    } else {
        (f64::from(x - left) / f64::from(right - left)).clamp(0.0, 1.0)
    };
    let bottom_offset = (f64::from((bottom - y).max(0)) / scale.max(0.5)).round();
    PetAnchor {
        x_ratio,
        bottom_offset,
    }
}

fn pet_position(
    monitor: &Monitor,
    corner: &str,
    companion: &str,
    saved_x: Option<i32>,
    anchor: Option<&PetAnchor>,
) -> (i32, i32) {
    let (left, top, right, bottom, _) = bounds(monitor, PET_W, PET_H, PET_EDGE_MARGIN);
    let y = anchor.map_or(bottom, |a| anchor_y(top, bottom, a.bottom_offset, monitor.scale_factor()));
    if companion == "corner" {
        return match anchor {
            Some(a) => (anchor_x(left, right, a.x_ratio), y),
            None => corner_coords(corner, left, top, right, bottom),
        };
    }
    let area = monitor.work_area();
    let x = saved_x
        .filter(|&px| px >= area.position.x && px <= area.position.x + area.size.width as i32)
        .map(|px| px.clamp(left, right))
        .or_else(|| anchor.map(|a| anchor_x(left, right, a.x_ratio)))
        .unwrap_or_else(|| corner_coords(corner, left, top, right, bottom).0);
    (x, y)
}

fn clamp_card_x(pet_x: i32, pet_w: i32, card_w: i32, left: i32, right: i32) -> i32 {
    (pet_x + pet_w / 2 - card_w / 2).clamp(left, right)
}

fn card_position(
    monitor: &Monitor,
    corner: &str,
    companion: &str,
    pet_x: Option<i32>,
    anchor: Option<&PetAnchor>,
) -> (i32, i32) {
    let (left, top, right, bottom, card_w) = bounds(monitor, CARD_W, CARD_H, PET_EDGE_MARGIN);
    let scale = monitor.scale_factor();
    let y = anchor.map_or(bottom, |a| anchor_y(top, bottom, a.bottom_offset, scale));
    if companion == "roam" || anchor.is_some() {
        if let Some(px) = pet_x {
            let area = monitor.work_area();
            if px >= area.position.x && px <= area.position.x + area.size.width as i32 {
                let pet_w = (PET_W * scale).round() as i32;
                return (clamp_card_x(px, pet_w, card_w, left, right), y);
            }
        }
        if let Some(a) = anchor {
            let pet_w = (PET_W * scale).round() as i32;
            let (p_left, _, p_right, _, _) = bounds(monitor, PET_W, PET_H, PET_EDGE_MARGIN);
            let px = anchor_x(p_left, p_right, a.x_ratio);
            return (clamp_card_x(px, pet_w, card_w, left, right), y);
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
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            SetWindowPos, ShowWindow, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOOWNERZORDER,
            SWP_NOSIZE, SW_SHOWNOACTIVATE,
        };
        if let Ok(hwnd) = win.hwnd() {
            // Show without activating: the user's keyboard focus must stay put.
            unsafe {
                ShowWindow(hwnd.0, SW_SHOWNOACTIVATE);
                SetWindowPos(
                    hwnd.0,
                    HWND_TOPMOST,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER,
                );
            }
            return window_visible(win);
        }
    }
    win.show().is_ok() && window_visible(win)
}

/// Keeps the popup above other topmost windows (taskbar, borderless games,
/// overlays) without stealing focus, while yielding to open Win32 popup menus.
#[cfg(windows)]
fn ensure_topmost(win: &WebviewWindow) {
    use windows_sys::Win32::Foundation::RECT;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetClassNameW, GetWindow, GetWindowRect, IsWindowVisible, SetWindowPos, GW_HWNDPREV,
        HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOOWNERZORDER, SWP_NOSIZE,
    };
    let Ok(hwnd) = win.hwnd() else { return };
    let handle = hwnd.0;
    let mut needs_raise = false;
    let mut cur = handle;
    let mut buf = [0u16; 32];
    for _ in 0..64 {
        // SAFETY: read-only walk of the OS window Z-order chain.
        let prev = unsafe { GetWindow(cur, GW_HWNDPREV) };
        if prev.is_null() {
            break;
        }
        cur = prev;
        if unsafe { IsWindowVisible(prev) } == 0 {
            continue;
        }
        let len = unsafe { GetClassNameW(prev, buf.as_mut_ptr(), buf.len() as i32) };
        if len > 0 && String::from_utf16_lossy(&buf[..len as usize]) == "#32768" {
            // Never cover an open native right-click menu.
            return;
        }
        let mut rect = RECT::default();
        if unsafe { GetWindowRect(prev, &mut rect) } != 0
            && rect.right > rect.left
            && rect.bottom > rect.top
        {
            needs_raise = true;
        }
    }
    if needs_raise {
        unsafe {
            SetWindowPos(
                handle,
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER,
            );
        }
    }
}

#[cfg(not(windows))]
fn ensure_topmost(_win: &WebviewWindow) {}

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
    use super::{anchor_from_coords, anchor_x, anchor_y, clamp_card_x, corner_coords};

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

    #[test]
    fn anchor_round_trip_and_clamping_work_across_dpi() {
        // 1.0x DPI flush bottom and raised
        let a = anchor_from_coords(880, 880, 16, 1740, 928, 1.0);
        assert_eq!(a.bottom_offset, 48.0);
        assert_eq!(anchor_x(16, 1740, a.x_ratio), 880);
        assert_eq!(anchor_y(16, 928, a.bottom_offset, 1.0), 880);

        // 1.5x DPI conversion & top clamping
        let b = anchor_from_coords(-950, 1100, -1900, -200, 1175, 1.5);
        assert_eq!(b.bottom_offset, 50.0);
        assert_eq!(anchor_x(-1900, -200, b.x_ratio), -950);
        assert_eq!(anchor_y(24, 1175, b.bottom_offset, 1.5), 1100);
        assert_eq!(anchor_y(24, 1175, 9999.0, 1.5), 24);
    }
}
