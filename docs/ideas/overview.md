# Overview

Why the project exists, what it is made of and what is out of scope. This is a
stable description, not a status page.

## Why

Balancing a shooter by feel is unreliable. The long-term goal is a reproducible
experiment: change a number in JSON, run N rounds on fixed seeds, read TTK,
hitrate and winrate, then keep the change or revert it. The same seed and the
same actions must always produce the same result; `replay --verify` proves it by
re-simulating the recorded actions.

The project is a mechanics and balance testbed for a 3D shooter: a deterministic
headless core, a scripted demo runner and a replay viewer. It is not a game and
not a game client.

## Principles

- The core is headless. It owns rules and state; no NN, controller or training
  types enter core or contract.
- `Observation` is the player-legal contract for controllers and the future game
  client. Keep player-legal aiming and ADS fields even without a consumer.
- Numbers live in configs; code never stores balance numbers.

## Parts

| Part | What it does | Why it exists |
|---|---|---|
| Core and game loop | deterministic headless round | one source of truth for rules and hitboxes |
| Demo and replay viewer | scripted actions, 3D playback | see what actually happened and check animation |
| Synthetic agents | scripted decisions through shared perception and mechanical layers | exercise matches without a client or NN |
| Balance metrics | TTK, hitrate, winrate, reports | the numbers decisions are made from |

## Out of scope

- final FPS client, menus, progression, skins;
- animation and content quality;
- networking, matchmaking, anti-cheat;
- full 3D map editor;
- neural networks and training until the core is stable.

## Documentation

- [`../conventions.md`](../conventions.md) — development conventions.
- [`game-rules.md`](game-rules.md) — movement, ADS, shooting, heals, drone,
  hitboxes, invariants.
- [`bots-and-nn.md`](bots-and-nn.md) — synthetic-agent stack and parked NN design.
- [`../guides/agent-guide.md`](../guides/agent-guide.md) — running and extending scripted agents.
- [`../architecture/systems.md`](../architecture/systems.md) — systems,
  responsibilities, data flow, layout.
- [`../architecture/contracts/`](../architecture/contracts/) — full boundary
  signatures and semantics, including
  [`synthetic-agents.md`](../architecture/contracts/synthetic-agents.md).
- [`../guides/provider-guide.md`](../guides/provider-guide.md) — implementing a
  motion provider.
- [`../roadmap.md`](../roadmap.md) — current and planned work.
- [`../../content/README.md`](../../content/README.md) — which config owns what.
- `cargo doc --workspace --no-deps --open` — exact Rust API.

## Terms

| Term | Meaning |
|---|---|
| Core | Code that owns state and computes the round. Does not render, does not train. |
| Match | One round from reset to done. In code: `Match`. Prefer "match" over "episode". |
| Observation | Everything one agent is allowed to know: HUD, visible allies and enemies, their pose, objective and sound. No rays or hidden enemy state. |
| ActionPacket | One agent's intent for one decision tick. A request, not a state change. |
| Demo | Scripted action timeline. Not a controller: it never observes or decides. |
| Replay | Binary record of a round: meta, actions, snapshots, events, observations. |
| Range | Shooting stand: one shot at a target, useful for hitboxes and TTK. |
| Player-legal | An agent may use only what a player could see or hear. |
| TTK | Time from the first hit on a victim to their death. |
