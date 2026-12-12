//! Timer state machine. Owns all timing logic; the UI only renders snapshots.
//!
//! Uses a monotonic `Instant` only, so sleep/wake and clock changes cannot
//! corrupt the count.

use serde::Serialize;
use std::time::{Duration, Instant};

const NUDGE_AFTER: Duration = Duration::from_secs(120);
const NUDGE_EVERY: Duration = Duration::from_secs(300);
/// A single tick never credits more than this, so a stalled loop cannot inflate
/// active time. Longer gaps are handled as away time.
const MAX_TICK_SECS: u64 = 5;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum State {
    Working,
    Paused,
    Reminding,
    Snoozed,
    Focus,
    BreakPrompt,
    Break,
    ResumePrompt,
}

impl State {
    pub fn as_str(self) -> &'static str {
        match self {
            State::Working => "working",
            State::Paused => "paused",
            State::Reminding => "reminding",
            State::Snoozed => "snoozed",
            State::Focus => "focus",
            State::BreakPrompt => "breakPrompt",
            State::Break => "break",
            State::ResumePrompt => "resumePrompt",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RemindKind {
    Work,
    Break,
    Resume,
}

impl RemindKind {
    pub fn as_str(self) -> &'static str {
        match self {
            RemindKind::Work => "work",
            RemindKind::Break => "break",
            RemindKind::Resume => "resume",
        }
    }
}

/// What the tick loop must announce to the popup.
///
/// Hiding is not an effect: the loop derives popup visibility from the
/// snapshot every tick, so a lost `Hide` can never leave a stale card up.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Effect {
    Show(RemindKind),
    Nudge,
}

#[derive(Clone, Copy, Debug)]
pub struct Config {
    pub pomodoro: bool,
    /// Keep the 20-minute reminder running while a pomodoro focus session runs.
    pub reminder_with_pomodoro: bool,
    pub work_sec: u64,
    pub idle_sec: u64,
    pub natural_sec: u64,
    pub focus_sec: u64,
    pub short_sec: u64,
    pub long_sec: u64,
    pub cycles: u32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            pomodoro: false,
            reminder_with_pomodoro: true,
            work_sec: 20 * 60,
            idle_sec: 120,
            natural_sec: 300,
            focus_sec: 25 * 60,
            short_sec: 5 * 60,
            long_sec: 15 * 60,
            cycles: 4,
        }
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub state: &'static str,
    pub active_sec: u64,
    pub remaining_sec: u64,
    pub progress: f64,
    pub cycle: u32,
    pub cycles: u32,
    pub popup: bool,
    /// Reminder shown on top of a running pomodoro focus session.
    pub eye_break: bool,
    pub outside_work_hours: bool,
}


pub struct Engine {
    cfg: Config,
    state: State,
    active: u64,
    /// Independent 20-minute counter used while pomodoro mode is active.
    reminder_active: u64,
    eye_break: bool,
    outside_work_hours: bool,
    break_left: u64,
    break_total: u64,
    cycle: u32,
    last: Instant,
    /// Seconds credited to active use since the last `take_credited()`.
    credited: u64,
    shown_at: Option<Instant>,
    last_nudge: Option<Instant>,
    snooze_until: Option<Instant>,
    pause_until: Option<Instant>,
}

impl Engine {
    pub fn new(cfg: Config, now: Instant) -> Self {
        let state = if cfg.pomodoro { State::Focus } else { State::Working };
        Self {
            cfg,
            state,
            active: 0,
            reminder_active: 0,
            eye_break: false,
            outside_work_hours: false,
            break_left: 0,
            break_total: 0,
            cycle: 0,
            last: now,
            credited: 0,
            shown_at: None,
            last_nudge: None,
            snooze_until: None,
            pause_until: None,
        }
    }

    /// Re-apply settings. Switching mode restarts the session so the two modes
    /// never share accumulated time.
    pub fn set_config(&mut self, cfg: Config) {
        let mode_changed = cfg.pomodoro != self.cfg.pomodoro;
        self.cfg = cfg;
        if mode_changed {
            self.reset(Instant::now());
        }
        let cap = if self.cfg.pomodoro { self.cfg.focus_sec } else { self.cfg.work_sec };
        self.active = self.active.min(cap);
        if !self.cfg.reminder_with_pomodoro && self.eye_break {
            self.state = State::Focus;
            self.eye_break = false;
            self.reminder_active = 0;
            self.shown_at = None;
        }
    }

