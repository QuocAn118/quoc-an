use leptos::{html, prelude::*};

use super::Img;
use crate::content::{TESTIMONIALS, WHY, asset};
use crate::motion::{after_lead, ease_in_out, observe_intersection, on_scroll_progress, seg, set_var, viewport_h};

#[component]
pub fn Why() -> impl IntoView {
    let wrap = NodeRef::<html::Section>::new();
    let stick = NodeRef::<html::Div>::new();
    let video = NodeRef::<html::Video>::new();

    wrap.on_load(move |wrap| {
        let Some(el) = stick.get_untracked() else { return };
        let h = wrap.clone();
        on_scroll_progress(wrap, move |p| {
            // the first screen is spent under the road scene as it fades out
            let p = after_lead(p, (h.offset_height() as f64 - viewport_h()) / viewport_h());
            set_var(&el, "--zoom", ease_in_out(seg(p, 0.0, 0.42)));
            set_var(&el, "--sail", p);
            set_var(&el, "--cloud", ease_in_out(seg(p, 0.8, 0.98)));
        });
    });

    // The wave video only downloads/plays near the viewport (preload="none", no autoplay).
    video.on_load(move |v| {
        v.set_muted(true);
        let target = v.clone();
        observe_intersection(&target, Some("50% 0px"), None, move |hit, _| {
            if hit {
                let _ = v.play();
            } else {
                let _ = v.pause();
            }
        });
    });

    view! {
        <section node_ref=wrap class="qa-why" data-theme="dark">
            <div class="qa-why-pin">
                <div node_ref=stick class="qa-why-stick">
                    <div class="qa-why-ocean">
                        <Img src=asset("img/ocean-1-.jpg") />
                        <video
                            node_ref=video
                            class="qa-why-waves"
                            muted
                            loop
                            playsinline
                            preload="none"
                            poster=asset("img/sea-wave-2-1-_poster.0000000.jpg")
                        >
                            <source src=asset("video/sea-wave-2-1-_webm.webm") type="video/webm" />
                            <source src=asset("video/sea-wave-2-1-_mp4.mp4") type="video/mp4" />
                        </video>
                    </div>
                    <div class="qa-why-ship">
                        <Img src=asset("img/home-ship.avif") alt="Container ship seen from above" />
                    </div>
                    <div class="qa-why-decor qa-why-decor-1"><Img src=asset("img/cloud-left.avif") /></div>
                    <div class="qa-why-decor qa-why-decor-2"><Img src=asset("img/cloud-right.avif") /></div>
                    <div class="qa-why-clouds" aria-hidden="true">
                        <div class="qa-why-cloud qa-why-cloud-1"><Img src=asset("img/cloud-bottom.avif") /></div>
                        <div class="qa-why-cloud qa-why-cloud-2"><Img src=asset("img/cloud-template.avif") /></div>
                        <div class="qa-why-cloud qa-why-cloud-3"><Img src=asset("img/cloud-bottom.avif") /></div>
                        <div class="qa-why-cloud qa-why-cloud-4"><Img src=asset("img/cloud-template.avif") /></div>
                        <div class="qa-why-white"></div>
                    </div>
                </div>
            </div>
            <div class="qa-container qa-why-main">
                <div class="qa-why-head">
                    <p class="qa-mono qa-fs-12">"Why us"</p>
                    <h2 class="qa-heading qa-h2">"Logistics that works as hard as you do."</h2>
                </div>
                <ul class="qa-why-list">
                    {WHY
                        .iter()
                        .map(|w| {
                            view! {
                                <li class="qa-why-item">
                                    <div class="qa-why-item-ic"><Img src=asset(&format!("img/{}", w.icon)) /></div>
                                    <h3 class="qa-heading qa-h6">{w.title}</h3>
                                    <p class="qa-fs-16">{w.desc}</p>
                                </li>
                            }
                        })
                        .collect_view()}
                </ul>
            </div>
        </section>
    }
}

#[component]
pub fn Testimonials() -> impl IntoView {
    let pin = NodeRef::<html::Div>::new();
    let plane = NodeRef::<html::Div>::new();

    // the pin starts one screen early, so the plane crosses while the clouds clear (mid-screen ~0.6 screen into the section)
    pin.on_load(move |pin| {
        let Some(el) = plane.get_untracked() else { return };
        on_scroll_progress(pin.into(), move |p| set_var(&el, "--fly", seg(p, 0.45, 1.1)));
    });

    view! {
        <section class="qa-testi" data-theme="light">
            <div node_ref=pin class="qa-testi-pin" aria-hidden="true">
                <div node_ref=plane class="qa-testi-plane">
                    <div class="qa-testi-plane-shadow"><Img src=asset("img/plain-blur.avif") /></div>
                    <div class="qa-testi-plane-img"><Img src=asset("img/plain.avif") /></div>
                </div>
            </div>
            <div class="qa-container qa-testi-grid">
                <h2 class="qa-heading qa-h2 qa-testi-title">
                    "Trusted by businesses" <br /> <span class="qa-note">"across APAC"</span>
                </h2>
                <p class="qa-fs-16 qa-testi-desc">
                    "From first-time importers to high-volume shippers, our customers keep coming back because we treat their freight like our own."
                </p>
                <ul class="qa-testi-list">
                    {TESTIMONIALS
                        .iter()
                        .map(|t| {
                            view! {
                                <li class="qa-testi-item">
                                    <div class="qa-testi-person">
                                        <div class="qa-testi-avatar qa-heading" aria-hidden="true">{t.initials()}</div>
                                        <p class="qa-heading qa-fs-16">{t.name}</p>
                                        <p class="qa-fs-14 qa-testi-role">{t.role} <br /> "at " {t.company}</p>
                                    </div>
                                    <blockquote class="qa-fs-28 qa-testi-quote">
                                        {t.quote.iter().map(|line| view! { <p>{*line}</p> }).collect_view()}
                                    </blockquote>
                                </li>
                            }
                        })
                        .collect_view()}
                </ul>
            </div>
        </section>
    }
}
