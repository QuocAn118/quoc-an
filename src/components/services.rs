use std::{
    cell::Cell,
    rc::Rc,
};

use leptos::{ev, html, prelude::*};

use super::Img;
use crate::{
    content::{FEATURES, SERVICES, asset, src},
    motion::{
        FrameSequence, ease_in_out, frame_urls, observe_intersection, on_scroll_progress, raf_loop, scroll_y,
        seg, set_var, viewport_h, viewport_w,
    },
};

// Desktop crane = lift-up + rotate + put-container frames (source skips odd lift/put frames).
const CRANE_FRAMES: f64 = (80 + 97 + 49) as f64;
const LIFT_END: f64 = 80.0 / CRANE_FRAMES;
const ROTATE_END: f64 = 177.0 / CRANE_FRAMES;

fn crane_urls() -> Vec<String> {
    [frame_urls("crane-lift", 80), frame_urls("crane-rotate", 97), frame_urls("crane-put", 49)].concat()
}

/// Scroll-speed readout ("00 km/h") pinned at the top-left of the services run.
/// Unlike the source's endless rAF loop, it only runs while the section is near the viewport and
/// stops once the readout has settled at "00"; a scroll restarts it.
#[component]
fn Speed(section: NodeRef<html::Section>) -> impl IntoView {
    let num = NodeRef::<html::Span>::new();
    num.on_load(move |span| {
        let Some(section) = section.get_untracked() else { return };
        let visible = Rc::new(Cell::new(false));
        let last: Rc<Cell<Option<(f64, f64)>>> = Rc::new(Cell::new(None)); // (scrollY, time) of the previous frame
        let shown = Cell::new(0.0);
        let start = raf_loop({
            let visible = visible.clone();
            move |t| {
                let y = scroll_y();
                // first frame after a (re)start only sets the baseline, so it can't produce a spike
                let Some((ly, lt)) = last.replace(Some((y, t))) else { return true };
                let v = (y - ly).abs() / (t - lt).max(1.0); // px per ms
                let mut s = shown.get() + ((v * 40.0).min(99.0) - shown.get()) * 0.1;
                let idle = v == 0.0 && s < 0.5;
                if idle {
                    s = 0.0;
                }
                shown.set(s);
                span.set_text_content(Some(&format!("{:02}", s.round() as i64)));
                let keep = visible.get() && !idle;
                if !keep {
                    last.set(None);
                }
                keep
            }
        });
        let s = start.clone();
        let vis = visible.clone();
        window_event_listener(ev::scroll, move |_| {
            if vis.get() {
                s()
            }
        });
        // a screen of margin so the readout is already tracking when the section scrolls in
        observe_intersection(&section, Some("100% 0px"), None, move |hit, _| {
            visible.set(hit);
            if hit {
                start()
            }
        });
    });
    view! {
        <div class="uc-speed uc-mono uc-fs-12" aria-hidden="true">
            <span node_ref=num>"00"</span>" km/h"
        </div>
    }
}

#[component]
fn CraneScene() -> impl IntoView {
    let wrap = NodeRef::<html::Div>::new();
    let scene = NodeRef::<html::Div>::new();
    let canvas = NodeRef::<html::Canvas>::new();
    // canvas is the last ref in the tree, so wrap and scene are set by the time it loads
    canvas.on_load(move |canvas| {
        let (Some(wrap), Some(el)) = (wrap.get_untracked(), scene.get_untracked()) else { return };
        let seq = FrameSequence::new(canvas, crane_urls(), true);
        on_scroll_progress(wrap.into(), move |p| {
            let s = seg(p, 0.222, 1.0); // frames scrub from +100vh to +450vh, as the source
            set_var(&el, "--in", ease_in_out(seg(p, 0.0, 0.2)));
            set_var(&el, "--stack", 1.0 - seg(s, LIFT_END, LIFT_END + 0.05));
            // the source eases the crane right while it turns to face the camera
            set_var(&el, "--shift", ease_in_out(seg(s, LIFT_END, ROTATE_END)));
            set_var(&el, "--trailer", ease_in_out(seg(s, LIFT_END + 0.1, ROTATE_END)));
            seq.show(s);
        });
    });

    view! {
        <div node_ref=wrap class="uc-crane-wrap">
            <div node_ref=scene class="uc-crane-stick">
                <div class="uc-scene">
                    <div class="uc-crane-stack">
                        <div class="uc-crane-cont"><Img src=asset("img/container-blue.avif")/></div>
                        <div class="uc-crane-cont"><Img src=asset("img/container-orange.avif")/></div>
                    </div>
                    <canvas node_ref=canvas class="uc-crane-canvas" aria-label="Reach stacker lifting a container" role="img"></canvas>
                </div>
                <div class="uc-crane-trailer">
                    <Img src=asset("img/only-car.avif")/>
                    // wheels ship as separate images; x = wheel centre as a fraction of the truck width
                    {[0.187, 0.262, 0.34, 0.675, 0.912]
                        .iter()
                        .enumerate()
                        .map(|(i, x)| {
                            let img = if i == 4 { "banh-truoc" } else { "banh-sau" };
                            view! {
                                <span class="uc-wheel" style=format!("--x:{x}")>
                                    <Img src=asset(&format!("img/{img}.avif"))/>
                                </span>
                            }
                        })
                        .collect_view()}
                </div>
                <div class="uc-land"></div>
            </div>
        </div>
    }
}

