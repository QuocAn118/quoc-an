"use client";

import Lenis from "lenis";
import { useEffect, useRef } from "react";

/** Page-wide smooth scrolling (the source runs Lenis with its defaults). */
export function SmoothScroll() {
  useEffect(() => {
    if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    const lenis = new Lenis({ autoRaf: true });
    return () => lenis.destroy();
  }, []);
  return null;
}

/** Dot + ring cursor; the ring's stroke shows page scroll progress. Hidden on touch devices. */
export function Cursor() {
  const ref = useRef<HTMLDivElement>(null);
  const circle = useRef<SVGCircleElement>(null);

  useEffect(() => {
    const el = ref.current;
    if (!el || !window.matchMedia("(hover: hover) and (pointer: fine)").matches) return;
    const target = { x: window.innerWidth / 2, y: window.innerHeight / 2 };
    const pos = { ...target };
    let raf = 0;
    const move = (e: PointerEvent) => {
      target.x = e.clientX;
      target.y = e.clientY;
      el.dataset.active = "true";
    };
    const tick = () => {
      pos.x += (target.x - pos.x) * 0.18;
      pos.y += (target.y - pos.y) * 0.18;
      el.style.transform = `translate3d(${pos.x}px, ${pos.y}px, 0)`;
      const max = document.documentElement.scrollHeight - window.innerHeight;
      circle.current?.style.setProperty("stroke-dashoffset", String(1 - (max > 0 ? window.scrollY / max : 0)));
      raf = requestAnimationFrame(tick);
    };
    window.addEventListener("pointermove", move);
    raf = requestAnimationFrame(tick);
    return () => {
      cancelAnimationFrame(raf);
      window.removeEventListener("pointermove", move);
    };
  }, []);

  return (
    <div ref={ref} className="uc-cursor" aria-hidden="true">
      <svg viewBox="0 0 52 52">
        <circle cx="26" cy="26" r="25" pathLength={1} className="uc-cursor-track" />
        <circle ref={circle} cx="26" cy="26" r="25" pathLength={1} className="uc-cursor-progress" />
      </svg>
      <span className="uc-cursor-dot" />
    </div>
  );
}
