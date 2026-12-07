use leptos::prelude::*;

use super::Img;
use crate::motion::observe_intersection;
use crate::content::{
    EMAIL, FOOTER_COMPANY, FOOTER_INDUSTRIES, FOOTER_SERVICES, HOTLINE, INSIGHTS, LEGAL, OFFICES, PAYMENTS, SOCIALS, asset, src,
};

#[component]
pub fn Insights() -> impl IntoView {
    let active = RwSignal::new(0usize);
    view! {
        <section class="qa-ins" data-theme="dark">
            <div class="qa-container qa-ins-grid">
                <h2 class="qa-heading qa-h2 qa-ins-title">
                    <span class="qa-note">"What's moving"</span> <br /> "in your industry"
                </h2>
                <div class="qa-ins-side">
                    <p class="qa-fs-16">
                        "Stay ahead of the shifts shaping trade across APAC — from regulatory changes to new shipping routes and supply chain trends."
                    </p>
                    <a href=src("/insights") class="qa-btn qa-btn-ghost"><span class="qa-mono qa-fs-12">"View all"</span></a>
                </div>
                <ul class="qa-ins-list">
                    {INSIGHTS
                        .iter()
                        .enumerate()
                        .map(|(i, n)| {
                            view! {
                                <li>
                                    <a
                                        href=src(n.href)
                                        class="qa-ins-row"
                                        data-active=move || (i == active.get()).to_string()
                                        on:pointerenter=move |_| active.set(i)
                                        on:focus=move |_| active.set(i)
                                    >
                                        <span class="qa-mono qa-fs-10 qa-ins-date">{n.date}</span>
                                        <span class="qa-fs-16 qa-medium qa-ins-name">{n.title}</span>
                                        <span class="qa-mono qa-fs-10 qa-ins-region">{n.region}</span>
                                    </a>
                                </li>
                            }
                        })
                        .collect_view()}
                </ul>
                <div class="qa-ins-thumbs" aria-hidden="true">
                    {INSIGHTS
                        .iter()
                        .enumerate()
                        .map(|(i, n)| {
                            view! {
                                <div class="qa-ins-thumb" data-active=move || (i == active.get()).to_string()>
                                    <Img src=asset(&format!("img/{}", n.img)) />
                                </div>
                            }
                        })
                        .collect_view()}
                </div>
            </div>
        </section>
    }
}

#[component]
pub fn Cta() -> impl IntoView {
    view! {
        <a href=src("/contact") class="qa-cta" data-theme="dark">
            <span class="qa-cta-rings" aria-hidden="true">
                {(0..9).map(|i| view! { <i style=format!("--i:{i}")></i> }).collect_view()}
            </span>
            <span class="qa-cta-inner">
                <span class="qa-heading qa-h2">"Ready to move smarter?"</span>
                <span class="qa-fs-16 qa-cta-desc">
                    "We are here to help you grow without hassle. No call centres. No runaround. Just experienced people ready to help."
                </span>
            </span>
        </a>
    }
}

