# shooter-concept

A mechanics and balance testbed for a 3D shooter: a deterministic headless core,
a scripted demo runner and a replay viewer. It is not a game and not a game
client. Start with [`docs/ideas/overview.md`](docs/ideas/overview.md) for why,
scope, principles and the documentation map.

## Quickstart

Requirements: Rust (edition 2021) with `cargo`, `rustfmt` and `clippy`. Cargo is
used with `--offline`; no network access is needed.

```bash
cargo test --offline                     # core invariants
cargo run --offline -p sim-cli -- range  # one shot at a target
cargo run --offline -p sim-cli -- demo   # scripted demo replay
cargo run --offline -p sim-cli -- motion-check humanoid --ticks 240
cargo run --offline -p sim-viewer -- var/replays/demo.replay
cargo run --offline -p sim-viewer        # launcher: browse, generate, settings
tools/replay-viewer.sh                   # builds a demo replay and opens it
```

Replays are written under `var/replays/` and are never committed. Viewer controls
are shown in the launcher; the map editor is a browser page at
`tools/map-editor/index.html`.

## Verification

```bash
tools/verify.sh
```

Runs formatting, clippy, Rust tests and contract doc checks. Viewer runtime changes
also need `tools/viewer-smoke.sh`, which runs headless.

## License

Licensed under the Apache License, Version 2.0. See [`LICENSE`](LICENSE).
