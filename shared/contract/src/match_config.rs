//! Match, map and world configs.
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RangeConfig {
    pub name: String,
    pub map: String,
    pub character: String,
    pub rules: String,
    pub weapons: String,
    pub weapon: String,
    pub max_distance_m: f64,
    /// Core-owned body contract. Its values must match the hitbox package.
    pub body: String,
    pub shooter: Spawn3d,
    pub target: Spawn3d,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Spawn3d {
    pub pos: [f64; 3],
    pub yaw: f64,
    pub pitch: f64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Map3d {
    pub name: String,
    pub floor_y: f64,
    pub walls: Vec<Wall3d>,
    #[serde(default)]
    pub spawns: Vec<MapSpawn>,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wall3d {
    pub min: [f64; 3],
    pub max: [f64; 3],
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum VictoryMode {
    ObjectiveTimer,
    ChargeZoneShrink,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChargeConfig {
    pub radius_m: f64,
    pub per_s: f64,
    pub cap: f64,
    pub min_shield: f64,
    #[serde(default)]
    pub split_among_full: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShrinkConfig {
    pub start_after_s: f64,
    pub shrink_time_s: f64,
    pub start_radius_m: f64,
    pub end_radius_m: f64,
    pub damage_per_s: [f64; 2],
    pub after_shrink_growth_per_s: f64,
    pub damage_targets: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArenaConfig {
    pub name: String,
    pub map: String,
    pub world: String,
    pub weapon: String,
    pub sight: String,
    pub max_distance_m: f64,
    pub round_time_s: f64,
    pub seed: u64,
    /// Simulation rate in ticks per second.
    pub tick_hz: f64,
    /// Character rig id; one character per match for now.
    pub character: String,
    pub point: [f64; 3],
    pub point_radius_m: f64,
    pub hold_time_s: f64,
    pub victory: VictoryMode,
    #[serde(default)]
    pub charge: Option<ChargeConfig>,
    #[serde(default)]
    pub shrink: Option<ShrinkConfig>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorldConfig {
    pub rules: String,
    pub weapons: String,
    pub sights: String,
    pub movement: String,
    pub heals: String,
    pub drone: String,
    pub sound: String,
    pub characters: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MapSpawn {
    pub team: u8,
    /// Stable team-local player slot; array order is used when omitted.
    #[serde(default)]
    pub slot: Option<u32>,
    pub pos: [f64; 3],
    pub yaw: f64,
    pub pitch: f64,
    /// Character override for this spawn; falls back to the scenario default.
    #[serde(default)]
    pub character: Option<String>,
}
