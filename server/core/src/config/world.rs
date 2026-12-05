//! Match, map and world config validation.
use super::ConfigError;
use std::path::Path;

pub use sim_contract::match_config::*;

pub fn validate_map(map: &Map3d, path: &Path) -> Result<(), ConfigError> {
    for wall in &map.walls {
        let ok =
            wall.min[0] < wall.max[0] && wall.min[1] < wall.max[1] && wall.min[2] < wall.max[2];
        if !ok {
            return Err(ConfigError::Invalid {
                path: path.to_path_buf(),
                reason: "wall min must be lower than max".to_string(),
            });
        }
    }
    Ok(())
}
