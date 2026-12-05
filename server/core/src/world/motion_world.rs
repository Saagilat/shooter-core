//! Read-only world view exposed to the motion provider.
use crate::config::Map3d;
use glam::DVec3;
use sim_contract::{MotionWorld, Surface, WorldHit};

pub struct MatchWorld {
    floor_y: f64,
    walls: Vec<[f64; 6]>,
}

impl MatchWorld {
    pub fn from_map(map: &Map3d) -> Self {
        Self {
            floor_y: map.floor_y,
            walls: map
                .walls
                .iter()
                .map(|wall| {
                    [
                        wall.min[0],
                        wall.min[1],
                        wall.min[2],
                        wall.max[0],
                        wall.max[1],
                        wall.max[2],
                    ]
                })
                .collect(),
        }
    }
}

impl MotionWorld for MatchWorld {
    fn ground(&self, at: DVec3) -> WorldHit {
        WorldHit {
            point: DVec3::new(at.x, self.floor_y, at.z),
            normal: DVec3::Y,
            distance: (at.y - self.floor_y).abs(),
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
        let direction = direction.normalize_or_zero();
        if direction.length_squared() < 1e-12 {
            return None;
        }
        let radius = radius_m.max(0.0);
        if radius <= 1e-12 {
            let mut best = floor_ray(self.floor_y, origin, direction, max_distance);
            for wall in &self.walls {
                if let Some((distance, normal)) = ray_aabb(origin, direction, wall) {
                    if distance > max_distance {
                        continue;
                    }
                    if best.is_none_or(|hit| distance < hit.distance) {
                        best = Some(WorldHit {
                            point: origin + direction * distance,
                            normal,
                            distance,
                            surface: Surface::Other,
                        });
                    }
                }
            }
            return best;
        }
        let mut best = floor_sphere(self.floor_y, origin, radius, direction, max_distance);
        for wall in &self.walls {
            if let Some((distance, normal)) = sphere_aabb(origin, radius, direction, wall) {
                if distance > max_distance {
                    continue;
                }
                if best.is_none_or(|hit| distance < hit.distance) {
                    best = Some(WorldHit {
                        point: origin + direction * distance - normal * radius,
                        normal,
                        distance,
                        surface: Surface::Other,
                    });
                }
            }
        }
        best
    }
}

fn floor_ray(floor_y: f64, origin: DVec3, direction: DVec3, max_distance: f64) -> Option<WorldHit> {
    if direction.y.abs() < 1e-12 {
        return None;
    }
    let distance = (floor_y - origin.y) / direction.y;
    if !distance.is_finite() || distance < 0.0 || distance > max_distance {
        return None;
    }
    Some(WorldHit {
        point: origin + direction * distance,
        normal: if direction.y < 0.0 {
            DVec3::Y
        } else {
            -DVec3::Y
        },
        distance,
        surface: Surface::Floor,
    })
}

fn floor_sphere(
    floor_y: f64,
    center: DVec3,
    radius: f64,
    direction: DVec3,
    max_distance: f64,
) -> Option<WorldHit> {
    let bottom = center.y - radius;
    let distance = if bottom <= floor_y {
        0.0
    } else if direction.y < -1e-12 {
        (bottom - floor_y) / -direction.y
    } else {
        return None;
    };
    if !distance.is_finite() || distance > max_distance {
        return None;
    }
    Some(WorldHit {
        point: DVec3::new(
            center.x + direction.x * distance,
            floor_y,
            center.z + direction.z * distance,
        ),
        normal: DVec3::Y,
        distance,
        surface: Surface::Floor,
    })
}

fn sphere_aabb(
    center: DVec3,
    radius: f64,
    direction: DVec3,
    wall: &[f64; 6],
) -> Option<(f64, DVec3)> {
    let inflated = [
        wall[0] - radius,
        wall[1] - radius,
        wall[2] - radius,
        wall[3] + radius,
        wall[4] + radius,
        wall[5] + radius,
    ];
    ray_aabb(center, direction, &inflated)
}

fn ray_aabb(origin: DVec3, direction: DVec3, wall: &[f64; 6]) -> Option<(f64, DVec3)> {
    let min = DVec3::new(wall[0], wall[1], wall[2]);
    let max = DVec3::new(wall[3], wall[4], wall[5]);
    let mut near = f64::NEG_INFINITY;
    let mut far = f64::INFINITY;
    let mut normal = DVec3::ZERO;
    for axis in 0..3 {
        let origin = origin[axis];
        let direction = direction[axis];
        if direction.abs() < 1e-12 {
            if origin < min[axis] || origin > max[axis] {
                return None;
            }
            continue;
        }
        let mut t1 = (min[axis] - origin) / direction;
        let mut t2 = (max[axis] - origin) / direction;
        let mut axis_normal = -DVec3::AXES[axis];
        if t1 > t2 {
            std::mem::swap(&mut t1, &mut t2);
            axis_normal = DVec3::AXES[axis];
        }
        if t1 > near {
            near = t1;
            normal = axis_normal;
        }
        far = far.min(t2);
        if near > far {
            return None;
        }
    }
    if far < 0.0 {
        return None;
    }
    Some((near.max(0.0), normal))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{Map3d, Wall3d};

    fn world() -> MatchWorld {
        MatchWorld::from_map(&Map3d {
            name: "test".to_string(),
            floor_y: 0.0,
            walls: vec![Wall3d {
                min: [1.0, 0.0, -1.0],
                max: [2.0, 2.0, 1.0],
            }],
            spawns: Vec::new(),
        })
    }

    #[test]
    fn cast_hits_floor() {
        let hit = world()
            .cast(DVec3::new(0.0, 5.0, 0.0), -DVec3::Y, 10.0, 0.0)
            .expect("floor hit");
        assert_eq!(hit.surface, Surface::Floor);
        assert!((hit.distance - 5.0).abs() < 1e-9);
        assert!((hit.point.y - 0.0).abs() < 1e-9);
    }

    #[test]
    fn cast_hits_wall_without_floor() {
        let hit = world()
            .cast(DVec3::new(0.0, 1.0, 0.0), DVec3::X, 10.0, 0.0)
            .expect("wall hit");
        assert_eq!(hit.surface, Surface::Other);
        assert!((hit.distance - 1.0).abs() < 1e-9);
        assert_eq!(hit.normal, -DVec3::X);
    }

    #[test]
    fn sphere_cast_stops_before_wall() {
        let hit = world()
            .cast(DVec3::new(0.0, 1.0, 0.0), DVec3::X, 10.0, 0.25)
            .expect("wall hit");
        assert!((hit.distance - 0.75).abs() < 1e-9);
        assert!((hit.point.x - 1.0).abs() < 1e-9);
    }

    #[test]
    fn sphere_cast_hits_floor() {
        let hit = world()
            .cast(DVec3::new(0.0, 1.0, 0.0), -DVec3::Y, 10.0, 0.5)
            .expect("floor hit");
        assert!((hit.distance - 0.5).abs() < 1e-9);
        assert!((hit.point.y - 0.0).abs() < 1e-9);
    }
}