#[component]
pub fn Footer() -> impl IntoView {
    let tab = RwSignal::new("industries");
    // the marquee animation runs forever; pause it while the footer is off screen
    let marquee = NodeRef::<leptos::html::Div>::new();
    marquee.on_load(|el| {
        let target = el.clone();
        observe_intersection(&target, None, None, move |hit, _| {
            let _ = if hit { el.remove_attribute("data-paused") } else { el.set_attribute("data-paused", "") };
        });
    });

    view! {
        <footer class="qa-footer" data-theme="light" id="contact">
            <div class="qa-container qa-footer-grid">
                <p class="qa-fs-14 qa-medium qa-soft qa-footer-tagline">"One operator." <br /> "Every leg of the journey."</p>
                <i class="qa-footer-line qa-footer-line-a"></i>
                <i class="qa-footer-line qa-footer-line-b"></i>

                <div class="qa-footer-socials">
                    <p class="qa-mono qa-fs-10 qa-footer-label">"Socials"</p>
                    <div class="qa-footer-social-list">
                        {SOCIALS
                            .iter()
                            .map(|&(label, icon, href)| {
                                view! {
                                    <a href=href target="_blank" rel="noreferrer" aria-label=label class="qa-footer-social">
                                        <img
                                            src=asset(&format!("icons/{icon}"))
                                            alt=""
                                            width="16"
                                            height="16"
                                            decoding="async"
                                            loading="lazy"
                                            style="color:transparent"
                                        />
                                    </a>
                                }
                            })
                            .collect_view()}
                    </div>
                </div>

                <div class="qa-footer-company">
                    <p class="qa-mono qa-fs-10 qa-footer-label">"Company"</p>
                    <ul>
                        {FOOTER_COMPANY
                            .iter()
                            .map(|l| {
                                let home = l.href == "/";
                                view! {
                                    <li>
                                        <a
                                            href={if home { "/".to_string() } else { src(l.href) }}
                                            class="qa-fs-16 qa-medium"
                                            aria-current=home.then_some("page")
                                        >
                                            {l.label}
                                        </a>
                                    </li>
                                }
                            })
                            .collect_view()}
                    </ul>
                </div>

                <div class="qa-footer-pay">
                    <p class="qa-mono qa-fs-10 qa-footer-label">"Secure Payments"</p>
                    <p class="qa-fs-14 qa-medium qa-soft">
                        "Payments secured via PCI-DSS compliant gateway." <br /> "Card details are not stored."
                    </p>
                    <div class="qa-footer-pay-list">
                        {PAYMENTS
                            .iter()
                            .map(|&p| {
                                view! {
                                    <img
                                        src=asset(&format!("icons/pay-{p}.svg"))
                                        alt=p
                                        width="34"
                                        height="24"
                                        decoding="async"
                                        loading="lazy"
                                        style="color:transparent"
                                    />
                                }
                            })
                            .collect_view()}
                    </div>
                </div>

                <div class="qa-footer-info">
                    <div class="qa-footer-switch" role="tablist" aria-label="Footer lists">
                        {["industries", "services"]
                            .into_iter()
                            .map(|t| {
                                view! {
                                    <button
                                        type="button"
                                        role="tab"
                                        aria-selected=move || (tab.get() == t).to_string()
                                        class="qa-mono qa-fs-10"
                                        on:click=move |_| tab.set(t)
                                    >
                                        {t}
                                    </button>
                                }
                            })
                            .collect_view()}
                    </div>
                    <div class="qa-footer-marquee" node_ref=marquee>
                        // Recreated on tab change (React `key={tab}`), which restarts the CSS marquee animation.
                        {move || {
                            let (items, href) = if tab.get() == "industries" {
                                (FOOTER_INDUSTRIES, "/industries")
                            } else {
                                (FOOTER_SERVICES, "/services")
                            };
                            view! {
                                <div class="qa-marquee">
                                    {[0, 1]
                                        .into_iter()
                                        .map(|copy| {
                                            view! {
                                                <span aria-hidden=(copy == 1).to_string()>
                                                    {items
                                                        .iter()
                                                        .map(|&it| {
                                                            view! {
                                                                <a
                                                                    href=src(href)
                                                                    class="qa-fs-32 qa-medium"
                                                                    tabindex={if copy == 1 { "-1" } else { "0" }}
                                                                >
                                                                    {it}
                                                                    <i aria-hidden="true">"·"</i>
                                                                </a>
                                                            }
                                                        })
                                                        .collect_view()}
                                                </span>
                                            }
                                        })
                                        .collect_view()}
                                </div>
                            }
                        }}
                    </div>
                </div>

                <div class="qa-footer-thumb"><Img src=asset("img/footer-thumb.jpg") /></div>

                <div class="qa-footer-address">
                    <p class="qa-mono qa-fs-10 qa-footer-label">"Head Office"</p>
                    <p class="qa-fs-16 qa-medium">"District 1," <br /> "Ho Chi Minh City, Vietnam."</p>
                    <a href=OFFICES[0].href target="_blank" rel="noreferrer" class="qa-fs-14 qa-medium qa-footer-direction">
                        "↪ " <u>"Direction on Google"</u>
                    </a>
                    <p class="qa-mono qa-fs-10 qa-footer-label">"Operating across"</p>
                    <p class="qa-fs-16 qa-medium qa-footer-offices">
                        {OFFICES
                            .iter()
                            .enumerate()
                            .map(|(i, o)| {
                                view! {
                                    <span>
                                        {(i > 0).then(|| view! { <span class="qa-footer-slash">" / "</span> })}
                                        <a href=o.href target="_blank" rel="noreferrer">{o.label}</a>
                                    </span>
                                }
                            })
                            .collect_view()}
                    </p>
                </div>

                <div class="qa-footer-contact">
                    <p class="qa-mono qa-fs-10 qa-footer-label">"Email"</p>
                    <a href=format!("mailto:{EMAIL}") class="qa-fs-16 qa-medium">{EMAIL}</a>
                    <p class="qa-mono qa-fs-10 qa-footer-label">"Hotline"</p>
                    <a href=format!("tel:{}", HOTLINE.replace(' ', "")) class="qa-fs-16 qa-medium">{HOTLINE}</a>
                    <p class="qa-mono qa-fs-10 qa-footer-label">"Office Hours"</p>
                    <p class="qa-fs-16 qa-medium">"Monday - Friday / 8:30AM - 5PM"</p>
                </div>

                <div class="qa-footer-map">
                    <Img src=asset("img/map.png") alt="Map of offices across Australia, New Zealand, Hong Kong and China" />
                </div>

                <div class="qa-footer-bot">
                    <p class="qa-mono qa-fs-9">
                        "© 2026 Quoc An. All rights reserved."
                    </p>
                    <ul class="qa-footer-legal">
                        {LEGAL
                            .iter()
                            .map(|l| view! { <li><a href=src(l.href) class="qa-mono qa-fs-9">{l.label}</a></li> })
                            .collect_view()}
                        <li><span class="qa-mono qa-fs-9">"Cookie Settings"</span></li>
                    </ul>
                    <p class="qa-mono qa-fs-9">"All prices in VND, inclusive of VAT."</p>
                </div>

                <div class="qa-footer-logo"><Img src=asset("img/logo-dot.svg") alt="Quoc An" /></div>
            </div>
        </footer>
    }
}
