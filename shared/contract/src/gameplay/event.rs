//! Gameplay events shared with replay, metrics and clients.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Event {
    pub tick: u64,
    pub seq: u32,
    pub kind: EventKind,
}
