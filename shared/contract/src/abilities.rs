//! Heals, sound and drone configs.
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Heals {
    pub instant: InstantHeal,
    pub stream: StreamHeal,
    pub burst: BurstHeal,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InstantHeal {
    pub count: u32,
    pub cast_s: f64,
    pub hp: f64,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StreamHeal {
    pub count: u32,
    pub hp_per_s: f64,
    pub pool_hp: f64,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BurstHeal {
    pub count: u32,
    pub cast_s: f64,
    pub shield: f64,
    pub hp: f64,
    pub hp_over_s: f64,
    pub shield_time_s: f64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SoundConfig {
    pub sectors: u8,
    pub elevation_bands: u8,
    pub elevation_limit_deg: f64,
    pub latency_s: f64,
    pub through_wall_multiplier: f64,
    pub min_speed_mps: f64,
    pub radius_m: SoundRadius,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SoundRadius {
    pub walk: f64,
    pub strafe: f64,
    pub sprint: f64,
    pub crouch: f64,
    pub reload: f64,
    pub heal: f64,
    pub drone: f64,
    pub sneak: f64,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DroneConfig {
    pub cast_s: f64,
    pub call_cost_pool_s: f64,
    pub offset_m: f64,
    pub base_cap_s: f64,
    pub sprint_cap_s: f64,
    pub regen_s_per_s: DroneRegen,
    pub idle_decay_after_s: f64,
    pub idle_decay_s_per_s: f64,
    pub can_shoot_while_feed: bool,
    pub audible_radius_m: f64,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DroneRegen {
    pub stand: f64,
    pub walk: f64,
    pub sprint: f64,
}
