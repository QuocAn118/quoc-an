"use client";

import { useEffect, useRef } from "react";
import { A } from "./content";

type GlobeData = {
  dots: [number, number][];
  airports: { label: string; lat: number; lng: number }[];
  flights: [number, number, number, number][];
};

const ORANGE = "#F45300";
const RAD = Math.PI / 180;
const TILT = 0.17; // camera looks slightly down on the northern hemisphere
const START_LNG = 20; // Europe/Africa face the camera on load, then it turns east toward Asia (source phi 3.8)
const SPEED = 0.0015; // radians per 60fps frame, as the source ticker

const toVec = (lat: number, lng: number): [number, number, number] => {
  const la = lat * RAD;
  const ln = lng * RAD;
  return [Math.cos(la) * Math.sin(ln), Math.sin(la), Math.cos(la) * Math.cos(ln)];
};

/** Great-circle points between two lat/lng pairs, lifted into an arc. */
function arcPoints(f: [number, number, number, number], n = 48) {
  const a = toVec(f[0], f[1]);
  const b = toVec(f[2], f[3]);
  const dot = Math.min(1, Math.max(-1, a[0] * b[0] + a[1] * b[1] + a[2] * b[2]));
  const omega = Math.acos(dot);
  const alt = 0.04 + 0.22 * (omega / Math.PI);
  const pts: [number, number, number][] = [];
  for (let i = 0; i <= n; i++) {
    const t = i / n;
    const sa = Math.sin((1 - t) * omega) / Math.sin(omega);
    const sb = Math.sin(t * omega) / Math.sin(omega);
    const lift = 1 + alt * Math.sin(Math.PI * t);
    pts.push([(a[0] * sa + b[0] * sb) * lift, (a[1] * sa + b[1] * sb) * lift, (a[2] * sa + b[2] * sb) * lift]);
  }
  return pts;
}

export function Globe() {
  const canvasRef = useRef<HTMLCanvasElement>(null);

  useEffect(() => {
    const canvas = canvasRef.current;
    const ctx = canvas?.getContext("2d");
    if (!canvas || !ctx) return;
    let data: GlobeData | null = null;
    let arcs: [number, number, number][][] = [];
    let raf = 0;
    let visible = true;
    let rot = -START_LNG * RAD;
    let last = performance.now();
    const reduce = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    const labelFont = getComputedStyle(document.documentElement).getPropertyValue("--uc-font-mono").trim() || "monospace";

    fetch(`${A}/globe.json`)
      .then((r) => r.json())
      .then((d: GlobeData) => {
        data = d;
        arcs = d.flights.map((f) => arcPoints(f));
      })
      .catch(() => {});

    const resize = () => {
      const dpr = Math.min(window.devicePixelRatio || 1, 2);
      canvas.width = Math.round(canvas.clientWidth * dpr);
      canvas.height = Math.round(canvas.clientHeight * dpr);
    };
    resize();
    const ro = new ResizeObserver(resize);
    ro.observe(canvas);
    const io = new IntersectionObserver((e) => (visible = e[0].isIntersecting));
    io.observe(canvas);

    const frame = (now: number) => {
      raf = requestAnimationFrame(frame);
      const dt = Math.min(64, now - last);
      last = now;
      if (!visible || !data) return;
      if (!reduce) rot -= SPEED * (dt / 16.666);

      const w = canvas.width;
      const h = canvas.height;
      const r = w * 0.46;
      const cx = w / 2;
      const cy = h / 2;
      const cr = Math.cos(rot), sr = Math.sin(rot), ct = Math.cos(TILT), st = Math.sin(TILT);
      // rotate around Y by `rot`, then tilt around X; z > 0 faces the camera
      const project = (v: [number, number, number]) => {
        const x1 = v[0] * cr + v[2] * sr;
        const z1 = -v[0] * sr + v[2] * cr;
        const y2 = v[1] * ct - z1 * st;
        const z2 = v[1] * st + z1 * ct;
        return [cx + x1 * r, cy - y2 * r, z2] as const;
      };

      ctx.clearRect(0, 0, w, h);
      const s = w / 900; // dot size scales with the globe box
      ctx.fillStyle = "#fff";
      for (const [lat, lng] of data.dots) {
        const [x, y, z] = project(toVec(lat, lng));
        if (z <= 0) continue;
        // dimmer and smaller toward the limb, like the source's ndv falloff
        ctx.globalAlpha = 0.35 + 0.65 * Math.min(1, z / 0.35);
        const d = (0.9 + 0.7 * Math.min(1, z / 0.25)) * s;
        ctx.fillRect(x - d / 2, y - d / 2, d, d);
      }

      // flight arcs: faint full path + a travelling highlight
      ctx.lineCap = "round";
      arcs.forEach((pts, k) => {
        const head = ((now / 4200 + k * 0.137) % 1.4) * pts.length;
        for (let i = 1; i < pts.length; i++) {
          const [x0, y0, z0] = project(pts[i - 1]);
          const [x1, y1, z1] = project(pts[i]);
          const r0 = Math.hypot(x0 - cx, y0 - cy);
          if (z0 < 0 && z1 < 0 && r0 < r) continue; // hidden behind the globe
          const near = Math.max(0, 1 - Math.abs(i - head) / 14);
          ctx.globalAlpha = 0.25 + 0.75 * near;
          ctx.strokeStyle = ORANGE;
          ctx.lineWidth = (1 + near) * s;
          ctx.beginPath();
          ctx.moveTo(x0, y0);
          ctx.lineTo(x1, y1);
          ctx.stroke();
        }
      });

      // airport markers + labels
      ctx.font = `${10 * s}px ${labelFont}`;
      ctx.textBaseline = "middle";
      for (const a of data.airports) {
        const [x, y, z] = project(toVec(a.lat, a.lng));
        if (z <= 0.08) continue;
        ctx.globalAlpha = Math.min(1, z / 0.3);
        ctx.fillStyle = ORANGE;
        ctx.beginPath();
        ctx.arc(x, y, 4 * s, 0, Math.PI * 2);
        ctx.fill();
        const text = a.label.toUpperCase();
        const tw = ctx.measureText(text).width;
        const bx = x - tw / 2 - 5 * s;
        const by = y - 27 * s;
        ctx.fillStyle = "rgba(17,17,17,0.85)";
        ctx.fillRect(bx, by, tw + 10 * s, 18 * s);
        ctx.fillStyle = "#fff";
        ctx.fillText(text, bx + 5 * s, by + 9.5 * s);
      }
      ctx.globalAlpha = 1;
    };
    raf = requestAnimationFrame(frame);

    return () => {
      cancelAnimationFrame(raf);
      ro.disconnect();
      io.disconnect();
    };
  }, []);

  return <canvas ref={canvasRef} className="uc-globe-canvas" aria-hidden="true" />;
}
