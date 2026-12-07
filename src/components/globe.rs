use std::{
    cell::{Cell, OnceCell},
    f64::consts::PI,
    rc::Rc,
};

use leptos::prelude::*;
use serde::Deserialize;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, Response};

use crate::content::asset;
use crate::motion::{ctx2d, fit_canvas, observe_intersection, observe_resize, phone, raf_loop, reduced_motion, win};

#[derive(Deserialize)]
struct GlobeData {
    dots: Vec<[f64; 2]>,
    airports: Vec<Airport>,
    flights: Vec<[f64; 4]>,
}

#[derive(Deserialize)]
struct Airport {
    label: String,
    lat: f64,
    lng: f64,
}

type Vec3 = [f64; 3];

/// Unit vectors computed once after load, so frames only rotate/project.
struct Scene {
    dots: Vec<Vec3>,
    airports: Vec<(Vec3, String)>,
    arcs: Vec<Vec<Vec3>>,
}

const ORANGE: &str = "#F45300";
const RAD: f64 = PI / 180.0;
const TILT: f64 = 0.17; // camera looks slightly down on the northern hemisphere
const START_LNG: f64 = 20.0; // Europe/Africa face the camera on load, then it turns east toward Asia (source phi 3.8)
const SPEED: f64 = 0.0015; // radians per 60fps frame, as the source ticker

fn to_vec(lat: f64, lng: f64) -> Vec3 {
    let (la, ln) = (lat * RAD, lng * RAD);
    [la.cos() * ln.sin(), la.sin(), la.cos() * ln.cos()]
}

/// Great-circle points between two lat/lng pairs, lifted into an arc.
fn arc_points(f: [f64; 4], n: usize) -> Vec<Vec3> {
    let a = to_vec(f[0], f[1]);
    let b = to_vec(f[2], f[3]);
    let dot = (a[0] * b[0] + a[1] * b[1] + a[2] * b[2]).clamp(-1.0, 1.0);
    let omega = dot.acos();
    let alt = 0.04 + 0.22 * (omega / PI);
    (0..=n)
        .map(|i| {
            let t = i as f64 / n as f64;
            let sa = ((1.0 - t) * omega).sin() / omega.sin();
            let sb = (t * omega).sin() / omega.sin();
            let lift = 1.0 + alt * (PI * t).sin();
            [0, 1, 2].map(|k| (a[k] * sa + b[k] * sb) * lift)
        })
        .collect()
}

impl Scene {
    fn new(d: GlobeData) -> Self {
        Self {
            dots: d.dots.iter().map(|&[lat, lng]| to_vec(lat, lng)).collect(),
            airports: d.airports.into_iter().map(|a| (to_vec(a.lat, a.lng), a.label.to_uppercase())).collect(),
            arcs: d.flights.into_iter().map(|f| arc_points(f, 48)).collect(),
        }
    }

