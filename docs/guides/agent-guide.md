# Synthetic agent guide

How scripted agents use the player-legal gameplay contract. The implementation is
`server/agents`; it does not depend on core state or motion-provider internals.
The exact agent-boundary signatures are in
[`../architecture/contracts/synthetic-agents.md`](../architecture/contracts/synthetic-agents.md).

## Pipeline

```text
Observation
  -> PerceptionLayer -> SyntheticObservation (sensory view + own profile values)
  -> Policy (ScriptedPolicy now, encoder/NN later) + static MapGeometry
  -> Decision
  -> MechanicalLayer
  -> MotorCommand
  -> Controller
  -> ActionPacket
```

`SyntheticAgentPipeline` composes one fighter's layers; it is not a core agent or
an entity in the match. Every fighter owns its perception and mechanical state.
Perception and mechanics use independent deterministic random streams derived from
the match seed and stable roster index. A policy cannot read hidden match state or
bypass perception.

`SyntheticObservation` copies the active perception and mechanical profile values
by value at assembly time. The policy reads configured error parameters directly,
but never the actual sampled aim bias, noise offset or missed-contact decision.
There are no reference lifetimes or a separate capability snapshot. A composition
root may replace a layer profile at runtime through the pipeline setters; malformed
profiles are rejected and the next observation carries the new values. Mid-match
file hot reload is not implicit because it would make runs non-reproducible.

`MapGeometry` contains only static geometry loaded from the same map asset as the
core: map name, floor height and wall boxes. It has no navigation mesh, waypoints,
cover annotations or dynamic state. It is passed separately from the per-tick
observation and policies decide how to reason over it.

`Controller` only adds packet tick/sequence fields. The core still validates every
resulting `ActionPacket` and owns all game rules.

## Run matches

Use the release wrapper for full matches, batch runs and training. It rebuilds
the optimized CLI before every invocation:

```bash
tools/sim-cli-release.sh bots
tools/sim-cli-release.sh bots --seed 10 --rounds 20 --report var/replays/bots.json
tools/sim-cli-release.sh bots --seed 10 --replay var/replays/bots.replay
tools/sim-cli-release.sh replay var/replays/bots.replay --verify --metrics
```

Debug `target/debug/sim-cli` is for development and tests, not long runs or
training. The GUI also prefers `target/release/sim-cli`; rebuild it after core or
agent changes with `cargo build --offline --release -p sim-cli` or any release
wrapper invocation.

The viewer launcher can generate the same single-round replay: open **Generate
replay**, switch **Replay from** to **Scripted bots**, choose the scenario and
seed, then press **Generate**. Generation runs on a background worker, so the
launcher stays responsive; the result is saved under `var/replays/` and opened
automatically. Demo generation remains available from the same source selector.

`--rounds` uses consecutive seeds starting at `--seed`. `--replay` is limited to
one round. `--max-ticks` is a diagnostic limit; a match stopped this way is
reported as unfinished. The default scenario is `content/scenarios/basic3v3.json`.

Batch reports aggregate wins, draws, timeouts, shots, hitrate, headshots, damage,
deaths and TTK. Policies make decisions at `mechanical.decision_hz`; actions are
held and restamped on intermediate core ticks. Replays contain the raw core
observations used at decision ticks plus the final state, not the private
synthetic observations. Agent profiles are external to replay compatibility:
replay verification resimulates recorded actions and does not rerun policies.

## Profiles

The default profile is `server/agents/configs/default.json`. Select another with:

```bash
sim-cli bots --profile server/agents/configs/default.json
```

All fields are required and unknown fields are rejected.

- `perception.detection_delay_s`: delay after an enemy first becomes visible;
- `perception.miss_probability`: chance to omit a detected enemy on a tick;
- `perception.position_noise_m`: Gaussian position noise applied consistently to
  the contact root and pose;
- `perception.angle_noise_deg`: Gaussian yaw/pitch noise;
- `mechanical.decision_hz`: policy/mechanical decision rate; the runner holds and
  restamps resulting actions on intermediate core ticks;
- `mechanical.action_delay_s`: delay before motor commands reach the core;
- `mechanical.turn_speed_deg_s`: maximum camera correction speed;
- `mechanical.aim_error_deg`: Gaussian aim bias sampled when focus changes;
- `mechanical.fire_tolerance_deg`: maximum residual correction before firing;
- `mechanical.weapon_compensation`: fraction of the observed weapon offset that
  mechanical aim compensates, from 0 to 1;
- `policy.engage_range_m`: distance at which the scripted policy stops to engage;
- `policy.objective_stop_radius_m`: distance at which objective movement stops;
- `policy.fire`, `policy.ads`, `policy.sprint`: scripted policy switches.

Delays, noise, errors and ranges must be finite and valid on load. Profile values
are agent-skill settings, not core balance numbers.

## Add another policy

Implement `Policy::decide(&SyntheticObservation, &MapGeometry) -> Decision` and
construct the pipeline with `SyntheticAgentPipeline::with_policy`. The observation
contains the synthetic sensory view and copies of the fighter's own perception and
mechanical parameters. Focus is a synthetic-observed contact/world point, not a
camera angle. The mechanical layer resolves that focus and owns aiming and action
delay, so a scripted policy and a future encoder/NN policy share the same execution
path.

Keep policy, perception, mechanical, profile and RNG types in `server/agents` or a
separate consumer crate. Only `Observation` and `ActionPacket` cross the core
boundary.
