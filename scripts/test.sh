#!/usr/bin/env bash
set -euo pipefail

root_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

echo "==> frontend tests"
cd "$root_dir/frontend"
npm install --no-audit --no-fund
npm test

echo "==> backend tests"
cd "$root_dir"
cargo test

