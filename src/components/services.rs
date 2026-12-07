use leptos::{html, prelude::*};
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

use super::Img;
use crate::{
    content::{FEATURES, SERVICES, asset, src},
    motion::{
        FrameSequence, ease_in_out, frame_urls, on_scroll_progress, phone, seg, set_var, viewport_h, viewport_w, win,
    },
};

// Desktop crane = lift-up + rotate + put-container frames (source skips odd lift/put frames).
const CRANE_FRAMES: f64 = (80 + 97 + 49) as f64;
const LIFT_END: f64 = 80.0 / CRANE_FRAMES;
const ROTATE_END: f64 = 177.0 / CRANE_FRAMES;

/// Phones get every 2nd frame: half the download, still smooth at phone scroll speeds.
fn frame_step() -> usize {
    if phone() { 2 } else { 1 }
}

// each part halves in step, so LIFT_END/ROTATE_END stay within a frame of the full set
fn crane_urls() -> Vec<String> {
    let s = frame_step();
    [frame_urls("crane-lift", 80, s), frame_urls("crane-rotate", 97, s), frame_urls("crane-put", 49, s)].concat()
}

fn query(sel: &str) -> Option<HtmlElement> {
    win().document()?.query_selector(sel).ok()??.dyn_into().ok()
}

/// Screens scrolled into a pinned wrapper, and its total scroll range in screens.
fn screens_in(wrap: &HtmlElement, p: f64) -> (f64, f64) {
    let range = (wrap.offset_height() as f64 - viewport_h()) / viewport_h();
    (p * range, range)
}

/// Offset (px) and scale that move the loaded trailer onto the first truck frame of "Our services",
/// whose stick is pinned under this one when the scenes cross-fade.
fn truck_target(trailer: &HtmlElement) -> Option<(f64, f64, f64)> {
    let os = query(".qa-os-truck")?;
    let (w2, h2) = (os.offset_width() as f64, os.offset_height() as f64);
    // truck/000.avif is 2880x809, truck pixels span x 75..2829, bottom at 749 (contain-fitted)
    let k2 = (w2 / 2880.0).min(h2 / 809.0);
    let x = os.offset_left() as f64 + (w2 - 2880.0 * k2) / 2.0 + 75.0 * k2;
    let bottom = os.offset_top() as f64 + (h2 - 809.0 * k2) / 2.0 + 749.0 * k2;
    // both offsets are relative to their (pinned, top: 0) sticks, i.e. to the viewport during the fade
    let (w, h) = (trailer.offset_width() as f64, trailer.offset_height() as f64);
    // only-car.avif + only-container.avif (2664x614, left-bottom anchored) = the 2663px-wide truck
    let k1 = (w / 2664.0).min(h / 614.0);
    let left = trailer.offset_left() as f64;
    let bot = trailer.offset_top() as f64 + h;
    Some((x - left, bottom - bot, 2754.0 * k2 / (2663.0 * k1)))
}

