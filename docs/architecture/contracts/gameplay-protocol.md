# Gameplay protocol contract

Audience: anyone implementing a controller, a client, or consuming a replay.

`Observation` is the player-legal view. `ActionPacket` is a request. Neither the
full `WorldState` nor hidden enemy state crosses this boundary.

## Observation

Version: `OBSERVATION_VERSION` in `shared/contract/src/gameplay/observation.rs`.

<!-- contract: shared/contract/src/gameplay/observation.rs#Observation -->
```rust
pub struct Observation {
    pub version: u16,
    pub tick: u64,
    pub me: SelfView,
    pub teammates: Vec<ContactView>,
    pub enemies: Vec<ContactView>,
    pub sounds: Vec<SoundCue>,
    pub objective: ObjectiveView,
}
```
<!-- /contract -->

A visible contact carries its `HitPose`; hidden hp/shield/ammo and rays are not
present. `SelfView` is the agent's own HUD. `ContactView` is a visible teammate
or enemy.

<!-- contract: shared/contract/src/gameplay/observation.rs#SelfView -->
```rust
pub struct SelfView {
    pub state: PrivateAgentState,
    /// Own camera position; player-legal self knowledge used by controllers.
    pub cam: [f64; 3],
    pub mag: u32,
    pub zoom: f64,
    pub weapon_offset: [f64; 2],
    pub sway_offset: [f64; 2],
    pub pose: HitPose,
}
```
<!-- /contract -->

<!-- contract: shared/contract/src/gameplay/observation.rs#ContactView -->
```rust
pub struct ContactView {
    pub agent: usize,
    pub team: u8,
    pub pos: [f64; 3],
    pub yaw: f64,
    pub pitch: f64,
    pub alive: bool,
    pub lean: f64,
    pub crouch: bool,
    pub crouch_amount: f64,
    pub drone_active: bool,
    pub drone_pos: [f64; 3],
    pub pose: HitPose,
}
```
<!-- /contract -->

<!-- contract: shared/contract/src/gameplay/observation.rs#ObjectiveView -->
```rust
pub struct ObjectiveView {
    pub point: [f64; 3],
    pub radius_m: f64,
    pub hold: [f64; 2],
    pub round_time_s: f64,
    pub round_time_left: f64,
    pub finished: bool,
    pub winner: Option<u8>,
    pub zone_radius_m: f64,
    pub zone_active: bool,
    pub charge_radius_m: f64,
}
```
<!-- /contract -->

<!-- contract: shared/contract/src/gameplay/observation.rs#SoundCue -->
```rust
pub struct SoundCue {
    pub sector: u8,
    /// World-relative elevation band; `0` is the lowest band.
    pub elevation: u8,
    pub distance_ratio: f64,
    pub through_wall: bool,
}
```
<!-- /contract -->

## Action

An action is an intent for one decision tick. The core validates and sanitizes it;
the packet never mutates state directly.

<!-- contract: shared/contract/src/gameplay/action.rs#ActionPacket -->
```rust
pub struct ActionPacket {
    pub seq: u64,
    pub tick: u64,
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
<!-- /contract -->

<!-- contract: shared/contract/src/gameplay/action.rs#MoveInput -->
```rust
pub struct MoveInput {
    pub forward: f64,
    pub right: f64,
    pub sprint: bool,
    pub sneak: bool,
}
```
<!-- /contract -->

## Events

Events are facts for replay, metrics and the client overlay animator. They are not
part of `HitPose` and are not a provider contract.

<!-- contract: shared/contract/src/gameplay/event.rs#Event -->
```rust
pub struct Event {
    pub tick: u64,
    pub seq: u32,
    pub kind: EventKind,
}
```
<!-- /contract -->

<!-- contract: shared/contract/src/gameplay/event.rs#EventKind -->
```rust
pub enum EventKind {
    RoundStart,
    ReloadStart {
        agent: usize,
    },
    ReloadEnd {
        agent: usize,
    },
    HealStart {
        agent: usize,
        kind: u8,
    },
    HealEnd {
        agent: usize,
        kind: u8,
    },
    DroneCast {
        agent: usize,
    },
    DroneActive {
        agent: usize,
    },
    DroneEnd {
        agent: usize,
    },
    LeanStart {
        agent: usize,
        side: i8,
    },
    LeanEnd {
        agent: usize,
    },
    Ads {
        agent: usize,
        on: bool,
    },
    Sprint {
        agent: usize,
        on: bool,
    },
    Shot {
        from: usize,
    },
    ShotBlocked {
        from: usize,
        at: [f64; 3],
    },
    Hit {
        from: usize,
        to: usize,
        part: String,
        damage: f64,
    },
    ZoneDamage {
        id: usize,
        damage: f64,
    },
    Death {
        id: usize,
        killer: usize,
    },
    RoundEnd {
        winner: Option<u8>,
        reason: String,
    },
}
```
<!-- /contract -->

The core writes events; the client draws effects from them. No effect type belongs
in the core or provider contract.
