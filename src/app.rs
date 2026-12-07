use leptos::prelude::*;

use crate::components::{
    header::Header,
    hero::{Hero, Intro},
    lower::{Cta, Footer, Insights},
    services::Services,
    why::{Testimonials, Why},
};

const FONTS: [&str; 3] = [
    "/sites/united-carriers/fonts/space-grotesk-700-latin.woff2",
    "/sites/united-carriers/fonts/space-mono-700-latin.woff2",
    "/sites/united-carriers/fonts/arimo-400-latin.woff2",
];

/// Page-wide smooth scrolling (the source runs Lenis with its defaults); skipped for reduced motion.
const LENIS_INIT: &str = "if(!matchMedia('(prefers-reduced-motion: reduce)').matches)new Lenis({autoRaf:true})";

/// The HTML document the server renders around the app.
pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8" />
                <meta name="viewport" content="width=device-width, initial-scale=1" />
                <title>"Quoc An | Global Freight Forwarding and Logistics"</title>
                <meta
                    name="description"
                    content="Quoc An: freight forwarding, land transport, and customs brokerage across Vietnam and APAC, under one accountable team."
                />
                <link rel="icon" href="/favicon.svg" type="image/svg+xml" />
                {FONTS.map(|f| view! { <link rel="preload" href=f r#as="font" r#type="font/woff2" crossorigin="" /> })}
                <link rel="stylesheet" href="/pkg/united-carriers.css" />
                <script src="/vendor/lenis.min.js" defer></script>
                <script type="module">{format!("addEventListener('DOMContentLoaded',()=>{{{LENIS_INIT}}})")}</script>
                <AutoReload options=options.clone() />
                <HydrationScripts options />
            </head>
            <body>
                <App />
            </body>
        </html>
    }
}

#[component]
pub fn App() -> impl IntoView {
    view! {
        <div class="uc-page">
            <Header />
            <main>
                <Hero />
                <Intro />
                <Services />
                <Why />
                <Testimonials />
                <Insights />
                <Cta />
            </main>
            <Footer />
        </div>
    }
}
