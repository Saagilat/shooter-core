#!/usr/bin/env bash
# Run a GUI command on a private virtual X display (Xvfb), never on the
# user's real display. Usage: tools/headless-display.sh <command> [args...]
set -euo pipefail

if [[ $# -eq 0 ]]; then
  echo "usage: tools/headless-display.sh <command> [args...]" >&2
  exit 2
fi

if command -v xvfb-run >/dev/null 2>&1; then
  exec xvfb-run -a -s "-screen 0 1600x900x24" "$@"
fi

XVFB="$(command -v Xvfb || true)"
if [[ -z "$XVFB" && -x "$HOME/.local/bin/Xvfb" ]]; then
  XVFB="$HOME/.local/bin/Xvfb"
fi
if [[ -z "$XVFB" ]]; then
  echo "headless-display: Xvfb not found; install xvfb or xvfb-run" >&2
  exit 1
fi

display=""
for candidate in $(seq 99 120); do
  if [[ ! -e "/tmp/.X11-unix/X$candidate" ]]; then
    display="$candidate"
    break
  fi
done
if [[ -z "$display" ]]; then
  echo "headless-display: no free display between :99 and :120" >&2
  exit 1
fi

"$XVFB" ":$display" -screen 0 1600x900x24 -nolisten tcp >/dev/null 2>&1 &
xvfb_pid=$!
cleanup() {
  kill "$xvfb_pid" 2>/dev/null || true
  wait "$xvfb_pid" 2>/dev/null || true
}
trap cleanup EXIT

for _ in $(seq 1 50); do
  [[ -S "/tmp/.X11-unix/X$display" ]] && break
  sleep 0.1
done
if [[ ! -S "/tmp/.X11-unix/X$display" ]]; then
  echo "headless-display: Xvfb failed to start on :$display" >&2
  exit 1
fi

DISPLAY=":$display" "$@"
