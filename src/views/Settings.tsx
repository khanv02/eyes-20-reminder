import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { useEffect, useState, type ReactNode } from "react";
import { mmss, useStore, type Settings } from "../store";

type Tab = "general" | "reminders" | "pomodoro" | "appearance";

const inputClass =
  "rounded-lg border border-slate-200 bg-white px-2 py-1 text-[13px] text-slate-800 outline-none focus:border-emerald-500 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-100";

export default function SettingsView() {
  const settings = useStore((s) => s.settings);
  const snapshot = useStore((s) => s.snapshot);
  const update = useStore((s) => s.update);
  const t = useStore((s) => s.t);
  const [tab, setTab] = useState<Tab>("general");

  if (!settings) return null;
  const set = (patch: Record<string, unknown>) => update(patch);

  const isPaused = snapshot?.state === "paused";
  const sleeping = isPaused || Boolean(snapshot?.outsideWorkHours);
  const clock = mmss(snapshot?.remainingSec ?? 0);

  const statusText = !snapshot
    ? t("settings.title")
    : snapshot.outsideWorkHours && !snapshot.popup && !isPaused
      ? t("status.outsideHours")
      : snapshot.state === "paused"
        ? t("status.paused")
        : snapshot.state === "reminding" ||
            snapshot.state === "breakPrompt" ||
            snapshot.state === "resumePrompt"
          ? t("status.reminding")
          : snapshot.state === "snoozed"
            ? t("status.snoozed", { time: clock })
            : snapshot.state === "break"
              ? t("status.break", { time: clock })
              : snapshot.state === "focus"
                ? t("status.focus", { time: clock })
                : t("status.working", { time: clock });

  return (
    <div className="window-surface flex min-h-screen flex-col px-5 py-4 text-sm">
      <header className="mb-3 flex items-center justify-between gap-2">
        <div className="flex items-center gap-2.5">
          <div className="grid size-9 place-items-center rounded-xl bg-emerald-100/80 ring-1 ring-emerald-500/20 dark:bg-emerald-500/15">
            <img
              src={sleeping ? "/mascots/sleep.svg" : "/mascots/idle.svg"}
              alt="BreakBuddy"
              className="pixel-art size-7"
            />
          </div>
          <div>
            <h1 className="text-[15px] font-semibold leading-tight">
              BreakBuddy · {t("settings.title")}
            </h1>
            <p className="text-[12px] text-slate-500 tabular-nums dark:text-slate-400">
              {statusText}
            </p>
          </div>
        </div>
        <div className="flex items-center gap-1.5">
          <button
            type="button"
            onClick={() =>
              void invoke(isPaused ? "resume_timer" : "pause", isPaused ? {} : { minutes: 30 })
            }
            className="cursor-pointer rounded-lg border border-slate-200 bg-white px-2.5 py-1.5 text-[12px] font-medium text-slate-700 transition hover:border-emerald-400 hover:text-emerald-700 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-200 dark:hover:text-emerald-300"
          >
            {isPaused ? t("status.resume") : t("status.pause30")}
          </button>
          <button
            type="button"
            onClick={() => void invoke("open_stats")}
            className="cursor-pointer rounded-lg bg-emerald-600 px-3 py-1.5 text-[12px] font-medium text-white transition hover:bg-emerald-700"
          >
            {t("settings.openStats")}
          </button>
        </div>
      </header>

      <nav className="mb-3 grid grid-cols-4 gap-1 rounded-xl border border-slate-200 bg-white/70 p-1 dark:border-slate-800 dark:bg-slate-900/60">
        {(["general", "reminders", "pomodoro", "appearance"] as const).map((key) => {
          const active = tab === key;
          return (
            <button
              key={key}
              type="button"
              onClick={() => setTab(key)}
              className={`cursor-pointer rounded-lg px-2 py-1.5 text-[12px] font-medium transition ${
                active
                  ? "bg-emerald-600 text-white shadow-xs"
                  : "text-slate-600 hover:text-slate-900 dark:text-slate-300 dark:hover:text-white"
              }`}
            >
              {t(`settings.${key}`)}
            </button>
          );
        })}
      </nav>

      <main className="flex-1 space-y-3">
        {tab === "general" && (
          <Card title={t("settings.general")}>
            <Row label={t("settings.mode")}>
              <Segmented
                value={settings.mode}
                options={[
                  { value: "reminder", label: t("settings.modeReminder") },
                  { value: "pomodoro", label: t("settings.modePomodoro") },
                ]}
                onChange={(mode) => set({ mode })}
              />
            </Row>
            <div className="py-2">
              <div className="flex items-center justify-between gap-3">
                <span className="text-slate-700 dark:text-slate-200">
                  {t("settings.companion")}
                </span>
                <Segmented
                  value={settings.companion}
                  options={[
                    { value: "roam", label: t("settings.companionRoam") },
                    { value: "corner", label: t("settings.companionCorner") },
                    { value: "off", label: t("settings.companionOff") },
                  ]}
                  onChange={(companion) => set({ companion })}
                />
              </div>
              <p className="mt-1 text-[11px] leading-snug text-slate-500 dark:text-slate-400">
                {t("settings.companionHint")}
              </p>
              {settings.companion !== "off" && (
                <div className="mt-2 flex items-center justify-between gap-2 rounded-lg border border-slate-200/80 bg-slate-50/80 px-2.5 py-1.5 text-[12px] dark:border-slate-700/70 dark:bg-slate-800/60">
                  <span className="text-slate-600 tabular-nums dark:text-slate-300">
                    {settings.petAnchor
                      ? t("settings.positionCustom", {
                          px: Math.round(settings.petAnchor.bottomOffset),
                        })
                      : t("settings.positionDefault")}
                  </span>
                  {settings.petAnchor && (
                    <button
                      type="button"
                      onClick={() => set({ petAnchor: null })}
                      className="cursor-pointer rounded-md border border-slate-200 bg-white px-2 py-0.5 text-[11px] font-medium text-emerald-700 transition hover:border-emerald-400 dark:border-slate-600 dark:bg-slate-700 dark:text-emerald-300"
                    >
                      {t("settings.resetPosition")}
                    </button>
                  )}
                </div>
              )}
            </div>
            <SwitchRow
              label={t("settings.autostart")}
              checked={settings.autostart}
              onChange={(autostart) => set({ autostart })}
            />
            <SwitchRow
              label={t("settings.workHours")}
              checked={settings.workHours !== null}
              onChange={(on) =>
                set({ workHours: on ? { start: "09:00", end: "18:00" } : null })
              }
            />
            {settings.workHours && (
              <Row label={`${t("settings.start")} – ${t("settings.end")}`}>
                <div className="flex items-center gap-1.5">
                  <input
                    type="time"
                    value={settings.workHours.start}
                    onChange={(e) =>
                      set({ workHours: { ...settings.workHours!, start: e.target.value } })
                    }
                    className={inputClass}
                  />
                  <input
                    type="time"
                    value={settings.workHours.end}
                    onChange={(e) =>
                      set({ workHours: { ...settings.workHours!, end: e.target.value } })
                    }
                    className={inputClass}
                  />
                </div>
              </Row>
            )}
          </Card>
        )}

        {tab === "reminders" && (
          <Card title={t("settings.reminders")}>
            <NumberRow
              label={t("settings.workMinutes")}
              unit={t("settings.minUnit")}
              value={settings.workMinutes}
              min={1}
              max={180}
              onChange={(workMinutes) => set({ workMinutes })}
            />
            <NumberRow
              label={t("settings.idleThreshold")}
              unit={t("settings.secUnit")}
              value={settings.idleThresholdSec}
              min={10}
              max={1800}
              onChange={(idleThresholdSec) => set({ idleThresholdSec })}
            />
            <NumberRow
              label={t("settings.naturalBreak")}
              unit={t("settings.secUnit")}
              value={settings.naturalBreakSec}
              min={30}
              max={3600}
              onChange={(naturalBreakSec) => set({ naturalBreakSec })}
            />
            <SwitchRow
              label={t("settings.sound")}
              checked={settings.sound}
              onChange={(sound) => set({ sound })}
            />
            <SwitchRow
              label={t("settings.snooze")}
              checked={settings.snoozeEnabled}
              onChange={(snoozeEnabled) => set({ snoozeEnabled })}
            />
            <NumberRow
              label={t("settings.snoozeMinutes")}
              unit={t("settings.minUnit")}
              value={settings.snoozeMinutes}
              min={1}
              max={60}
              onChange={(snoozeMinutes) => set({ snoozeMinutes })}
            />
            <SwitchRow
              label={t("settings.dnd")}
              checked={settings.doNotDisturbFullscreen}
              onChange={(doNotDisturbFullscreen) => set({ doNotDisturbFullscreen })}
            />
          </Card>
        )}

        {tab === "pomodoro" && (
          <Card title={t("settings.pomodoro")}>
            <SwitchRow
              label={t("settings.reminderWithPomodoro", { minutes: settings.workMinutes })}
              checked={settings.reminderWithPomodoro}
              onChange={(reminderWithPomodoro) => set({ reminderWithPomodoro })}
            />
            <NumberRow
              label={t("settings.focus")}
              unit={t("settings.minUnit")}
              value={settings.pomodoro.focus}
              min={1}
              max={120}
              onChange={(focus) => set({ pomodoro: { ...settings.pomodoro, focus } })}
            />
            <NumberRow
              label={t("settings.short")}
              unit={t("settings.minUnit")}
              value={settings.pomodoro.short}
              min={1}
              max={60}
              onChange={(short) => set({ pomodoro: { ...settings.pomodoro, short } })}
            />
            <NumberRow
              label={t("settings.long")}
              unit={t("settings.minUnit")}
              value={settings.pomodoro.long}
              min={1}
              max={120}
              onChange={(long) => set({ pomodoro: { ...settings.pomodoro, long } })}
            />
            <NumberRow
              label={t("settings.cycles")}
              value={settings.pomodoro.cycles}
              min={1}
              max={12}
              onChange={(cycles) => set({ pomodoro: { ...settings.pomodoro, cycles } })}
            />
          </Card>
        )}

        {tab === "appearance" && (
          <Card title={t("settings.appearance")}>
            <Row label={t("settings.corner")}>
              <CornerPicker
                value={settings.popupCorner}
                onChange={(popupCorner) =>
                  set({
                    popupCorner,
                    ...(settings.companion === "corner" ? { petAnchor: null } : {}),
                  })
                }
                labels={{
                  "top-left": t("settings.topLeft"),
                  "top-right": t("settings.topRight"),
                  "bottom-left": t("settings.bottomLeft"),
                  "bottom-right": t("settings.bottomRight"),
                }}
              />
            </Row>
            <Row label={t("settings.theme")}>
              <Segmented
                value={settings.theme}
                options={[
                  { value: "system", label: t("settings.themeSystem") },
                  { value: "light", label: t("settings.themeLight") },
                  { value: "dark", label: t("settings.themeDark") },
                ]}
                onChange={(theme) => set({ theme })}
              />
            </Row>
            <Row label={t("settings.language")}>
              <Segmented
                value={settings.language}
                options={[
                  { value: "en", label: "English" },
                  { value: "vi", label: "Tiếng Việt" },
                ]}
                onChange={(language) => set({ language })}
              />
            </Row>
          </Card>
        )}
      </main>

      <footer className="mt-4 flex items-center justify-between gap-3 border-t border-slate-200/80 pt-3 dark:border-slate-800">
        <p className="text-[11px] text-slate-500 dark:text-slate-400">
          {t("settings.instant")}
        </p>
        <button
          type="button"
          onClick={() => void getCurrentWindow().close()}
          className="cursor-pointer rounded-lg bg-slate-200/80 px-3.5 py-1.5 text-[12px] font-medium text-slate-700 transition hover:bg-slate-300/80 dark:bg-slate-800 dark:text-slate-200 dark:hover:bg-slate-700"
        >
          {t("settings.close")}
        </button>
      </footer>
    </div>
  );
}

