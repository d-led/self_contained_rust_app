#!/usr/bin/env bash
set -euo pipefail

root_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

echo "==> format (frontend)"
cd "$root_dir/frontend"
npm install --no-audit --no-fund
npm run format

echo "==> static checks (frontend)"
npm run typecheck
npm run lint

echo "==> tests (frontend)"
npm test

echo "==> format (backend)"
cd "$root_dir"
cargo fmt

echo "==> static checks (backend)"
cargo clippy --all-targets -- -D warnings

echo "==> tests (backend)"
cargo test

