// Adapted from patch-gg/pixelfx `status/sleep` (MIT License, Copyright (c) 2026 Hugo Duprez).
// Calm one-by-one pixel Z rising gently beside the sleeping cat.
import { TAU, bitmap, fit, icon } from "./core.js";

export const meta = {
  name: "Sleep Zzz",
  duration: 4.8,
  loop: true,
  options: {
    palette: ["#064e3b", "#059669", "#34d399", "#a7f3d0", "#ecfdf5", "#ffffff"],
    seed: 3,
  },
};

const D = meta.duration;
const NZ = 2;
const ACTIVE_FRAC = 0.56;
const ZS = [
  ["####", "..#.", ".#..", "####"],
  ["#####", "...#.", "..#..", ".#...", "#####"],
].map((rows) => bitmap(rows));

function zAt(i, v) {
  const x = 1 + 4.5 * v + 1.1 * Math.sin(TAU * 0.9 * v + i * 2.2);
  const y = 0 - 16 * (1 - Math.pow(1 - v, 1.25));
  const size = v < 0.45 ? 0 : 1;
  const k = Math.min(1, v / 0.15) * Math.min(1, (1 - v) / 0.28);
  return { x, y, size, k };
}

export function draw(p, t, o) {
  const C = fit(o.palette, 6);
  const zs = [];
  for (let i = 0; i < NZ; i++) {
    const u = ((((t - (i * D) / NZ) % D) + D) % D) / D;
    if (u < ACTIVE_FRAC) {
      zs.push({ i, v: u / ACTIVE_FRAC });
    }
  }
  zs.sort((a, b) => b.v - a.v);
  for (const { i, v } of zs) {
    const z = zAt(i, v);
    const old = v > 0.72 ? 1 : 0;
    const R = old ? [C[0], C[1], C[2], C[3]] : [C[0], C[2], C[3], C[4]];
    icon(p, z.x, z.y, 4, ZS[z.size], R, z.k);
    p.glow(z.x, z.y, 3 + z.size, C[3], 0.12 * z.k);
  }
}
