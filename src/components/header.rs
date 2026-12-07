use std::{cell::Cell, time::Duration};

use leptos::{ev, prelude::*};
use wasm_bindgen::JsCast;

use crate::{
    components::Img,
    content::{DROPDOWN, NAV, NEWS, asset, src},
    motion::{on_mount, on_scroll_frame, scroll_y, win},
};

/// Header colours follow the `[data-theme]` section under this y (px from viewport top).
const PROBE: f64 = 40.0;

/// Theme of the section under the probe line; "dark" when none.
fn theme_under_probe() -> String {
    let mut theme = "dark".to_string();
    if let Some(Ok(list)) = win().document().map(|d| d.query_selector_all("[data-theme]")) {
        for i in 0..list.length() {
            let Some(el) = list.item(i).and_then(|n| n.dyn_into::<web_sys::Element>().ok()) else { continue };
            let r = el.get_bounding_client_rect();
            if r.top() <= PROBE && r.bottom() > PROBE
                && let Some(t) = el.get_attribute("data-theme") {
                    theme = t;
                }
        }
    }
    theme
}

#[component]
pub fn Header() -> impl IntoView {
    let scrolled = RwSignal::new(false);
    let open = RwSignal::new(false);
    let dark = RwSignal::new(true);
    let hidden = RwSignal::new(false);
    let news_index = RwSignal::new(0usize);

    on_mount(move || {
        let last_y = Cell::new(scroll_y());
        on_scroll_frame(move || {
            let y = scroll_y();
            scrolled.set(y > 40.0);
            // hides while scrolling down, returns on scroll up
            if (y - last_y.get()).abs() > 4.0 {
                hidden.set(y > last_y.get() && y > 200.0);
            }
            last_y.set(y);
            dark.set(theme_under_probe() == "dark");
        });
        set_interval(move || news_index.update(|i| *i = (*i + 1) % NEWS.len()), Duration::from_millis(4000));
        window_event_listener(ev::keydown, move |e| {
            if e.key() == "Escape" {
                open.set(false);
            }
        });
    });

    view! {
        <header
            class="uc-header"
            data-scrolled=move || scrolled.get().to_string()
            data-dark=move || dark.get().to_string()
            data-open=move || open.get().to_string()
            data-hidden=move || hidden.get().to_string()
        >
            <div class="uc-news">
                <div class="uc-container uc-news-inner">
                    <div class="uc-news-left">
                        <span class="uc-mono uc-fs-10 uc-news-label">"News:"</span>
                        <div class="uc-news-list">
                            {NEWS
                                .iter()
                                .enumerate()
                                .map(|(i, n)| {
                                    view! {
                                        <a
                                            href=src(n.href)
                                            class="uc-mono uc-fs-10 uc-news-link"
                                            data-active=move || (i == news_index.get()).to_string()
                                            tabindex=move || if i == news_index.get() { "0" } else { "-1" }
                                        >
                                            {n.title}
                                        </a>
                                    }
                                })
                                .collect_view()}
                        </div>
                    </div>
                    <div class="uc-news-right uc-mono uc-fs-10">
                        <a href="https://www.carboncare.org/en/co2-emissions-calculator" target="_blank" rel="noreferrer">
                            "Carbon Calculator"
                        </a>
                        <span aria-hidden="true">"|"</span>
                        <a
                            href="http://u25prd.webtracker.wisegrid.net/Login/Login.aspx?ReturnUrl=%2fDefault.aspx"
                            target="_blank"
                            rel="noreferrer"
                        >
                            "Live Tracking Portal"
                        </a>
                    </div>
                </div>
            </div>

            <div class="uc-container uc-header-inner">
                <a href="/" class="uc-header-logo" aria-label="United Carriers home">
                    <Img src=asset("img/logo.svg") priority=true />
                </a>

                <nav class="uc-header-menu" aria-label="Main">
                    <ul class="uc-header-list">
                        {NAV
                            .iter()
                            .map(|l| {
                                view! {
                                    <li>
                                        <a href=src(l.href) class="uc-mono uc-fs-12 uc-header-link">
                                            {l.label}
                                        </a>
                                    </li>
                                }
                            })
                            .collect_view()}
                    </ul>
                    <button
                        type="button"
                        class="uc-header-toggle"
                        aria-expanded=move || open.get().to_string()
                        aria-controls="uc-dropdown"
                        on:click=move |_| open.update(|o| *o = !*o)
                    >
                        <span class="uc-header-dots" aria-hidden="true">
                            <i></i>
                            <i></i>
                            <i></i>
                            <i></i>
                        </span>
                        <span class="uc-mono uc-fs-12">{move || if open.get() { "Close" } else { "Menu" }}</span>
                    </button>
                    <div id="uc-dropdown" class="uc-dropdown" hidden=move || !open.get()>
                        <ul>
                            {DROPDOWN
                                .iter()
                                .map(|l| {
                                    view! {
                                        <li>
                                            <a
                                                href={ if l.href == "/" { "/".to_string() } else { src(l.href) } }
                                                class="uc-dropdown-link"
                                                on:click=move |_| open.set(false)
                                            >
                                                {l.label}
                                            </a>
                                        </li>
                                    }
                                })
                                .collect_view()}
                        </ul>
                        <div class="uc-dropdown-bot">
                            <span class="uc-mono uc-fs-10">"Connect with us:"</span>
                            <a href="mailto:contact@unitedcarriers.com">"contact@unitedcarriers.com"</a>
                        </div>
                    </div>
                </nav>

                <a
                    class="uc-header-linkedin"
                    href="https://www.linkedin.com/company/united-carriers-apac/"
                    aria-label="Follow us on LinkedIn"
                >
                    <span class="uc-marquee" aria-hidden="true">
                        {(0..6)
                            .map(|_| view! { <span class="uc-mono uc-fs-12">"Follow us on linkedin " <i></i></span> })
                            .collect_view()}
                    </span>
                </a>

                <a href=src("/contact") class="uc-btn uc-btn-solid uc-header-btn">
                    <span class="uc-mono uc-fs-12">"Work with us"</span>
                </a>
            </div>
        </header>
    }
}