    fn draw(&self, ctx: &CanvasRenderingContext2d, canvas: &HtmlCanvasElement, rot: f64, now: f64, label_font: &str) {
        let w = canvas.width() as f64;
        let h = canvas.height() as f64;
        let r = w * 0.46;
        let (cx, cy) = (w / 2.0, h / 2.0);
        let (cr, sr, ct, st) = (rot.cos(), rot.sin(), TILT.cos(), TILT.sin());
        // rotate around Y by `rot`, then tilt around X; z > 0 faces the camera
        let project = |v: &Vec3| {
            let x1 = v[0] * cr + v[2] * sr;
            let z1 = -v[0] * sr + v[2] * cr;
            let y2 = v[1] * ct - z1 * st;
            let z2 = v[1] * st + z1 * ct;
            (cx + x1 * r, cy - y2 * r, z2)
        };

        ctx.clear_rect(0.0, 0.0, w, h);
        let s = w / 900.0; // dot size scales with the globe box
        ctx.set_fill_style_str("#fff");
        for v in &self.dots {
            let (x, y, z) = project(v);
            if z <= 0.0 {
                continue;
            }
            // dimmer and smaller toward the limb, like the source's ndv falloff
            ctx.set_global_alpha(0.35 + 0.65 * (z / 0.35).min(1.0));
            let d = (0.9 + 0.7 * (z / 0.25).min(1.0)) * s;
            ctx.fill_rect(x - d / 2.0, y - d / 2.0, d, d);
        }

        // flight arcs: faint full path + a travelling highlight
        ctx.set_line_cap("round");
        for (k, pts) in self.arcs.iter().enumerate() {
            let head = ((now / 4200.0 + k as f64 * 0.137) % 1.4) * pts.len() as f64;
            for i in 1..pts.len() {
                let (x0, y0, z0) = project(&pts[i - 1]);
                let (x1, y1, z1) = project(&pts[i]);
                let r0 = (x0 - cx).hypot(y0 - cy);
                if z0 < 0.0 && z1 < 0.0 && r0 < r {
                    continue; // hidden behind the globe
                }
                let near = (1.0 - (i as f64 - head).abs() / 14.0).max(0.0);
                ctx.set_global_alpha(0.25 + 0.75 * near);
                ctx.set_stroke_style_str(ORANGE);
                ctx.set_line_width((1.0 + near) * s);
                ctx.begin_path();
                ctx.move_to(x0, y0);
                ctx.line_to(x1, y1);
                ctx.stroke();
            }
        }

        // airport markers + labels
        ctx.set_font(&format!("{}px {label_font}", 10.0 * s));
        ctx.set_text_baseline("middle");
        for (v, text) in &self.airports {
            let (x, y, z) = project(v);
            if z <= 0.08 {
                continue;
            }
            ctx.set_global_alpha((z / 0.3).min(1.0));
            ctx.set_fill_style_str(ORANGE);
            ctx.begin_path();
            let _ = ctx.arc(x, y, 4.0 * s, 0.0, PI * 2.0);
            ctx.fill();
            let tw = ctx.measure_text(text).map(|m| m.width()).unwrap_or(0.0);
            let bx = x - tw / 2.0 - 5.0 * s;
            let by = y - 27.0 * s;
            ctx.set_fill_style_str("rgba(17,17,17,0.85)");
            ctx.fill_rect(bx, by, tw + 10.0 * s, 18.0 * s);
            ctx.set_fill_style_str("#fff");
            let _ = ctx.fill_text(text, bx + 5.0 * s, by + 9.5 * s);
        }
        ctx.set_global_alpha(1.0);
    }
}

async fn load() -> Option<Scene> {
    let resp: Response = JsFuture::from(win().fetch_with_str(&asset("globe.json"))).await.ok()?.dyn_into().ok()?;
    let text = JsFuture::from(resp.text().ok()?).await.ok()?.as_string()?;
    serde_json::from_str(&text).ok().map(Scene::new)
}

#[component]
pub fn Globe() -> impl IntoView {
    let r = NodeRef::<leptos::html::Canvas>::new();
    r.on_load(|canvas| {
        let Some(ctx) = ctx2d(&canvas) else { return };
        let scene: Rc<OnceCell<Scene>> = Rc::default();
        let visible = Rc::new(Cell::new(false));
        let reduce = reduced_motion();
        // phones draw at ~30fps: the canvas redraw is the page's biggest per-frame cost
        let min_dt = if phone() { 30.0 } else { 0.0 };
        let label_font = win()
            .document()
            .and_then(|d| d.document_element())
            .and_then(|el| win().get_computed_style(&el).ok().flatten())
            .and_then(|cs| cs.get_property_value("--qa-font-mono").ok())
            .map(|f| f.trim().to_string())
            .filter(|f| !f.is_empty())
            .unwrap_or_else(|| "monospace".into());

        fit_canvas(&canvas);
        observe_resize(&canvas, {
            let canvas = canvas.clone();
            move || fit_canvas(&canvas)
        });

        // Runs only while visible and loaded; `last` is cleared on stop so a restart doesn't jump.
        let start = raf_loop({
            let (canvas, scene, visible) = (canvas.clone(), scene.clone(), visible.clone());
            let mut rot = -START_LNG * RAD;
            let mut last: Option<f64> = None;
            move |now| {
                let Some(sc) = scene.get().filter(|_| visible.get()) else {
                    last = None;
                    return false;
                };
                let dt = last.map_or(0.0, |l| (now - l).min(64.0));
                if last.is_some() && dt < min_dt {
                    return true;
                }
                last = Some(now);
                if !reduce {
                    rot -= SPEED * (dt / 16.666);
                }
                sc.draw(&ctx, &canvas, rot, now, &label_font);
                true
            }
        });

        observe_intersection(&canvas, None, None, {
            let start = start.clone();
            move |hit, _| {
                visible.set(hit);
                if hit {
                    start();
                }
            }
        });

        leptos::task::spawn_local(async move {
            if let Some(sc) = load().await {
                let _ = scene.set(sc);
                start();
            }
        });
    });

    view! { <canvas class="qa-globe-canvas" aria-hidden="true" node_ref=r></canvas> }
}
