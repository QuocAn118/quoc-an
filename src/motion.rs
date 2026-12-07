//! Shared browser-side motion helpers: scroll progress, rAF loops, observers, frame sequences.
//!
//! Everything here touches the DOM, so call it only from client-only code
//! (`NodeRef::on_load`, `on_mount`, event handlers) — never while rendering on the server.
//!
//! shortcut: listeners, observers and rAF closures are leaked (`forget`) because this is a
//! single page whose components never unmount; add cleanup if routing/unmounting is introduced.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use leptos::{ev, prelude::*};
use wasm_bindgen::{JsCast, closure::Closure};
use web_sys::{
    CanvasRenderingContext2d, Element, HtmlCanvasElement, HtmlElement, HtmlImageElement,
    IntersectionObserver, IntersectionObserverEntry, IntersectionObserverInit, ResizeObserver,
};

// ---------- pure math (unit tested) ----------

pub fn clamp01(v: f64) -> f64 {
    v.clamp(0.0, 1.0)
}

/// Progress of `p` within [a, b], clamped to 0..1.
pub fn seg(p: f64, a: f64, b: f64) -> f64 {
    clamp01((p - a) / (b - a))
}

pub fn ease_in_out(t: f64) -> f64 {
    if t < 0.5 { 4.0 * t * t * t } else { 1.0 - (-2.0 * t + 2.0).powi(3) / 2.0 }
}

/// Scroll progress of a wrapper: 0 when its top reaches the viewport top,
/// 1 when its bottom reaches the viewport bottom.
pub fn wrapper_progress(top: f64, height: f64, viewport: f64) -> f64 {
    let range = height - viewport;
    if range > 0.0 {
        clamp01(-top / range)
    } else if top < 0.0 {
        1.0
    } else {
        0.0
    }
}

/// Progress of a pinned wrapper whose first screen is spent under the previous scene
/// (`screens` = scroll range in viewport heights): 0 until one screen in, then 0..1 over the rest.
pub fn after_lead(p: f64, screens: f64) -> f64 {
    seg(p * screens, 1.0, screens)
}

// ---------- DOM basics ----------

pub fn win() -> web_sys::Window {
    web_sys::window().expect("no window")
}

pub fn now() -> f64 {
    win().performance().map(|p| p.now()).unwrap_or(0.0)
}

pub fn viewport_w() -> f64 {
    win().inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(0.0)
}

pub fn viewport_h() -> f64 {
    win().inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(0.0)
}

pub fn scroll_y() -> f64 {
    win().scroll_y().unwrap_or(0.0)
}

pub fn media(query: &str) -> bool {
    win().match_media(query).ok().flatten().is_some_and(|m| m.matches())
}

/// Phone-sized viewport (same breakpoint as the CSS): animations drop frames here to save battery.
pub fn phone() -> bool {
    media("(max-width: 767px)")
}

pub fn reduced_motion() -> bool {
    media("(prefers-reduced-motion: reduce)")
}

/// `el.style.setProperty(name, value)` with a number, for CSS custom properties.
pub fn set_var(el: &HtmlElement, name: &str, value: f64) {
    let _ = el.style().set_property(name, &value.to_string());
}

/// Runs `f` once, client-side, after the component has mounted/hydrated.
pub fn on_mount(f: impl FnOnce() + 'static) {
    let f = Cell::new(Some(f));
    Effect::new(move |_| {
        if let Some(f) = f.take() {
            untrack(f);
        }
    });
}

// ---------- animation loops ----------

/// A requestAnimationFrame loop that runs `f(timestamp)` every frame while it returns `true`
/// and stops when it returns `false`. Call the returned `start` to (re)start it; calling it while
/// already running is a no-op, so it is safe to call from scroll/pointer handlers.
pub fn raf_loop(f: impl FnMut(f64) -> bool + 'static) -> Rc<dyn Fn()> {
    type Slot = Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>>;
    fn request(slot: &Slot) {
        if let Some(cb) = slot.borrow().as_ref() {
            let _ = win().request_animation_frame(cb.as_ref().unchecked_ref());
        }
    }
    let running = Rc::new(Cell::new(false));
    let slot: Slot = Rc::new(RefCell::new(None));
    let mut f = f;
    {
        let (running, slot2) = (running.clone(), slot.clone());
        *slot.borrow_mut() = Some(Closure::new(move |t: f64| {
            if f(t) { request(&slot2) } else { running.set(false) }
        }));
    }
    Rc::new(move || {
        if !running.replace(true) {
            request(&slot);
        }
    })
}