    /// Active seconds counted since the previous call; the caller persists them
    /// per local day so partial sessions are not lost.
    pub fn take_credited(&mut self) -> u64 {
        std::mem::take(&mut self.credited)
    }

    pub fn state(&self) -> State {
        if self.pause_until.is_some() {
            return State::Paused;
        }
        self.state
    }

    pub fn snapshot(&self) -> Snapshot {
        let state = self.state();
        let (remaining, progress) = match self.state {
            State::Working | State::Paused if !self.cfg.pomodoro => (
                self.cfg.work_sec.saturating_sub(self.active),
                ratio(self.active, self.cfg.work_sec),
            ),
            State::Focus => (
                self.cfg.focus_sec.saturating_sub(self.active),
                ratio(self.active, self.cfg.focus_sec),
            ),
            // Eye-break overlay during focus: keep showing the focus ring.
            State::Reminding if self.eye_break => (
                self.cfg.focus_sec.saturating_sub(self.active),
                ratio(self.active, self.cfg.focus_sec),
            ),
            State::Break => (
                self.break_left,
                ratio(self.break_total.saturating_sub(self.break_left), self.break_total),
            ),
            State::Snoozed => (
                self.snooze_until
                    .map(|t| t.saturating_duration_since(Instant::now()).as_secs())
                    .unwrap_or(0),
                1.0,
            ),
            _ => (0, 1.0),
        };
        // A completed set must show "4/4", not wrap to "0/4" on the long-break prompt.
        let cycle = if self.cfg.cycles == 0 {
            0
        } else {
            match self.cycle % self.cfg.cycles {
                0 if self.cycle > 0 => self.cfg.cycles,
                n => n,
            }
        };
        Snapshot {
            state: state.as_str(),
            active_sec: self.active,
            remaining_sec: remaining,
            progress,
            cycle,
            cycles: self.cfg.cycles,
            popup: matches!(
                self.state,
                State::Reminding | State::BreakPrompt | State::ResumePrompt
            ),
            eye_break: self.eye_break,
            outside_work_hours: self.outside_work_hours,
        }
    }

    pub fn tick(&mut self, now: Instant, idle_secs: u64, allow_reminders: bool) -> Vec<Effect> {
        self.outside_work_hours = !allow_reminders;
        let mut fx = Vec::new();

        if let Some(until) = self.pause_until {
            if now < until {
                self.last = now;
                return fx;
            }
            self.pause_until = None;
        }

        let raw_dt = now.saturating_duration_since(self.last).as_secs();
        // Sleep/wake or a stalled loop: treat the gap as away time.
        if raw_dt >= self.cfg.natural_sec {
            self.reset(now);
            return fx;
        }
        let dt = if raw_dt > MAX_TICK_SECS {
            self.last = now;
            MAX_TICK_SECS
        } else {
            // Advance only by whole counted seconds so sub-second timer jitter never drifts slow.
            self.last += Duration::from_secs(raw_dt);
            raw_dt
        };

        // Reminder / snooze are shared by both modes.
        match self.state {
            State::Reminding => {
                self.last = now;
                self.tick_reminding(now, idle_secs, allow_reminders, &mut fx);
                return fx;
            }
            State::Snoozed => {
                self.last = now;
                if allow_reminders && self.snooze_until.is_some_and(|t| now >= t) {
                    let eye = self.eye_break;
                    self.enter_reminding(now, &mut fx, eye);
                }
                return fx;
            }
            _ => {}
        }

        if self.cfg.pomodoro {
            self.tick_pomodoro(now, idle_secs, dt, allow_reminders, &mut fx);
        } else {
            self.tick_reminder(now, idle_secs, dt, allow_reminders, &mut fx);
        }
        fx
    }

