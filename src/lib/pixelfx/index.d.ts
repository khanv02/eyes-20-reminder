export interface Frame {
  w: number;
  h: number;
  ox: number;
  oy: number;
  color: Uint32Array;
  light: Uint32Array;
}

export interface FxInstance {
  update(dt: number): void;
  draw(frame: Frame, layer?: "back" | "front"): void;
  stop(): void;
  done(): boolean;
}

export interface FxOptions {
  x?: number;
  y?: number;
  flip?: boolean;
  angle?: number;
  seed?: number;
  palette?: string[];
  light?: number;
}

export interface FxModule {
  meta: { name: string; duration: number; loop: boolean };
}

export function createFrame(w: number, h: number, ox?: number, oy?: number): Frame;
export function clearFrame(frame: Frame): Frame;
export function createFx(mod: FxModule, opts?: FxOptions): FxInstance;
export function composite(
  frame: Frame,
  out: Uint8ClampedArray,
  bg?: number | Uint32Array | null,
  lightK?: number,
): Uint8ClampedArray;

export const heartsBurst: FxModule;
export const sparkleBurst: FxModule;
export const sleepZzz: FxModule;