#[component]
fn OurServices() -> impl IntoView {
    let wrap = NodeRef::<html::Div>::new();
    let stick = NodeRef::<html::Div>::new();
    let track = NodeRef::<html::Div>::new();
    let canvas = NodeRef::<html::Canvas>::new();
    // track is the last ref in the tree, so the others are set by the time it loads
    track.on_load(move |tr| {
        let (Some(wrap), Some(el), Some(canvas)) = (wrap.get_untracked(), stick.get_untracked(), canvas.get_untracked())
        else {
            return;
        };
        let seq = FrameSequence::new(canvas, frame_urls("truck", 45), false);
        on_scroll_progress(wrap.into(), move |p| {
            let slide = seg(p, 0.06, 0.7);
            let max = (tr.scroll_width() as f64 - viewport_w()).max(0.0);
            let x = -slide * max + 0.0; // + 0.0 turns -0 into 0, as JS prints it
            let _ = web_sys::HtmlElement::style(&tr).set_property("transform", &format!("translate3d({x}px,0,0)"));
            set_var(&el, "--label", p);
            let turn = seg(p, 0.72, 0.97);
            set_var(&el, "--turn", ease_in_out(turn));
            set_var(&el, "--roll", slide);
            seq.show(turn);
        });
    });

    view! {
        <div node_ref=wrap class="uc-os-wrap">
            <div node_ref=stick class="uc-os-stick" data-theme="light">
                <div class="uc-os-top">
                    <p class="uc-heading uc-os-label" aria-hidden="true">"Our services"</p>
                    <canvas node_ref=canvas class="uc-os-truck" aria-label="Container truck" role="img"></canvas>
                </div>
                <div class="uc-os-band" data-theme="dark">
                    <div class="uc-os-road uc-os-road-top"></div>
                    <div class="uc-os-road uc-os-road-bot"></div>
                    <div node_ref=track class="uc-os-track">
                        <div class="uc-os-intro">
                            <h2 class="uc-heading uc-h2">
                                "Everything your freight needs."
                                <br/>
                                <span class="uc-note">"Under one group."</span>
                            </h2>
                            <div class="uc-fs-18 uc-os-sub">
                                <p>"From air to sea, from customs clearance to final delivery, we bring decades of expertise across every freight discipline."</p>
                                <p>"Our integrated service network means one partner, one point of contact, and total visibility from origin to destination."</p>
                            </div>
                        </div>
                        <ul class="uc-os-list">
                            {SERVICES
                                .iter()
                                .map(|s| {
                                    view! {
                                        <li class="uc-os-item">
                                            <div class="uc-os-item-ic"><Img src=asset(&format!("img/{}", s.icon))/></div>
                                            <h3 class="uc-heading uc-h6">{s.title}</h3>
                                            <p class="uc-fs-16 uc-os-item-desc">{s.desc}</p>
                                        </li>
                                    }
                                })
                                .collect_view()}
                        </ul>
                    </div>
                    <a href=src("/services") class="uc-btn uc-btn-ghost uc-os-btn"><span class="uc-mono uc-fs-12">"Our services"</span></a>
                </div>
            </div>
        </div>
    }
}

#[component]
fn Road() -> impl IntoView {
    let wrap = NodeRef::<html::Div>::new();
    let stick = NodeRef::<html::Div>::new();
    stick.on_load(move |el| {
        let Some(w) = wrap.get_untracked() else { return };
        let h: web_sys::HtmlElement = w.into();
        on_scroll_progress(h.clone(), move |p| {
            // the turn happens within the first ~2 screens of the run, regardless of the content height
            let screens = (h.offset_height() as f64 - viewport_h()) / viewport_h();
            let vh = p * screens;
            set_var(&el, "--drive", seg(vh, 0.0, 0.8));
            set_var(&el, "--turn", ease_in_out(seg(vh, 0.8, 1.8)));
            set_var(&el, "--flow", vh);
        });
    });

    view! {
        <div node_ref=wrap class="uc-road-wrap">
            <div class="uc-road-pin">
                <div node_ref=stick class="uc-road-stick" data-theme="light">
                    <div class="uc-road-band">
                        <div class="uc-road-dash uc-road-dash-h"></div>
                        <div class="uc-road-dash uc-road-dash-v"></div>
                    </div>
                    <div class="uc-road-truck">
                        <Img src=asset("img/truck-top_view.avif")/>
                        <Img src=asset("img/container-top_view.avif")/>
                    </div>
                </div>
            </div>
            <div class="uc-container uc-road-content">
                <div class="uc-road-title-wrap">
                    <div class="uc-road-title">
                        <h2 class="uc-heading uc-h2">
                            <span class="uc-note">"Reliability"</span>
                            <br/>
                            "at every milestone"
                        </h2>
                        <p class="uc-fs-18 uc-road-desc">
                            "With every service under one roof and one accountable team, your supply chain moves the way your business demands: predictably, transparently, and without excuses."
                        </p>
                    </div>
                </div>
                <ul class="uc-road-features">
                    {FEATURES
                        .iter()
                        .map(|f| {
                            view! {
                                <li>
                                    <div class="uc-road-feature-ic"><Img src=asset(&format!("img/{}", f.icon))/></div>
                                    <h3 class="uc-heading uc-h6">{f.title}</h3>
                                    <p class="uc-fs-16">{f.desc}</p>
                                </li>
                            }
                        })
                        .collect_view()}
                </ul>
            </div>
        </div>
    }
}

#[component]
pub fn Services() -> impl IntoView {
    let section = NodeRef::<html::Section>::new();
    view! {
        <section node_ref=section class="uc-service" data-theme="light" id="services">
            <Speed section=section/>
            <CraneScene/>
            <OurServices/>
            <Road/>
        </section>
    }
}
