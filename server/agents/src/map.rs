//! Static map geometry available to synthetic policies.
use sim_contract::Wall3d;
use std::path::Path;

/// Known static world geometry.
///
/// It intentionally contains no navigation model, dynamic agents or projectile
/// state. Policies decide how to reason over the geometry.
#[derive(Debug, Clone)]
pub struct MapGeometry {
    name: String,
    floor_y: f64,
    walls: Vec<Wall3d>,
}

impl MapGeometry {
    pub fn load(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path)
            .map_err(|error| format!("cannot read map {}: {error}", path.display()))?;
        let map: sim_contract::Map3d = serde_json::from_str(&text)
            .map_err(|error| format!("invalid map {}: {error}", path.display()))?;
        Self::new(map.name, map.floor_y, map.walls)
    }

    pub fn new(name: String, floor_y: f64, walls: Vec<Wall3d>) -> Result<Self, String> {
        if name.trim().is_empty() {
            return Err("map geometry name must not be empty".to_string());
        }
        if !floor_y.is_finite() {
            return Err("map floor_y must be finite".to_string());
        }
        for wall in &walls {
            if !wall
                .min
                .iter()
                .chain(&wall.max)
                .all(|value| value.is_finite())
            {
                return Err("map wall coordinates must be finite".to_string());
            }
            if wall.min[0] >= wall.max[0]
                || wall.min[1] >= wall.max[1]
                || wall.min[2] >= wall.max[2]
            {
                return Err("map wall min must be less than max on every axis".to_string());
            }
        }
        Ok(Self {
            name,
            floor_y,
            walls,
        })
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn floor_y(&self) -> f64 {
        self.floor_y
    }

    pub fn walls(&self) -> &[Wall3d] {
        &self.walls
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(2)
            .expect("sim-agents is inside the workspace")
            .to_path_buf()
    }

    #[test]
    fn loads_only_geometry_from_the_game_map() {
        let map = MapGeometry::load(&root().join("content/maps/arena3d.json")).expect("map loads");
        assert_eq!(map.name(), "arena3d");
        assert_eq!(map.floor_y(), 0.0);
        assert_eq!(map.walls().len(), 6);
    }

    #[test]
    fn invalid_wall_geometry_is_rejected() {
        let wall = Wall3d {
            min: [1.0, 0.0, 0.0],
            max: [0.0, 1.0, 1.0],
        };
        assert!(MapGeometry::new("bad".to_string(), 0.0, vec![wall]).is_err());
    }
}
