#!/usr/bin/env bash
# Open the sim-viewer launcher: replay browser, generation and settings.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
CARGO="${CARGO:-$(command -v cargo || true)}"
if [[ -z "$CARGO" ]]; then
  CARGO="$HOME/.cargo/bin/cargo"
fi

cd "$ROOT"
echo "opening sim-viewer launcher (menu)"
echo "the first launch may build sim-viewer; cargo output follows"
exec "$CARGO" run --offline -p sim-viewer --
