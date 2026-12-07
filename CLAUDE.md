# United Carriers homepage (Rust + Leptos)

Single-page site rendered on the server by Leptos 0.8 (axum) and hydrated in the browser as WebAssembly.

## Commands
- `bash scripts/build.sh` then `./target/release/united-carriers` — release build, serves http://127.0.0.1:3000 (run from the project root)
- `cargo leptos watch` / `cargo leptos build --release` — same, with live reload, if cargo-leptos is installed (not on the Windows dev machine)
- `cargo test --features ssr` — unit tests (pure math/formatting)
- `cargo clippy --features ssr` and `cargo clippy --lib --features hydrate --target wasm32-unknown-unknown`

Windows (GNU toolchain): MinGW-w64 (`dlltool`, `as`) must be on PATH. If the home path has spaces, link with rustup's
bundled gcc (`linker` + `-C link-self-contained=yes` in `~/.cargo/config.toml`) and set `[profile.dev] debug = 0`.

## Layout
- `src/main.rs` — axum server: `/` streams the page, everything else is a static file from `target/site`; adds compression + cache headers.
- `src/lib.rs` — `hydrate()` entry for the wasm build.
- `src/app.rs` — HTML shell (`<head>`, font preloads, Lenis) and the `App` section list.
- `src/components/*.rs` — one file per page area; `mod.rs` has `Img` (fill image).
- `src/motion.rs` — shared browser helpers: scroll progress, rAF loops that stop when idle, observers, scroll-scrubbed frame sequences.
- `src/content.rs` — all copy and links.
- `style/main.css` — the whole stylesheet (reset + fonts + page CSS); class names are the contract with the components.
- `public/` — static assets served as-is (`sites/united-carriers/{img,frames,fonts,icons,video}`, `vendor/lenis.min.js`).
- `scripts/build-globe-data.py` — regenerates `public/sites/united-carriers/globe.json`.

## Rules
- Rendering runs on the server too: DOM access only inside `NodeRef::on_load`, `motion::on_mount` or event handlers.
- Keep markup/class names identical to what `style/main.css` expects.
- Continuous animations must stop when off-screen or idle (see `motion::raf_loop`).
