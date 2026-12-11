import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { create } from "zustand";
import { translate, type Lang } from "./lib/i18n";

export type PetAnchor = { xRatio: number; bottomOffset: number };

export type Settings = {
  mode: "reminder" | "pomodoro";
  workMinutes: number;
  idleThresholdSec: number;
  naturalBreakSec: number;
  popupCorner: "top-left" | "top-right" | "bottom-left" | "bottom-right";
  sound: boolean;
  snoozeEnabled: boolean;
  snoozeMinutes: number;
  pomodoro: { focus: number; short: number; long: number; cycles: number };
  reminderWithPomodoro: boolean;
  autostart: boolean;
  theme: "light" | "dark" | "system";
  language: Lang;
  workHours: { start: string; end: string } | null;
  doNotDisturbFullscreen: boolean;
  companion: "roam" | "corner" | "off";
  petAnchor: PetAnchor | null;
};

export type Snapshot = {
  state: string;
  activeSec: number;
  remainingSec: number;
  progress: number;
  cycle: number;
  cycles: number;
  popup: boolean;
  eyeBreak: boolean;
  outsideWorkHours: boolean;
};

export type Reminder = { kind: "work" | "break" | "resume"; tip: string };
export type PetWalk = { walking: boolean; dir: 1 | -1 };

type Store = {
  settings: Settings | null;
  snapshot: Snapshot | null;
  reminder: Reminder | null;
  petWalk: PetWalk;
  nudges: number;
  lang: Lang;
  t: (key: string, vars?: Record<string, string | number>) => string;
  /** Subscribes to Rust events needed by this window; returns unsubscribe fn. */
  init: (label: string) => () => void;
  update: (patch: Record<string, unknown>) => Promise<void>;
};

export const mmss = (secs: number) => {
  const safe = Math.max(0, Math.round(secs));
  return `${String(Math.floor(safe / 60)).padStart(2, "0")}:${String(safe % 60).padStart(2, "0")}`;
};

export const useStore = create<Store>((set, get) => ({
  settings: null,
  snapshot: null,
  reminder: null,
  petWalk: { walking: false, dir: 1 },
  nudges: 0,
  lang: "en",
  t: (key, vars) => translate(get().lang, key, vars),
  update: async (patch) => {
    const settings = await invoke<Settings>("update_settings", { patch });
    set({ settings, lang: settings.language });
  },
  init: (label) => {
    let disposed = false;

    invoke<Settings>("get_settings").then((settings) => {
      if (!disposed) set({ settings, lang: settings.language });
    });

    const pending: Promise<UnlistenFn>[] = [
      listen<Settings>("settings:changed", (event) =>
        set({ settings: event.payload, lang: event.payload.language }),
      ),
    ];

    if (label === "popup" || label === "settings") {
      invoke<Snapshot>("get_snapshot").then((snapshot) => {
        if (!disposed) set({ snapshot });
      });
      pending.push(
        listen<Snapshot>("timer:tick", (event) =>
          set((state) => ({
            snapshot: event.payload,
            reminder: event.payload.popup ? state.reminder : null,
          })),
        ),
      );
    }

    if (label === "popup") {
      invoke<Reminder | null>("get_reminder").then((reminder) => {
        if (!disposed) set({ reminder });
      });
      pending.push(
        listen<Reminder>("timer:remind", (event) =>
          set({ reminder: event.payload, nudges: 0 }),
        ),
        listen("timer:nudge", () => set((state) => ({ nudges: state.nudges + 1 }))),
        listen<PetWalk>("pet:walk", (event) => set({ petWalk: event.payload })),
      );
    }

    const subscriptions = Promise.all(pending);

    return () => {
      disposed = true;
      subscriptions.then((unlisten) => unlisten.forEach((fn) => fn()));
    };
  },
}));
