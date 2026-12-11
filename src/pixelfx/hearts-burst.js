// Adapted from patch-gg/pixelfx `status/charmed` (MIT License, Copyright (c) 2026 Hugo Duprez).
// One-shot pixel heart burst rising cleanly above the cat's ears.
import { Rng, TAU, bitmap, fit, icon, sparkle } from "./core.js";

export const meta = {
  name: "Hearts burst",
  duration: 1.05,
  loop: false,
  options: {
    palette: ["#3a0a1e", "#881337", "#e11d48", "#fb7185", "#fda4af", "#ffe4e6", "#ffffff"],
    seed: 8,
  },
};

const HEART5 = bitmap([".#.#.", "#####", "#####", ".###.", "..#.."]);

export function create(o) {
  const C = fit(o.palette, 7);
  const R = new Rng(o.seed);
  const hearts = [-1, 1].map((side, i) => ({
    x0: side * R.range(8, 12),
    y0: R.range(0, 3) + i * 2,
    vx: side * R.range(3, 5),
    vy: -R.range(12, 17),
    ph: R.range(0, TAU),
    life: R.range(0.75, 0.95),
  }));
  let t = 0;

  return {
    update(dt) {
      t += dt;
    },
    draw(p) {
      for (const h of hearts) {
        if (t > h.life) continue;
        const u = t / h.life;
        const x = h.x0 + h.vx * t + Math.sin(t * 7 + h.ph) * 1.4;
        const y = h.y0 + h.vy * t;
        if (u > 0.82) {
          const q = (u - 0.82) / 0.18;
          sparkle(p, x, y, Math.round(2 * (1 - q)), C[5], C[4], 0.35 * (1 - q));
          continue;
        }
        const a = Math.min(1, u * 7);
        icon(p, x, y, 4, HEART5, [C[0], C[2], C[3], C[4]], a);
        p.px(x - 1, y - 1, C[6]);
        p.glow(x, y, 4, C[3], 0.16 * a);
      }
    },
  };
}