    fn tick_reminder(
        &mut self,
        now: Instant,
        idle: u64,
        dt: u64,
        allow_reminders: bool,
        fx: &mut Vec<Effect>,
    ) {
        match self.state {
            State::Working => {
                if idle >= self.cfg.natural_sec {
                    self.active = 0;
                } else if idle >= self.cfg.idle_sec {
                    self.state = State::Paused;
                } else {
                    // Always record active usage in stats even outside work hours.
                    self.credited += dt;
                    if allow_reminders {
                        self.active += dt;
                        if self.active >= self.cfg.work_sec {
                            self.enter_reminding(now, fx, false);
                        }
                    }
                }
            }
            State::Paused => {
                if idle >= self.cfg.natural_sec {
                    self.active = 0;
                    self.state = State::Working;
                } else if idle < self.cfg.idle_sec {
                    self.state = State::Working;
                }
            }
            _ => {}
        }
    }

    /// Reminder on screen (or snoozed): wait for Done, nudge gently, and treat a
    /// long absence as the break.
    fn tick_reminding(
        &mut self,
        now: Instant,
        idle: u64,
        allow_reminders: bool,
        fx: &mut Vec<Effect>,
    ) {
        if idle >= self.cfg.natural_sec {
            self.reset(now);
            return;
        }
        if !allow_reminders {
            return;
        }
        let shown = *self.shown_at.get_or_insert(now);
        let due = now.saturating_duration_since(shown) >= NUDGE_AFTER
            && self
                .last_nudge
                .is_none_or(|t| now.saturating_duration_since(t) >= NUDGE_EVERY);
        if due {
            self.last_nudge = Some(now);
            fx.push(Effect::Nudge);
        }
    }


    fn tick_pomodoro(
        &mut self,
        now: Instant,
        idle: u64,
        dt: u64,
        allow_reminders: bool,
        fx: &mut Vec<Effect>,
    ) {
        match self.state {
            State::Focus => {
                if idle >= self.cfg.natural_sec {
                    self.active = 0;
                    self.reminder_active = 0;
                } else if idle < self.cfg.idle_sec {
                    self.credited += dt;
                    if allow_reminders {
                        self.active += dt;
                        self.reminder_active += dt;
                        if self.active >= self.cfg.focus_sec {
                            self.state = State::BreakPrompt;
                            self.cycle += 1;
                            self.reminder_active = 0;
                            self.shown_at = Some(now);
                            self.last_nudge = None;
                            fx.push(Effect::Show(RemindKind::Break));
                        } else if self.cfg.reminder_with_pomodoro
                            && self.reminder_active >= self.cfg.work_sec
                        {
                            // Eye break on top of focus; focus time is kept.
                            self.enter_reminding(now, fx, true);
                        }
                    }
                }
            }
            State::Break => {
                self.break_left = self.break_left.saturating_sub(dt);
                if self.break_left == 0 {
                    self.state = State::ResumePrompt;
                    self.shown_at = Some(now);
                    self.last_nudge = None;
                    fx.push(Effect::Show(RemindKind::Resume));
                }
            }
            _ => {}
        }
    }

    fn enter_reminding(&mut self, now: Instant, fx: &mut Vec<Effect>, eye_break: bool) {
        self.state = State::Reminding;
        self.eye_break = eye_break;
        self.shown_at = Some(now);
        self.snooze_until = None;
        self.last_nudge = None;
        fx.push(Effect::Show(RemindKind::Work));
    }

    /// The one primary button: "Start break" while prompted, "Done" otherwise.
    /// Returns whether the state machine moved.
    pub fn primary_action(&mut self, now: Instant) -> bool {
        match self.state {
            State::BreakPrompt => {
                self.begin_break(now);
                true
            }
            State::Reminding | State::Snoozed | State::ResumePrompt => {
                self.done(now);
                true
            }
            _ => false,
        }
    }

    /// Done: acknowledge the reminder / resume work after a break.
    fn done(&mut self, now: Instant) {
        match self.state {
            State::Reminding | State::Snoozed if self.eye_break => {
                // The pomodoro focus session continues where it left off.
                self.state = State::Focus;
                self.eye_break = false;
                self.reminder_active = 0;
                self.shown_at = None;
                self.last_nudge = None;
                self.snooze_until = None;
            }
            State::Reminding | State::Snoozed => self.reset(now),
            State::ResumePrompt => {
                self.active = 0;
                self.reminder_active = 0;
                if self.cfg.cycles > 0 && self.cycle.is_multiple_of(self.cfg.cycles) {
                    self.cycle = 0;
                }
                self.state = State::Focus;
                self.shown_at = None;
            }
            _ => {}
        }
    }

