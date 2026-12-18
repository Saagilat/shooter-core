# Synthetic-agent contract

Audience: anyone implementing a `Policy`, a synthetic perception or mechanical
layer, or tooling that runs synthetic agents.

This is the internal contract of `server/agents`. It is not part of
`shared/contract`: `sim-core` never imports these types. Only the existing
player-legal `Observation` enters the pipeline and only `ActionPacket` leaves it.
The core remains authoritative for validation, rules, hits, damage and replay.

See `docs/guides/agent-guide.md` for configuration examples and commands.

## Pipeline

```text
Observation
  -> PerceptionLayer -> SyntheticObservation
  -> Policy + MapGeometry -> Decision
  -> MechanicalLayer -> MotorCommand
  -> Controller -> ActionPacket
```

`SyntheticAgentPipeline` composes these parts for one fighter. It owns perception,
policy, mechanical execution and the read-only map. It does not own world state or
gameplay rules.

```rust
pub struct SyntheticAgentPipeline { /* private layers and map */ }

impl SyntheticAgentPipeline {
    pub fn scripted(
        seed: u64,
        agent: usize,
        profile: &AgentProfile,
        map: Arc<MapGeometry>,
    ) -> Self;

    pub fn with_policy(
        seed: u64,
        agent: usize,
        profile: &AgentProfile,
        map: Arc<MapGeometry>,
        policy: Box<dyn Policy>,
    ) -> Self;

    pub fn act(&mut self, observation: &Observation, tick_hz: f64) -> ActionPacket;

    pub fn set_perception_profile(&mut self, profile: PerceptionProfile)
        -> Result<(), String>;
    pub fn set_mechanical_profile(&mut self, profile: MechanicalProfile)
        -> Result<(), String>;
    pub fn set_map(&mut self, map: Arc<MapGeometry>);
}
```

`act` runs one decision: perceive, decide, execute mechanically and stamp the
packet. If a runner holds actions between decisions, it must restamp `tick` and
`seq` to the current core tick before passing them to the core.

## Synthetic observation

`SyntheticObservation` is the only world view a policy receives. It contains
perceived contacts and HUD data plus copies of the fighter's own active profile
values.

```rust
pub struct SyntheticObservation {
    pub tick: u64,
    pub me: SelfView,
    pub teammates: Vec<ContactView>,
    pub enemies: Vec<ContactView>,
    pub sounds: Vec<SoundCue>,
    pub objective: ObjectiveView,
    pub perception: PerceptionProfile,
    pub mechanical: MechanicalProfile,
}
```

The profile fields are configured capability parameters, not realized errors.
A policy may know `aim_error_deg` or `miss_probability`, but not the sampled aim
bias, current position-noise offset, pending delayed command or which contact was
hidden by perception. It never receives the opponent profile or hidden match state.

`PerceptionLayer` applies detection delay to enemies, can miss a detected enemy,
and applies the configured position/pose and angle noise to perceived contacts.
It keeps no memory after a contact leaves the player-legal observation. Replacing
the perception profile restarts contact acquisition.

## Policy

```rust
pub trait Policy {
    fn decide(
        &mut self,
        observation: &SyntheticObservation,
        map: &MapGeometry,
    ) -> Decision;
}
```

`ScriptedPolicy` is the current baseline. It selects the nearest perceived enemy,
aims at the chest centroid when present (otherwise the mean part center), stops
to engage inside `engage_range_m`, otherwise moves toward the objective, and
requests reload/fire/ADS according to `PolicyProfile`. It does not currently use
`MapGeometry` for navigation.

A policy returns intent, not camera angles:

```rust
pub enum Focus {
    Contact { agent: usize, point: [f64; 3] },
    WorldPoint([f64; 3]),
}

pub struct Decision {
    pub focus: Option<Focus>,
    pub move_toward: Option<[f64; 3]>,
    pub fire: bool,
    pub ads: bool,
    pub crouch: bool,
    pub reload: bool,
    pub lean: i8,
    pub heal: u8,
    pub drone: bool,
    pub sprint: bool,
    pub sneak: bool,
}
```

