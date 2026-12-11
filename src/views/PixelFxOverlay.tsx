import { useEffect, useRef } from "react";
import {
  clearFrame,
  composite,
  createFrame,
  createFx,
  heartsBurst,
  sleepZzz,
  sparkleBurst,
  type FxInstance,
} from "../lib/pixelfx";

const SIZE = 64;

export default function PixelFxOverlay({
  petCount,
  remindCount,
  sleeping,
}: {
  petCount: number;
  remindCount: number;
  sleeping: boolean;
}) {
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const frameRef = useRef(createFrame(SIZE, SIZE));
  const imgRef = useRef<ImageData | null>(null);
  const oneshotsRef = useRef<FxInstance[]>([]);
  const sleepRef = useRef<FxInstance | null>(null);
  const rafRef = useRef<number | null>(null);
  const lastTimeRef = useRef<number>(0);
  const prevPetRef = useRef(petCount);
  const prevRemindRef = useRef(remindCount);

  const ensureLoop = () => {
    if (rafRef.current !== null) return;
    lastTimeRef.current = performance.now();

    const step = (now: number) => {
      const canvas = canvasRef.current;
      const ctx = canvas?.getContext("2d");
      if (!canvas || !ctx) {
        rafRef.current = null;
        return;
      }
      if (!imgRef.current) imgRef.current = ctx.createImageData(SIZE, SIZE);

      const dt = Math.min(0.05, Math.max(0.001, (now - lastTimeRef.current) / 1000));
      lastTimeRef.current = now;

      const frame = clearFrame(frameRef.current);
      const list = oneshotsRef.current;
      for (let i = list.length - 1; i >= 0; i--) {
        const fx = list[i];
        fx.update(dt);
        fx.draw(frame);
        if (fx.done()) list.splice(i, 1);
      }

      const sleepFx = sleepRef.current;
      if (sleepFx) {
        sleepFx.update(dt);
        sleepFx.draw(frame);
        if (sleepFx.done()) sleepRef.current = null;
      }

      if (list.length === 0 && !sleepRef.current) {
        ctx.clearRect(0, 0, SIZE, SIZE);
        rafRef.current = null;
        return;
      }

      composite(frame, imgRef.current.data, null);
      ctx.putImageData(imgRef.current, 0, 0);
      rafRef.current = window.requestAnimationFrame(step);
    };

    rafRef.current = window.requestAnimationFrame(step);
  };

  useEffect(() => {
    if (petCount <= prevPetRef.current) {
      prevPetRef.current = petCount;
      return;
    }
    prevPetRef.current = petCount;
    oneshotsRef.current.push(
      createFx(heartsBurst, { x: 32, y: 24, seed: petCount * 17 + 3 }),
    );
    ensureLoop();
  }, [petCount]);

  useEffect(() => {
    if (remindCount <= prevRemindRef.current) {
      prevRemindRef.current = remindCount;
      return;
    }
    prevRemindRef.current = remindCount;
    oneshotsRef.current.push(
      createFx(sparkleBurst, { x: 32, y: 30, seed: remindCount * 31 + 7 }),
    );
    ensureLoop();
  }, [remindCount]);

  useEffect(() => {
    if (sleeping) {
      if (!sleepRef.current) {
        sleepRef.current = createFx(sleepZzz, { x: 42, y: 42 });
      }
      ensureLoop();
    } else {
      sleepRef.current?.stop();
    }
  }, [sleeping]);

  useEffect(() => {
    return () => {
      if (rafRef.current !== null) {
        window.cancelAnimationFrame(rafRef.current);
        rafRef.current = null;
      }
    };
  }, []);

  return (
    <canvas
      ref={canvasRef}
      width={SIZE}
      height={SIZE}
      aria-hidden
      className="pixel-art pointer-events-none absolute -top-7 left-1/2 size-32 -translate-x-1/2"
    />
  );
}
