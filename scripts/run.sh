#!/usr/bin/env bash
set -euo pipefail

root_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root_dir"

mode="${1:-dev}"

case "$mode" in
  dev)
    export STATIC_MODE=fs
    export STATIC_DIR="${STATIC_DIR:-frontend/dist}"
    ;;
  embedded)
    unset STATIC_MODE || true
    unset STATIC_DIR || true
    ;;
  *)
    echo "Usage: $0 [dev|embedded]" >&2
    echo "Default: dev" >&2
    exit 2
    ;;
esac

export HOST="${HOST:-0.0.0.0}"
export PORT="${PORT:-8080}"
export RUST_LOG="${RUST_LOG:-info}"

exec cargo run

