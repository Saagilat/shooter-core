//! Arena, objective zone and FOV cone gizmos.
use crate::scene::Scene;
use bevy::math::Isometry3d;
use bevy::prelude::*;

pub(super) fn draw_arena(gizmos: &mut Gizmos, scene: &Scene, min: Vec3, max: Vec3) {
    let center = (min + max) * 0.5;
    let size = (max - min).max(Vec3::splat(1.0));
    let floor = scene.floor_y as f32;
    gizmos.cuboid(
        Transform {
            translation: Vec3::new(center.x, floor - 0.05, center.z),
            rotation: Quat::IDENTITY,
            scale: Vec3::new(size.x, 0.1, size.z),
        },
        Color::srgba(0.10, 0.13, 0.18, 0.9),
    );
    for wall in &scene.walls {
        let wall_min = Vec3::new(wall[0] as f32, wall[1] as f32, wall[2] as f32);
        let wall_max = Vec3::new(wall[3] as f32, wall[4] as f32, wall[5] as f32);
        let wall_size = (wall_max - wall_min).max(Vec3::splat(0.01));
        gizmos.cuboid(
            Transform {
                translation: (wall_min + wall_max) * 0.5,
                rotation: Quat::IDENTITY,
                scale: wall_size,
            },
            Color::srgb(0.35, 0.40, 0.50),
        );
    }
}

pub(super) fn draw_zone(gizmos: &mut Gizmos, scene: &Scene, time: f64) {
    let zone = scene.zone;
    let floor = scene.floor_y as f32 + 0.02;
    let rotation = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
    let point = Vec3::new(zone.point[0] as f32, floor, zone.point[2] as f32);
    gizmos.circle(
        Isometry3d::new(point, rotation),
        zone.point_radius_m as f32,
        Color::srgba(0.3, 0.9, 0.5, 0.7),
    );
    if zone.mode {
        let radius = crate::scene::zone_radius(&zone, time);
        gizmos.circle(
            Isometry3d::new(point, rotation),
            radius as f32,
            Color::srgba(0.9, 0.55, 0.2, 0.7),
        );
    }
}

pub(super) fn draw_fov_cone(
    gizmos: &mut Gizmos,
    scene: &Scene,
    agent: &sim_core::replay::AgentSnapshot,
) {
    let origin = Vec3::new(
        agent.state.pos[0] as f32,
        scene.floor_y as f32 + 0.03,
        agent.state.pos[2] as f32,
    );
    let yaw = (agent.state.yaw as f32).to_radians();
    let scale = 1.0 + (scene.ads_fov_scale - 1.0) * agent.ads_amount;
    let half = ((scene.fov_deg * scale) as f32).to_radians() * 0.5;
    let radius = scene.max_distance_m as f32;
    let color = Color::srgba(0.30, 0.70, 1.0, 0.55);
    let steps = 20;
    let point_at = |angle: f32| origin + Vec3::new(angle.sin(), 0.0, angle.cos()) * radius;
    let first = point_at(yaw - half);
    let last = point_at(yaw + half);
    gizmos.line(origin, first, color);
    gizmos.line(origin, last, color);
    let mut previous = first;
    for step in 1..=steps {
        let angle = yaw - half + 2.0 * half * step as f32 / steps as f32;
        let next = point_at(angle);
        gizmos.line(previous, next, color);
        previous = next;
    }
}
