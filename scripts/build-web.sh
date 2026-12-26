#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --locked --lib --release --target wasm32-unknown-unknown
mkdir -p web/assets
cp "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/release/mermaidrender.wasm" web/assets/
cp assets/mermaid/mermaid.min.js js/render.js web/assets/
cp assets/fonts/*.txt assets/mermaid/{LICENSE,THIRD_PARTY_NOTICES} web/assets/
cp -r licenses web/assets/