Changing focus lets the mechanical layer sample new aim error. A policy decides
movement and actions; the mechanical layer decides whether requested fire is
aligned and executed.

## Mechanical execution

`MechanicalLayer` turns `Decision` into `MotorCommand` using the active mechanical
profile:

- computes desired yaw/pitch from `me.cam` to the focus point;
- compensates the observed weapon offset by `weapon_compensation`;
- samples Gaussian aim bias when focus changes;
- limits camera correction by `turn_speed_deg_s`;
- applies trigger discipline through `fire_tolerance_deg`;
- delays emitted commands by `action_delay_s`;
- converts world movement toward `move_toward` into camera-relative `MoveInput`.

It never changes world rules, hit result or damage. Replacing the mechanical
profile discards pending commands and resamples aim error on the next focus.

```rust
pub struct MotorCommand {
    pub input: MoveInput,
    pub aim_yaw: f64,
    pub aim_pitch: f64,
    pub fire: bool,
    pub ads: bool,
    pub crouch: bool,
    pub reload: bool,
    pub lean: i8,
    pub heal: u8,
    pub drone: bool,
}
```

## Controller

`Controller` is intentionally stateless and contains no gameplay logic. It copies
a `MotorCommand` into an `ActionPacket` and stamps `seq = tick`. The core still
sanitizes the packet and checks cooldowns, resources, capabilities and hit rules.

## Map geometry

`MapGeometry` is a read-only view of the static map asset shared with the core:

```rust
pub struct MapGeometry { /* private */ }

impl MapGeometry {
    pub fn load(path: &Path) -> Result<Self, String>;
    pub fn new(name: String, floor_y: f64, walls: Vec<Wall3d>)
        -> Result<Self, String>;
    pub fn name(&self) -> &str;
    pub fn floor_y(&self) -> f64;
    pub fn walls(&self) -> &[Wall3d];
}
```

It contains only name, floor height and wall boxes. There is no navigation mesh,
waypoint graph, cover annotation or dynamic state. Spatial reasoning and any
pathfinding are policy-private.

## Profiles

Profiles live in `server/agents/configs/*.json`, reject unknown fields, require
every field and are validated before use. The schema types are:

```rust
pub struct AgentProfile {
    pub name: String,
    pub perception: PerceptionProfile,
    pub mechanical: MechanicalProfile,
    pub policy: PolicyProfile,
}

pub struct PerceptionProfile {
    pub detection_delay_s: f64,
    pub miss_probability: f64,
    pub position_noise_m: f64,
    pub angle_noise_deg: f64,
}

pub struct MechanicalProfile {
    pub decision_hz: f64,
    pub action_delay_s: f64,
    pub turn_speed_deg_s: f64,
    pub aim_error_deg: f64,
    pub fire_tolerance_deg: f64,
    pub weapon_compensation: f64,
}

pub struct PolicyProfile {
    pub engage_range_m: f64,
    pub objective_stop_radius_m: f64,
    pub fire: bool,
    pub ads: bool,
    pub sprint: bool,
}
```

`decision_hz` is the runner's policy/mechanical decision rate. `act` itself takes
the effective decision `tick_hz`; it does not schedule core ticks internally.

## Determinism and ownership

- Perception and mechanics use independent deterministic RNG streams derived from
  the match seed, roster index and layer tag. One agent's layer draws do not
  perturb another agent's stream.
- All input comes from the per-agent `Observation`, layer state and static
  `MapGeometry`.
- Profiles may be replaced at runtime through validated pipeline setters. The
  next `SyntheticObservation` contains the new values. Implicit file hot reload is
  not allowed because it would make runs non-reproducible.
- Replays store raw core observations and resulting actions, not
  `SyntheticObservation`, `Decision` or sampled agent errors. Replay verification
  resimulates recorded actions and does not rerun policies.
- A custom policy or runner must preserve deterministic ordering and must not read
  `WorldState`, core `Agent` fields or the provider directly.

## Changing this contract

Keep agent-internal types in `server/agents` or a separate consumer crate. Do not
add them to `shared/contract` unless a future client transport genuinely needs
them. Update this document and `docs/guides/agent-guide.md` when policy input,
decision output, profile schema or lifecycle changes.
