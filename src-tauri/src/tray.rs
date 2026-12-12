//! System tray: state icon, tooltip, menu.

use crate::windows;
use tauri::image::Image;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::AppHandle;

const ID: &str = "main";
const WORKING: &[u8] = include_bytes!("../icons/tray-working.png");
const PAUSED: &[u8] = include_bytes!("../icons/tray-paused.png");
const REMINDING: &[u8] = include_bytes!("../icons/tray-reminding.png");

fn icon(state: &str) -> Option<Image<'static>> {
    let bytes = match state {
        "paused" => PAUSED,
        "reminding" => REMINDING,
        _ => WORKING,
    };
    Image::from_bytes(bytes).ok()
}

fn label(language: &str, key: &str) -> &'static str {
    let vi = language == "vi";
    match key {
        "pause30" => if vi { "Tạm dừng 30 phút" } else { "Pause 30 min" },
        "pause60" => if vi { "Tạm dừng 1 giờ" } else { "Pause 1 hour" },
        "pauseToday" => if vi { "Tạm dừng đến mai" } else { "Pause until tomorrow" },
        "resume" => if vi { "Tiếp tục" } else { "Resume" },
        "settings" => if vi { "Cài đặt" } else { "Settings" },
        "stats" => if vi { "Thống kê" } else { "Stats" },
        "resetPos" => if vi { "Đặt lại vị trí mèo" } else { "Reset cat position" },
        "hideCat" => if vi { "Ẩn mèo" } else { "Hide cat" },
        "quit" => if vi { "Thoát" } else { "Quit" },
        "done" => if vi { "Đã nghỉ xong ✓" } else { "Done ✓" },
        _ => "",
    }
}

pub fn handle_menu_event(app: &AppHandle, id: &str) {
    match id {
        "done" => crate::finish(app),
        "pause-30" => crate::pause_for(app, Some(30)),
        "pause-60" => crate::pause_for(app, Some(60)),
        "pause-today" => crate::pause_for(app, None),
        "resume" => crate::resume(app),
        "settings" => windows::open_settings(app),
        "stats" => windows::open_stats(app),
        "reset-pos" => crate::reset_pet_position(app),
        "hide-cat" => crate::hide_companion(app),
        "quit" => crate::quit_app(app),
        _ => {}
    }
}

pub fn pet_context_menu(
    app: &AppHandle,
    language: &str,
    status: &str,
    reminding: bool,
    paused: bool,
    has_anchor: bool,
) -> tauri::Result<Menu<tauri::Wry>> {
    let item = |id: &str, text: &str, enabled: bool| {
        MenuItem::with_id(app, id, text, enabled, None::<&str>)
    };

    let menu = Menu::new(app)?;
    menu.append(&item("pet:status", status, false)?)?;
    menu.append(&PredefinedMenuItem::separator(app)?)?;
    if reminding {
        menu.append(&item("pet:done", label(language, "done"), true)?)?;
        menu.append(&PredefinedMenuItem::separator(app)?)?;
    }
    menu.append(&item("pet:settings", label(language, "settings"), true)?)?;
    menu.append(&item("pet:stats", label(language, "stats"), true)?)?;
    menu.append(&PredefinedMenuItem::separator(app)?)?;
    if paused {
        menu.append(&item("pet:resume", label(language, "resume"), true)?)?;
    } else {
        menu.append(&item("pet:pause-30", label(language, "pause30"), true)?)?;
        menu.append(&item("pet:pause-60", label(language, "pause60"), true)?)?;
        menu.append(&item("pet:pause-today", label(language, "pauseToday"), true)?)?;
    }
    menu.append(&PredefinedMenuItem::separator(app)?)?;
    if has_anchor {
        menu.append(&item("pet:reset-pos", label(language, "resetPos"), true)?)?;
    }
    menu.append(&item("pet:hide-cat", label(language, "hideCat"), true)?)?;
    menu.append(&item("pet:quit", label(language, "quit"), true)?)?;
    Ok(menu)
}

fn menu(app: &AppHandle, language: &str) -> tauri::Result<Menu<tauri::Wry>> {
    let pause30 = MenuItem::with_id(app, "pause-30", label(language, "pause30"), true, None::<&str>)?;
    let pause60 = MenuItem::with_id(app, "pause-60", label(language, "pause60"), true, None::<&str>)?;
    let pause_today =
        MenuItem::with_id(app, "pause-today", label(language, "pauseToday"), true, None::<&str>)?;
    let resume = MenuItem::with_id(app, "resume", label(language, "resume"), true, None::<&str>)?;
    let done = MenuItem::with_id(app, "done", label(language, "done"), true, None::<&str>)?;
    let settings = MenuItem::with_id(app, "settings", label(language, "settings"), true, None::<&str>)?;
    let stats = MenuItem::with_id(app, "stats", label(language, "stats"), true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", label(language, "quit"), true, None::<&str>)?;
    Menu::with_items(
        app,
        &[
            &done,
            &PredefinedMenuItem::separator(app)?,
            &pause30,
            &pause60,
            &pause_today,
            &resume,
            &PredefinedMenuItem::separator(app)?,
            &settings,
            &stats,
            &PredefinedMenuItem::separator(app)?,
            &quit,
        ],
    )
}

pub fn init(app: &AppHandle, language: &str) -> tauri::Result<()> {
    let mut builder = TrayIconBuilder::with_id(ID)
        .tooltip("BreakBuddy")
        .menu(&menu(app, language)?)
        .show_menu_on_left_click(true)
        .on_menu_event(|app, event| handle_menu_event(app, event.id().as_ref()));
    if let Some(img) = icon("working") {
        builder = builder.icon(img);
    }
    builder.build(app)?;
    Ok(())
}

/// Rebuild the menu so its labels follow a language change.
pub fn set_language(app: &AppHandle, language: &str) {
    let Some(tray) = app.tray_by_id(ID) else { return };
    match menu(app, language) {
        Ok(menu) => {
            let _ = tray.set_menu(Some(menu));
        }
        Err(err) => eprintln!("tray menu: {err}"),
    }
}

pub fn set_state(app: &AppHandle, state: &str) {
    let Some(tray) = app.tray_by_id(ID) else { return };
    if let Some(img) = icon(state) {
        let _ = tray.set_icon(Some(img));
    }
}

pub fn set_tooltip(app: &AppHandle, text: &str) {
    let Some(tray) = app.tray_by_id(ID) else { return };
    let _ = tray.set_tooltip(Some(text));
}
