#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
EDITOR="$ROOT/tools/map-editor/index.html"

if [[ ! -f "$EDITOR" ]]; then
  echo "map editor not found: $EDITOR" >&2
  exit 1
fi

if command -v xdg-open >/dev/null 2>&1; then
  exec xdg-open "$EDITOR"
fi
if command -v gio >/dev/null 2>&1; then
  exec gio open "$EDITOR"
fi

echo "cannot open browser: install xdg-open or gio" >&2
exit 1
