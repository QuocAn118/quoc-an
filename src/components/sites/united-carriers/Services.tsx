"use client";

import Image from "next/image";
import { useEffect, useRef } from "react";
import { A, features, services, src } from "./content";
import { easeInOut, frameUrls, seg, useFrameSequence, useScrollProgress } from "./scroll";

// Desktop crane = lift-up + rotate + put-container frames (source skips odd lift/put frames).
const CRANE = [...frameUrls("crane-lift", 80), ...frameUrls("crane-rotate", 97), ...frameUrls("crane-put", 49)];
const LIFT_END = 80 / CRANE.length;
const ROTATE_END = 177 / CRANE.length;
const TRUCK = frameUrls("truck", 45);

/** Scroll-speed readout ("00 km/h") pinned at the top-left of the services run. */
function Speed() {
  const ref = useRef<HTMLSpanElement>(null);
  useEffect(() => {
    let lastY = window.scrollY;
    let lastT = performance.now();
    let shown = 0;
    let raf = 0;
    const tick = (now: number) => {
      const v = Math.abs(window.scrollY - lastY) / Math.max(1, now - lastT); // px per ms
      lastY = window.scrollY;
      lastT = now;
      shown += (Math.min(99, v * 40) - shown) * 0.1;
      if (ref.current) ref.current.textContent = String(Math.round(shown)).padStart(2, "0");
      raf = requestAnimationFrame(tick);
    };
    raf = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(raf);
  }, []);
  return (
    <div className="uc-speed uc-mono uc-fs-12" aria-hidden="true">
      <span ref={ref}>00</span> km/h
    </div>
  );
}

function CraneScene() {
  const wrap = useRef<HTMLDivElement>(null);
  const scene = useRef<HTMLDivElement>(null);
  const canvas = useRef<HTMLCanvasElement>(null);
  const show = useFrameSequence(canvas, CRANE, "cover");

  useScrollProgress(wrap, (p) => {
    const el = scene.current;
    if (!el) return;
    const seq = seg(p, 0.222, 1); // frames scrub from +100vh to +450vh, as the source
    el.style.setProperty("--in", String(easeInOut(seg(p, 0, 0.2))));
    el.style.setProperty("--stack", String(1 - seg(seq, LIFT_END, LIFT_END + 0.05)));
    // the source eases the crane right while it turns to face the camera
    el.style.setProperty("--shift", String(easeInOut(seg(seq, LIFT_END, ROTATE_END))));
    el.style.setProperty("--trailer", String(easeInOut(seg(seq, LIFT_END + 0.1, ROTATE_END))));
    show(seq);
  });

  return (
    <div ref={wrap} className="uc-crane-wrap">
      <div ref={scene} className="uc-crane-stick">
        <div className="uc-scene">
          <div className="uc-crane-stack">
            <div className="uc-crane-cont"><Image src={`${A}/img/container-blue.avif`} alt="" fill unoptimized /></div>
            <div className="uc-crane-cont"><Image src={`${A}/img/container-orange.avif`} alt="" fill unoptimized /></div>
          </div>
          <canvas ref={canvas} className="uc-crane-canvas" aria-label="Reach stacker lifting a container" role="img" />
        </div>
        <div className="uc-crane-trailer">
          <Image src={`${A}/img/only-car.avif`} alt="" fill unoptimized />
          {/* wheels ship as separate images; x = wheel centre as a fraction of the truck width */}
          {[0.187, 0.262, 0.34, 0.675, 0.912].map((x, i) => (
            <span key={x} className="uc-wheel" style={{ "--x": x } as React.CSSProperties}>
              <Image src={`${A}/img/${i === 4 ? "banh-truoc" : "banh-sau"}.avif`} alt="" fill unoptimized />
            </span>
          ))}
        </div>
        <div className="uc-land" />
      </div>
    </div>
  );
}

