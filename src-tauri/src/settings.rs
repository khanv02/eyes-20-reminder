//! Settings: one JSON file, merged patches, applied immediately.

use crate::engine;
use chrono::{Local, NaiveTime};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Pomodoro {
    pub focus: u64,
    pub short: u64,
    pub long: u64,
    pub cycles: u32,
}

impl Default for Pomodoro {
    fn default() -> Self {
        Self { focus: 25, short: 5, long: 15, cycles: 4 }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WorkHours {
    pub start: String,
    pub end: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PetAnchor {
    pub x_ratio: f64,
    pub bottom_offset: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub mode: String,
    pub work_minutes: u64,
    pub idle_threshold_sec: u64,
    pub natural_break_sec: u64,
    pub popup_corner: String,
    pub sound: bool,
    pub snooze_enabled: bool,
    pub snooze_minutes: u64,
    pub pomodoro: Pomodoro,
    /// Keep the 20-minute reminder running during pomodoro focus sessions.
    pub reminder_with_pomodoro: bool,
    pub autostart: bool,
    pub theme: String,
    pub language: String,
    pub work_hours: Option<WorkHours>,
    pub do_not_disturb_fullscreen: bool,
    pub companion: String,
    pub pet_anchor: Option<PetAnchor>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            mode: "reminder".into(),
            work_minutes: 20,
            idle_threshold_sec: 120,
            natural_break_sec: 300,
            popup_corner: "bottom-right".into(),
            sound: true,
            snooze_enabled: true,
            snooze_minutes: 5,
            pomodoro: Pomodoro::default(),
            reminder_with_pomodoro: true,
            autostart: true,
            theme: "system".into(),
            language: "en".into(),
            work_hours: None,
            do_not_disturb_fullscreen: false,
            companion: "roam".into(),
            pet_anchor: None,
        }
    }
}

impl Settings {
    pub fn load(dir: &Path) -> Self {
        std::fs::read_to_string(dir.join("settings.json"))
            .ok()
            // A hand-edited file may start with a BOM; don't silently fall back to defaults.
            .and_then(|raw| serde_json::from_str(raw.trim_start_matches('\u{feff}')).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, dir: &Path) {
        if let Err(err) = std::fs::create_dir_all(dir) {
            eprintln!("settings dir: {err}");
            return;
        }
        match serde_json::to_string_pretty(self) {
            Ok(json) => {
                if let Err(err) = std::fs::write(dir.join("settings.json"), json) {
                    eprintln!("settings write: {err}");
                }
            }
            Err(err) => eprintln!("settings serialise: {err}"),
        }
    }

    /// Merge a partial object (what the settings window sends) into the current
    /// settings. Unknown keys are ignored; invalid values keep their old value.
    pub fn apply_patch(&mut self, patch: serde_json::Value) {
        let Ok(base) = serde_json::to_value(&*self) else { return };
        let mut merged = base;
        merge(&mut merged, patch);
        if let Ok(next) = serde_json::from_value::<Settings>(merged) {
            *self = next;
        }
    }

    pub fn engine_config(&self) -> engine::Config {
        let idle_sec = self.idle_threshold_sec.clamp(1, 24 * 3600);
        engine::Config {
            pomodoro: self.mode == "pomodoro",
            reminder_with_pomodoro: self.reminder_with_pomodoro,
            work_sec: self.work_minutes.clamp(1, 24 * 60) * 60,
            idle_sec,
            natural_sec: self.natural_break_sec.clamp(1, 24 * 3600).max(idle_sec),
            focus_sec: self.pomodoro.focus.clamp(1, 24 * 60) * 60,
            short_sec: self.pomodoro.short.clamp(1, 24 * 60) * 60,
            long_sec: self.pomodoro.long.clamp(1, 24 * 60) * 60,
            cycles: self.pomodoro.cycles.clamp(1, 24),
        }
    }

    /// Reminders only appear inside this window when one is configured.
    pub fn inside_work_hours(&self) -> bool {
        let Some(hours) = &self.work_hours else { return true };
        let parse = |s: &str| NaiveTime::parse_from_str(s, "%H:%M").ok();
        let (Some(start), Some(end)) = (parse(&hours.start), parse(&hours.end)) else {
            return true;
        };
        let now = Local::now().time();
        if start == end {
            true // start == end is a full day, not an empty window
        } else if start < end {
            now >= start && now <= end
        } else {
            // Window crosses midnight.
            now >= start || now <= end
        }
    }
}

fn merge(base: &mut serde_json::Value, patch: serde_json::Value) {
    match (base, patch) {
        (serde_json::Value::Object(b), serde_json::Value::Object(p)) => {
            for (k, v) in p {
                match b.get_mut(&k) {
                    Some(slot) => merge(slot, v),
                    None => {
                        b.insert(k, v);
                    }
                }
            }
        }
        (b, p) => *b = p,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patch_updates_only_given_keys() {
        let mut s = Settings::default();
        s.apply_patch(serde_json::json!({ "workMinutes": 30, "pomodoro": { "focus": 50 } }));
        assert_eq!(s.work_minutes, 30);
        assert_eq!(s.pomodoro.focus, 50);
        assert_eq!(s.pomodoro.short, 5, "missing nested keys keep defaults");
        assert_eq!(s.idle_threshold_sec, 120);
    }

    #[test]
    fn work_hours_window() {
        let mut s = Settings::default();
        assert!(s.inside_work_hours());
        s.work_hours = Some(WorkHours { start: "00:00".into(), end: "23:59".into() });
        assert!(s.inside_work_hours());
        s.work_hours = Some(WorkHours { start: "00:00".into(), end: "00:00".into() });
        assert!(s.inside_work_hours(), "start == end is a full day, not empty");
    }

    #[test]
    fn engine_config_clamps_overflow_and_idle_gt_natural() {
        let mut s = Settings::default();
        s.work_minutes = u64::MAX;
        s.pomodoro.focus = u64::MAX;
        s.idle_threshold_sec = 600;
        s.natural_break_sec = 30;
        let cfg = s.engine_config();
        assert_eq!(cfg.work_sec, 24 * 60 * 60);
        assert_eq!(cfg.focus_sec, 24 * 60 * 60);
        assert_eq!(cfg.idle_sec, 600);
        assert!(cfg.natural_sec >= cfg.idle_sec);
    }

    #[test]
    fn load_handles_utf8_bom_and_defaults_companion() {
        let dir = std::env::temp_dir().join(format!(
            "breakbuddy-settings-test-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("settings.json"), "\u{feff}{\"workMinutes\": 35}").unwrap();
        let loaded = Settings::load(&dir);
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(loaded.work_minutes, 35);
        assert_eq!(loaded.companion, "roam");
    }

    #[test]
    fn patch_sets_and_resets_pet_anchor() {
        let mut s = Settings::default();
        assert!(!s.do_not_disturb_fullscreen);
        assert_eq!(s.pet_anchor, None);
        s.apply_patch(serde_json::json!({
            "petAnchor": { "xRatio": 0.42, "bottomOffset": 48.0 }
        }));
        assert_eq!(
            s.pet_anchor,
            Some(PetAnchor { x_ratio: 0.42, bottom_offset: 48.0 })
        );
        s.apply_patch(serde_json::json!({ "petAnchor": null }));
        assert_eq!(s.pet_anchor, None);
    }
}
