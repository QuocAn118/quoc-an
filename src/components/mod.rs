pub mod chrome;
pub mod globe;
pub mod header;
pub mod hero;
pub mod lower;
pub mod services;
pub mod why;

use leptos::prelude::*;

/// The inline style `next/image` puts on `fill` images; kept inline so it wins over the page CSS
/// exactly as before.
const FILL: &str = "position:absolute;height:100%;width:100%;left:0;top:0;right:0;bottom:0;color:transparent";

/// `next/image fill unoptimized` replacement: absolutely fills its positioned parent.
/// `priority` = above the fold: eager + high fetch priority; otherwise lazy-loaded.
#[component]
pub fn Img(#[prop(into)] src: String, #[prop(optional)] alt: &'static str, #[prop(optional)] priority: bool) -> impl IntoView {
    view! {
        <img
            src=src
            alt=alt
            style=FILL
            decoding="async"
            loading=if priority { "eager" } else { "lazy" }
            fetchpriority=priority.then_some("high")
        />
    }
}
