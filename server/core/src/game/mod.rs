//! Deterministic headless match with movement, shooting and a round timer.
mod access;
mod agent;
mod events;
mod lifecycle;
mod load;
mod motion;
mod observe;
mod probe;
mod round;
mod separation;
mod sound;
mod spawn;
mod step;
mod zone;

pub use agent::Agent;
pub use spawn::CharacterSpec;

use crate::config::{
    BodyPlan, DroneConfig, Heals, MovementConfig, RulesConfig, SightConfig, SoundConfig,
    WeaponConfig,
};
use crate::protocol::Event;
use crate::world::{geom::Wall, motion_world::MatchWorld};
use glam::DVec3;
use sim_contract::{HitBodySpec, MotionEvent};

fn agent_salt(index: usize) -> u64 {
    (index as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15)
}

pub struct Match {
    pub name: String,
    pub agents: Vec<Agent>,
    pub events: Vec<Event>,
    round_time_s: f64,
    fov_deg: f64,
    max_distance_m: f64,
    seed: u64,
    config_path: String,
    config_hash: String,
    map_name: String,
    map_bounds: [f64; 4],
    tick_hz: f64,
    character: String,
    point: DVec3,
    point_radius_m: f64,
    hold_time_s: f64,
    pub(crate) hold: [f64; 2],
    zone: zone::ZoneState,
    time: f64,
    tick: u64,
    event_seq: u32,
    pub(crate) shots: u32,
    pub(crate) hits: u32,
    deaths: u32,
    pub(crate) winner: Option<u8>,
    reason: &'static str,
    pub(crate) finished: bool,
    characters: std::collections::BTreeMap<String, CharacterSpec>,
    pub(crate) rules: RulesConfig,
    pub(crate) weapon: WeaponConfig,
    pub(crate) weapon_name: String,
    pub(crate) sight: SightConfig,
    pub(crate) sight_name: String,
    pub(crate) movement: MovementConfig,
    pub(crate) heals: Heals,
    pub(crate) drone: DroneConfig,
    pub(crate) sound: SoundConfig,
    pub(crate) walls: Vec<Wall>,
    motion_world: MatchWorld,
    motion_events: Vec<Vec<MotionEvent>>,
    pub(crate) recorder: crate::replay::Recorder,
    pub(crate) recording: bool,
    initial_agents: Vec<Agent>,
}

impl Match {
    pub fn tick_hz(&self) -> f64 {
        self.tick_hz
    }

    pub fn dt(&self) -> f64 {
        1.0 / self.tick_hz
    }

    pub fn character(&self) -> &str {
        &self.character
    }

    pub(crate) fn character_at(&self, index: usize) -> &CharacterSpec {
        let id = &self.agents[index].character;
        self.characters
            .get(id)
            .or_else(|| self.characters.values().next())
            .expect("match has at least one character")
    }

    pub(crate) fn hit_parts_at(&self, index: usize) -> &HitBodySpec {
        &self.character_at(index).hit_parts
    }

    pub(crate) fn body_at(&self, index: usize) -> &BodyPlan {
        &self.character_at(index).body
    }

    pub(crate) fn default_body(&self) -> &BodyPlan {
        &self
            .characters
            .values()
            .next()
            .expect("match has at least one character")
            .body
    }

    pub fn provider_identities(
        &self,
    ) -> std::collections::BTreeMap<String, crate::config::ProviderIdentity> {
        self.characters
            .iter()
            .map(|(id, spec)| {
                (
                    id.clone(),
                    crate::config::ProviderIdentity {
                        id: spec.provider_id.clone(),
                        version: spec.provider_version,
                    },
                )
            })
            .collect()
    }

    /// Provider-owned debug JSON for tests, metrics and diagnostics.
    pub(crate) fn hit_pose(&self, agent: &Agent) -> sim_contract::HitPose {
        self.characters
            .get(&agent.character)
            .expect("agent character was validated")
            .provider
            .pose(&agent.motion)
    }
}
