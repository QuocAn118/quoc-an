# Quoc An homepage (Rust + Leptos)

Single-page site rendered on the server by Leptos 0.8 (axum) and hydrated in the browser as WebAssembly.

## Commands
- `cargo leptos watch` — dev server with live reload at http://127.0.0.1:3000
- `cargo leptos build --release` then `./target/release/quoc-an` — release build (run from the project root)
- `cargo test --features ssr` — unit tests (pure math/formatting)
- `cargo clippy --features ssr` and `cargo clippy --lib --features hydrate --target wasm32-unknown-unknown`

Windows (GNU toolchain): MinGW-w64 must live in a path without spaces (here `C:\dev\mingw64`, on PATH) and be set as
`linker` + `CC`/`CXX` in `$CARGO_HOME/config.toml`; gcc breaks when its own install path contains a space.

## Layout
- `src/main.rs` — axum server: `/` streams the page, everything else is a static file from `target/site`; adds compression + cache headers.
- `src/lib.rs` — `hydrate()` entry for the wasm build.
- `src/app.rs` — HTML shell (`<head>`, font preloads, Lenis) and the `App` section list.
- `src/components/*.rs` — one file per page area; `mod.rs` has `Img` (fill image).
- `src/motion.rs` — shared browser helpers: scroll progress, rAF loops that stop when idle, observers, scroll-scrubbed frame sequences.
- `src/content.rs` — all copy and links.
- `style/main.css` — the whole stylesheet (reset + fonts + page CSS); class names are the contract with the components.
- `public/` — static assets served as-is (`sites/quoc-an/{img,frames,fonts,icons,video}`, `vendor/lenis.min.js`).
- `scripts/build-globe-data.py` — regenerates `public/sites/quoc-an/globe.json`.

## Rules
- Rendering runs on the server too: DOM access only inside `NodeRef::on_load`, `motion::on_mount` or event handlers.
- Keep markup/class names identical to what `style/main.css` expects.
- Continuous animations must stop when off-screen or idle (see `motion::raf_loop`).
- Scene hand-offs overlap: `.qa-os-wrap`, `.qa-road-wrap` and `.qa-why` start 200vh early (negative margin) so their
  sticks are pinned under the previous scene (higher z-index) while it fades; their scroll progress skips that first
  screen. The road starts on the exact last frame of "Our services", so that fade is invisible.
  The pixel constants in `truck_target`/`ship_target` and the `.qa-crane-trailer` box come from the frame/image files.
