use leptos::{html, prelude::*};

use super::Img;
use crate::content::{TESTIMONIALS, WHY, asset};
use crate::motion::{ease_in_out, observe_intersection, on_scroll_progress, seg, set_var};

#[component]
pub fn Why() -> impl IntoView {
    let wrap = NodeRef::<html::Section>::new();
    let stick = NodeRef::<html::Div>::new();
    let video = NodeRef::<html::Video>::new();

    wrap.on_load(move |wrap| {
        let Some(el) = stick.get_untracked() else { return };
        on_scroll_progress(wrap, move |p| {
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
        <section node_ref=wrap class="uc-why" data-theme="dark">
            <div class="uc-why-pin">
                <div node_ref=stick class="uc-why-stick">
                    <div class="uc-why-ocean">
                        <Img src=asset("img/ocean-1-.jpg") />
                        <video
                            node_ref=video
                            class="uc-why-waves"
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
                    <div class="uc-why-ship">
                        <Img src=asset("img/home-ship.avif") alt="Container ship seen from above" />
                    </div>
                    <div class="uc-why-decor uc-why-decor-1"><Img src=asset("img/cloud-left.avif") /></div>
                    <div class="uc-why-decor uc-why-decor-2"><Img src=asset("img/cloud-right.avif") /></div>
                    <div class="uc-why-clouds" aria-hidden="true">
                        <div class="uc-why-cloud uc-why-cloud-1"><Img src=asset("img/cloud-bottom.avif") /></div>
                        <div class="uc-why-cloud uc-why-cloud-2"><Img src=asset("img/cloud-template.avif") /></div>
                        <div class="uc-why-cloud uc-why-cloud-3"><Img src=asset("img/cloud-bottom.avif") /></div>
                        <div class="uc-why-cloud uc-why-cloud-4"><Img src=asset("img/cloud-template.avif") /></div>
                        <div class="uc-why-white"></div>
                    </div>
                </div>
            </div>
            <div class="uc-container uc-why-main">
                <div class="uc-why-head">
                    <p class="uc-mono uc-fs-12">"Why us"</p>
                    <h2 class="uc-heading uc-h2">"Logistics that works as hard as you do."</h2>
                </div>
                <ul class="uc-why-list">
                    {WHY
                        .iter()
                        .map(|w| {
                            view! {
                                <li class="uc-why-item">
                                    <div class="uc-why-item-ic"><Img src=asset(&format!("img/{}", w.icon)) /></div>
                                    <h3 class="uc-heading uc-h6">{w.title}</h3>
                                    <p class="uc-fs-16">{w.desc}</p>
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
        <section class="uc-testi" data-theme="light">
            <div node_ref=pin class="uc-testi-pin" aria-hidden="true">
                <div node_ref=plane class="uc-testi-plane">
                    <div class="uc-testi-plane-shadow"><Img src=asset("img/plain-blur.avif") /></div>
                    <div class="uc-testi-plane-img"><Img src=asset("img/plain.avif") /></div>
                </div>
            </div>
            <div class="uc-container uc-testi-grid">
                <h2 class="uc-heading uc-h2 uc-testi-title">
                    "Trusted by businesses" <br /> <span class="uc-note">"across APAC"</span>
                </h2>
                <p class="uc-fs-16 uc-testi-desc">
                    "From first-time importers to high-volume shippers, our customers keep coming back because we treat their freight like our own."
                </p>
                <ul class="uc-testi-list">
                    {TESTIMONIALS
                        .iter()
                        .map(|t| {
                            view! {
                                <li class="uc-testi-item">
                                    <div class="uc-testi-person">
                                        <div class="uc-testi-avatar"><Img src=asset(&format!("img/{}", t.img)) alt=t.name /></div>
                                        <p class="uc-heading uc-fs-16">{t.name}</p>
                                        <p class="uc-fs-14 uc-testi-role">{t.role} <br /> "at " {t.company}</p>
                                    </div>
                                    <blockquote class="uc-fs-28 uc-testi-quote">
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
