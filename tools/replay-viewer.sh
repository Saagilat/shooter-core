#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
REPLAY="${1:-}"
CARGO="${CARGO:-$(command -v cargo || true)}"
if [[ -z "$CARGO" ]]; then
  CARGO="$HOME/.cargo/bin/cargo"
fi
CACHE="${XDG_CACHE_HOME:-$HOME/.cache}/shooter-concept"
mkdir -p "$CACHE"

if [[ -z "$REPLAY" ]]; then
  REPLAY="$CACHE/demo.replay"
  echo "building demo replay"
  (
    cd "$ROOT"
    "$CARGO" run --offline -q -p sim-cli -- demo \
      --script content/demos/basic.json \
      --out "$REPLAY"
  )
fi

if [[ ! -f "$REPLAY" ]]; then
  echo "replay not found: $REPLAY" >&2
  exit 1
fi

REPLAY="$(realpath "$REPLAY")"

echo "opening sim-viewer: $REPLAY"
echo "the first launch may build sim-viewer; cargo output follows"
if ! (
  cd "$ROOT"
  "$CARGO" run --offline -p sim-viewer -- "$REPLAY"
); then
  echo "viewer failed to open. Replay: $REPLAY" >&2
  echo "Check DISPLAY/Wayland and run: cargo run -p sim-viewer -- \"$REPLAY\"" >&2
  exit 1
fi