    fn begin_break(&mut self, now: Instant) {
        if self.state != State::BreakPrompt {
            return;
        }
        let long = self.cfg.cycles > 0 && self.cycle.is_multiple_of(self.cfg.cycles);
        self.break_total = if long { self.cfg.long_sec } else { self.cfg.short_sec };
        self.break_left = self.break_total;
        self.reminder_active = 0;
        self.state = State::Break;
        self.shown_at = Some(now);
    }

    pub fn snooze(&mut self, now: Instant, minutes: u64) {
        if self.state != State::Reminding {
            return;
        }
        self.state = State::Snoozed;
        self.snooze_until = Some(now + Duration::from_secs(minutes * 60));
    }

    pub fn pause(&mut self, until: Option<Instant>) {
        self.pause_until = until;
        if until.is_some() {
            // A manual pause dismisses any active prompt/break so resuming never
            // re-triggers the same reminder or double-counts a pomodoro cycle.
            if matches!(
                self.state,
                State::Reminding
                    | State::Snoozed
                    | State::BreakPrompt
                    | State::Break
                    | State::ResumePrompt
            ) {
                self.active = 0;
                self.reminder_active = 0;
                self.break_left = 0;
                self.break_total = 0;
                self.snooze_until = None;
                self.last_nudge = None;
            }
            self.state = if self.cfg.pomodoro { State::Focus } else { State::Working };
            self.eye_break = false;
            self.shown_at = None;
        }
    }

    pub fn resume(&mut self) {
        self.pause_until = None;
    }

    fn reset(&mut self, now: Instant) {
        self.active = 0;
        self.reminder_active = 0;
        self.eye_break = false;
        self.break_left = 0;
        self.break_total = 0;
        self.cycle = 0;
        self.shown_at = None;
        self.last_nudge = None;
        self.snooze_until = None;
        self.state = if self.cfg.pomodoro { State::Focus } else { State::Working };
        self.last = now;
    }
}

fn ratio(done: u64, total: u64) -> f64 {
    if total == 0 {
        return 1.0;
    }
    (done as f64 / total as f64).clamp(0.0, 1.0)
}


#[cfg(test)]
mod tests {
    use super::*;

    /// Drives the engine one tick per second, returns at the first tick that
    /// emitted an effect (or after `secs`).
    fn run(e: &mut Engine, t: Instant, secs: u64, idle: u64) -> (Instant, Vec<Effect>) {
        let mut effects = Vec::new();
        for i in 1..=secs {
            effects = e.tick(t + Duration::from_secs(i), idle, true);
            if !effects.is_empty() {
                return (t + Duration::from_secs(i), effects);
            }
        }
        (t + Duration::from_secs(secs), effects)
    }

    fn engine(pomodoro: bool) -> (Engine, Instant) {
        let now = Instant::now();
        let cfg = Config {
            pomodoro,
            work_sec: 20 * 60,
            ..Config::default()
        };
        (Engine::new(cfg, now), now)
    }

    #[test]
    fn active_time_is_reported_for_usage_stats() {
        let (mut e, t0) = engine(false);
        run(&mut e, t0, 10, 0);
        assert_eq!(e.take_credited(), 10);
        assert_eq!(e.take_credited(), 0, "credit is consumed once");

        // Idle time is not usage.
        let t = t0 + Duration::from_secs(10);
        run(&mut e, t, 5, 130);
        assert_eq!(e.take_credited(), 0);
    }

    #[test]
    fn reminds_after_work_minutes() {
        let (mut e, t0) = engine(false);
        let t = run(&mut e, t0, 20 * 60 - 1, 0).0;
        assert_eq!(e.state(), State::Working);
        let fx = e.tick(t + Duration::from_secs(1), 0, true);
        assert_eq!(e.state(), State::Reminding);
        assert_eq!(fx, vec![Effect::Show(RemindKind::Work)]);
    }

