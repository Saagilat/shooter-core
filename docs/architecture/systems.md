# Systems

Audience: anyone changing the core, contract, viewer or tooling.

The project is a set of systems with explicit responsibilities. Contracts live in
`docs/architecture/contracts/`; provider steps live in
`docs/guides/provider-guide.md`; synthetic-agent steps live in
`docs/guides/agent-guide.md`.

## Systems

```mermaid
flowchart LR
    content(["Content + bootstrap<br/>load · validate · build"])
    core(["Core<br/>rules · state · hits · replay"])
    provider(["Motion provider<br/>IK · gait · HitPose"])
    controller(["Synthetic agents<br/>perception · policy · motor"])
    demo(["CLI + demo<br/>scripted actions · reports"])
    viewer(["Replay viewer<br/>render only"])
    metrics["Metrics report"]

    gameplay_c{{"gameplay-protocol.md"}}
    motion_c{{"motion-provider.md"}}
    content_c{{"content.md"}}
    replay_c{{"replay.md"}}

    controller -->|Observation| gameplay_c
    gameplay_c --> core
    core -->|ActionPacket| gameplay_c
    gameplay_c --> controller
    demo -->|ActionPacket| gameplay_c

    core -->|"AdvanceContext / MotionState"| motion_c
    motion_c --> provider
    provider -->|"MotionState + HitPose"| motion_c
    motion_c --> core

    content -->|"config + content"| content_c
    content_c --> core
    core -->|Replay| replay_c
    replay_c --> viewer
    core -->|metrics| metrics

    classDef system fill:#e8f1ff,stroke:#2563eb,stroke-width:2px,color:#0f172a
    classDef contract fill:#fff4e5,stroke:#ea580c,stroke-width:2px,stroke-dasharray:5 3,color:#7c2d12,font-size:12px
    classDef output fill:#f8fafc,stroke:#94a3b8,stroke-width:1px,color:#334155
    class content,core,provider,controller,demo,viewer system
    class gameplay_c,motion_c,content_c,replay_c contract
    class metrics output
```

Blue stadiums are systems. Amber dashed hexagons name contract documents. Grey
rectangles are artifacts. Open the matching row in the table below.

The core owns state and rules. A synthetic agent gets an `Observation` and returns
an `ActionPacket`; it never sees `WorldState`. `server/agents` applies perception,
a replaceable policy decision, mechanical execution and a thin controller. A demo
applies fixed `ActionPacket`s and does not observe or decide. The match advances in
fixed ticks at the scenario `tick_hz`. The scripted stack and parked NN design are
described in `docs/ideas/bots-and-nn.md`.

## Contracts

| Contract |
|---|
| [gameplay-protocol.md](contracts/gameplay-protocol.md) |
| [motion-provider.md](contracts/motion-provider.md) |
| [content.md](contracts/content.md) |
| [replay.md](contracts/replay.md) |
| [synthetic-agents.md](contracts/synthetic-agents.md) |

## Boundaries

- `sim-core` depends only on `sim-contract`. It never imports agents, viewer, CLI
  or any archived training crate.
- `shared/contract` contains the cross-boundary contracts: motion, agent
  protocol, replay schema and content configs, plus provider
  factory/compatibility and body/hit-body/world/pose data.
- `sim-bootstrap` is the composition root: it loads content, validates body
  contracts and registers concrete providers. `sim-core` receives a
  `Box<dyn MotionProvider>` and never builds one itself.
- A dependency pointing outward is a design bug.

Generated Rust API reference: `cargo doc --workspace --no-deps --open`.

## Invariants

- `WorldState` never leaves the core. Only the player-legal `Observation` leaves.
- `ActionPacket` is a request, not a state change.
- Shooting and line-of-sight use the core-validated 3D hit pose; animation and
  client visuals cannot change a hit.
- Balance numbers live in JSON configs, never in code.
- One domain concept has one canonical type.
- Reproducibility is a feature: seed, config hash and a re-verifiable replay.

## Where to change what

| Goal | Touch |
|---|---|
| change a weapon number | `server/core/configs/weapons.json` |
| change movement, HP, shield, FOV | `server/core/configs/*.json` |
| change a body capability or collision | `server/core/configs/bodies/<type>.json` |
| add a character package | `content/characters/<id>/` + `content/characters.json` |
| add or edit a map | `content/maps/*.json` + scenario; `tools/map-editor` |
| add or change a demo | `content/demos/*.json` |
| change a motion provider | `docs/guides/provider-guide.md` |
| add an observation field | `server/core/src/protocol.rs`, bump `OBSERVATION_VERSION` |
| add a replay field | `server/core/src/replay/types.rs`, bump version |
| add a CLI command | `server/cli/src/main.rs` |
| change synthetic-agent skill or policy | `server/agents/configs/`, `server/agents/src/` |

## Repository layout

| Path | Contents |
|---|---|
| `shared/contract` | motion boundary: input, opaque state, events, world queries, pose and cues |
| `server/core` | headless core: config, game loop, combat, mechanics, world, replay, range |
| `server/cli` | CLI for bots, range, demo, replay, batch metrics and validation |
| `server/motion`, `server/animation-providers` | provider host and provider crates |
| `server/bootstrap` | content loading, body validation and provider construction |
| `server/agents` | scripted policy, perception, mechanical execution and thin controller |
| `client/viewer` | Bevy replay viewer and launcher |
| `content` | characters, maps, scenarios, ranges, demos and the character catalog |
| `tools` | map editor, replay/viewer launchers, checks |
| `docs` | project documentation |

Config ownership is in `content/README.md`; boundary contracts are in
`docs/architecture/contracts/`.

## Tests and verification

| Layer | Where |
|---|---|
| core invariants | `server/core/tests/*.rs` |
| unit tests next to code | `*_tests.rs` |
| CLI and metrics | `server/cli/src/*_tests.rs` |
| synthetic-agent layers | `server/agents/src/*_tests.rs` or tests next to each layer |
| viewer UI and launcher | `cargo test -p sim-viewer` |

`tools/verify.sh` runs formatting, clippy, Rust tests, contract doc checks and
`motion-check`. Viewer runtime changes also need `tools/viewer-smoke.sh`.
