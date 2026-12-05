//! Movement, stance and lean configs.
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MovementConfig {
    pub exponential: ExponentialConfig,
    pub speeds_mps: Speeds,
    pub diagonal_normalized: bool,
    pub sprint_requires_forward: bool,
    pub ads_multiplier: f64,
    pub stance: StanceConfig,
    /// Speed below which the agent is considered idle, metres per second.
    pub idle_speed_mps: f64,
    pub lean: LeanConfig,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StanceConfig {
    /// Movement speed multiplier when fully crouched.
    pub speed_factor: f64,
    pub enter_s: f64,
    pub exit_s: f64,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LeanConfig {
    pub speed_factor: f64,
    pub can_shoot: bool,
    pub enter_s: f64,
    pub exit_s: f64,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExponentialConfig {
    pub k_accel: f64,
    pub k_decel: f64,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Speeds {
    pub walk: f64,
    pub strafe: f64,
    pub back: f64,
    pub sprint: f64,
    pub sneak: f64,
}
