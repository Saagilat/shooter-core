# Replay contract

Audience: anyone reading or writing replay files, or implementing the viewer.

A replay is a binary `postcard` file with meta, validated actions per simulation
tick, snapshots, events and optional player-legal observations. `Replay::verify`
re-simulates the actions and compares the result. The viewer never re-simulates.

## Replay

<!-- contract: server/core/src/replay.rs#Replay -->
```rust
pub struct Replay {
    pub meta: ReplayMeta,
    pub actions: Vec<ActionFrame>,
    pub snapshots: Vec<Snapshot>,
    pub observations: Vec<ObservationFrame>,
    pub events: Vec<Event>,
}
```
<!-- /contract -->

<!-- contract: server/core/src/replay.rs#ActionFrame -->
```rust
pub struct ActionFrame {
    pub tick: u64,
    pub actions: Vec<ActionPacket>,
}
```
<!-- /contract -->

<!-- contract: server/core/src/replay.rs#ObservationFrame -->
```rust
pub struct ObservationFrame {
    pub tick: u64,
    pub agent: usize,
    pub observation: Observation,
}
```
<!-- /contract -->

## Meta and snapshots

<!-- contract: shared/contract/src/replay/meta.rs#ReplayMeta -->
```rust
pub struct ReplayMeta {
    pub version: u32,
    pub core_version: String,
    pub name: String,
    /// Character rig id and hit-pose contract version.
    pub character: String,
    pub pose_version: u32,
    /// Provider identity per character; a match may mix providers.
    pub providers: BTreeMap<String, ProviderIdentity>,
    pub seed: u64,
    pub config_path: String,
    pub config_hash: String,
    pub map_name: String,
    pub tick_hz: f64,
    pub noise_model: bool,
}
```
<!-- /contract -->

<!-- contract: shared/contract/src/replay/snapshot.rs#Snapshot -->
```rust
pub struct Snapshot {
    pub tick: u64,
    pub time: f64,
    pub hold: [f64; 2],
    pub winner: Option<u8>,
    pub finished: bool,
    pub agents: Vec<AgentSnapshot>,
}
```
<!-- /contract -->

<!-- contract: shared/contract/src/replay/snapshot.rs#AgentSnapshot -->
```rust
pub struct AgentSnapshot {
    pub state: PrivateAgentState,
    pub character: String,
    /// Provider-owned motion state: body yaw, turn, gait and foot plants.
    pub motion: MotionState,
    pub weapon_yaw: f64,
    pub weapon_pitch: f64,
    pub ads_amount: f64,
}
```
<!-- /contract -->

Meta stores the seed, versions, config path/hash, map and roster. The config hash
covers every participating JSON file and character package, so a byte change
requires a new run.

Snapshots store world state and opaque provider motion bytes. The viewer rebuilds
hit parts from the snapshot and config with the same provider; hit parts are not
stored separately. Events are defined in
`docs/architecture/contracts/gameplay-protocol.md`.

Replays and metrics reports live under `var/replays/` and are never committed.
Current files use `.replay`; the viewer still reads legacy `.bin` recordings.
