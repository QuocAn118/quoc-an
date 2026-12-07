#!/usr/bin/env bash
# Release build without cargo-leptos (it needs CMake/NASM for aws-lc-sys on Windows):
# wasm (hydrate) -> wasm-bindgen -> css + public assets -> server binary.
# Needs: rustup target wasm32-unknown-unknown, `cargo install wasm-bindgen-cli --version <same as Cargo.lock>`.
# Run the result from the project root: ./target/release/united-carriers
set -euo pipefail
cd "$(dirname "$0")/.."

# baked into both builds: the server reads it for the /pkg/ file names
export LEPTOS_OUTPUT_NAME=united-carriers
SITE=target/site
PKG=$SITE/pkg

cargo build --lib --target wasm32-unknown-unknown --features hydrate --profile wasm-release
mkdir -p "$PKG"
wasm-bindgen --target web --no-typescript --remove-name-section --out-dir "$PKG" --out-name united-carriers \
  target/wasm32-unknown-unknown/wasm-release/united_carriers.wasm
mv -f "$PKG/united-carriers_bg.wasm" "$PKG/united-carriers.wasm"
cp style/main.css "$PKG/united-carriers.css"
cp -r public/. "$SITE/"

cargo build --release --features ssr
echo "done: ./target/release/united-carriers  ->  http://127.0.0.1:3000"
