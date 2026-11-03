"use client";

import Image from "next/image";
import { useState } from "react";
import { A, faqs, footerCompany, footerIndustries, footerServices, insights, legal, offices, partnerGroups, payments, socials, src } from "./content";

const COLS = 5;
const logoFile = (def: string) => (def.endsWith(".png") ? def : `state-default-logo-${def}.png`);

export function Partners() {
  return (
    <section className="uc-partners" data-theme="light">
      <div className="uc-container">
        {partnerGroups.map((g) => {
          const empty = (COLS - (g.logos.length % COLS)) % COLS;
          return (
            <div key={g.label} className="uc-partners-group">
              <div className="uc-partners-label">
                <p className="uc-fs-16 uc-medium">Our partners</p>
                <p className="uc-heading uc-fs-16">{g.label}</p>
              </div>
              <ul className="uc-partners-grid">
                {g.logos.map(([alt, def, hover]) => (
                  <li key={alt} className="uc-partners-item">
                    <i className="uc-dot tl" /><i className="uc-dot tr" /><i className="uc-dot bl" /><i className="uc-dot br" />
                    <div className="uc-partners-logo">
                      <Image src={`${A}/img/${logoFile(def)}`} alt={alt} fill unoptimized sizes="20vw" />
                    </div>
                    <div className="uc-partners-logo uc-partners-logo-hover" aria-hidden="true">
                      <Image src={`${A}/img/${hover}`} alt="" fill unoptimized sizes="20vw" />
                    </div>
                  </li>
                ))}
                {Array.from({ length: empty }, (_, i) => (
                  <li key={`e${i}`} className="uc-partners-item is-empty" aria-hidden="true">
                    <i className="uc-dot tl" /><i className="uc-dot tr" /><i className="uc-dot bl" /><i className="uc-dot br" />
                  </li>
                ))}
              </ul>
            </div>
          );
        })}
      </div>
      <div className="uc-partners-bg" aria-hidden="true">
        <Image src={`${A}/img/partners-bg-1-.avif`} alt="" fill unoptimized sizes="100vw" />
      </div>
    </section>
  );
}

export function Insights() {
  const [active, setActive] = useState(0);
  return (
    <section className="uc-ins" data-theme="dark">
      <div className="uc-container uc-ins-grid">
        <h2 className="uc-heading uc-h2 uc-ins-title">
          <span className="uc-note">What&apos;s moving</span>
          <br />
          in your industry
        </h2>
        <div className="uc-ins-side">
          <p className="uc-fs-16">Stay ahead of the shifts shaping trade across APAC — from regulatory changes to new shipping routes and supply chain trends.</p>
          <a href={src("/insights")} className="uc-btn uc-btn-ghost"><span className="uc-mono uc-fs-12">View all</span></a>
        </div>
        <ul className="uc-ins-list">
          {insights.map((n, i) => (
            <li key={n.href}>
              <a href={src(n.href)} className="uc-ins-row" data-active={i === active} onPointerEnter={() => setActive(i)} onFocus={() => setActive(i)}>
                <span className="uc-mono uc-fs-10 uc-ins-date">{n.date}</span>
                <span className="uc-fs-16 uc-medium uc-ins-name">{n.title}</span>
                <span className="uc-mono uc-fs-10 uc-ins-region">{n.region}</span>
              </a>
            </li>
          ))}
        </ul>
        <div className="uc-ins-thumbs" aria-hidden="true">
          {insights.map((n, i) => (
            <div key={n.href} className="uc-ins-thumb" data-active={i === active}>
              <Image src={`${A}/img/${n.img}`} alt="" fill unoptimized sizes="20vw" />
            </div>
          ))}
        </div>
      </div>
    </section>
  );
}

export function Faq() {
  const [open, setOpen] = useState<number | null>(null);
  return (
    <section className="uc-faq" data-theme="light">
      <div className="uc-container uc-faq-grid">
        <div className="uc-faq-head">
          <h2 className="uc-heading uc-h2">F.A.Q</h2>
          <p className="uc-fs-16 uc-soft">Straightforward answers, so you can move forward with confidence.</p>
        </div>
        <ul className="uc-faq-list">
          {faqs.map(([q, a], i) => (
            <li key={q} className="uc-faq-item" data-open={open === i}>
              <button type="button" className="uc-faq-q" aria-expanded={open === i} aria-controls={`uc-faq-${i}`} onClick={() => setOpen(open === i ? null : i)}>
                <span className="uc-mono uc-fs-10">{String(i + 1).padStart(2, "0")}</span>
                <span className="uc-fs-16 uc-medium">{q}</span>
                <i className="uc-faq-dot" />
              </button>
              <div id={`uc-faq-${i}`} className="uc-faq-a" role="region">
                <div>
                  <p className="uc-fs-16 uc-soft">{a}</p>
                </div>
              </div>
            </li>
          ))}
        </ul>
        <div className="uc-faq-sub">
          <p className="uc-fs-16">Still have questions? Our team is here to help.</p>
          <a href="mailto:contact@unitedcarriers.com" className="uc-mono uc-fs-12 uc-hover-line">Email us</a>
        </div>
      </div>
    </section>
  );
}

export function Cta() {
  return (
    <a href={src("/contact")} className="uc-cta" data-theme="dark">
      <span className="uc-cta-rings" aria-hidden="true">
        {Array.from({ length: 9 }, (_, i) => (
          <i key={i} style={{ "--i": i } as React.CSSProperties} />
        ))}
      </span>
      <span className="uc-cta-inner">
        <span className="uc-heading uc-h2">Ready to move smarter?</span>
        <span className="uc-fs-16 uc-cta-desc">We are here to help you grow without hassle. No call centres. No runaround. Just experienced people ready to help.</span>
      </span>
    </a>
  );
}