function Card({ title, children }: { title: string; children: ReactNode }) {
  return (
    <section className="rounded-xl border border-slate-200 bg-white/85 px-3.5 py-2.5 shadow-xs dark:border-slate-800 dark:bg-slate-900/70">
      <h2 className="mb-1 text-[11px] font-semibold uppercase tracking-wider text-emerald-700 dark:text-emerald-300">
        {title}
      </h2>
      <div className="divide-y divide-slate-100 dark:divide-slate-800/80">{children}</div>
    </section>
  );
}

function Row({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div className="flex items-center justify-between gap-3 py-2">
      <span className="text-[13px] text-slate-700 dark:text-slate-200">{label}</span>
      {children}
    </div>
  );
}

function SwitchRow({
  label,
  checked,
  onChange,
}: {
  label: string;
  checked: boolean;
  onChange: (value: boolean) => void;
}) {
  return (
    <div className="flex items-center justify-between gap-3 py-2">
      <span className="text-[13px] text-slate-700 dark:text-slate-200">{label}</span>
      <button
        type="button"
        role="switch"
        aria-checked={checked}
        onClick={() => onChange(!checked)}
        className={`relative h-5 w-9 shrink-0 cursor-pointer rounded-full transition-colors focus:outline-none focus-visible:ring-2 focus-visible:ring-emerald-500 ${
          checked ? "bg-emerald-600" : "bg-slate-300 dark:bg-slate-700"
        }`}
      >
        <span
          className={`absolute top-0.5 left-0.5 size-4 rounded-full bg-white shadow-xs transition-transform ${
            checked ? "translate-x-4" : "translate-x-0"
          }`}
        />
      </button>
    </div>
  );
}

