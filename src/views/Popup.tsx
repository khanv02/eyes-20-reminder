import { invoke } from "@tauri-apps/api/core";
import { useEffect, useRef, useState, type MouseEvent, type PointerEvent } from "react";
import { mmss, useStore, type Reminder } from "../store";
import PixelFxOverlay from "./PixelFxOverlay";

const MEOW_LINES = ["meow meow!", "meow~", "purr~", "mew~"] as const;

function playPurr() {
  try {
    const AudioCtx =
      window.AudioContext ||
      (window as unknown as { webkitAudioContext: typeof AudioContext }).webkitAudioContext;
    if (!AudioCtx) return;
    const ctx = new AudioCtx();
    const now = ctx.currentTime;
    const osc = ctx.createOscillator();
    const gain = ctx.createGain();
    osc.type = "sine";
    osc.frequency.setValueAtTime(520, now);
    osc.frequency.exponentialRampToValueAtTime(760, now + 0.09);
    osc.frequency.exponentialRampToValueAtTime(640, now + 0.16);
    gain.gain.setValueAtTime(0.001, now);
    gain.gain.linearRampToValueAtTime(0.05, now + 0.03);
    gain.gain.exponentialRampToValueAtTime(0.001, now + 0.18);
    osc.connect(gain);
    gain.connect(ctx.destination);
    osc.start(now);
    osc.stop(now + 0.19);
    osc.onended = () => void ctx.close();
  } catch {
    // Missing audio device or blocked AudioContext must never break the pet.
  }
}

