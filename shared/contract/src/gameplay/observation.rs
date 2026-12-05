//! Player-legal observation views.
use super::PrivateAgentState;
use crate::motion::HitPose;
use serde::{Deserialize, Serialize};

/// Schema version of the player-legal observation.
pub const OBSERVATION_VERSION: u16 = 13;

/// Everything the controlled agent knows about itself, equivalent to its HUD.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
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

/// A visible agent. Hidden state (hp, shield, velocity) is deliberately absent.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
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

/// Coarse auditory cue: sector and distance band, no exact position.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SoundCue {
    pub sector: u8,
    /// World-relative elevation band; `0` is the lowest band.
    pub elevation: u8,
    pub distance_ratio: f64,
    pub through_wall: bool,
}

/// Single player-legal observation shared by humans, bots and policies.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Observation {
    pub version: u16,
    pub tick: u64,
    pub me: SelfView,
    pub teammates: Vec<ContactView>,
    pub enemies: Vec<ContactView>,
    pub sounds: Vec<SoundCue>,
    pub objective: ObjectiveView,
}
