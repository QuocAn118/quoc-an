use std::{cell::Cell, rc::Rc};

use leptos::{ev, prelude::*};

use crate::motion::{media, raf_loop, scroll_y, viewport_h, viewport_w, win};

/// Dot + ring cursor; the ring's stroke shows page scroll progress. Hidden on touch devices.
#[component]
pub fn Cursor() -> impl IntoView {
    let root = NodeRef::<leptos::html::Div>::new();

    root.on_load(|el| {
        if !media("(hover: hover) and (pointer: fine)") {
            return;
        }
        let circle = el.query_selector(".uc-cursor-progress").ok().flatten();
        let target = Rc::new(Cell::new((viewport_w() / 2.0, viewport_h() / 2.0)));
        let mut pos = target.get();
        let mut last_offset = f64::NAN;

        // Unlike the source's endless rAF, the loop stops once the dot has settled and the
        // progress ring is unchanged; pointermove/scroll/resize restart it.
        let start = raf_loop({
            let (el, target) = (el.clone(), target.clone());
            move |_| {
                let (tx, ty) = target.get();
                pos.0 += (tx - pos.0) * 0.18;
                pos.1 += (ty - pos.1) * 0.18;
                let settled = (tx - pos.0).abs() < 0.1 && (ty - pos.1).abs() < 0.1;
                if settled {
                    pos = (tx, ty);
                }
                let _ = web_sys::HtmlElement::style(&el).set_property("transform", &format!("translate3d({}px, {}px, 0)", pos.0, pos.1));

                let max = win().document().and_then(|d| d.document_element()).map_or(0.0, |d| d.scroll_height() as f64) - viewport_h();
                let offset = 1.0 - if max > 0.0 { scroll_y() / max } else { 0.0 };
                if let Some(c) = &circle {
                    // SVG circle has no HtmlElement::style in web-sys; it carries no other inline style.
                    let _ = c.set_attribute("style", &format!("stroke-dashoffset: {offset}"));
                }
                let changed = offset != last_offset;
                last_offset = offset;
                !settled || changed
            }
        });

        let s = start.clone();
        window_event_listener(ev::pointermove, move |e| {
            target.set((e.client_x() as f64, e.client_y() as f64));
            let _ = el.set_attribute("data-active", "true");
            s();
        });
        let s = start.clone();
        window_event_listener(ev::scroll, move |_| s());
        let s = start.clone();
        window_event_listener(ev::resize, move |_| s());
        start();
    });

    view! {
        <div node_ref=root class="uc-cursor" aria-hidden="true">
            <svg viewBox="0 0 52 52">
                <circle cx="26" cy="26" r="25" pathLength="1" class="uc-cursor-track"></circle>
                <circle cx="26" cy="26" r="25" pathLength="1" class="uc-cursor-progress"></circle>
            </svg>
            <span class="uc-cursor-dot"></span>
        </div>
    }
}