export default function Popup() {
  const settings = useStore((s) => s.settings);
  const snapshot = useStore((s) => s.snapshot);
  const reminder = useStore((s) => s.reminder);
  const petWalk = useStore((s) => s.petWalk);
  const nudges = useStore((s) => s.nudges);
  const t = useStore((s) => s.t);

  const audio = useRef<HTMLAudioElement>(null);
  const lastChimeKey = useRef<string | null>(null);
  const petTimer = useRef<number | null>(null);
  const wasCard = useRef(false);
  const wasWalking = useRef(false);
  const dragRef = useRef<{
    pointerId: number;
    startX: number;
    startY: number;
    moved: boolean;
    pendingDx: number;
    pendingDy: number;
  } | null>(null);
  const dragRafRef = useRef<number | null>(null);

  const [dragging, setDragging] = useState(false);
  const [petted, setPetted] = useState(false);
  const [meow, setMeow] = useState<string | null>(null);
  const [petCount, setPetCount] = useState(0);
  const [remindCount, setRemindCount] = useState(0);
  const [walkPhase, setWalkPhase] = useState<"idle" | "standing" | "walking" | "sitting">("idle");
  const [walkFrame, setWalkFrame] = useState<0 | 1 | 2 | 3 | 4 | 5 | 6 | 7>(0);
  const [sleepFrame, setSleepFrame] = useState<0 | 1>(0);
  const [remindFrame, setRemindFrame] = useState<0 | 1>(0);
  const [blinking, setBlinking] = useState(false);

  const isCard = Boolean(snapshot?.popup);
  const kind: Reminder["kind"] = reminder?.kind ?? "work";
  const pomodoro = settings?.mode === "pomodoro";
  const sleeping = snapshot?.state === "paused" || Boolean(snapshot?.outsideWorkHours);

  useEffect(() => {
    if (isCard && !wasCard.current) {
      setRemindCount((n) => n + 1);
    }
    wasCard.current = isCard;
  }, [isCard]);

  // Play the chime only once per newly presented reminder or nudge — never when
  // toggling sound in Settings while the popup is hidden or unchanged.
  useEffect(() => {
    if (!isCard || !reminder || !settings) {
      lastChimeKey.current = null;
      return;
    }
    const key = `${reminder.kind}:${reminder.tip}:${nudges}`;
    if (lastChimeKey.current === key) return;
    lastChimeKey.current = key;
    if (!settings.sound) return;
    audio.current?.play().catch(() => {});
  }, [isCard, reminder, nudges, settings]);

  useEffect(() => {
    if (petted || dragging || sleeping || isCard) {
      wasWalking.current = false;
      setWalkPhase("idle");
      setWalkFrame(0);
      return;
    }
    if (petWalk.walking) {
      wasWalking.current = true;
      setWalkPhase("standing");
      const standId = window.setTimeout(() => setWalkPhase("walking"), 180);
      const frameId = window.setInterval(
        () => setWalkFrame((f) => ((f + 1) % 8) as 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7),
        170
      );
      return () => {
        window.clearTimeout(standId);
        window.clearInterval(frameId);
      };
    }
    setWalkFrame(0);
    if (wasWalking.current) {
      wasWalking.current = false;
      setWalkPhase("sitting");
      const sitId = window.setTimeout(() => setWalkPhase("idle"), 160);
      return () => window.clearTimeout(sitId);
    }
    setWalkPhase("idle");
  }, [petWalk.walking, isCard, petted, dragging, sleeping]);

  useEffect(() => {
    if (!sleeping || isCard || petted) {
      setSleepFrame(0);
      return;
    }
    const id = window.setInterval(() => setSleepFrame((f) => (f === 0 ? 1 : 0)), 950);
    return () => window.clearInterval(id);
  }, [sleeping, isCard, petted]);

  useEffect(() => {
    if (!isCard || petted || kind === "break") {
      setRemindFrame(0);
      return;
    }
    const id = window.setInterval(() => setRemindFrame((f) => (f === 0 ? 1 : 0)), 360);
    return () => window.clearInterval(id);
  }, [isCard, petted, kind]);

  useEffect(() => {
    if (isCard || petWalk.walking || sleeping || petted) {
      setBlinking(false);
      return;
    }
    let openTimer: number | null = null;
    const schedule = () => {
      const delay = 3200 + Math.floor(Math.random() * 2000);
      return window.setTimeout(() => {
        setBlinking(true);
        openTimer = window.setTimeout(() => {
          setBlinking(false);
          blinkTimer = schedule();
        }, 180);
      }, delay);
    };
    let blinkTimer = schedule();
    return () => {
      window.clearTimeout(blinkTimer);
      if (openTimer !== null) window.clearTimeout(openTimer);
    };
  }, [isCard, petWalk.walking, sleeping, petted]);

  useEffect(() => {
    return () => {
      if (petTimer.current !== null) window.clearTimeout(petTimer.current);
      if (dragRafRef.current !== null) window.cancelAnimationFrame(dragRafRef.current);
    };
  }, []);

  const petCat = () => {
    void invoke("pet_cat");
    setPetted(true);
    setMeow(MEOW_LINES[petCount % MEOW_LINES.length]);
    setPetCount((n) => n + 1);
    if (settings?.sound) playPurr();
    if (petTimer.current !== null) window.clearTimeout(petTimer.current);
    petTimer.current = window.setTimeout(() => {
      setPetted(false);
      setMeow(null);
    }, 1800);
  };

  const onPetPointerDown = (e: PointerEvent<HTMLButtonElement>) => {
    if (e.button !== 0) return;
    e.currentTarget.setPointerCapture(e.pointerId);
    dragRef.current = {
      pointerId: e.pointerId,
      startX: e.screenX,
      startY: e.screenY,
      moved: false,
      pendingDx: 0,
      pendingDy: 0,
    };
  };

  const onPetPointerMove = (e: PointerEvent<HTMLButtonElement>) => {
    const d = dragRef.current;
    if (!d || d.pointerId !== e.pointerId) return;
    const dx = e.screenX - d.startX;
    const dy = e.screenY - d.startY;
    if (!d.moved) {
      if (Math.hypot(dx, dy) < 5) return;
      d.moved = true;
      setDragging(true);
      void invoke("drag_pet", { dx, dy, start: true });
      return;
    }
    d.pendingDx = dx;
    d.pendingDy = dy;
    if (dragRafRef.current === null) {
      dragRafRef.current = window.requestAnimationFrame(() => {
        dragRafRef.current = null;
        const cur = dragRef.current;
        if (cur && cur.moved) {
          void invoke("drag_pet", { dx: cur.pendingDx, dy: cur.pendingDy, start: false });
        }
      });
    }
  };

  const finishPetPointer = (e: PointerEvent<HTMLButtonElement>, cancelled: boolean) => {
    const d = dragRef.current;
    if (!d || d.pointerId !== e.pointerId) return;
    dragRef.current = null;
    if (dragRafRef.current !== null) {
      window.cancelAnimationFrame(dragRafRef.current);
      dragRafRef.current = null;
    }
    try {
      if (e.currentTarget.hasPointerCapture(e.pointerId)) {
        e.currentTarget.releasePointerCapture(e.pointerId);
      }
    } catch {
      // Capture may already be released by the platform.
    }
    if (d.moved) {
      setDragging(false);
      const dx = e.screenX - d.startX;
      const dy = e.screenY - d.startY;
      void invoke("drag_pet", { dx, dy, start: false }).then(() => invoke("end_drag_pet"));
    } else if (!cancelled) {
      petCat();
    }
  };

  const done = () => invoke("complete_break");
  const snooze = () => invoke("snooze", { minutes: settings?.snoozeMinutes ?? 5 });
  const openMenu = (e: MouseEvent) => {
    e.preventDefault();
    void invoke("open_pet_menu");
  };

  const title =
    kind === "work"
      ? t("popup.workTitle", { minutes: settings?.workMinutes ?? 20 })
      : kind === "break"
        ? t("popup.breakTitle")
        : t("popup.resumeTitle");
  const tip = reminder?.tip ? t(`tips.${reminder.tip}`) : t("popup.workBody");
  const action = kind === "break" ? t("popup.startBreak") : t("popup.done");
  const showSnooze = kind === "work" && settings?.snoozeEnabled;

  const petSprite = petted
    ? "/mascots/happy.svg"
    : dragging
      ? "/mascots/idle.svg"
      : sleeping
        ? sleepFrame === 0
          ? "/mascots/sleep.svg"
          : "/mascots/sleep2.svg"
        : walkPhase === "walking"
          ? `/mascots/walk${walkFrame + 1}.svg`
          : walkPhase === "standing" || walkPhase === "sitting"
            ? "/mascots/stand.svg"
            : blinking
              ? "/mascots/idle2.svg"
              : "/mascots/idle.svg";

  const petMotion = petted
    ? "animate-[cat-sit_0.18s_ease-out]"
    : dragging
      ? ""
      : walkPhase === "standing"
        ? "animate-[cat-stand_0.18s_ease-out]"
        : walkPhase === "walking"
          ? ""
          : walkPhase === "sitting"
            ? "animate-[cat-sit_0.16s_ease-out]"
            : "";

  const cardSprite = petted
    ? "/mascots/happy.svg"
    : kind === "break"
      ? "/mascots/happy.svg"
      : remindFrame === 0
        ? "/mascots/remind.svg"
        : "/mascots/remind2.svg";

  const timeBadge =
    kind === "work"
      ? `${settings?.workMinutes ?? 20}m`
      : kind === "break"
        ? mmss(snapshot?.remainingSec ?? 0)
        : mmss(snapshot?.activeSec ?? 0);

  return (
    <>
      <audio ref={audio} src="/chime.wav" preload="auto" />
      {!isCard ? (
        <div
          onContextMenu={openMenu}
          className="group flex h-screen w-screen select-none flex-col items-center justify-end overflow-hidden pb-0"
        >
          <div className="mb-1 flex h-8 items-end justify-center">
            {meow ? (
              <div className="pixel-bubble relative animate-[meow-pop_0.18s_ease-out] px-2.5 py-1 text-[11px] font-bold leading-none whitespace-nowrap text-slate-800 dark:text-emerald-100">
                {meow}
                <svg
                  aria-hidden
                  viewBox="0 0 8 5"
                  shapeRendering="crispEdges"
                  className="pointer-events-none absolute -bottom-[5px] left-1/2 h-[6px] w-[10px] -translate-x-1/2"
                >
                  <rect x="2" y="0" width="4" height="2" className="fill-[#d1fae5] dark:fill-[#134e4a]" />
                  <rect x="2" y="0" width="3" height="2" className="fill-white dark:fill-slate-900" />
                  <rect x="1" y="0" width="1" height="2" className="fill-[#2b1e16] dark:fill-emerald-400" />
                  <rect x="6" y="0" width="1" height="2" className="fill-[#2b1e16] dark:fill-emerald-400" />
                  <rect x="2" y="2" width="1" height="1" className="fill-[#2b1e16] dark:fill-emerald-400" />
                  <rect x="5" y="2" width="1" height="1" className="fill-[#2b1e16] dark:fill-emerald-400" />
                  <rect x="3" y="2" width="2" height="1" className="fill-white dark:fill-slate-900" />
                  <rect x="3" y="3" width="2" height="2" className="fill-[#2b1e16] dark:fill-emerald-400" />
                </svg>
              </div>
            ) : (
              <div className="pixel-bubble flex items-center gap-1.5 px-2 py-0.5 text-[11px] font-bold text-slate-800 opacity-0 transition-opacity duration-150 group-hover:opacity-100 focus-within:opacity-100 dark:text-emerald-100">
                <span className="tabular-nums">
                  {sleeping ? t("pet.sleeping") : mmss(snapshot?.remainingSec ?? 0)}
                </span>
                <button
                  type="button"
                  onClick={(e) => {
                    e.stopPropagation();
                    void invoke("open_settings");
                  }}
                  aria-label={t("pet.settings")}
                  title={t("pet.settings")}
                  className="grid size-4 cursor-pointer place-items-center text-slate-600 transition hover:text-emerald-600 dark:text-emerald-300 dark:hover:text-emerald-200"
                >
                  <PixelGearIcon />
                </button>
              </div>
            )}
          </div>

          <button
            type="button"
            onPointerDown={onPetPointerDown}
            onPointerMove={onPetPointerMove}
            onPointerUp={(e) => finishPetPointer(e, false)}
            onPointerCancel={(e) => finishPetPointer(e, true)}
            onKeyDown={(e) => {
              if (e.key === "Enter" || e.key === " ") {
                e.preventDefault();
                petCat();
              }
            }}
            title={t("pet.petHint")}
            className={`relative grid touch-none place-items-center px-1 pt-1 pb-0 focus:outline-none focus-visible:ring-2 focus-visible:ring-emerald-500 ${
              dragging ? "cursor-grabbing" : "cursor-grab"
            }`}
          >
            <PixelFxOverlay
              petCount={petCount}
              remindCount={remindCount}
              sleeping={sleeping && !petted && !dragging}
            />
            <span
              className={`block transition-transform duration-150 ${
                !petted && (petWalk.walking || walkPhase === "sitting") && petWalk.dir < 0
                  ? "-scale-x-100"
                  : ""
              }`}
            >
              <img
                src={petSprite}
                alt="BreakBuddy"
                draggable={false}
                className={`pixel-art block -mb-[6px] size-24 origin-bottom drop-shadow-sm ${petMotion}`}
              />
            </span>
          </button>
        </div>
      ) : (
        <div
          onContextMenu={openMenu}
          className="flex h-screen w-screen select-none flex-col items-center justify-end overflow-hidden px-2.5 pb-0"
        >
          <div
            key={nudges}
            className={`relative w-full ${
              nudges > 0
                ? "animate-[shake_0.5s_ease-in-out]"
                : "animate-[card-in_0.22s_ease-out]"
            }`}
          >
            {/* Flanking pixel sparkles matching docs/arts/chat */}
            <PixelPlusSparkle className="absolute -top-1.5 -left-1.5 text-emerald-500" />
            <PixelPlusSparkle className="absolute -right-1.5 bottom-4 text-amber-400" />

            <div className="pixel-bubble relative mb-3 px-3.5 py-2.5">
              <div className="flex items-center justify-between gap-2">
                <div className="flex items-center gap-2">
                  <span className="inline-flex items-center gap-1.5 border border-[#2b1e16]/25 bg-emerald-50 px-2 py-0.5 text-[11px] font-bold text-emerald-800 tabular-nums dark:border-emerald-400/35 dark:bg-emerald-950/70 dark:text-emerald-200">
                    <PixelClockIcon />
                    {timeBadge}
                  </span>
                  {pomodoro && snapshot && (
                    <span
                      className="inline-flex items-center gap-1"
                      title={t("popup.cycle", { n: snapshot.cycle, total: snapshot.cycles })}
                    >
                      {Array.from({ length: snapshot.cycles }, (_, i) => (
                        <span
                          key={i}
                          className={`size-2 border border-[#2b1e16]/60 dark:border-emerald-300/60 ${
                            i < snapshot.cycle
                              ? "bg-emerald-500"
                              : "bg-slate-200 dark:bg-slate-700"
                          }`}
                        />
                      ))}
                    </span>
                  )}
                </div>
                {pomodoro && (
                  <Ring
                    progress={snapshot?.progress ?? 0}
                    label={mmss(snapshot?.remainingSec ?? 0)}
                  />
                )}
              </div>

              <p className="mt-1.5 text-[14px] font-bold leading-snug text-slate-900 dark:text-slate-100">
                {title}
              </p>

              <p className="mt-1 flex items-center gap-1.5 text-[12.5px] leading-snug text-slate-600 dark:text-slate-300">
                <PixelTipIcon kind={kind} tip={reminder?.tip} />
                <span>
                  {kind === "work"
                    ? tip
                    : t(kind === "break" ? "popup.breakBody" : "popup.resumeBody")}
                </span>
              </p>

              <div className="mt-3 flex items-center gap-2.5">
                <button
                  type="button"
                  onClick={done}
                  className="pixel-btn flex-1 cursor-pointer px-3 py-1.5 text-[13px] font-bold transition focus:outline-none focus-visible:ring-2 focus-visible:ring-emerald-400"
                >
                  {action}
                </button>
                {showSnooze && (
                  <button
                    type="button"
                    onClick={snooze}
                    title={t("popup.snooze", { minutes: settings.snoozeMinutes })}
                    aria-label={t("popup.snooze", { minutes: settings.snoozeMinutes })}
                    className="pixel-btn-secondary inline-flex cursor-pointer items-center gap-1 px-2.5 py-1.5 text-[12px] font-semibold transition"
                  >
                    <PixelSnoozeIcon />
                    <span>+{settings.snoozeMinutes}m</span>
                  </button>
                )}
              </div>

              {/* Stepped pixel speech-bubble tail pointing down to the cat */}
              <svg
                aria-hidden
                viewBox="0 0 12 8"
                shapeRendering="crispEdges"
                className="pointer-events-none absolute -bottom-[8px] left-1/2 h-[10px] w-[15px] -translate-x-1/2"
              >
                <rect x="2" y="0" width="8" height="2" className="fill-[#d1fae5] dark:fill-[#134e4a]" />
                <rect x="3" y="0" width="5" height="2" className="fill-white dark:fill-slate-900" />
                <rect x="3" y="2" width="6" height="2" className="fill-[#d1fae5] dark:fill-[#134e4a]" />
                <rect x="4" y="2" width="3" height="2" className="fill-white dark:fill-slate-900" />
                <rect x="4" y="4" width="3" height="2" className="fill-white dark:fill-slate-900" />
                <rect x="1" y="0" width="1" height="2" className="fill-[#2b1e16] dark:fill-emerald-400" />
                <rect x="10" y="0" width="1" height="2" className="fill-[#2b1e16] dark:fill-emerald-400" />
                <rect x="2" y="2" width="1" height="2" className="fill-[#2b1e16] dark:fill-emerald-400" />
                <rect x="9" y="2" width="1" height="2" className="fill-[#2b1e16] dark:fill-emerald-400" />
                <rect x="3" y="4" width="1" height="2" className="fill-[#2b1e16] dark:fill-emerald-400" />
                <rect x="7" y="4" width="2" height="2" className="fill-[#2b1e16] dark:fill-emerald-400" />
                <rect x="4" y="6" width="3" height="2" className="fill-[#2b1e16] dark:fill-emerald-400" />
              </svg>
            </div>
          </div>

          <button
            type="button"
            onClick={petCat}
            title={t("pet.petHint")}
            className="relative grid cursor-pointer place-items-center px-1 pt-1 pb-0 focus:outline-none focus-visible:ring-2 focus-visible:ring-emerald-500"
          >
            <PixelFxOverlay petCount={petCount} remindCount={remindCount} sleeping={false} />
            <img
              src={cardSprite}
              alt="BreakBuddy"
              draggable={false}
              className="pixel-art block -mb-[6px] size-24 drop-shadow-sm"
            />
          </button>
        </div>
      )}
    </>
  );
}

