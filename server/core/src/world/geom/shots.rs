//! Hitscan resolution against walls and posed hit parts.
use super::{Shot, ShotKind, Wall};
use glam::DVec3;
use parry3d_f64::math::Pose;
use parry3d_f64::query::{Ray, RayCast};
use parry3d_f64::shape::{Ball, Capsule, Cuboid, RoundShape};
use sim_contract::{HitPose, PartPose};

#[derive(Debug, Clone)]
pub struct TargetBody {
    pub pose: HitPose,
    pub alive: bool,
}

impl TargetBody {
    pub fn from_pose(pose: HitPose) -> Self {
        Self { pose, alive: true }
    }
}

#[derive(Debug, Clone)]
pub struct TargetShot {
    pub shot: Shot,
    pub victim: Option<usize>,
}

pub fn resolve_targets(
    origin: DVec3,
    direction: DVec3,
    max_distance: f64,
    walls: &[Wall],
    targets: &[TargetBody],
    exclude_agent: Option<usize>,
) -> TargetShot {
    let ray = Ray::new(origin, direction);
    let mut best = Shot {
        kind: ShotKind::Miss,
        part: None,
        distance: max_distance,
        point: origin + direction * max_distance,
    };
    let mut victim = None;

    for wall in walls {
        if let Some(toi) = wall.shape.cast_ray(&wall.pose, &ray, max_distance, true) {
            if toi < best.distance {
                best = Shot {
                    kind: ShotKind::Wall,
                    part: None,
                    distance: toi,
                    point: origin + direction * toi,
                };
            }
        }
    }

    for (index, target) in targets.iter().enumerate() {
        if Some(index) == exclude_agent || !target.alive {
            continue;
        }
        if let Some((part, toi)) = hit_target(&ray, &target.pose, best.distance) {
            if toi < best.distance {
                best = Shot {
                    kind: ShotKind::Hit,
                    part,
                    distance: toi,
                    point: origin + direction * toi,
                };
                victim = Some(index);
            }
        }
    }

    TargetShot { shot: best, victim }
}

fn hit_target(ray: &Ray, pose: &HitPose, max_distance: f64) -> Option<(Option<String>, f64)> {
    let identity = Pose::translation(0.0, 0.0, 0.0);
    let mut best: Option<(Option<String>, f64)> = None;

    for part in &pose.parts {
        let toi = match &part.shape {
            PartPose::Capsule(capsule) => Capsule::new(capsule.a, capsule.b, capsule.radius_m)
                .cast_ray(&identity, ray, max_distance, true),
            PartPose::RoundBox(round_box) => {
                let shape = RoundShape {
                    inner_shape: Cuboid::new(round_box.half),
                    border_radius: round_box.radius_m,
                };
                let local = Pose::from_parts(round_box.center, round_box.rotation);
                shape.cast_ray(&local, ray, max_distance, true)
            }
            PartPose::Sphere(sphere) => {
                let shape = Ball::new(sphere.radius_m);
                let local = Pose::translation(sphere.center.x, sphere.center.y, sphere.center.z);
                shape.cast_ray(&local, ray, max_distance, true)
            }
        };
        if let Some(toi) = toi {
            if best.as_ref().is_none_or(|(_, current)| toi < *current) {
                best = Some((Some(part.part_name.to_string()), toi));
            }
        }
    }

    best
}

/// First wall point on the segment `start -> end`, if any.
///
/// Used for the weapon barrel so a shot is blocked when the barrel itself is
/// inside or crosses a wall, regardless of the eye position.
pub fn segment_blocked(start: DVec3, end: DVec3, walls: &[Wall]) -> Option<DVec3> {
    let delta = end - start;
    let length = delta.length();
    if length < 1e-9 {
        return None;
    }
    let ray = Ray::new(start, delta / length);
    let mut best: Option<(f64, DVec3)> = None;
    for wall in walls {
        if let Some(toi) = wall.shape.cast_ray(&wall.pose, &ray, length, true) {
            if toi <= length + 1e-6 {
                let distance = toi.max(0.0);
                if best.is_none_or(|(current, _)| distance < current) {
                    best = Some((distance, start + ray.dir * distance));
                }
            }
        }
    }
    best.map(|(_, point)| point)
}
