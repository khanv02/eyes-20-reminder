//! Reads OS idle seconds. No input hooks, no keylogging: only the counter the
//! OS already keeps.

#[cfg(windows)]
mod platform {
    use windows_sys::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
    };
    use windows_sys::Win32::System::SystemInformation::GetTickCount;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
    use windows_sys::Win32::Foundation::{HWND, RECT};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetClassNameW, GetForegroundWindow, GetWindowRect,
    };

    /// Shell windows also cover the whole monitor; they are not fullscreen apps.
    const SHELL_CLASSES: [&str; 4] = [
        "Progman",              // desktop
        "WorkerW",              // desktop wallpaper host
        "Shell_TrayWnd",        // taskbar
        "Shell_SecondaryTrayWnd",
    ];

    fn class_name(hwnd: HWND) -> Option<String> {
        let mut buf = [0u16; 256];
        // SAFETY: buf is writable and the handle came from the OS.
        let len = unsafe { GetClassNameW(hwnd, buf.as_mut_ptr(), buf.len() as i32) };
        (len > 0).then(|| String::from_utf16_lossy(&buf[..len as usize]))
    }

    pub fn idle_seconds() -> u64 {
        let mut info = LASTINPUTINFO {
            cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
            dwTime: 0,
        };
        // SAFETY: info is a valid LASTINPUTINFO with cbSize set.
        if unsafe { GetLastInputInfo(&mut info) } == 0 {
            return 0;
        }
        let now = unsafe { GetTickCount() };
        u64::from(now.wrapping_sub(info.dwTime)) / 1000
    }

    /// True when the foreground window covers its whole monitor (game, video,
    /// fullscreen presentation). Screenshare detection is not covered.
    pub fn fullscreen_foreground() -> bool {
        // SAFETY: handles are read-only queries.
        unsafe {
            let hwnd = GetForegroundWindow();
            if hwnd.is_null() {
                return false;
            }
            if class_name(hwnd).is_some_and(|class| SHELL_CLASSES.contains(&class.as_str())) {
                return false;
            }
            let mut rect = RECT::default();
            if GetWindowRect(hwnd, &mut rect) == 0 {
                return false;
            }
            let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
            let Some(info) = monitor_info(monitor) else { return false };
            // A maximized window stops at the work area; fullscreen covers the monitor.
            rect.left <= info.rcMonitor.left
                && rect.top <= info.rcMonitor.top
                && rect.right >= info.rcMonitor.right
                && rect.bottom >= info.rcMonitor.bottom
        }
    }

    unsafe fn monitor_info(monitor: *mut core::ffi::c_void) -> Option<MONITORINFO> {
        let mut info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        // SAFETY: info has cbSize set and monitor came from the OS.
        if unsafe { GetMonitorInfoW(monitor, &mut info) } == 0 {
            None
        } else {
            Some(info)
        }
    }
}

#[cfg(target_os = "macos")]
mod platform {
    #[link(name = "CoreGraphics", kind = "framework")]
    unsafe extern "C" {
        fn CGEventSourceSecondsSinceLastEventType(state: u32, event_type: u32) -> f64;
    }

    pub fn idle_seconds() -> u64 {
        const COMBINED_SESSION_STATE: u32 = 0;
        const ANY_INPUT_EVENT: u32 = 0xFFFF_FFFF;
        // SAFETY: documented CoreGraphics call with constant arguments.
        let secs =
            unsafe { CGEventSourceSecondsSinceLastEventType(COMBINED_SESSION_STATE, ANY_INPUT_EVENT) };
        secs.max(0.0) as u64
    }

    pub fn fullscreen_foreground() -> bool {
        false // shortcut: macOS fullscreen deferral not implemented
    }
}

#[cfg(not(any(windows, target_os = "macos")))]
mod platform {
    pub fn idle_seconds() -> u64 {
        0
    }
    pub fn fullscreen_foreground() -> bool {
        false
    }
}

pub fn idle_seconds() -> u64 {
    platform::idle_seconds()
}

/// True when a fullscreen app owns the monitor. Used by the do-not-disturb
/// setting to defer the popup.
pub fn fullscreen_foreground() -> bool {
    platform::fullscreen_foreground()
}

