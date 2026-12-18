//! 3D geometry helpers built on parry3d-f64.
use glam::DVec3;
use parry3d_f64::math::Pose;
use parry3d_f64::query::{Ray, RayCast};
use parry3d_f64::shape::Cuboid;
use sim_contract::{HitPose, PartPose};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShotKind {
    Hit,
    Wall,
    Miss,
}

impl ShotKind {
    pub fn as_str(self) -> &'static str {
        match self {
            ShotKind::Hit => "HIT",
            ShotKind::Wall => "WALL",
            ShotKind::Miss => "MISS",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Shot {
    pub kind: ShotKind,
    pub part: Option<String>,
    pub distance: f64,
    pub point: DVec3,
}

pub struct Wall {
    shape: Cuboid,
    pose: Pose,
}

pub fn forward(yaw_deg: f64, pitch_deg: f64) -> DVec3 {
    let yaw = yaw_deg.to_radians();
    let pitch = pitch_deg.to_radians();
    DVec3::new(
        pitch.cos() * yaw.sin(),
        pitch.sin(),
        pitch.cos() * yaw.cos(),
    )
}

pub fn vec3(values: [f64; 3]) -> DVec3 {
    DVec3::new(values[0], values[1], values[2])
}

pub fn angles_to(origin: DVec3, target: DVec3) -> (f64, f64) {
    let delta = target - origin;
    let horizontal = (delta.x * delta.x + delta.z * delta.z).sqrt();
    let yaw = delta.x.atan2(delta.z).to_degrees().rem_euclid(360.0);
    let pitch = delta.y.atan2(horizontal).to_degrees();
    (yaw, pitch)
}

pub fn line_blocked(origin: DVec3, target: DVec3, walls: &[Wall]) -> bool {
    let delta = target - origin;
    let distance = delta.length();
    if distance < 1e-6 {
        return false;
    }
    let ray = Ray::new(origin, delta / distance);
    walls.iter().any(|wall| {
        wall.shape
            .cast_ray(&wall.pose, &ray, distance, true)
            .is_some_and(|toi| toi < distance - 1e-6)
    })
}

pub fn part_center(pose: &HitPose, name: &str) -> Option<DVec3> {
    pose.parts
        .iter()
        .find(|part| part.part_name == name)
        .map(|part| match part.shape {
            PartPose::Capsule(capsule) => (capsule.a + capsule.b) * 0.5,
            PartPose::RoundBox(round_box) => round_box.center,
            PartPose::Sphere(sphere) => sphere.center,
        })
}

pub fn visible(origin: DVec3, target: DVec3, yaw_deg: f64, fov_deg: f64, walls: &[Wall]) -> bool {
    visible_with_forward(origin, target, forward(yaw_deg, 0.0), fov_deg, walls)
}

pub(crate) fn visible_with_forward(
    origin: DVec3,
    target: DVec3,
    forward: DVec3,
    fov_deg: f64,
    walls: &[Wall],
) -> bool {
    let delta = target - origin;
    let distance = delta.length();
    if distance < 1e-6 {
        return true;
    }
    let dir = delta / distance;
    if forward.dot(dir).clamp(-1.0, 1.0).acos().to_degrees() > fov_deg * 0.5 {
        return false;
    }
    let ray = Ray::new(origin, dir);
    for wall in walls {
        if let Some(toi) = wall.shape.cast_ray(&wall.pose, &ray, distance, true) {
            if toi < distance - 1e-6 {
                return false;
            }
        }
    }
    true
}

mod collision;
mod shots;

pub use collision::*;
pub use shots::*;
