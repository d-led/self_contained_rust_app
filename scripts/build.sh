#!/usr/bin/env bash
set -euo pipefail

root_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

echo "==> build (frontend)"
cd "$root_dir/frontend"
npm install --no-audit --no-fund
npm run build

echo "==> build (backend, release, embeds frontend/dist)"
cd "$root_dir"
cargo build --release

echo "==> done"
echo "binary: $root_dir/target/release/self_contained_rust_app"