/// Calls `f` now, then at most once per frame after any window scroll or resize.
pub fn on_scroll_frame(f: impl FnMut() + 'static) {
    let f = Rc::new(RefCell::new(f));
    (f.borrow_mut())();
    let start = raf_loop({
        let f = f.clone();
        move |_| {
            (f.borrow_mut())();
            false
        }
    });
    let s = start.clone();
    window_event_listener(ev::scroll, move |_| s());
    window_event_listener(ev::resize, move |_| start());
}

/// Calls `f(progress)` (see [`wrapper_progress`]) at most once per frame as the page scrolls,
/// only while `el` is on (or within a screen of) the viewport. One extra call when it leaves settles the final (clamped) state.
pub fn on_scroll_progress(el: HtmlElement, mut f: impl FnMut(f64) + 'static) {
    let on_screen = Rc::new(Cell::new(true));
    let target = el.clone();
    let update = Rc::new(RefCell::new(move || {
        let r = el.get_bounding_client_rect();
        f(wrapper_progress(r.top(), r.height(), viewport_h()));
    }));
    on_scroll_frame({
        let (on_screen, update) = (on_screen.clone(), update.clone());
        move || if on_screen.get() { (update.borrow_mut())() }
    });
    // a screen of margin so updates resume before the element is painted again
    observe_intersection(&target, Some("100% 0px"), None, move |hit, _| {
        on_screen.set(hit);
        (update.borrow_mut())();
    });
}

// ---------- observers ----------

/// IntersectionObserver on one element; `f(is_intersecting, observer)` fires on every change.
/// Use `observer.disconnect()` inside `f` for one-shot triggers.
pub fn observe_intersection(
    el: &Element,
    root_margin: Option<&str>,
    threshold: Option<f64>,
    mut f: impl FnMut(bool, &IntersectionObserver) + 'static,
) {
    let cb = Closure::<dyn FnMut(js_sys::Array, IntersectionObserver)>::new(
        move |entries: js_sys::Array, obs: IntersectionObserver| {
            if let Ok(e) = entries.get(entries.length().saturating_sub(1)).dyn_into::<IntersectionObserverEntry>() {
                f(e.is_intersecting(), &obs);
            }
        },
    );
    let opts = IntersectionObserverInit::new();
    if let Some(m) = root_margin {
        opts.set_root_margin(m);
    }
    if let Some(t) = threshold {
        opts.set_threshold(&t.into());
    }
    if let Ok(io) = IntersectionObserver::new_with_options(cb.as_ref().unchecked_ref(), &opts) {
        io.observe(el);
    }
    cb.forget();
}

/// ResizeObserver on one element; `f()` fires when its size changes (and once on observe).
pub fn observe_resize(el: &Element, f: impl FnMut() + 'static) {
    let cb = Closure::<dyn FnMut()>::new(f);
    if let Ok(ro) = ResizeObserver::new(cb.as_ref().unchecked_ref()) {
        ro.observe(el);
    }
    cb.forget();
}

/// Sizes a canvas's backing store to its CSS box × devicePixelRatio (capped at 2).
pub fn fit_canvas(canvas: &HtmlCanvasElement) {
    let dpr = win().device_pixel_ratio().clamp(1.0, 2.0);
    canvas.set_width((canvas.client_width() as f64 * dpr).round() as u32);
    canvas.set_height((canvas.client_height() as f64 * dpr).round() as u32);
}

pub fn ctx2d(canvas: &HtmlCanvasElement) -> Option<CanvasRenderingContext2d> {
    canvas.get_context("2d").ok().flatten()?.dyn_into().ok()
}

// ---------- scroll-scrubbed image sequence ----------

/// Every `step`-th frame of a folder (step 2 on phones halves the download and decode work).
pub fn frame_urls(folder: &str, count: usize, step: usize) -> Vec<String> {
    (0..count).step_by(step).map(|i| format!("/sites/quoc-an/frames/{folder}/{i:03}.avif")).collect()
}

/// Load order: every 8th frame first (so scrubbing has coverage early), then the rest.
pub fn load_order(count: usize) -> Vec<usize> {
    let (mut first, rest): (Vec<_>, Vec<_>) = (0..count).partition(|i| i % 8 == 0);
    first.extend(rest);
    first
}

struct SeqState {
    canvas: HtmlCanvasElement,
    urls: Vec<String>,
    images: Vec<HtmlImageElement>,
    order: Vec<usize>,
    next: usize,
    target: usize,
    drawn: Option<usize>,
    cover: bool,
}

/// Scroll-scrubbed image sequence drawn to a canvas: cover/contain fit, progressive loading
/// starting two screens before it is visible, nearest loaded frame while the target loads.
#[derive(Clone)]
pub struct FrameSequence(Rc<RefCell<SeqState>>);

