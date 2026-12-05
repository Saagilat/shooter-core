#!/usr/bin/env bash
# Headless runtime smoke test for sim-viewer: generate a short replay, open it
# on a private Xvfb display, quit after a few seconds and check the diagnostics.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

TMP="$(mktemp -d "${TMPDIR:-/tmp}/shooter-viewer-smoke.XXXXXX")"
cleanup() {
  status=$?
  if [[ $status -ne 0 ]]; then
    echo
    echo "--- viewer log"
    tail -40 "$TMP/viewer.log" 2>/dev/null || true
    echo "--- demo log"
    tail -20 "$TMP/demo.log" 2>/dev/null || true
  fi
  rm -rf "$TMP"
  exit "$status"
}
trap cleanup EXIT

export CARGO_TERM_COLOR=never
cargo build --offline -q -p sim-cli -p sim-viewer

./target/debug/sim-cli demo content/scenarios/basic3v3.json \
  --script content/demos/basic.json \
  --seed 1 \
  --out "$TMP/smoke.replay" >"$TMP/demo.log" 2>&1

tools/headless-display.sh ./target/debug/sim-viewer "$TMP/smoke.replay" \
  --quit-after 4 \
  --diag "$TMP/viewer.jsonl" >"$TMP/viewer.log" 2>&1

python3 - "$TMP/viewer.jsonl" <<'PY'
import json
import sys

path = sys.argv[1]
lines = [json.loads(line) for line in open(path, encoding="utf-8") if line.strip()]
assert lines, "no diagnostics written"
last = lines[-1]
count = last["playback"]["count"]
assert count > 0, f"viewer saw no snapshots: {last['playback']}"
print(f"viewer smoke: OK ({count} snapshots, {len(lines)} diag lines)")
PY