export function Footer() {
  const [tab, setTab] = useState<"industries" | "services">("industries");
  const items = tab === "industries" ? footerIndustries : footerServices;
  const href = tab === "industries" ? "/industries" : "/services";

  return (
    <footer className="uc-footer" data-theme="light">
      <div className="uc-container uc-footer-grid">
        <p className="uc-fs-14 uc-medium uc-soft uc-footer-tagline">One operator.<br />Every leg of the journey.</p>
        <i className="uc-footer-line uc-footer-line-a" />
        <i className="uc-footer-line uc-footer-line-b" />

        <div className="uc-footer-socials">
          <p className="uc-mono uc-fs-10 uc-footer-label">Socials</p>
          <div className="uc-footer-social-list">
            {socials.map((s) => (
              <a key={s.label} href={s.href} target="_blank" rel="noreferrer" aria-label={s.label} className="uc-footer-social">
                <Image src={`${A}/icons/${s.icon}`} alt="" width={16} height={16} unoptimized />
              </a>
            ))}
          </div>
        </div>

        <div className="uc-footer-company">
          <p className="uc-mono uc-fs-10 uc-footer-label">Company</p>
          <ul>
            {footerCompany.map((l) => (
              <li key={l.label}>
                <a href={l.href === "/" ? "/" : src(l.href)} className="uc-fs-16 uc-medium" aria-current={l.href === "/" ? "page" : undefined}>{l.label}</a>
              </li>
            ))}
          </ul>
        </div>

        <div className="uc-footer-pay">
          <p className="uc-mono uc-fs-10 uc-footer-label">Secure Payments</p>
          <p className="uc-fs-14 uc-medium uc-soft">Payments secured via PCI-DSS compliant gateway.<br />Card details are not stored.</p>
          <div className="uc-footer-pay-list">
            {payments.map((p) => (
              <Image key={p} src={`${A}/icons/pay-${p}.svg`} alt={p} width={34} height={24} unoptimized />
            ))}
          </div>
        </div>

        <div className="uc-footer-info">
          <div className="uc-footer-switch" role="tablist" aria-label="Footer lists">
            {(["industries", "services"] as const).map((t) => (
              <button key={t} type="button" role="tab" aria-selected={tab === t} className="uc-mono uc-fs-10" onClick={() => setTab(t)}>
                {t}
              </button>
            ))}
          </div>
          <div className="uc-footer-marquee">
            <div className="uc-marquee" key={tab}>
              {[0, 1].map((copy) => (
                <span key={copy} aria-hidden={copy === 1}>
                  {items.map((it) => (
                    <a key={it} href={src(href)} className="uc-fs-32 uc-medium" tabIndex={copy === 1 ? -1 : 0}>
                      {it}
                      <i aria-hidden="true">·</i>
                    </a>
                  ))}
                </span>
              ))}
            </div>
          </div>
        </div>

        <div className="uc-footer-thumb"><Image src={`${A}/img/footer-thumb.jpg`} alt="" fill unoptimized sizes="20vw" /></div>

        <div className="uc-footer-address">
          <p className="uc-mono uc-fs-10 uc-footer-label">Head Offfice</p>
          <p className="uc-fs-16 uc-medium">2A International Square,<br />Tullamarine VIC 3043, Australia.</p>
          <a href={offices[0].href} target="_blank" rel="noreferrer" className="uc-fs-14 uc-medium uc-footer-direction">↪ <u>Direction on Google</u></a>
          <p className="uc-mono uc-fs-10 uc-footer-label">Operating across</p>
          <p className="uc-fs-16 uc-medium uc-footer-offices">
            {offices.map((o, i) => (
              <span key={o.label}>
                {i > 0 && <span className="uc-footer-slash"> / </span>}
                <a href={o.href} target="_blank" rel="noreferrer">{o.label}</a>
              </span>
            ))}
          </p>
        </div>

        <div className="uc-footer-contact">
          <p className="uc-mono uc-fs-10 uc-footer-label">Email</p>
          <a href="mailto:contact@unitedcarriers.com" className="uc-fs-16 uc-medium">contact@unitedcarriers.com</a>
          <p className="uc-mono uc-fs-10 uc-footer-label">Hotline</p>
          <a href="tel:1300000082" className="uc-fs-16 uc-medium">1300 000 082</a>
          <p className="uc-mono uc-fs-10 uc-footer-label">Office Hours</p>
          <p className="uc-fs-16 uc-medium">Monday - Friday / 8:30AM - 5PM</p>
        </div>

        <div className="uc-footer-map"><Image src={`${A}/img/map.png`} alt="Map of offices across Australia, New Zealand, Hong Kong and China" fill unoptimized sizes="25vw" /></div>

        <div className="uc-footer-bot">
          <p className="uc-mono uc-fs-9">
            © 2026 United Carriers APAC Pty Ltd. Crafted by{" "}
            <a href="https://www.bear.plus/" target="_blank" rel="noreferrer" className="uc-hover-line">Bearplus</a>
          </p>
          <ul className="uc-footer-legal">
            {legal.map((l) => (
              <li key={l.href}><a href={src(l.href)} className="uc-mono uc-fs-9">{l.label}</a></li>
            ))}
            <li><span className="uc-mono uc-fs-9">Cookie Settings</span></li>
          </ul>
          <p className="uc-mono uc-fs-9">All prices in AUD, inclusive of GST. Powered by Stripe.</p>
        </div>

        <div className="uc-footer-logo"><Image src={`${A}/img/logo-dot.png`} alt="United Carriers" fill unoptimized sizes="100vw" /></div>
      </div>
    </footer>
  );
}
