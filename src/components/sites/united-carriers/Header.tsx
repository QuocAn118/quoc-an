"use client";

import Image from "next/image";
import Link from "next/link";
import { useEffect, useState } from "react";
import { A, dropdownLinks, navLinks, news, src } from "./content";

export function Header() {
  const [scrolled, setScrolled] = useState(false);
  const [open, setOpen] = useState(false);
  const [dark, setDark] = useState(true);
  const [hidden, setHidden] = useState(false);
  const [newsIndex, setNewsIndex] = useState(0);

  useEffect(() => {
    let raf = 0;
    let lastY = window.scrollY;
    const update = () => {
      raf = 0;
      const y = window.scrollY;
      setScrolled(y > 40);
      // hides while scrolling down, returns on scroll up
      if (Math.abs(y - lastY) > 4) setHidden(y > lastY && y > 200);
      lastY = y;
      // header colours follow the section underneath it, like the source's data-section switch
      const probe = 40;
      const sections = document.querySelectorAll<HTMLElement>("[data-theme]");
      let theme = "dark";
      sections.forEach((s) => {
        const r = s.getBoundingClientRect();
        if (r.top <= probe && r.bottom > probe) theme = s.dataset.theme ?? theme;
      });
      setDark(theme === "dark");
    };
    const onScroll = () => {
      if (!raf) raf = requestAnimationFrame(update);
    };
    update();
    window.addEventListener("scroll", onScroll, { passive: true });
    const id = window.setInterval(() => setNewsIndex((i) => (i + 1) % news.length), 4000);
    return () => {
      cancelAnimationFrame(raf);
      window.removeEventListener("scroll", onScroll);
      window.clearInterval(id);
    };
  }, []);

  useEffect(() => {
    if (!open) return;
    const onKey = (e: KeyboardEvent) => e.key === "Escape" && setOpen(false);
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [open]);

  return (
    <header className="uc-header" data-scrolled={scrolled} data-dark={dark} data-open={open} data-hidden={hidden}>
      <div className="uc-news">
        <div className="uc-container uc-news-inner">
          <div className="uc-news-left">
            <span className="uc-mono uc-fs-10 uc-news-label">News:</span>
            <div className="uc-news-list">
              {news.map((n, i) => (
                <a key={n.href} href={src(n.href)} className="uc-mono uc-fs-10 uc-news-link" data-active={i === newsIndex} tabIndex={i === newsIndex ? 0 : -1}>
                  {n.title}
                </a>
              ))}
            </div>
          </div>
          <div className="uc-news-right uc-mono uc-fs-10">
            <a href="https://www.carboncare.org/en/co2-emissions-calculator" target="_blank" rel="noreferrer">Carbon Calculator</a>
            <span aria-hidden="true">|</span>
            <a href="http://u25prd.webtracker.wisegrid.net/Login/Login.aspx?ReturnUrl=%2fDefault.aspx" target="_blank" rel="noreferrer">Live Tracking Portal</a>
          </div>
        </div>
      </div>

      <div className="uc-container uc-header-inner">
        <Link href="/" className="uc-header-logo" aria-label="United Carriers home">
          <Image src={`${A}/img/logo.svg`} alt="" fill unoptimized priority />
        </Link>

        <nav className="uc-header-menu" aria-label="Main">
          <ul className="uc-header-list">
            {navLinks.map((l) => (
              <li key={l.href}>
                <a href={src(l.href)} className="uc-mono uc-fs-12 uc-header-link">
                  {l.label}
                </a>
              </li>
            ))}
          </ul>
          <button type="button" className="uc-header-toggle" aria-expanded={open} aria-controls="uc-dropdown" onClick={() => setOpen((o) => !o)}>
            <span className="uc-header-dots" aria-hidden="true">
              <i /><i /><i /><i />
            </span>
            <span className="uc-mono uc-fs-12">{open ? "Close" : "Menu"}</span>
          </button>
          <div id="uc-dropdown" className="uc-dropdown" hidden={!open}>
            <ul>
              {dropdownLinks.map((l) => (
                <li key={l.href}>
                  <a href={l.href === "/" ? "/" : src(l.href)} className="uc-dropdown-link" onClick={() => setOpen(false)}>
                    {l.label}
                  </a>
                </li>
              ))}
            </ul>
            <div className="uc-dropdown-bot">
              <span className="uc-mono uc-fs-10">Connect with us:</span>
              <a href="mailto:contact@unitedcarriers.com">contact@unitedcarriers.com</a>
            </div>
          </div>
        </nav>

        <a className="uc-header-linkedin" href="https://www.linkedin.com/company/united-carriers-apac/" aria-label="Follow us on LinkedIn">
          <span className="uc-marquee" aria-hidden="true">
            {Array.from({ length: 6 }, (_, i) => (
              <span key={i} className="uc-mono uc-fs-12">Follow us on linkedin <i /></span>
            ))}
          </span>
        </a>

        <a href={src("/contact")} className="uc-btn uc-btn-solid uc-header-btn">
          <span className="uc-mono uc-fs-12">Work with us</span>
        </a>
      </div>
    </header>
  );
}
