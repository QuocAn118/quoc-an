use std::cell::Cell;

use leptos::prelude::*;

use crate::components::{Img, globe::Globe};
use crate::content::{STATS, asset, src};
use crate::motion::{now, observe_intersection, on_scroll_progress, raf_loop, seg, set_var};

#[component]
pub fn Hero() -> impl IntoView {
    let r = NodeRef::<leptos::html::Section>::new();
    // the globe drifts up and fades as the intro's gradient slides over it
    r.on_load(|el| on_scroll_progress(el.clone(), move |p| set_var(&el, "--p", seg(p, 0.0, 1.0))));

    view! {
        <section class="qa-hero" data-theme="dark" node_ref=r>
            <div class="qa-hero-stick">
                <div class="qa-hero-star">
                    <Img src=asset("img/star.avif") alt="" priority=true/>
                </div>
                <div class="qa-hero-globe">
                    <div class="qa-hero-globe-blur">
                        <Img src=asset("img/start-blur.avif") alt="" priority=true/>
                    </div>
                    <div class="qa-hero-glow qa-hero-glow-soft"></div>
                    <div class="qa-hero-glow"></div>
                    <div class="qa-hero-sphere"></div>
                    <Globe/>
                </div>
                <div class="qa-container qa-hero-grid">
                    <div class="qa-hero-text">
                        <p class="qa-heading qa-fs-20 qa-reveal" style="--d:0.2s">"One operator"</p>
                        <h1 class="qa-heading qa-h1">
                            <span class="qa-line"><span class="qa-reveal" style="--d:0.3s">"Every"</span></span>
                            <span class="qa-line"><span class="qa-reveal" style="--d:0.38s">"leg of the"</span></span>
                            <span class="qa-line"><span class="qa-reveal" style="--d:0.46s">"journey"</span></span>
                        </h1>
                        <p class="qa-fs-16 qa-hero-desc qa-reveal" style="--d:0.6s">
                            "Freight forwarding, land transport, and customs brokerage, unified across Vietnam and APAC under one accountable team."
                        </p>
                        <div class="qa-hero-links qa-reveal" style="--d:0.7s">
                            <a href=src("/contact") class="qa-btn qa-btn-light"><span class="qa-mono qa-fs-12">"Talk with us"</span></a>
                            <a href=src("/services") class="qa-btn qa-btn-ghost"><span class="qa-mono qa-fs-12">"Our services"</span></a>
                        </div>
                    </div>
                </div>
            </div>
        </section>
    }
}

/// `v.toFixed(decimals)`, with "." inserted every 3 digits of each digit run when `thousands`
/// (same as the source's `/\B(?=(\d{3})+(?!\d))/g` replace).
fn fmt_stat(v: f64, decimals: usize, thousands: bool) -> String {
    let s = format!("{v:.decimals$}");
    if !thousands {
        return s;
    }
    let mut out = String::with_capacity(s.len() + 4);
    let chars: Vec<char> = s.chars().collect();
    for (i, &c) in chars.iter().enumerate() {
        let run_left = chars[i..].iter().take_while(|c| c.is_ascii_digit()).count();
        let inside_run = i > 0 && chars[i - 1].is_ascii_digit();
        if c.is_ascii_digit() && inside_run && run_left % 3 == 0 {
            out.push('.');
        }
        out.push(c);
    }
    out
}

#[component]
fn Stat(value: f64, decimals: usize, thousands: bool, suffix: &'static str, label: &'static str) -> impl IntoView {
    let num = NodeRef::<leptos::html::Span>::new();
    num.on_load(move |el| {
        let fmt = move |v: f64| fmt_stat(v, decimals, thousands);
        el.set_text_content(Some(&fmt(0.0)));
        let start = std::rc::Rc::new(Cell::new(0.0));
        let run = raf_loop({
            let (el, start) = (el.clone(), start.clone());
            move |ts| {
                let t = ((ts - start.get()) / 1600.0).min(1.0);
                el.set_text_content(Some(&fmt(value * (1.0 - (1.0 - t).powi(4)))));
                t < 1.0
            }
        });
        observe_intersection(&el, None, Some(0.6), move |hit, io| {
            if hit {
                io.disconnect();
                start.set(now());
                run();
            }
        });
    });

    view! {
        <div class="qa-stat">
            <p class="qa-heading qa-h0">
                <span node_ref=num>{fmt_stat(value, decimals, thousands)}</span>
                {suffix}
            </p>
            <p class="qa-fs-24 qa-soft">{label}</p>
        </div>
    }
}

#[component]
pub fn Intro() -> impl IntoView {
    view! {
        <section class="qa-intro" data-theme="light">
            <div class="qa-intro-overlap" aria-hidden="true">
                <Img src=asset("img/hero-blur.png") alt=""/>
            </div>
            <div class="qa-container qa-intro-grid">
                <div class="qa-intro-stick-wrap">
                    <div class="qa-intro-stick">
                        <div class="qa-intro-thumb">
                            <Img src=asset("img/intro-thumb.jpg") alt=""/>
                        </div>
                        <h2 class="qa-heading qa-h2">
                            <span class="qa-note">"We move"<br/>"freight."</span>
                            <br/>
                            "We own"<br/>"the outcome."
                        </h2>
                    </div>
                </div>
                <div class="qa-intro-text">
                    <div class="qa-fs-28 qa-intro-desc">
                        <p>"With every service under one roof and one accountable team, your supply chain moves the way your business demands: predictably, transparently, and without excuses."</p>
                        <p>"That means no finger-pointing between vendors. No delays lost in handoffs. Just one team, accountable from origin to destination."</p>
                    </div>
                    <a href=src("/about") class="qa-btn qa-btn-outline"><span class="qa-mono qa-fs-12">"Learn more about us"</span></a>
                    <p class="qa-fs-16 qa-intro-label">"From countless journeys, clarity emerges"</p>
                    <div class="qa-intro-stats">
                        {STATS
                            .iter()
                            .map(|s| view! {
                                <Stat value=s.value decimals=s.decimals thousands=s.thousands suffix=s.suffix label=s.label/>
                            })
                            .collect_view()}
                    </div>
                </div>
            </div>
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::fmt_stat;

    #[test]
    fn stat_format() {
        assert_eq!(fmt_stat(2500.0, 0, true), "2.500");
        assert_eq!(fmt_stat(98.2, 1, false), "98.2");
        assert_eq!(fmt_stat(1234567.0, 0, true), "1.234.567");
        assert_eq!(fmt_stat(0.0, 0, true), "0");
        assert_eq!(fmt_stat(999.0, 0, true), "999");
        assert_eq!(fmt_stat(1234.5, 1, true), "1.234.5");
    }
}