    #[test]
    fn idle_pauses_and_resumes() {
        let (mut e, t0) = engine(false);
        let t = run(&mut e, t0, 600, 0).0;
        assert_eq!(e.snapshot().active_sec, 600);

        let t = run(&mut e, t, 5, 130).0;
        assert_eq!(e.state(), State::Paused);
        assert_eq!(e.snapshot().active_sec, 600);

        e.tick(t + Duration::from_secs(1), 0, true);
        assert_eq!(e.state(), State::Working);
    }

    #[test]
    fn natural_break_resets_timer() {
        let (mut e, t0) = engine(false);
        let t = run(&mut e, t0, 600, 0).0;
        e.tick(t + Duration::from_secs(1), 300, true);
        assert_eq!(e.snapshot().active_sec, 0);
        assert_eq!(e.state(), State::Working);
    }

    #[test]
    fn done_resets_timer() {
        let (mut e, t0) = engine(false);
        e.set_config(Config { work_sec: 60, ..Config::default() });
        let t = run(&mut e, t0, 60, 0).0;
        assert_eq!(e.state(), State::Reminding);

        assert!(e.primary_action(t));
        assert_eq!(e.state(), State::Working);
        e.tick(t + Duration::from_secs(1), 0, true);
        assert_eq!(e.snapshot().active_sec, 1);
    }

    #[test]
    fn popup_never_auto_dismisses() {
        let (mut e, t0) = engine(false);
        e.set_config(Config { work_sec: 5, ..Config::default() });
        let t = run(&mut e, t0, 5, 0).0;
        assert_eq!(e.state(), State::Reminding);
        run(&mut e, t, 900, 0);
        assert_eq!(e.state(), State::Reminding);
        assert!(e.snapshot().popup);
    }

    #[test]
    fn snooze_then_remind_again() {
        let (mut e, t0) = engine(false);
        e.set_config(Config { work_sec: 5, ..Config::default() });
        let t = run(&mut e, t0, 5, 0).0;
        e.snooze(t, 5);
        assert_eq!(e.state(), State::Snoozed);

        let t = run(&mut e, t, 299, 0).0;
        assert_eq!(e.state(), State::Snoozed);
        let fx = e.tick(t + Duration::from_secs(1), 0, true);
        assert_eq!(e.state(), State::Reminding);
        assert_eq!(fx, vec![Effect::Show(RemindKind::Work)]);
    }

    #[test]
    fn nudge_is_rate_limited() {
        let (mut e, t0) = engine(false);
        e.set_config(Config { work_sec: 5, ..Config::default() });
        let t = run(&mut e, t0, 5, 0).0;

        let (t, fx) = run(&mut e, t, 119, 0);
        assert!(fx.is_empty());
        let nudge_at = t + Duration::from_secs(1);
        let fx = e.tick(nudge_at, 0, true);
        assert_eq!(fx, vec![Effect::Nudge]);

        let (t, fx) = run(&mut e, nudge_at, 298, 0);
        assert!(fx.is_empty());
        let fx = e.tick(t + Duration::from_secs(2), 0, true);
        assert_eq!(fx, vec![Effect::Nudge]);
    }


    #[test]
    fn away_while_reminding_counts_as_break() {
        let (mut e, t0) = engine(false);
        e.set_config(Config { work_sec: 5, ..Config::default() });
        let t = run(&mut e, t0, 5, 0).0;
        let fx = e.tick(t + Duration::from_secs(1), 300, true);
        assert!(fx.is_empty());
        assert_eq!(e.state(), State::Working);
        assert_eq!(e.snapshot().active_sec, 0);
    }

    #[test]
    fn sleep_gap_resets_and_hides() {
        let (mut e, t0) = engine(false);
        let t = run(&mut e, t0, 600, 0).0;
        let fx = e.tick(t + Duration::from_secs(3600), 0, true);
        assert!(fx.is_empty());
        assert_eq!(e.snapshot().active_sec, 0);
    }

