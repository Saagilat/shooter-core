//! Movement and stance validation.
use super::ConfigError;
use std::path::Path;

pub use sim_contract::movement::*;

pub fn validate_movement(movement: &MovementConfig, path: &Path) -> Result<(), ConfigError> {
    let speeds = movement.speeds_mps;
    let stance = movement.stance;
    let ok = speeds.walk > 0.0
        && speeds.strafe > 0.0
        && speeds.back > 0.0
        && speeds.sprint > 0.0
        && speeds.sneak >= 0.0
        && (0.0..=1.0).contains(&stance.speed_factor)
        && stance.speed_factor > 0.0
        && stance.enter_s >= 0.0
        && stance.exit_s >= 0.0
        && movement.ads_multiplier > 0.0
        && movement.idle_speed_mps >= 0.0;
    if !ok {
        return Err(ConfigError::Invalid {
            path: path.to_path_buf(),
            reason: "invalid movement or stance values".to_string(),
        });
    }
    Ok(())
}
