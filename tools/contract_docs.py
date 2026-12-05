#!/usr/bin/env python3
"""Render full Rust signatures into contract documents.

Markdown uses directives:

    <!-- contract: path/to/file.rs#TypeName -->
    ```rust
    ...
    ```
    <!-- /contract -->

The tool finds the item, copies its doc comments and full body, and replaces the
block. Run `--check` from verify.sh to catch stale signatures.
"""
from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DOCS = ROOT / "docs"
DIRECTIVE = re.compile(r"<!--\s*contract:\s*(\S+)#([A-Za-z_][A-Za-z0-9_]*)\s*-->")
ITEM = re.compile(
    r"^\s*pub\s+(struct|enum|trait|type)\s+([A-Za-z_][A-Za-z0-9_]*)\b"
)
END = "<!-- /contract -->"


def find_item(path: Path, name: str) -> str:
    lines = path.read_text(errors="ignore").splitlines()
    start = None
    kind = ""
    for index, line in enumerate(lines):
        match = ITEM.match(line)
        if match and match.group(2) == name:
            start = index
            kind = match.group(1)
            break
    if start is None:
        raise ValueError(f"{path}: public {name} not found")

    first = start
    while first > 0 and lines[first - 1].lstrip().startswith("///"):
        first -= 1

    text = "\n".join(lines[start:])
    brace = text.find("{")
    semicolon = text.find(";")
    if kind == "type" or (kind == "struct" and (brace == -1 or (semicolon != -1 and semicolon < brace))):
        end = semicolon if semicolon != -1 else len(text) - 1
    elif brace == -1:
        raise ValueError(f"{path}: {name} has no body")
    else:
        depth = 0
        end = brace
        for end in range(brace, len(text)):
            if text[end] == "{":
                depth += 1
            elif text[end] == "}":
                depth -= 1
                if depth == 0:
                    break
        if depth:
            raise ValueError(f"{path}: {name} has unbalanced braces")
    end_line = start + text[: end + 1].count("\n")
    return "\n".join(lines[first : end_line + 1])


def block(path: str, name: str) -> str:
    signature = find_item(ROOT / path, name)
    return "\n".join(
        [
            f"<!-- contract: {path}#{name} -->",
            "```rust",
            signature,
            "```",
            END,
        ]
    )


def render_file(path: Path, write: bool) -> bool:
    text = path.read_text()
    changes = False
    position = 0
    output: list[str] = []
    while True:
        match = DIRECTIVE.search(text, position)
        if not match:
            output.append(text[position:])
            break
        output.append(text[position : match.start()])
        end = text.find(END, match.end())
        if end == -1:
            raise ValueError(f"{path}: missing {END} for {match.group(0)}")
        end += len(END)
        generated = block(match.group(1), match.group(2)) + "\n"
        output.append(generated)
        changes |= text[match.start() : end] + "\n" != generated
        position = end + 1
    rendered = "".join(output)
    if write and rendered != text:
        path.write_text(rendered)
    return not changes


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--write", action="store_true")
    args = parser.parse_args()
    if not args.check and not args.write:
        parser.error("choose --check or --write")

    stale = []
    for path in sorted(DOCS.rglob("*.md")):
        if not args.check:
            render_file(path, write=True)
            continue
        try:
            fresh = render_file(path, write=False)
        except ValueError as error:
            print(error, file=sys.stderr)
            return 1
        if not fresh:
            stale.append(path.relative_to(ROOT))
    if stale:
        print("contract docs are stale; run tools/contract_docs.py --write", file=sys.stderr)
        for path in stale:
            print(f"  {path}", file=sys.stderr)
        return 1
    print("contract docs: OK")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