    #[test]
    fn manual_pause_freezes_then_resumes() {
        let (mut e, t0) = engine(false);
        let t = run(&mut e, t0, 100, 0).0;
        e.pause(Some(t + Duration::from_secs(60)));
        assert_eq!(e.state(), State::Paused);

        let t = run(&mut e, t, 59, 0).0;
        assert_eq!(e.snapshot().active_sec, 100);

        let t = t + Duration::from_secs(1);
        e.tick(t, 0, true);
        assert_eq!(e.state(), State::Working);
        assert_eq!(e.snapshot().active_sec, 101);

        e.resume();
        e.tick(t + Duration::from_secs(1), 0, true);
        assert_eq!(e.snapshot().active_sec, 102);
    }

    #[test]
    fn pomodoro_cycle_and_long_break() {
        let now = Instant::now();
        let cfg = Config {
            pomodoro: true,
            focus_sec: 60,
            short_sec: 30,
            long_sec: 90,
            cycles: 2,
            ..Config::default()
        };
        let mut e = Engine::new(cfg, now);
        assert_eq!(e.state(), State::Focus);

        let t = run(&mut e, now, 60, 0).0;
        assert_eq!(e.state(), State::BreakPrompt);
        assert_eq!(e.snapshot().cycle, 1);

        e.begin_break(t);
        assert_eq!(e.state(), State::Break);
        let t = run(&mut e, t, 30, 0).0;
        assert_eq!(e.state(), State::ResumePrompt);
        e.primary_action(t);
        assert_eq!(e.state(), State::Focus);

        let t = run(&mut e, t, 60, 0).0;
        assert_eq!(e.state(), State::BreakPrompt);
        e.begin_break(t);
        assert_eq!(e.snapshot().remaining_sec, 90);
    }

    #[test]
    fn reminder_runs_alongside_pomodoro_focus() {
        let now = Instant::now();
        let cfg = Config {
            pomodoro: true,
            reminder_with_pomodoro: true,
            work_sec: 60,
            focus_sec: 300,
            ..Config::default()
        };
        let mut e = Engine::new(cfg, now);

        let t = run(&mut e, now, 60, 0).0;
        assert_eq!(e.state(), State::Reminding);
        assert!(e.snapshot().eye_break);
        assert!(e.snapshot().popup);

        // Focus time survives the eye break.
        assert!(e.primary_action(t));
        assert_eq!(e.state(), State::Focus);
        assert_eq!(e.snapshot().active_sec, 60);

        let t = run(&mut e, t, 60, 0).0;
        assert_eq!(e.state(), State::Reminding, "next eye break while focus continues");
        e.primary_action(t);
        assert_eq!(e.snapshot().active_sec, 120);
    }

    #[test]
    fn reminder_can_be_disabled_with_pomodoro() {
        let now = Instant::now();
        let cfg = Config {
            pomodoro: true,
            reminder_with_pomodoro: false,
            work_sec: 60,
            focus_sec: 120,
            ..Config::default()
        };
        let mut e = Engine::new(cfg, now);
        let (_, fx) = run(&mut e, now, 120, 0);
        assert_eq!(e.state(), State::BreakPrompt);
        assert_eq!(fx.last(), Some(&Effect::Show(RemindKind::Break)));
    }

    #[test]
    fn pomodoro_pauses_when_idle() {
        let now = Instant::now();
        let cfg = Config { pomodoro: true, focus_sec: 60, ..Config::default() };
        let mut e = Engine::new(cfg, now);
        let t = run(&mut e, now, 10, 130).0;
        assert_eq!(e.snapshot().active_sec, 0);
        run(&mut e, t, 60, 0);
        assert_eq!(e.state(), State::BreakPrompt);
    }

    #[test]
    fn reminds_again_after_each_done() {
        let (mut e, t0) = engine(false);
        e.set_config(Config { work_sec: 60, ..Config::default() });
        let t = run(&mut e, t0, 60, 0).0;
        assert_eq!(e.state(), State::Reminding);
        assert!(e.primary_action(t));

        let (t, fx) = run(&mut e, t, 60, 0);
        assert_eq!(e.state(), State::Reminding, "every cycle must remind again");
        assert_eq!(fx, vec![Effect::Show(RemindKind::Work)]);
        assert!(e.primary_action(t));
        assert_eq!(e.snapshot().active_sec, 0);
    }

