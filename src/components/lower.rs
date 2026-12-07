use leptos::prelude::*;

use super::Img;
use crate::content::{
    FOOTER_COMPANY, FOOTER_INDUSTRIES, FOOTER_SERVICES, INSIGHTS, LEGAL, OFFICES, PAYMENTS, SOCIALS, asset, src,
};

#[component]
pub fn Insights() -> impl IntoView {
    let active = RwSignal::new(0usize);
    view! {
        <section class="uc-ins" data-theme="dark">
            <div class="uc-container uc-ins-grid">
                <h2 class="uc-heading uc-h2 uc-ins-title">
                    <span class="uc-note">"What's moving"</span> <br /> "in your industry"
                </h2>
                <div class="uc-ins-side">
                    <p class="uc-fs-16">
                        "Stay ahead of the shifts shaping trade across APAC — from regulatory changes to new shipping routes and supply chain trends."
                    </p>
                    <a href=src("/insights") class="uc-btn uc-btn-ghost"><span class="uc-mono uc-fs-12">"View all"</span></a>
                </div>
                <ul class="uc-ins-list">
                    {INSIGHTS
                        .iter()
                        .enumerate()
                        .map(|(i, n)| {
                            view! {
                                <li>
                                    <a
                                        href=src(n.href)
                                        class="uc-ins-row"
                                        data-active=move || (i == active.get()).to_string()
                                        on:pointerenter=move |_| active.set(i)
                                        on:focus=move |_| active.set(i)
                                    >
                                        <span class="uc-mono uc-fs-10 uc-ins-date">{n.date}</span>
                                        <span class="uc-fs-16 uc-medium uc-ins-name">{n.title}</span>
                                        <span class="uc-mono uc-fs-10 uc-ins-region">{n.region}</span>
                                    </a>
                                </li>
                            }
                        })
                        .collect_view()}
                </ul>
                <div class="uc-ins-thumbs" aria-hidden="true">
                    {INSIGHTS
                        .iter()
                        .enumerate()
                        .map(|(i, n)| {
                            view! {
                                <div class="uc-ins-thumb" data-active=move || (i == active.get()).to_string()>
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
        <a href=src("/contact") class="uc-cta" data-theme="dark">
            <span class="uc-cta-rings" aria-hidden="true">
                {(0..9).map(|i| view! { <i style=format!("--i:{i}")></i> }).collect_view()}
            </span>
            <span class="uc-cta-inner">
                <span class="uc-heading uc-h2">"Ready to move smarter?"</span>
                <span class="uc-fs-16 uc-cta-desc">
                    "We are here to help you grow without hassle. No call centres. No runaround. Just experienced people ready to help."
                </span>
            </span>
        </a>
    }
}

#[component]
pub fn Footer() -> impl IntoView {
    let tab = RwSignal::new("industries");

    view! {
        <footer class="uc-footer" data-theme="light">
            <div class="uc-container uc-footer-grid">
                <p class="uc-fs-14 uc-medium uc-soft uc-footer-tagline">"One operator." <br /> "Every leg of the journey."</p>
                <i class="uc-footer-line uc-footer-line-a"></i>
                <i class="uc-footer-line uc-footer-line-b"></i>

                <div class="uc-footer-socials">
                    <p class="uc-mono uc-fs-10 uc-footer-label">"Socials"</p>
                    <div class="uc-footer-social-list">
                        {SOCIALS
                            .iter()
                            .map(|&(label, icon, href)| {
                                view! {
                                    <a href=href target="_blank" rel="noreferrer" aria-label=label class="uc-footer-social">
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

                <div class="uc-footer-company">
                    <p class="uc-mono uc-fs-10 uc-footer-label">"Company"</p>
                    <ul>
                        {FOOTER_COMPANY
                            .iter()
                            .map(|l| {
                                let home = l.href == "/";
                                view! {
                                    <li>
                                        <a
                                            href={if home { "/".to_string() } else { src(l.href) }}
                                            class="uc-fs-16 uc-medium"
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

                <div class="uc-footer-pay">
                    <p class="uc-mono uc-fs-10 uc-footer-label">"Secure Payments"</p>
                    <p class="uc-fs-14 uc-medium uc-soft">
                        "Payments secured via PCI-DSS compliant gateway." <br /> "Card details are not stored."
                    </p>
                    <div class="uc-footer-pay-list">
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

                <div class="uc-footer-info">
                    <div class="uc-footer-switch" role="tablist" aria-label="Footer lists">
                        {["industries", "services"]
                            .into_iter()
                            .map(|t| {
                                view! {
                                    <button
                                        type="button"
                                        role="tab"
                                        aria-selected=move || (tab.get() == t).to_string()
                                        class="uc-mono uc-fs-10"
                                        on:click=move |_| tab.set(t)
                                    >
                                        {t}
                                    </button>
                                }
                            })
                            .collect_view()}
                    </div>
                    <div class="uc-footer-marquee">
                        // Recreated on tab change (React `key={tab}`), which restarts the CSS marquee animation.
                        {move || {
                            let (items, href) = if tab.get() == "industries" {
                                (FOOTER_INDUSTRIES, "/industries")
                            } else {
                                (FOOTER_SERVICES, "/services")
                            };
                            view! {
                                <div class="uc-marquee">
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
                                                                    class="uc-fs-32 uc-medium"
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

                <div class="uc-footer-thumb"><Img src=asset("img/footer-thumb.jpg") /></div>

                <div class="uc-footer-address">
                    <p class="uc-mono uc-fs-10 uc-footer-label">"Head Offfice"</p>
                    <p class="uc-fs-16 uc-medium">"2A International Square," <br /> "Tullamarine VIC 3043, Australia."</p>
                    <a href=OFFICES[0].href target="_blank" rel="noreferrer" class="uc-fs-14 uc-medium uc-footer-direction">
                        "↪ " <u>"Direction on Google"</u>
                    </a>
                    <p class="uc-mono uc-fs-10 uc-footer-label">"Operating across"</p>
                    <p class="uc-fs-16 uc-medium uc-footer-offices">
                        {OFFICES
                            .iter()
                            .enumerate()
                            .map(|(i, o)| {
                                view! {
                                    <span>
                                        {(i > 0).then(|| view! { <span class="uc-footer-slash">" / "</span> })}
                                        <a href=o.href target="_blank" rel="noreferrer">{o.label}</a>
                                    </span>
                                }
                            })
                            .collect_view()}
                    </p>
                </div>

                <div class="uc-footer-contact">
                    <p class="uc-mono uc-fs-10 uc-footer-label">"Email"</p>
                    <a href="mailto:contact@unitedcarriers.com" class="uc-fs-16 uc-medium">"contact@unitedcarriers.com"</a>
                    <p class="uc-mono uc-fs-10 uc-footer-label">"Hotline"</p>
                    <a href="tel:1300000082" class="uc-fs-16 uc-medium">"1300 000 082"</a>
                    <p class="uc-mono uc-fs-10 uc-footer-label">"Office Hours"</p>
                    <p class="uc-fs-16 uc-medium">"Monday - Friday / 8:30AM - 5PM"</p>
                </div>

                <div class="uc-footer-map">
                    <Img src=asset("img/map.png") alt="Map of offices across Australia, New Zealand, Hong Kong and China" />
                </div>

                <div class="uc-footer-bot">
                    <p class="uc-mono uc-fs-9">
                        "© 2026 United Carriers APAC Pty Ltd. Crafted by "
                        <a href="https://www.bear.plus/" target="_blank" rel="noreferrer" class="uc-hover-line">"Bearplus"</a>
                    </p>
                    <ul class="uc-footer-legal">
                        {LEGAL
                            .iter()
                            .map(|l| view! { <li><a href=src(l.href) class="uc-mono uc-fs-9">{l.label}</a></li> })
                            .collect_view()}
                        <li><span class="uc-mono uc-fs-9">"Cookie Settings"</span></li>
                    </ul>
                    <p class="uc-mono uc-fs-9">"All prices in AUD, inclusive of GST. Powered by Stripe."</p>
                </div>

                <div class="uc-footer-logo"><Img src=asset("img/logo-dot.png") alt="United Carriers" /></div>
            </div>
        </footer>
    }
}
