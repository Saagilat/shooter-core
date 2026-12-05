//! Rules, weapons and sights validation.
use super::ConfigError;
use std::path::Path;

pub use sim_contract::combat::*;

pub fn validate_weapon(name: &str, weapon: &WeaponConfig, path: &Path) -> Result<(), ConfigError> {
    let mut reason = None;
    if !(weapon.base_dmg >= 0.0
        && weapon.default_multiplier.is_finite()
        && weapon.default_multiplier >= 0.0
        && weapon
            .damage_classes
            .values()
            .all(|value| value.is_finite() && *value >= 0.0)
        && weapon.rpm > 0.0
        && weapon.mag > 0
        && weapon.reload_s >= 0.0)
    {
        reason = Some(format!("weapon {name} has invalid base values"));
    }
    if weapon.falloff.is_empty() {
        reason = Some(format!("weapon {name} has empty falloff"));
    }
    let mut previous = f64::NEG_INFINITY;
    for point in &weapon.falloff {
        if !point[0].is_finite() || !point[1].is_finite() || point[0] < 0.0 || point[1] < 0.0 {
            reason = Some(format!("weapon {name} has invalid falloff values"));
            break;
        }
        if point[0] <= previous {
            reason = Some(format!("weapon {name} falloff distances must increase"));
            break;
        }
        previous = point[0];
    }
    if weapon.recoil_pattern.is_empty() {
        reason = Some(format!("weapon {name} has an empty recoil pattern"));
    }
    for point in &weapon.recoil_pattern {
        if !point[0].is_finite() || !point[1].is_finite() {
            reason = Some(format!("weapon {name} has invalid recoil values"));
            break;
        }
    }
    if !(weapon.sway_scale.is_finite()
        && weapon.sway_scale >= 0.0
        && weapon.recoil_recovery_delay_s.is_finite()
        && weapon.recoil_recovery_delay_s >= 0.0
        && weapon.recoil_recovery_mrad_per_s.is_finite()
        && weapon.recoil_recovery_mrad_per_s >= 0.0
        && weapon.ads_recoil_multiplier.is_finite()
        && weapon.ads_recoil_multiplier >= 0.0)
    {
        reason = Some(format!("weapon {name} has invalid aim values"));
    }
    if weapon.sights.is_empty() {
        reason = Some(format!("weapon {name} has no compatible sights"));
    }
    match reason {
        Some(reason) => Err(ConfigError::Invalid {
            path: path.to_path_buf(),
            reason,
        }),
        None => Ok(()),
    }
}

pub fn validate_sight(name: &str, sight: &SightConfig, path: &Path) -> Result<(), ConfigError> {
    let ok = sight.fov_scale.is_finite()
        && sight.fov_scale > 0.0
        && sight.fov_scale <= 1.0
        && sight.ads_time_s.is_finite()
        && sight.ads_time_s >= 0.0
        && sight.sway_multiplier.is_finite()
        && sight.sway_multiplier >= 0.0
        && sight.recoil_multiplier.is_finite()
        && sight.recoil_multiplier >= 0.0;
    if ok {
        Ok(())
    } else {
        Err(ConfigError::Invalid {
            path: path.to_path_buf(),
            reason: format!("sight {name} has invalid values"),
        })
    }
}
