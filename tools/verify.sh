#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

echo "[1/4] Rust fmt"
(cd "$ROOT_DIR" && cargo fmt -- --check)

echo "[2/4] Rust clippy"
(cd "$ROOT_DIR" && cargo clippy --all-targets -- -D warnings)

echo "[3/4] Rust tests (native)"
(cd "$ROOT_DIR" && cargo test)

echo "[4/4] Rust tests (no-native subset)"
(cd "$ROOT_DIR" && cargo test --tests --features no-native)

echo "OK"