function Segmented<T extends string>({
  value,
  options,
  onChange,
}: {
  value: T;
  options: { value: T; label: string }[];
  onChange: (value: T) => void;
}) {
  return (
    <div className="inline-flex rounded-lg border border-slate-200 bg-slate-100/80 p-0.5 dark:border-slate-700 dark:bg-slate-800">
      {options.map((opt) => {
        const active = opt.value === value;
        return (
          <button
            key={opt.value}
            type="button"
            onClick={() => onChange(opt.value)}
            className={`cursor-pointer rounded-md px-2.5 py-1 text-[12px] font-medium transition ${
              active
                ? "bg-white text-emerald-700 shadow-xs dark:bg-slate-700 dark:text-emerald-300"
                : "text-slate-600 hover:text-slate-900 dark:text-slate-300 dark:hover:text-white"
            }`}
          >
            {opt.label}
          </button>
        );
      })}
    </div>
  );
}

type Corner = Settings["popupCorner"];
const CORNERS: Corner[] = ["top-left", "top-right", "bottom-left", "bottom-right"];

function CornerPicker({
  value,
  onChange,
  labels,
}: {
  value: Corner;
  onChange: (corner: Corner) => void;
  labels: Record<Corner, string>;
}) {
  return (
    <div className="flex items-center gap-2.5">
      <span className="text-[12px] text-slate-500 dark:text-slate-400">{labels[value]}</span>
      <div className="grid h-12 w-18 grid-cols-2 grid-rows-2 gap-1 rounded-lg border border-slate-200 bg-slate-100 p-1.5 dark:border-slate-700 dark:bg-slate-800">
        {CORNERS.map((corner) => {
          const active = value === corner;
          return (
            <button
              key={corner}
              type="button"
              aria-label={labels[corner]}
              title={labels[corner]}
              onClick={() => onChange(corner)}
              className={`cursor-pointer rounded-xs transition ${
                active
                  ? "bg-emerald-600 shadow-xs"
                  : "bg-slate-300/70 hover:bg-emerald-400/60 dark:bg-slate-700"
              }`}
            />
          );
        })}
      </div>
    </div>
  );
}