function PixelGearIcon() {
  return (
    <svg viewBox="0 0 11 11" shapeRendering="crispEdges" className="size-3 shrink-0" fill="currentColor">
      <rect x="4" y="0" width="3" height="2" />
      <rect x="4" y="9" width="3" height="2" />
      <rect x="0" y="4" width="2" height="3" />
      <rect x="9" y="4" width="2" height="3" />
      <rect x="2" y="1" width="1" height="2" />
      <rect x="8" y="1" width="1" height="2" />
      <rect x="2" y="8" width="1" height="2" />
      <rect x="8" y="8" width="1" height="2" />
      <rect x="2" y="2" width="7" height="7" />
      <rect x="4" y="4" width="3" height="3" className="fill-white dark:fill-slate-900" />
    </svg>
  );
}

function PixelPlusSparkle({ className }: { className?: string }) {
  return (
    <svg
      aria-hidden
      viewBox="0 0 5 5"
      shapeRendering="crispEdges"
      className={`size-2.5 ${className ?? ""}`}
      fill="currentColor"
    >
      <rect x="2" y="0" width="1" height="2" />
      <rect x="2" y="3" width="1" height="2" />
      <rect x="0" y="2" width="2" height="1" />
      <rect x="3" y="2" width="2" height="1" />
    </svg>
  );
}

