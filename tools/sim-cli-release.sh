#!/usr/bin/env bash
# Rebuild the optimized CLI and run it. Use for long bot runs and training.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

cargo build --offline --release -q -p sim-cli
exec "$ROOT/target/release/sim-cli" "$@"
