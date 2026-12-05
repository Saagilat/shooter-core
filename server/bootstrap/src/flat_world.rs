//! Deterministic flat world used by tools and load-time pose validation.
use glam::DVec3;
use sim_contract::{MotionWorld, Surface, WorldHit};

pub struct FlatWorld;

impl MotionWorld for FlatWorld {
    fn ground(&self, at: DVec3) -> WorldHit {
        WorldHit {
            point: DVec3::new(at.x, 0.0, at.z),
            normal: DVec3::Y,
            distance: at.y.abs(),
            surface: Surface::Floor,
        }
    }

    fn cast(
        &self,
        origin: DVec3,
        direction: DVec3,
        max_distance: f64,
        radius_m: f64,
    ) -> Option<WorldHit> {
        if radius_m <= 1e-12 {
            return None;
        }
        let direction = direction.normalize_or_zero();
        if direction.length_squared() < 1e-12 {
            return None;
        }
        let bottom = origin.y - radius_m.max(0.0);
        let distance = if bottom <= 0.0 {
            0.0
        } else if direction.y < -1e-12 {
            bottom / -direction.y
        } else {
            return None;
        };
        if distance > max_distance {
            return None;
        }
        Some(WorldHit {
            point: DVec3::new(
                origin.x + direction.x * distance,
                0.0,
                origin.z + direction.z * distance,
            ),
            normal: DVec3::Y,
            distance,
            surface: Surface::Floor,
        })
    }
}
