//! Wall colliders and body capsule collision queries.
use super::{vec3, Wall};
use crate::config::{BodyGeometry, Map3d, Wall3d};
use glam::DVec3;
use parry3d_f64::math::Pose;
use parry3d_f64::query::contact;
use parry3d_f64::shape::{Capsule, Cuboid};

pub fn build_walls(map: &Map3d) -> Vec<Wall> {
    map.walls
        .iter()
        .map(|wall| {
            let (shape, pose) = wall_collider(wall);
            Wall { shape, pose }
        })
        .collect()
}

pub fn capsule_blocked(feet: DVec3, walls: &[Wall], body: &dyn BodyGeometry) -> bool {
    capsule_blocked_height(feet, walls, body, body.collision().height_m)
}

/// Wall overlap for a body capsule with an explicit height.
pub fn capsule_blocked_height(
    feet: DVec3,
    walls: &[Wall],
    body: &dyn BodyGeometry,
    height_m: f64,
) -> bool {
    let capsule = body_capsule(feet, body, height_m);
    let identity = Pose::translation(0.0, 0.0, 0.0);
    walls.iter().any(|wall| {
        contact(&identity, &capsule, &wall.pose, &wall.shape, 1e-6)
            .ok()
            .flatten()
            .is_some()
    })
}

pub fn body_contact(
    a: DVec3,
    b: DVec3,
    a_body: &dyn BodyGeometry,
    b_body: &dyn BodyGeometry,
) -> Option<(DVec3, f64)> {
    let identity = Pose::translation(0.0, 0.0, 0.0);
    let a_capsule = body_capsule(a, a_body, a_body.collision().height_m);
    let b_capsule = body_capsule(b, b_body, b_body.collision().height_m);
    let hit = contact(&identity, &a_capsule, &identity, &b_capsule, 0.0)
        .ok()
        .flatten()?;
    if hit.dist >= 0.0 {
        return None;
    }
    let mut normal = DVec3::new(hit.normal1.x, 0.0, hit.normal1.z);
    if normal.length_squared() < 1e-9 {
        normal = DVec3::new(b.x - a.x, 0.0, b.z - a.z);
    }
    Some((normal.normalize_or_zero(), -hit.dist))
}

fn body_capsule(feet: DVec3, body: &dyn BodyGeometry, height_m: f64) -> Capsule {
    let radius = body.collision().radius_m;
    let a = feet + DVec3::Y * radius;
    let top = height_m.max(radius * 2.0);
    let b = feet + DVec3::Y * (top - radius);
    Capsule::new(a, b, radius)
}

fn wall_collider(wall: &Wall3d) -> (Cuboid, Pose) {
    let min = vec3(wall.min);
    let max = vec3(wall.max);
    let center = (min + max) * 0.5;
    let half = (max - min) * 0.5;
    let shape = Cuboid::new(half);
    let pose = Pose::translation(center.x, center.y, center.z);
    (shape, pose)
}