impl FrameSequence {
    pub fn new(canvas: HtmlCanvasElement, urls: Vec<String>, cover: bool) -> Self {
        let images = urls.iter().map(|_| HtmlImageElement::new().expect("img")).collect();
        let order = load_order(urls.len());
        let seq = Self(Rc::new(RefCell::new(SeqState {
            canvas: canvas.clone(),
            urls,
            images,
            order,
            next: 0,
            target: 0,
            drawn: None,
            cover,
        })));
        let s = seq.clone();
        observe_resize(&canvas, move || {
            fit_canvas(&s.0.borrow().canvas);
            s.draw();
        });
        let s = seq.clone();
        let started = Cell::new(false);
        observe_intersection(&canvas, Some("200% 0px"), None, move |hit, _| {
            if hit && !started.replace(true) {
                for _ in 0..6 {
                    s.pump();
                }
            }
        });
        seq
    }

    /// Show the frame at progress 0..1.
    pub fn show(&self, p: f64) {
        let t = {
            let st = self.0.borrow();
            let t = (clamp01(p) * (st.urls.len().saturating_sub(1)) as f64).round() as usize;
            if t == st.target && st.drawn == Some(t) {
                return;
            }
            t
        };
        self.0.borrow_mut().target = t;
        self.draw();
    }

    fn pump(&self) {
        let (i, img, url) = {
            let mut st = self.0.borrow_mut();
            let Some(&i) = st.order.get(st.next) else { return };
            st.next += 1;
            (i, st.images[i].clone(), st.urls[i].clone())
        };
        let s = self.clone();
        let done = Closure::<dyn FnMut()>::new(move || {
            let closer = {
                let st = s.0.borrow();
                st.drawn.is_none_or(|d| i.abs_diff(st.target) < d.abs_diff(st.target))
            };
            if closer {
                s.draw();
            }
            s.pump();
        });
        img.set_decoding("async");
        img.set_onload(Some(done.as_ref().unchecked_ref()));
        img.set_onerror(Some(done.as_ref().unchecked_ref()));
        // shortcut: one leaked closure per frame (~270 total); fine for a page that never unmounts
        done.forget();
        img.set_src(&url);
    }

    fn draw(&self) {
        let mut st = self.0.borrow_mut();
        let Some(ctx) = ctx2d(&st.canvas) else { return };
        let n = st.images.len() as isize;
        let target = st.target as isize;
        let loaded = |i: isize| (0..n).contains(&i) && st.images[i as usize].complete() && st.images[i as usize].natural_width() > 0;
        let Some(i) = (0..n).find_map(|d| [target - d, target + d].into_iter().find(|&i| loaded(i))) else { return };
        let img = &st.images[i as usize];
        let (w, h) = (st.canvas.width() as f64, st.canvas.height() as f64);
        let (iw, ih) = (img.natural_width() as f64, img.natural_height() as f64);
        let scale = if st.cover { (w / iw).max(h / ih) } else { (w / iw).min(h / ih) };
        let (dw, dh) = (iw * scale, ih * scale);
        ctx.clear_rect(0.0, 0.0, w, h);
        let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(img, (w - dw) / 2.0, (h - dh) / 2.0, dw, dh);
        st.drawn = Some(i as usize);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn math() {
        assert_eq!(seg(0.5, 0.0, 1.0), 0.5);
        assert_eq!(seg(-1.0, 0.0, 1.0), 0.0);
        assert_eq!(seg(2.0, 0.0, 1.0), 1.0);
        assert_eq!(ease_in_out(0.0), 0.0);
        assert_eq!(ease_in_out(0.5), 0.5);
        assert_eq!(ease_in_out(1.0), 1.0);
        assert_eq!(wrapper_progress(0.0, 2000.0, 1000.0), 0.0);
        assert_eq!(wrapper_progress(-500.0, 2000.0, 1000.0), 0.5);
        assert_eq!(wrapper_progress(-5000.0, 2000.0, 1000.0), 1.0);
        assert_eq!(wrapper_progress(-10.0, 500.0, 1000.0), 1.0);
        assert_eq!(after_lead(0.2, 5.0), 0.0);
        assert_eq!(after_lead(0.6, 5.0), 0.5);
        assert_eq!(after_lead(1.0, 5.0), 1.0);
    }

    #[test]
    fn frames() {
        assert_eq!(load_order(10), vec![0, 8, 1, 2, 3, 4, 5, 6, 7, 9]);
        assert_eq!(frame_urls("truck", 2, 1)[1], "/sites/quoc-an/frames/truck/001.avif");
        let half = frame_urls("truck", 45, 2);
        assert_eq!((half.len(), half[1].as_str()), (23, "/sites/quoc-an/frames/truck/002.avif"));
    }
}