#[component]
fn CraneScene() -> impl IntoView {
    let wrap = NodeRef::<html::Div>::new();
    let scene = NodeRef::<html::Div>::new();
    let trailer = NodeRef::<html::Div>::new();
    let canvas = NodeRef::<html::Canvas>::new();
    // canvas is the last ref in the tree, so the others are set by the time it loads
    canvas.on_load(move |canvas| {
        let (Some(wrap), Some(el), Some(trailer)) = (wrap.get_untracked(), scene.get_untracked(), trailer.get_untracked())
        else {
            return;
        };
        let wrap: HtmlElement = wrap.into();
        let trailer: HtmlElement = trailer.into();
        let seq = FrameSequence::new(canvas, crane_urls(), true);
        on_scroll_progress(wrap.clone(), move |p| {
            let (v, _) = screens_in(&wrap, p);
            let s = seg(v, 1.0, 4.5); // frames scrub from +100vh to +450vh, as the source
            set_var(&el, "--in", ease_in_out(seg(v, 0.0, 0.9)));
            set_var(&el, "--stack", 1.0 - seg(s, LIFT_END, LIFT_END + 0.05));
            // the source eases the crane right while it turns to face the camera
            set_var(&el, "--shift", ease_in_out(seg(s, LIFT_END, ROTATE_END)));
            set_var(&el, "--trailer", ease_in_out(seg(s, LIFT_END + 0.1, ROTATE_END)));
            // hand-off: the crane lets go (its container is swapped for the one on the trailer, same
            // pixels), the loaded truck settles where "Our services" draws it, then this scene fades out
            set_var(&el, "--crane-out", seg(v, 4.5, 4.8));
            let m = ease_in_out(seg(v, 4.8, 5.5));
            set_var(&el, "--move", m);
            if m > 0.0
                && let Some((dx, dy, k)) = truck_target(&trailer)
            {
                set_var(&el, "--mx", dx);
                set_var(&el, "--my", dy);
                set_var(&el, "--ms", k);
            }
            set_var(&el, "--out", seg(v, 5.5, 5.95));
            seq.show(s);
        });
    });

    view! {
        <div node_ref=wrap class="qa-crane-wrap">
            <div node_ref=scene class="qa-crane-stick">
                <div class="qa-scene">
                    <div class="qa-crane-stack">
                        <div class="qa-crane-cont"><Img src=asset("img/container-blue.avif")/></div>
                        <div class="qa-crane-cont"><Img src=asset("img/container-orange.avif")/></div>
                    </div>
                    <canvas node_ref=canvas class="qa-crane-canvas" aria-label="Reach stacker lifting a container" role="img"></canvas>
                </div>
                <div node_ref=trailer class="qa-crane-trailer">
                    <Img src=asset("img/only-car.avif")/>
                    <span class="qa-crane-load"><Img src=asset("img/only-container.avif")/></span>
                    // wheels ship as separate images; x = wheel centre as a fraction of the truck width
                    {[0.187, 0.262, 0.34, 0.675, 0.912]
                        .iter()
                        .enumerate()
                        .map(|(i, x)| {
                            let img = if i == 4 { "banh-truoc" } else { "banh-sau" };
                            view! {
                                <span class="qa-wheel" style=format!("--x:{x}")>
                                    <Img src=asset(&format!("img/{img}.avif"))/>
                                </span>
                            }
                        })
                        .collect_view()}
                </div>
                <div class="qa-land"></div>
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
        let seq = FrameSequence::new(canvas, frame_urls("truck", 45, frame_step()), false);
        let wrap: HtmlElement = wrap.into();
        on_scroll_progress(wrap.clone(), move |p| {
            // the first screen is spent under the crane scene as it fades out, the last one on top of
            // the pinned road scene (which starts on this scene's final frame) while this one fades
            let (v, range) = screens_in(&wrap, p);
            let p = seg(v, 1.0, range - 1.0);
            set_var(&el, "--out", seg(v, range - 1.0, range - 0.7));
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
        <div node_ref=wrap class="qa-os-wrap">
            <div node_ref=stick class="qa-os-stick" data-theme="light">
                <div class="qa-os-top">
                    <p class="qa-heading qa-os-label" aria-hidden="true">"Our services"</p>
                    <canvas node_ref=canvas class="qa-os-truck" aria-label="Container truck" role="img"></canvas>
                </div>
                <div class="qa-os-band" data-theme="dark">
                    <div class="qa-os-road qa-os-road-top"></div>
                    <div class="qa-os-road qa-os-road-bot"></div>
                    <div node_ref=track class="qa-os-track">
                        <div class="qa-os-intro">
                            <h2 class="qa-heading qa-h2">
                                "Everything your freight needs."
                                <br/>
                                <span class="qa-note">"Under one group."</span>
                            </h2>
                            <div class="qa-fs-18 qa-os-sub">
                                <p>"From air to sea, from customs clearance to final delivery, we bring decades of expertise across every freight discipline."</p>
                                <p>"Our integrated service network means one partner, one point of contact, and total visibility from origin to destination."</p>
                            </div>
                        </div>
                        <ul class="qa-os-list">
                            {SERVICES
                                .iter()
                                .map(|s| {
                                    view! {
                                        <li class="qa-os-item">
                                            <div class="qa-os-item-ic"><Img src=asset(&format!("img/{}", s.icon))/></div>
                                            <h3 class="qa-heading qa-h6">{s.title}</h3>
                                            <p class="qa-fs-16 qa-os-item-desc">{s.desc}</p>
                                        </li>
                                    }
                                })
                                .collect_view()}
                        </ul>
                    </div>
                    <a href=src("/services") class="qa-btn qa-btn-ghost qa-os-btn"><span class="qa-mono qa-fs-12">"Our services"</span></a>
                </div>
            </div>
        </div>
    }
}

/// Offset (px) and extra scale that put the turned truck's container on the white container of
/// the ship as "Why us" first shows it (pinned under the road while they cross-fade).
fn ship_target(truck: &HtmlElement) -> Option<(f64, f64, f64)> {
    let ship = query(".qa-why-ship")?;
    let sw = ship.offset_width() as f64;
    let left = (viewport_w() - sw) / 2.0; // left: 50% + translateX(-50%)
    let top = ship.offset_top() as f64;
    // home-ship.avif is 731px wide; the white container spans x 514..594, y 661..1034
    let (sx, sy, slot) = (left + 554.0 / 731.0 * sw, top + 847.5 / 731.0 * sw, 373.0 / 731.0 * sw);
    // container-top_view.avif (5760 wide, fills the truck box): container 4357px long, centred
    // 561.5px behind the truck centre; turned, the truck is drawn at 0.38
    let w = truck.offset_width() as f64 * 0.38;
    let k = slot / (4357.0 / 5760.0 * w);
    let behind = 561.5 / 5760.0 * w * k;
    Some((sx - viewport_w() / 2.0, sy + behind - viewport_h() / 2.0, k))
}

#[component]
fn Road() -> impl IntoView {
    let wrap = NodeRef::<html::Div>::new();
    let stick = NodeRef::<html::Div>::new();
    let truck = NodeRef::<html::Div>::new();
    stick.on_load(move |el| {
        let (Some(w), Some(truck)) = (wrap.get_untracked(), truck.get_untracked()) else { return };
        let h: HtmlElement = w.into();
        let truck: HtmlElement = truck.into();
        on_scroll_progress(h.clone(), move |p| {
            // the turn happens within the first ~2 screens of the run, regardless of the content height
            let (vh, screens) = screens_in(&h, p);
            // the first screen is spent under "Our services" as it fades out
            let (vh, screens) = ((vh - 1.0).max(0.0), screens - 1.0);
            set_var(&el, "--drive", seg(vh, 0.0, 0.8));
            set_var(&el, "--turn", ease_in_out(seg(vh, 0.8, 1.8)));
            set_var(&el, "--flow", vh);
            // hand-off: the truck parks its container on the white slot of the ship below, then fades
            let m = ease_in_out(seg(vh, screens - 1.8, screens - 1.0));
            set_var(&el, "--move", m);
            if m > 0.0
                && let Some((dx, dy, k)) = ship_target(&truck)
            {
                set_var(&el, "--mx", dx);
                set_var(&el, "--my", dy);
                set_var(&el, "--ms", k);
            }
            // road, page and copy fade first so the truck is seen sitting on the ship, then it goes
            set_var(&h, "--out", seg(vh, screens - 0.9, screens - 0.6));
            set_var(&h, "--truck-out", seg(vh, screens - 0.6, screens - 0.3));
        });
    });

    view! {
        <div node_ref=wrap class="qa-road-wrap">
            <div class="qa-road-pin">
                <div node_ref=stick class="qa-road-stick" data-theme="light">
                    <div class="qa-road-band">
                        <div class="qa-road-dash qa-road-dash-h"></div>
                        <div class="qa-road-dash qa-road-dash-v"></div>
                    </div>
                    <div node_ref=truck class="qa-road-truck">
                        <Img src=asset("img/truck-top_view.avif")/>
                        <Img src=asset("img/container-top_view.avif")/>
                    </div>
                </div>
            </div>
            <div class="qa-container qa-road-content">
                <div class="qa-road-title-wrap">
                    <div class="qa-road-title">
                        <h2 class="qa-heading qa-h2">
                            <span class="qa-note">"Reliability"</span>
                            <br/>
                            "at every milestone"
                        </h2>
                        <p class="qa-fs-18 qa-road-desc">
                            "With every service under one roof and one accountable team, your supply chain moves the way your business demands: predictably, transparently, and without excuses."
                        </p>
                    </div>
                </div>
                <ul class="qa-road-features">
                    {FEATURES
                        .iter()
                        .map(|f| {
                            view! {
                                <li>
                                    <div class="qa-road-feature-ic"><Img src=asset(&format!("img/{}", f.icon))/></div>
                                    <h3 class="qa-heading qa-h6">{f.title}</h3>
                                    <p class="qa-fs-16">{f.desc}</p>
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
    view! {
        <section class="qa-service" data-theme="light" id="services">
            <CraneScene/>
            <OurServices/>
            <Road/>
        </section>
    }
}
