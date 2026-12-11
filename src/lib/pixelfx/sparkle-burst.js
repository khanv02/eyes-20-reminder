// Adapted from patch-gg/pixelfx `pickups/collect-burst` (MIT License, Copyright (c) 2026 Hugo Duprez).
// One-shot emerald sparkle burst when a break reminder pops up.
import { Lights, Rng, TAU, WHITE, ease, fit, glint } from "./core.js";

export const meta = {
  name: "Sparkle burst",
  duration: 1.1,
  loop: false,
  options: {
    palette: ["#022c22", "#064e3b", "#047857", "#10b981", "#34d399", "#6ee7b7", "#fef08a", "#ffffff"],
    seed: 3,
  },
};

export function create(o) {
  const C = fit(o.palette, 8);
  const R = new Rng(o.seed);
  const lights = new Lights();
  lights.add(0, 0, 20, C[5], 0.65, 0.28);
  lights.add(0, 0, 8, WHITE, 0.55, 0.08);
  const stars = Array.from({ length: 12 }, (_, i) => {
    const a = (i / 12) * TAU + R.range(-0.2, 0.2);
    const sp = R.range(68, 108) * (i % 3 === 0 ? 1.1 : 0.85);
    return {
      x: 0,
      y: 0,
      a,
      sp,
      turn: (i % 2 ? 1 : -1) * R.range(2.4, 4.5),
      life: R.range(0.65, 1.0),
      age: 0,
      size: i % 3 === 0 ? 2.2 : R.range(1.1, 1.8),
      tr: [],
      c: i % 4 === 0 ? WHITE : i % 2 ? C[6] : C[5],
      ph: R.range(0, TAU),
    };
  });
  let t = 0;

  return {
    update(dt) {
      t += dt;
      for (const s of stars) {
        if (s.age > s.life) continue;
        s.age += dt;
        s.tr.unshift([s.x, s.y]);
        if (s.tr.length > 3) s.tr.pop();
        s.a += s.turn * dt * Math.max(0, 1 - s.age * 1.6);
        s.sp -= s.sp * 4.4 * dt;
        s.x += Math.cos(s.a) * s.sp * dt;
        s.y += Math.sin(s.a) * s.sp * dt;
      }
      lights.update(dt);
    },
    draw(p) {
      if (t < 0.08) p.circle(0, 0, 3.5 * (1 - t / 0.08) + 1, WHITE);
      if (t < 0.18) {
        const k = 1 - t / 0.18;
        const L = 14 * ease.outCubic(Math.min(1, t / 0.03 + 0.4)) * k;
        for (const [dx, dy, l] of [
          [1, 0, 1],
          [-1, 0, 1],
          [0, 1, 0.7],
          [0, -1, 0.7],
        ]) {
          p.line(
            0,
            0,
            dx * L * l,
            dy * L * l,
            (u) => (u < 0.3 ? WHITE : u < 0.65 ? C[6] : C[5]),
            (u) => (u < 0.5 ? 1 : (1 - u) * 2) * (0.5 + k),
          );
        }
        p.glow(0, 0, 12 * k + 3, C[5], 0.45 * k);
      }
      const u1 = t / 0.34;
      if (u1 < 1) {
        const r = 3 + 16 * ease.outExpo(u1);
        p.ring(0, 0, r, 1, u1 < 0.3 ? WHITE : C[6], 1.2 - u1 * 1.1);
        p.glowRing(0, 0, r, 3, C[5], 0.35 * (1 - u1));
      }
      for (const s of stars) {
        if (s.age > s.life) continue;
        const k = 1 - s.age / s.life;
        const tw = 0.65 + 0.35 * Math.sin(s.age * 24 + s.ph);
        s.tr.forEach(
          ([x, y], i) => i > 0 && p.dot(x, y, i < 2 ? C[5] : C[4], (1 - i / 3) * k * 1.2),
        );
        if (k < 0.3 && Math.sin(s.age * 38 + s.ph) < 0) continue;
        glint(p, s.x, s.y, Math.round(s.size * tw * Math.min(1, k * 2.5)), s.c, 0.4 * k);
      }
      lights.draw(p);
    },
  };
}
