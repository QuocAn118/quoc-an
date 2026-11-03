"use client";

import Image from "next/image";
import { useRef } from "react";
import { A, testimonials, whyItems } from "./content";
import { easeInOut, seg, useScrollProgress } from "./scroll";

export function Why() {
  const wrap = useRef<HTMLElement>(null);
  const stick = useRef<HTMLDivElement>(null);

  useScrollProgress(wrap, (p) => {
    const el = stick.current;
    if (!el) return;
    el.style.setProperty("--zoom", String(easeInOut(seg(p, 0, 0.42))));
    el.style.setProperty("--sail", String(p));
    el.style.setProperty("--cloud", String(easeInOut(seg(p, 0.8, 0.98))));
  });

  return (
    <section ref={wrap} className="uc-why" data-theme="dark">
      <div className="uc-why-pin">
        <div ref={stick} className="uc-why-stick">
          <div className="uc-why-ocean">
            <Image src={`${A}/img/ocean-1-.jpg`} alt="" fill unoptimized sizes="100vw" />
            <video className="uc-why-waves" autoPlay muted loop playsInline poster={`${A}/img/sea-wave-2-1-_poster.0000000.jpg`}>
              <source src={`${A}/video/sea-wave-2-1-_webm.webm`} type="video/webm" />
              <source src={`${A}/video/sea-wave-2-1-_mp4.mp4`} type="video/mp4" />
            </video>
          </div>
          <div className="uc-why-ship">
            <Image src={`${A}/img/home-ship.avif`} alt="Container ship seen from above" fill unoptimized sizes="40vw" />
          </div>
          <div className="uc-why-decor uc-why-decor-1"><Image src={`${A}/img/cloud-left.avif`} alt="" fill unoptimized /></div>
          <div className="uc-why-decor uc-why-decor-2"><Image src={`${A}/img/cloud-right.avif`} alt="" fill unoptimized /></div>
          <div className="uc-why-clouds" aria-hidden="true">
            <div className="uc-why-cloud uc-why-cloud-1"><Image src={`${A}/img/cloud-bottom.avif`} alt="" fill unoptimized /></div>
            <div className="uc-why-cloud uc-why-cloud-2"><Image src={`${A}/img/cloud-template.avif`} alt="" fill unoptimized /></div>
            <div className="uc-why-cloud uc-why-cloud-3"><Image src={`${A}/img/cloud-bottom.avif`} alt="" fill unoptimized /></div>
            <div className="uc-why-cloud uc-why-cloud-4"><Image src={`${A}/img/cloud-template.avif`} alt="" fill unoptimized /></div>
            <div className="uc-why-white" />
          </div>
        </div>
      </div>
      <div className="uc-container uc-why-main">
        <div className="uc-why-head">
          <p className="uc-mono uc-fs-12">Why us</p>
          <h2 className="uc-heading uc-h2">Logistics that works as hard as you do.</h2>
        </div>
        <ul className="uc-why-list">
          {whyItems.map((w) => (
            <li key={w.title} className="uc-why-item">
              <div className="uc-why-item-ic"><Image src={`${A}/img/${w.icon}`} alt="" fill unoptimized /></div>
              <h3 className="uc-heading uc-h6">{w.title}</h3>
              <p className="uc-fs-16">{w.desc}</p>
            </li>
          ))}
        </ul>
      </div>
    </section>
  );
}

export function Testimonials() {
  const pin = useRef<HTMLDivElement>(null);
  const plane = useRef<HTMLDivElement>(null);

  // the pin starts one screen early, so the plane crosses while the clouds clear (mid-screen ~0.6 screen into the section)
  useScrollProgress(pin, (p) => plane.current?.style.setProperty("--fly", String(seg(p, 0.45, 1.1))));

  return (
    <section className="uc-testi" data-theme="light">
      <div ref={pin} className="uc-testi-pin" aria-hidden="true">
        <div ref={plane} className="uc-testi-plane">
          <div className="uc-testi-plane-shadow"><Image src={`${A}/img/plain-blur.avif`} alt="" fill unoptimized /></div>
          <div className="uc-testi-plane-img"><Image src={`${A}/img/plain.avif`} alt="" fill unoptimized sizes="130vw" /></div>
        </div>
      </div>
      <div className="uc-container uc-testi-grid">
        <h2 className="uc-heading uc-h2 uc-testi-title">
          Trusted by businesses
          <br />
          <span className="uc-note">across APAC</span>
        </h2>
        <p className="uc-fs-16 uc-testi-desc">
          From first-time importers to high-volume shippers, our customers keep coming back because we treat their freight like our own.
        </p>
        <ul className="uc-testi-list">
          {testimonials.map((t) => (
            <li key={t.name} className="uc-testi-item">
              <div className="uc-testi-person">
                <div className="uc-testi-avatar"><Image src={`${A}/img/${t.img}`} alt={t.name} fill unoptimized sizes="20vw" /></div>
                <p className="uc-heading uc-fs-16">{t.name}</p>
                <p className="uc-fs-14 uc-testi-role">
                  {t.role}
                  <br />
                  at {t.company}
                </p>
              </div>
              <blockquote className="uc-fs-28 uc-testi-quote">
                {t.quote.split("\n").map((line) => (
                  <p key={line}>{line}</p>
                ))}
              </blockquote>
            </li>
          ))}
        </ul>
      </div>
    </section>
  );
}
