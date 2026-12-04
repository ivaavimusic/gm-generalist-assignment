#!/usr/bin/env bash
# Build the engine to wasm and place it where the web app serves static files.
# Needs: rustup target wasm32-unknown-unknown, wasm-bindgen CLI 0.2.130 (same as the crate pin).
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
cargo build -p engine-wasm --release --target wasm32-unknown-unknown
out="$root/web/public/engine"
mkdir -p "$out"
wasm-bindgen --target web --no-typescript --out-dir "$out" --out-name engine \
  "$root/target/wasm32-unknown-unknown/release/engine_wasm.wasm"
ls -l "$out"
printf 'gzipped wasm bytes: '; gzip -9 -c "$out/engine_bg.wasm" | wc -c