function PixelClockIcon() {
  return (
    <svg viewBox="0 0 12 12" shapeRendering="crispEdges" className="size-3 shrink-0" fill="currentColor">
      <rect x="3" y="1" width="6" height="1" />
      <rect x="2" y="2" width="1" height="1" />
      <rect x="9" y="2" width="1" height="1" />
      <rect x="1" y="3" width="1" height="6" />
      <rect x="10" y="3" width="1" height="6" />
      <rect x="2" y="9" width="1" height="1" />
      <rect x="9" y="9" width="1" height="1" />
      <rect x="3" y="10" width="6" height="1" />
      <rect x="5" y="3" width="1" height="4" />
      <rect x="6" y="6" width="2" height="1" />
    </svg>
  );
}

function PixelSnoozeIcon() {
  return (
    <svg viewBox="0 0 12 12" shapeRendering="crispEdges" className="size-3 shrink-0" fill="currentColor">
      <rect x="2" y="1" width="6" height="1" />
      <rect x="6" y="2" width="2" height="1" />
      <rect x="4" y="3" width="2" height="1" />
      <rect x="2" y="4" width="2" height="1" />
      <rect x="2" y="5" width="6" height="1" />
      <rect x="7" y="7" width="4" height="1" />
      <rect x="9" y="8" width="2" height="1" />
      <rect x="7" y="9" width="2" height="1" />
      <rect x="7" y="10" width="4" height="1" />
    </svg>
  );
}

