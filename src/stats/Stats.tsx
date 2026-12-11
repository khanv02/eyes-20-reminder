import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useEffect, useState } from "react";
import { useStore } from "../store";

type Day = {
  date: string;
  reminders: number;
  done: number;
  activeSecs: number;
  pomodoroCycles: number;
};

type Payload = {
  today: Day;
  week: Day[];
  avgSecs: number;
  lastAvgSecs: number;
  lastWeekDays: number;
  streak: number;
};

function shortDuration(secs: number): string {
  const mins = Math.round(secs / 60);
  if (mins === 0) return "";
  if (mins < 60) return `${mins}m`;
  const h = Math.floor(mins / 60);
  const m = mins % 60;
  return m === 0 ? `${h}h` : `${h}h${m}`;
}

export default function StatsView() {
  const [data, setData] = useState<Payload | null>(null);
  const lang = useStore((s) => s.lang);
  const t = useStore((s) => s.t);

  useEffect(() => {
    let alive = true;
    const load = () =>
      invoke<Payload>("get_stats").then((payload) => {
        if (alive) setData(payload);
      });
    load();
    const unlisten = listen("stats:changed", load);
    return () => {
      alive = false;
      unlisten.then((off) => off());
    };
  }, []);

  const duration = (secs: number) => {
    const minutes = Math.round(secs / 60);
    if (minutes < 60) return t("stats.minutes", { n: minutes });
    return t("stats.hours", { h: Math.floor(minutes / 60), m: minutes % 60 });
  };

  const days = data?.week ?? [];
  const max = Math.max(1, ...days.map((d) => d.activeSecs), data?.avgSecs ?? 0);
  const avg = data?.avgSecs ?? 0;
  const lastAvg = data?.lastAvgSecs ?? 0;
  const lastDays = data?.lastWeekDays ?? 0;
  const delta = avg - lastAvg;
  const MIN_DAYS = 3;
  const comparable = lastDays >= MIN_DAYS && lastAvg > 0;
  const pct = comparable ? Math.round((delta / lastAvg) * 100) : null;
  const hasData = days.some((d) => d.activeSecs > 0 || d.reminders > 0);
  const todayDate = data?.today.date;

  const reminders = data?.today.reminders ?? 0;
  const done = data?.today.done ?? 0;
  const completionPct = reminders > 0 ? Math.round((done / reminders) * 100) : null;

  const comparisonLabel =
    pct !== null
      ? `${delta === 0 ? "" : delta > 0 ? "▲" : "▼"} ${Math.abs(pct)}% ${t("stats.vsLastWeek")}`
      : lastDays === 0
        ? t("stats.noLastWeek")
        : lastDays === 1
          ? t("stats.notEnoughLastWeekOne")
          : t("stats.notEnoughLastWeek", { n: lastDays });

  return (
    <div className="window-surface min-h-screen px-5 py-4 text-sm">
      <header className="flex items-center justify-between gap-3">
        <div>
          <h1 className="text-base font-semibold">BreakBuddy · {t("stats.title")}</h1>
          <p className="mt-0.5 text-[11px] leading-snug text-slate-500 dark:text-slate-400">
            {t("stats.about")}
          </p>
        </div>
        <img
          src="/mascots/idle.svg"
          alt="BreakBuddy"
          className="pixel-art size-9 shrink-0 opacity-90"
        />
      </header>

      <div className="mt-3 grid grid-cols-2 gap-2">
        <Card label={t("stats.reminders")} value={String(reminders)} />
        <Card
          label={t("stats.done")}
          value={String(done)}
          badge={
            completionPct !== null
              ? t("stats.completionRate", { pct: completionPct })
              : undefined
          }
        />
        <Card label={t("stats.active")} value={duration(data?.today.activeSecs ?? 0)} />
        <Card label={t("stats.cycles")} value={String(data?.today.pomodoroCycles ?? 0)} />
      </div>

      <section className="mt-3.5 rounded-xl border border-slate-200 bg-white/85 p-3.5 shadow-xs dark:border-slate-800 dark:bg-slate-900/70">
        <div className="flex items-center justify-between">
          <h2 className="text-[11px] font-semibold uppercase tracking-wider text-emerald-700 dark:text-emerald-300">
            {t("stats.week")}
          </h2>
          {avg > 0 && (
            <span className="text-[11px] text-slate-500 tabular-nums dark:text-slate-400">
              {t("stats.avgLine", { time: duration(avg) })}
            </span>
          )}
        </div>

        {!hasData ? (
          <p className="mt-3 text-[12px] text-slate-500 dark:text-slate-400">
            {t("stats.empty")}
          </p>
        ) : (
          <div className="relative mt-4 flex h-32 items-end gap-2">
            {avg > 0 && (
              <div
                aria-hidden
                style={{ bottom: `calc(${(avg / max) * 100}% * 0.72 + 18px)` }}
                className="pointer-events-none absolute inset-x-0 border-t border-dashed border-emerald-500/40 dark:border-emerald-400/35"
              />
            )}
            {days.map((day) => {
              const isToday = day.date === todayDate;
              const label = new Date(`${day.date}T00:00:00`).toLocaleDateString(
                lang === "vi" ? "vi-VN" : "en-US",
                { weekday: "short" },
              );
              const barPct = Math.max(5, Math.round((day.activeSecs / max) * 100));
              const short = shortDuration(day.activeSecs);
              return (
                <div key={day.date} className="flex h-full flex-1 flex-col items-center gap-1">
                  <span className="h-3 text-[10px] text-slate-500 tabular-nums dark:text-slate-400">
                    {short}
                  </span>
                  <div className="flex w-full flex-1 items-end">
                    <div
                      title={`${day.date}: ${duration(day.activeSecs)}`}
                      style={{ height: `${barPct}%` }}
                      className={`w-full rounded-t-md transition-all ${
                        day.activeSecs === 0
                          ? "bg-emerald-500/15"
                          : isToday
                            ? "bg-emerald-600 ring-2 ring-emerald-400/50 dark:bg-emerald-500"
                            : "bg-emerald-500/75 hover:bg-emerald-500"
                      }`}
                    />
                  </div>
                  <span
                    className={`text-[10px] ${
                      isToday
                        ? "font-semibold text-emerald-700 dark:text-emerald-300"
                        : "text-slate-500 dark:text-slate-400"
                    }`}
                  >
                    {label}
                  </span>
                </div>
              );
            })}
          </div>
        )}

        <div className="mt-3 flex items-center justify-between border-t border-slate-200/80 pt-2.5 dark:border-slate-800">
          <div>
            <p className="text-[11px] text-slate-500 dark:text-slate-400">
              {t("stats.avgWeek")}
            </p>
            <p className="text-base font-semibold tabular-nums">{duration(avg)}</p>
          </div>
          <p
            className={`max-w-[58%] text-right text-xs font-medium tabular-nums ${
              pct === null
                ? "text-slate-500 dark:text-slate-400"
                : delta > 0
                  ? "text-amber-600 dark:text-amber-400"
                  : delta < 0
                    ? "text-emerald-600 dark:text-emerald-400"
                    : "text-slate-500 dark:text-slate-400"
            }`}
          >
            {comparisonLabel}
          </p>
        </div>
      </section>

      <div className="mt-3 flex items-center justify-between rounded-xl border border-emerald-500/30 bg-emerald-50 px-4 py-3 dark:bg-emerald-500/10">
        <div>
          <p className="text-[12px] font-medium text-emerald-800 dark:text-emerald-200">
            {t("stats.streak")}
          </p>
          <p className="text-xs text-emerald-700/80 dark:text-emerald-300/80">
            {t("stats.streakDays", { n: data?.streak ?? 0 })}
          </p>
        </div>
        <span className="text-2xl font-semibold text-emerald-700 tabular-nums dark:text-emerald-300">
          🔥 {data?.streak ?? 0}
        </span>
      </div>
    </div>
  );
}

function Card({ label, value, badge }: { label: string; value: string; badge?: string }) {
  return (
    <div className="rounded-xl border border-slate-200 bg-white/85 px-3 py-2.5 shadow-xs dark:border-slate-800 dark:bg-slate-900/70">
      <div className="flex items-center justify-between gap-1">
        <p className="text-[11px] text-slate-500 dark:text-slate-400">{label}</p>
        {badge && (
          <span className="rounded-full bg-emerald-500/15 px-1.5 py-0.5 text-[10px] font-medium text-emerald-700 tabular-nums dark:text-emerald-300">
            {badge}
          </span>
        )}
      </div>
      <p className="mt-0.5 text-lg font-semibold tabular-nums">{value}</p>
    </div>
  );
}