function OurServices() {
  const wrap = useRef<HTMLDivElement>(null);
  const stick = useRef<HTMLDivElement>(null);
  const track = useRef<HTMLDivElement>(null);
  const canvas = useRef<HTMLCanvasElement>(null);
  const show = useFrameSequence(canvas, TRUCK, "contain");

  useScrollProgress(wrap, (p) => {
    const el = stick.current;
    const tr = track.current;
    if (!el || !tr) return;
    const slide = seg(p, 0.06, 0.7);
    const max = Math.max(0, tr.scrollWidth - window.innerWidth);
    tr.style.transform = `translate3d(${-slide * max}px,0,0)`;
    el.style.setProperty("--label", String(p));
    const turn = seg(p, 0.72, 0.97);
    el.style.setProperty("--turn", String(easeInOut(turn)));
    el.style.setProperty("--roll", String(slide));
    show(turn);
  });

  return (
    <div ref={wrap} className="uc-os-wrap">
      <div ref={stick} className="uc-os-stick" data-theme="light">
        <div className="uc-os-top">
          <p className="uc-heading uc-os-label" aria-hidden="true">Our services</p>
          <canvas ref={canvas} className="uc-os-truck" aria-label="Container truck" role="img" />
        </div>
        <div className="uc-os-band" data-theme="dark">
          <div className="uc-os-road uc-os-road-top" />
          <div className="uc-os-road uc-os-road-bot" />
          <div ref={track} className="uc-os-track">
            <div className="uc-os-intro">
              <h2 className="uc-heading uc-h2">
                Everything your freight needs.
                <br />
                <span className="uc-note">Under one group.</span>
              </h2>
              <div className="uc-fs-18 uc-os-sub">
                <p>From air to sea, from customs clearance to final delivery, we bring decades of expertise across every freight discipline.</p>
                <p>Our integrated service network means one partner, one point of contact, and total visibility from origin to destination.</p>
              </div>
            </div>
            <ul className="uc-os-list">
              {services.map((s) => (
                <li key={s.title} className="uc-os-item">
                  <div className="uc-os-item-ic"><Image src={`${A}/img/${s.icon}`} alt="" fill unoptimized /></div>
                  <h3 className="uc-heading uc-h6">{s.title}</h3>
                  <p className="uc-fs-16 uc-os-item-desc">{s.desc}</p>
                </li>
              ))}
            </ul>
          </div>
          <a href={src("/services")} className="uc-btn uc-btn-ghost uc-os-btn"><span className="uc-mono uc-fs-12">Our services</span></a>
        </div>
      </div>
    </div>
  );
}

function Road() {
  const wrap = useRef<HTMLDivElement>(null);
  const stick = useRef<HTMLDivElement>(null);

  useScrollProgress(wrap, (p) => {
    const el = stick.current;
    const w = wrap.current;
    if (!el || !w) return;
    // the turn happens within the first ~2 screens of the run, regardless of the content height
    const screens = (w.offsetHeight - window.innerHeight) / window.innerHeight;
    const vh = p * screens;
    el.style.setProperty("--drive", String(seg(vh, 0, 0.8)));
    el.style.setProperty("--turn", String(easeInOut(seg(vh, 0.8, 1.8))));
    el.style.setProperty("--flow", String(vh));
  });

  return (
    <div ref={wrap} className="uc-road-wrap">
      <div className="uc-road-pin">
        <div ref={stick} className="uc-road-stick" data-theme="light">
          <div className="uc-road-band">
            <div className="uc-road-dash uc-road-dash-h" />
            <div className="uc-road-dash uc-road-dash-v" />
          </div>
          <div className="uc-road-truck">
            <Image src={`${A}/img/truck-top_view.avif`} alt="" fill unoptimized />
            <Image src={`${A}/img/container-top_view.avif`} alt="" fill unoptimized />
          </div>
        </div>
      </div>
      <div className="uc-container uc-road-content">
        <div className="uc-road-title-wrap">
          <div className="uc-road-title">
            <h2 className="uc-heading uc-h2">
              <span className="uc-note">Reliability</span>
              <br />
              at every milestone
            </h2>
            <p className="uc-fs-18 uc-road-desc">
              With every service under one roof and one accountable team, your supply chain moves the way your business demands: predictably, transparently, and without excuses.
            </p>
          </div>
        </div>
        <ul className="uc-road-features">
          {features.map((f) => (
            <li key={f.title}>
              <div className="uc-road-feature-ic"><Image src={`${A}/img/${f.icon}`} alt="" fill unoptimized /></div>
              <h3 className="uc-heading uc-h6">{f.title}</h3>
              <p className="uc-fs-16">{f.desc}</p>
            </li>
          ))}
        </ul>
      </div>
    </div>
  );
}

export function Services() {
  return (
    <section className="uc-service" data-theme="light" id="services">
      <Speed />
      <CraneScene />
      <OurServices />
      <Road />
    </section>
  );
}