function PixelTipIcon({ kind, tip }: { kind: Reminder["kind"]; tip?: string }) {
  const cls = "size-4 shrink-0 text-emerald-600 dark:text-emerald-400";
  if (kind === "break") {
    return (
      <svg viewBox="0 0 12 12" shapeRendering="crispEdges" className={cls} fill="currentColor">
        <rect x="3" y="1" width="1" height="2" />
        <rect x="6" y="1" width="1" height="2" />
        <rect x="2" y="4" width="7" height="5" />
        <rect x="3" y="9" width="5" height="1" />
        <rect x="9" y="5" width="2" height="1" />
        <rect x="10" y="6" width="1" height="2" />
        <rect x="9" y="8" width="2" height="1" />
      </svg>
    );
  }
  if (kind === "resume") {
    return (
      <svg viewBox="0 0 12 12" shapeRendering="crispEdges" className={cls} fill="currentColor">
        <rect x="5" y="1" width="2" height="1" />
        <rect x="5" y="10" width="2" height="1" />
        <rect x="1" y="5" width="1" height="2" />
        <rect x="10" y="5" width="1" height="2" />
        <rect x="4" y="4" width="4" height="4" />
        <rect x="2" y="2" width="1" height="1" />
        <rect x="9" y="2" width="1" height="1" />
        <rect x="2" y="9" width="1" height="1" />
        <rect x="9" y="9" width="1" height="1" />
      </svg>
    );
  }
  if (tip === "water") {
    return (
      <svg viewBox="0 0 12 12" shapeRendering="crispEdges" className={cls} fill="currentColor">
        <rect x="5" y="1" width="2" height="2" />
        <rect x="4" y="3" width="4" height="2" />
        <rect x="3" y="5" width="6" height="4" />
        <rect x="4" y="9" width="4" height="1" />
        <rect x="4" y="6" width="1" height="2" fill="#ffffff" />
      </svg>
    );
  }
  if (tip === "stretch") {
    return (
      <svg viewBox="0 0 12 12" shapeRendering="crispEdges" className={cls} fill="currentColor">
        <rect x="5" y="1" width="2" height="2" />
        <rect x="2" y="3" width="2" height="1" />
        <rect x="8" y="3" width="2" height="1" />
        <rect x="4" y="4" width="4" height="4" />
        <rect x="4" y="8" width="1" height="3" />
        <rect x="7" y="8" width="1" height="3" />
      </svg>
    );
  }
  if (tip === "shoulders") {
    return (
      <svg viewBox="0 0 12 12" shapeRendering="crispEdges" className={cls} fill="currentColor">
        <rect x="1" y="4" width="3" height="1" />
        <rect x="4" y="3" width="3" height="1" />
        <rect x="7" y="4" width="4" height="1" />
        <rect x="1" y="7" width="3" height="1" />
        <rect x="4" y="6" width="3" height="1" />
        <rect x="7" y="7" width="4" height="1" />
      </svg>
    );
  }
  // lookAway pixel eye
  return (
    <svg viewBox="0 0 12 12" shapeRendering="crispEdges" className={cls} fill="currentColor">
      <rect x="3" y="3" width="6" height="1" />
      <rect x="2" y="4" width="1" height="1" />
      <rect x="9" y="4" width="1" height="1" />
      <rect x="1" y="5" width="1" height="2" />
      <rect x="10" y="5" width="1" height="2" />
      <rect x="2" y="7" width="1" height="1" />
      <rect x="9" y="7" width="1" height="1" />
      <rect x="3" y="8" width="6" height="1" />
      <rect x="5" y="5" width="2" height="2" />
    </svg>
  );
}

function Ring({ progress, label }: { progress: number; label: string }) {
  const filled = Math.round(Math.max(0, Math.min(1, progress)) * 6);
  return (
    <div className="flex shrink-0 flex-col items-end gap-0.5">
      <span className="text-[10px] font-bold leading-none tabular-nums text-slate-700 dark:text-emerald-200">
        {label}
      </span>
      <div className="flex gap-0.5 border border-[#2b1e16]/60 bg-slate-100 p-0.5 dark:border-emerald-400/50 dark:bg-slate-800">
        {Array.from({ length: 6 }, (_, i) => (
          <span
            key={i}
            className={`h-1.5 w-1.5 ${
              i < filled ? "bg-emerald-500" : "bg-slate-200 dark:bg-slate-700"
            }`}
          />
        ))}
      </div>
    </div>
  );
}
