use std::cell::Cell;

use leptos::prelude::*;
use wasm_bindgen::JsCast;

use crate::{
    components::Img,
    content::{NAV, asset, src},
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
    let dark = RwSignal::new(true);
    let hidden = RwSignal::new(false);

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
    });

    view! {
        <header
            class="uc-header"
            data-scrolled=move || scrolled.get().to_string()
            data-dark=move || dark.get().to_string()
            data-hidden=move || hidden.get().to_string()
        >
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
                </nav>

                <a href=src("/contact") class="uc-btn uc-btn-solid uc-header-btn">
                    <span class="uc-mono uc-fs-12">"Work with us"</span>
                </a>
            </div>
        </header>
    }
}