function NumberRow({
  label,
  unit,
  value,
  min,
  max,
  onChange,
}: {
  label: string;
  unit?: string;
  value: number;
  min: number;
  max: number;
  onChange: (value: number) => void;
}) {
  const [draft, setDraft] = useState(String(value));
  const [focused, setFocused] = useState(false);

  useEffect(() => {
    if (!focused) setDraft(String(value));
  }, [value, focused]);

  const clampInt = (n: number) => Math.min(max, Math.max(min, Math.trunc(n)));

  const commit = () => {
    const parsed = Number.parseInt(draft, 10);
    if (Number.isFinite(parsed)) {
      const clamped = clampInt(parsed);
      setDraft(String(clamped));
      if (clamped !== value) onChange(clamped);
    } else {
      setDraft(String(value));
    }
  };

  const step = (delta: number) => {
    const next = clampInt(value + delta);
    setDraft(String(next));
    if (next !== value) onChange(next);
  };

  return (
    <Row label={label}>
      <div className="flex items-center gap-1.5">
        <div className="flex items-center overflow-hidden rounded-lg border border-slate-200 bg-white dark:border-slate-700 dark:bg-slate-800">
          <button
            type="button"
            aria-label="-"
            onClick={() => step(-1)}
            className="cursor-pointer px-2 py-1 text-[13px] text-slate-500 transition hover:bg-slate-100 hover:text-slate-900 dark:text-slate-400 dark:hover:bg-slate-700 dark:hover:text-white"
          >
            −
          </button>
          <input
            type="text"
            inputMode="numeric"
            value={draft}
            onFocus={() => setFocused(true)}
            onBlur={() => {
              setFocused(false);
              commit();
            }}
            onKeyDown={(e) => {
              if (e.key === "Enter") {
                commit();
                e.currentTarget.blur();
              } else if (e.key === "Escape") {
                setDraft(String(value));
                e.currentTarget.blur();
              }
            }}
            onChange={(e) => {
              const raw = e.target.value;
              if (!/^\d*$/.test(raw)) return;
              setDraft(raw);
              if (raw !== "") {
                const parsed = Number.parseInt(raw, 10);
                if (parsed >= min && parsed <= max && parsed !== value) {
                  onChange(parsed);
                }
              }
            }}
            className="w-12 bg-transparent py-1 text-center text-[13px] text-slate-800 tabular-nums outline-none dark:text-slate-100"
          />
          <button
            type="button"
            aria-label="+"
            onClick={() => step(1)}
            className="cursor-pointer px-2 py-1 text-[13px] text-slate-500 transition hover:bg-slate-100 hover:text-slate-900 dark:text-slate-400 dark:hover:bg-slate-700 dark:hover:text-white"
          >
            +
          </button>
        </div>
        {unit && (
          <span className="w-7 text-[11px] text-slate-500 dark:text-slate-400">{unit}</span>
        )}
      </div>
    </Row>
  );
}
