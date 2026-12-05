//! Rules, weapons and sights.
use serde::Deserialize;
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RulesConfig {
    pub fov_deg: f64,
    pub hp: f64,
    pub shield: f64,
    pub friendly_fire_multiplier: f64,
    pub round_time_cap_s: f64,
    pub regen_per_s: f64,
    pub regen_delay_s: f64,
    pub weapon_follow_hip_hz: f64,
    pub weapon_follow_ads_hz: f64,
    pub sway_slow_mrad: f64,
    pub sway_slow_tau_s: f64,
    pub sway_fast_mrad: f64,
    pub sway_fast_tau_s: f64,
    pub sway_ads_multiplier: f64,
    pub recoil_reset_s: f64,
    /// Additional sway in mrad per m/s of speed, scaled by `speed_penalty_ref_m`.
    pub hip_move_penalty_mrad_per_mps: f64,
    /// Additional sway in mrad per m/s of speed in ADS.
    pub ads_move_penalty_mrad_per_mps: f64,
    /// Reference speed for the movement sway penalty.
    pub speed_penalty_ref_m: f64,
    /// Sway multiplier when fully crouched.
    pub crouch_sway_multiplier: f64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WeaponConfig {
    pub base_dmg: f64,
    pub damage_classes: BTreeMap<String, f64>,
    /// Baseline multiplier for classes not listed in `damage_classes`.
    pub default_multiplier: f64,
    pub rpm: f64,
    pub mag: u32,
    pub reload_s: f64,
    pub falloff: Vec<[f64; 2]>,
    pub sway_scale: f64,
    pub recoil_pattern: Vec<[f64; 2]>,
    pub recoil_recovery_delay_s: f64,
    pub recoil_recovery_mrad_per_s: f64,
    pub ads_recoil_multiplier: f64,
    pub sights: Vec<String>,
}

impl WeaponConfig {
    /// Damage multiplier for a semantic class; unlisted classes use the
    /// weapon's baseline multiplier.
    pub fn damage_multiplier(&self, class: &str) -> f64 {
        self.damage_classes
            .get(class)
            .copied()
            .unwrap_or(self.default_multiplier)
    }

    /// Piecewise-linear damage multiplier by distance. Distances are metres.
    pub fn falloff_multiplier(&self, distance_m: f64) -> f64 {
        let Some(first) = self.falloff.first() else {
            return 1.0;
        };
        if distance_m <= first[0] {
            return first[1];
        }
        for pair in self.falloff.windows(2) {
            let [left, right] = [pair[0], pair[1]];
            if distance_m <= right[0] {
                let span = (right[0] - left[0]).max(1e-9);
                let t = ((distance_m - left[0]) / span).clamp(0.0, 1.0);
                return left[1] + (right[1] - left[1]) * t;
            }
        }
        self.falloff.last().map_or(1.0, |point| point[1])
    }
}

pub type WeaponTable = HashMap<String, WeaponConfig>;

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SightConfig {
    /// Eye FOV multiplier in ADS.
    pub fov_scale: f64,
    /// Raise and lower time in seconds.
    pub ads_time_s: f64,
    /// Multiplier on the weapon sway scale in ADS.
    pub sway_multiplier: f64,
    /// Multiplier on the weapon recoil in ADS.
    pub recoil_multiplier: f64,
}

impl SightConfig {
    /// Magnification proxy used by observation and zoom-aware turn.
    pub fn zoom(&self) -> f64 {
        1.0 / self.fov_scale.max(1e-6)
    }
}

pub type SightTable = HashMap<String, SightConfig>;
