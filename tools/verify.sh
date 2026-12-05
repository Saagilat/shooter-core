#!/usr/bin/env bash
# Single verification entry point: format, lint, Rust tests and motion checks.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

step() { printf '\n==> %s\n' "$*"; }

step "cargo fmt"
cargo fmt --all -- --check

step "cargo clippy"
cargo clippy --workspace --all-targets --offline -- -D warnings

step "cargo test"
cargo test --workspace --offline

step "contract docs"
python3 tools/contract_docs.py --check

step "motion-check"
cargo run --offline -q -p sim-cli -- motion-check humanoid --ticks 240
cargo run --offline -q -p sim-cli -- motion-check drone --ticks 120

printf '\nverify: OK\n'
