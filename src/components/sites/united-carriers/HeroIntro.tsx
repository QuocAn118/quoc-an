"use client";

import Image from "next/image";
import { useEffect, useRef } from "react";
import { Globe } from "./Globe";
import { A, src, stats } from "./content";
import { seg, useScrollProgress } from "./scroll";

export function Hero() {
  const ref = useRef<HTMLElement>(null);
  // the globe drifts up and fades as the intro's gradient slides over it
  useScrollProgress(ref, (p) => ref.current?.style.setProperty("--p", String(seg(p, 0, 1))));

  return (
    <section ref={ref} className="uc-hero" data-theme="dark">
      <div className="uc-hero-stick">
        <div className="uc-hero-star">
          <Image src={`${A}/img/star.avif`} alt="" fill unoptimized priority sizes="100vw" />
        </div>
        <div className="uc-hero-globe">
          <div className="uc-hero-globe-blur">
            <Image src={`${A}/img/start-blur.avif`} alt="" fill unoptimized priority />
          </div>
          <div className="uc-hero-glow uc-hero-glow-soft" />
          <div className="uc-hero-glow" />
          <div className="uc-hero-sphere" />
          <Globe />
        </div>
        <div className="uc-container uc-hero-grid">
          <div className="uc-hero-text">
            <p className="uc-heading uc-fs-20 uc-reveal" style={{ "--d": "0.2s" } as React.CSSProperties}>One operator</p>
            <h1 className="uc-heading uc-h1">
              <span className="uc-line"><span className="uc-reveal" style={{ "--d": "0.3s" } as React.CSSProperties}>Every</span></span>
              <span className="uc-line"><span className="uc-reveal" style={{ "--d": "0.38s" } as React.CSSProperties}>leg of the</span></span>
              <span className="uc-line"><span className="uc-reveal" style={{ "--d": "0.46s" } as React.CSSProperties}>journey</span></span>
            </h1>
            <p className="uc-fs-16 uc-hero-desc uc-reveal" style={{ "--d": "0.6s" } as React.CSSProperties}>
              Freight forwarding, land transport, and customs brokerage, unified across APAC under one accountable team.
            </p>
            <div className="uc-hero-links uc-reveal" style={{ "--d": "0.7s" } as React.CSSProperties}>
              <a href={src("/contact")} className="uc-btn uc-btn-light"><span className="uc-mono uc-fs-12">Talk with us</span></a>
              <a href={src("/services")} className="uc-btn uc-btn-ghost"><span className="uc-mono uc-fs-12">Our services</span></a>
            </div>
          </div>
        </div>
      </div>
    </section>
  );
}

function Stat({ value, decimals, thousands, suffix, label }: (typeof stats)[number]) {
  const num = useRef<HTMLSpanElement>(null);
  const fmt = (v: number) => {
    const s = v.toFixed(decimals);
    return thousands ? s.replace(/\B(?=(\d{3})+(?!\d))/g, ".") : s; // source uses "." as thousands separator
  };

  useEffect(() => {
    const el = num.current;
    if (!el) return;
    let raf = 0;
    const io = new IntersectionObserver(
      ([e]) => {
        if (!e.isIntersecting) return;
        io.disconnect();
        const start = performance.now();
        const tick = (now: number) => {
          const t = Math.min(1, (now - start) / 1600);
          el.textContent = fmt(value * (1 - Math.pow(1 - t, 4)));
          if (t < 1) raf = requestAnimationFrame(tick);
        };
        raf = requestAnimationFrame(tick);
      },
      { threshold: 0.6 },
    );
    el.textContent = fmt(0);
    io.observe(el);
    return () => {
      io.disconnect();
      cancelAnimationFrame(raf);
    };
    // fmt only depends on these props
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [value, decimals, thousands]);

  return (
    <div className="uc-stat">
      <p className="uc-heading uc-h0">
        <span ref={num}>{fmt(value)}</span>
        {suffix}
      </p>
      <p className="uc-fs-24 uc-soft">{label}</p>
    </div>
  );
}

export function Intro() {
  return (
    <section className="uc-intro" data-theme="light">
      <div className="uc-intro-overlap" aria-hidden="true">
        <Image src={`${A}/img/hero-blur.png`} alt="" fill unoptimized sizes="100vw" />
      </div>
      <div className="uc-container uc-intro-grid">
        <div className="uc-intro-stick-wrap">
          <div className="uc-intro-stick">
            <div className="uc-intro-thumb">
              <Image src={`${A}/img/intro-thumb.jpg`} alt="" fill unoptimized sizes="30vw" />
            </div>
            <h2 className="uc-heading uc-h2">
              <span className="uc-note">We move<br />freight.</span>
              <br />
              We own<br />the outcome.
            </h2>
          </div>
        </div>
        <div className="uc-intro-text">
          <div className="uc-fs-28 uc-intro-desc">
            <p>With every service under one roof and one accountable team, your supply chain moves the way your business demands: predictably, transparently, and without excuses.</p>
            <p>That means no finger-pointing between vendors. No delays lost in handoffs. Just one team, accountable from origin to destination.</p>
          </div>
          <a href={src("/about")} className="uc-btn uc-btn-outline"><span className="uc-mono uc-fs-12">Learn more about us</span></a>
          <p className="uc-fs-16 uc-intro-label">From countless journeys, clarity emerges</p>
          <div className="uc-intro-stats">
            {stats.map((s) => (
              <Stat key={s.label} {...s} />
            ))}
          </div>
        </div>
      </div>
    </section>
  );
}
