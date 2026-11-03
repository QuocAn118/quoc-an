"use client";

import { useCallback, useEffect, useRef, type RefObject } from "react";

export const clamp = (v: number, min = 0, max = 1) => Math.min(max, Math.max(min, v));
/** Progress of `p` within [a, b], clamped to 0..1. */
export const seg = (p: number, a: number, b: number) => clamp((p - a) / (b - a));
export const mix = (a: number, b: number, t: number) => a + (b - a) * t;
export const easeInOut = (t: number) => (t < 0.5 ? 4 * t * t * t : 1 - Math.pow(-2 * t + 2, 3) / 2);

/**
 * Calls `onProgress` with how far the viewport has scrolled through a tall wrapper:
 * 0 when its top reaches the viewport top, 1 when its bottom reaches the viewport bottom.
 * Runs at most once per frame and skips React renders entirely.
 */
export function useScrollProgress(ref: RefObject<HTMLElement | null>, onProgress: (p: number) => void) {
  const cb = useRef(onProgress);
  useEffect(() => {
    cb.current = onProgress;
  });

  useEffect(() => {
    const el = ref.current;
    if (!el) return;
    let raf = 0;
    const update = () => {
      raf = 0;
      const r = el.getBoundingClientRect();
      const range = r.height - window.innerHeight;
      cb.current(range > 0 ? clamp(-r.top / range) : r.top < 0 ? 1 : 0);
    };
    const schedule = () => {
      if (!raf) raf = requestAnimationFrame(update);
    };
    update();
    window.addEventListener("scroll", schedule, { passive: true });
    window.addEventListener("resize", schedule);
    return () => {
      cancelAnimationFrame(raf);
      window.removeEventListener("scroll", schedule);
      window.removeEventListener("resize", schedule);
    };
  }, [ref]);
}

/**
 * Scroll-scrubbed image sequence drawn to a canvas (mirrors the source's FrameSequence:
 * cover/contain fit, progressive loading, nearest loaded frame while the target loads).
 */
export function useFrameSequence(canvasRef: RefObject<HTMLCanvasElement | null>, urls: string[], fit: "cover" | "contain") {
  const state = useRef({ images: [] as HTMLImageElement[], target: 0, drawn: -1, draw: () => {} });

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const s = state.current;
    s.images = urls.map(() => new Image());
    s.drawn = -1;
    let started = false;

    const draw = () => {
      const ctx = canvas.getContext("2d");
      if (!ctx) return;
      // nearest loaded frame to the target
      let i = s.target;
      for (let d = 0; d < urls.length; d++) {
        const a = s.images[s.target - d];
        const b = s.images[s.target + d];
        if (a?.complete && a.naturalWidth) { i = s.target - d; break; }
        if (b?.complete && b.naturalWidth) { i = s.target + d; break; }
        if (d === urls.length - 1) return;
      }
      const img = s.images[i];
      const { width: w, height: h } = canvas;
      const scale = (fit === "cover" ? Math.max : Math.min)(w / img.naturalWidth, h / img.naturalHeight);
      const dw = img.naturalWidth * scale;
      const dh = img.naturalHeight * scale;
      ctx.clearRect(0, 0, w, h);
      ctx.drawImage(img, (w - dw) / 2, (h - dh) / 2, dw, dh);
      s.drawn = i;
    };

    const resize = () => {
      const dpr = Math.min(window.devicePixelRatio || 1, 2);
      canvas.width = Math.round(canvas.clientWidth * dpr);
      canvas.height = Math.round(canvas.clientHeight * dpr);
      draw();
    };

    const load = () => {
      if (started) return;
      started = true;
      // first, last and every 8th frame first so scrubbing has coverage early, then the rest
      const order = urls.map((_, i) => i).sort((a, b) => Number(b % 8 !== 0) - Number(a % 8 !== 0));
      let next = 0;
      const pump = () => {
        const i = order[next++];
        if (i === undefined) return;
        const img = s.images[i];
        img.decoding = "async";
        img.onload = img.onerror = () => {
          if (Math.abs(i - s.target) < Math.abs(s.drawn - s.target) || s.drawn < 0) draw();
          pump();
        };
        img.src = urls[i];
      };
      for (let c = 0; c < 6; c++) pump();
    };

    const io = new IntersectionObserver((e) => e[0].isIntersecting && load(), { rootMargin: "200% 0px" });
    io.observe(canvas);
    const ro = new ResizeObserver(resize);
    ro.observe(canvas);
    s.draw = draw;
    return () => {
      s.draw = () => {};
      io.disconnect();
      ro.disconnect();
      s.images.forEach((img) => (img.onload = img.onerror = null));
    };
  }, [canvasRef, urls, fit]);

  /** Show the frame at progress 0..1. */
  return useCallback(
    (p: number) => {
      const s = state.current;
      const t = Math.round(clamp(p) * (urls.length - 1));
      if (t === s.target && s.drawn === t) return;
      s.target = t;
      s.draw();
    },
    [urls],
  );
}

export const frameUrls = (folder: string, count: number) =>
  Array.from({ length: count }, (_, i) => `/sites/united-carriers/frames/${folder}/${String(i).padStart(3, "0")}.avif`);