    #[test]
    fn long_break_prompt_shows_full_cycle() {
        let now = Instant::now();
        let cfg = Config {
            pomodoro: true,
            focus_sec: 5,
            short_sec: 5,
            cycles: 2,
            ..Config::default()
        };
        let mut e = Engine::new(cfg, now);

        let t = run(&mut e, now, 5, 0).0;
        assert_eq!(e.snapshot().cycle, 1);
        e.primary_action(t); // short break

        let t = run(&mut e, t, 5, 0).0; // break ends → resume prompt
        e.primary_action(t); // back to focus
        run(&mut e, t, 5, 0);
        assert_eq!(e.state(), State::BreakPrompt);
        assert_eq!(e.snapshot().cycle, 2, "the Nth prompt must read N/N, not 0/N");
        assert_eq!(e.snapshot().cycles, 2);
    }

    #[test]
    fn primary_action_starts_break_from_prompt() {
        let now = Instant::now();
        let cfg = Config { pomodoro: true, focus_sec: 5, ..Config::default() };
        let mut e = Engine::new(cfg, now);
        let t = run(&mut e, now, 5, 0).0;
        assert_eq!(e.state(), State::BreakPrompt);
        assert!(e.primary_action(t));
        assert_eq!(e.state(), State::Break);
        assert!(!e.primary_action(t), "no primary action during a running break");
    }

    #[test]
    fn primary_action_is_noop_while_working() {
        let (mut e, t0) = engine(false);
        assert!(!e.primary_action(t0));
        assert_eq!(e.state(), State::Working);
    }

    #[test]
    fn pause_during_break_prompt_or_reminding_resets_active() {
        let now = Instant::now();
        let cfg = Config {
            pomodoro: true,
            focus_sec: 5,
            reminder_with_pomodoro: false,
            ..Config::default()
        };
        let mut e = Engine::new(cfg, now);
        let t = run(&mut e, now, 5, 0).0;
        assert_eq!(e.state(), State::BreakPrompt);
        assert_eq!(e.snapshot().cycle, 1);

        e.pause(Some(t + Duration::from_secs(60)));
        e.resume();
        let fx = e.tick(t + Duration::from_secs(1), 0, true);
        assert!(fx.is_empty(), "must not immediately re-trigger BreakPrompt");
        assert_eq!(e.state(), State::Focus);
        assert_eq!(e.snapshot().cycle, 1);
        assert_eq!(e.snapshot().active_sec, 1);

        let (mut r, t0) = engine(false);
        r.set_config(Config { work_sec: 5, ..Config::default() });
        let t = run(&mut r, t0, 5, 0).0;
        assert_eq!(r.state(), State::Reminding);
        r.pause(Some(t + Duration::from_secs(60)));
        r.resume();
        let fx = r.tick(t + Duration::from_secs(1), 0, true);
        assert!(fx.is_empty(), "must not immediately re-fire Reminding");
        assert_eq!(r.snapshot().active_sec, 1);
    }

    #[test]
    fn outside_work_hours_credits_usage_without_reminding() {
        let (mut e, t0) = engine(false);
        e.set_config(Config { work_sec: 5, ..Config::default() });
        for i in 1..=65 {
            let fx = e.tick(t0 + Duration::from_secs(i), 0, false);
            assert!(fx.is_empty());
        }
        assert_eq!(e.state(), State::Working);
        assert!(e.snapshot().outside_work_hours);
        assert_eq!(e.take_credited(), 65);
    }

    #[test]
    fn sub_second_jitter_does_not_drift_slow() {
        let (mut e, t0) = engine(false);
        e.set_config(Config { work_sec: 5, ..Config::default() });
        let mut t = t0;
        for _ in 0..3 {
            t += Duration::from_millis(1250);
            assert!(e.tick(t, 0, true).is_empty());
        }
        t += Duration::from_millis(1250); // 4 * 1250ms = 5000ms total
        let fx = e.tick(t, 0, true);
        assert_eq!(e.snapshot().active_sec, 5);
        assert_eq!(e.state(), State::Reminding);
        assert_eq!(fx, vec![Effect::Show(RemindKind::Work)]);
    }
}

