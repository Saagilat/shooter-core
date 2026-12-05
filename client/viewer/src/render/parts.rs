//! Agent hit-part and weapon gizmo drawing. Arena, zone, agent and trace
//! drawing share one gizmo pass so playback order and layering stay coherent.

use super::to_vec3;
use bevy::math::Isometry3d;
use bevy::prelude::*;
use glam::{DQuat, DVec3};
use sim_contract::PartPose;

pub(super) fn lerp_point(a: DVec3, b: DVec3, t: f64) -> DVec3 {
    a + (b - a) * t
}

pub(super) fn lerp_f64(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

pub(super) fn draw_part_lerp(
    gizmos: &mut Gizmos,
    a: &PartPose,
    b: &PartPose,
    t: f64,
    color: Color,
) {
    match (a, b) {
        (PartPose::Capsule(a), PartPose::Capsule(b)) => {
            let start = lerp_point(a.a, b.a, t);
            let end = lerp_point(a.b, b.b, t);
            let radius = lerp_f64(a.radius_m, b.radius_m, t) as f32;
            gizmos.line(to_vec3(start), to_vec3(end), color);
            gizmos.sphere(Isometry3d::from_translation(to_vec3(start)), radius, color);
            gizmos.sphere(Isometry3d::from_translation(to_vec3(end)), radius, color);
        }
        (PartPose::Sphere(a), PartPose::Sphere(b)) => {
            gizmos.sphere(
                Isometry3d::from_translation(to_vec3(lerp_point(a.center, b.center, t))),
                lerp_f64(a.radius_m, b.radius_m, t) as f32,
                color,
            );
        }
        (PartPose::RoundBox(a), PartPose::RoundBox(b)) => {
            let rotation = slerp_quat(a.rotation, b.rotation, t);
            let scale = Vec3::new(
                lerp_f64(a.half.x * 2.0, b.half.x * 2.0, t) as f32,
                lerp_f64(a.half.y * 2.0, b.half.y * 2.0, t) as f32,
                lerp_f64(a.half.z * 2.0, b.half.z * 2.0, t) as f32,
            );
            gizmos.cuboid(
                Transform {
                    translation: to_vec3(lerp_point(a.center, b.center, t)),
                    rotation: Quat::from_xyzw(
                        rotation.x as f32,
                        rotation.y as f32,
                        rotation.z as f32,
                        rotation.w as f32,
                    ),
                    scale,
                },
                color,
            );
        }
        _ => draw_part(gizmos, a, color),
    }
}

pub(super) fn slerp_quat(a: DQuat, b: DQuat, t: f64) -> DQuat {
    a.slerp(b, t)
}

pub(super) fn draw_part(gizmos: &mut Gizmos, part: &PartPose, color: Color) {
    match part {
        PartPose::Capsule(capsule) => {
            let a = to_vec3(capsule.a);
            let b = to_vec3(capsule.b);
            gizmos.line(a, b, color);
            let radius = capsule.radius_m as f32;
            gizmos.sphere(Isometry3d::from_translation(a), radius, color);
            gizmos.sphere(Isometry3d::from_translation(b), radius, color);
        }
        PartPose::RoundBox(round_box) => {
            let rotation = Quat::from_xyzw(
                round_box.rotation.x as f32,
                round_box.rotation.y as f32,
                round_box.rotation.z as f32,
                round_box.rotation.w as f32,
            );
            let scale = Vec3::new(
                (round_box.half.x * 2.0) as f32,
                (round_box.half.y * 2.0) as f32,
                (round_box.half.z * 2.0) as f32,
            );
            gizmos.cuboid(
                Transform {
                    translation: to_vec3(round_box.center),
                    rotation,
                    scale,
                },
                color,
            );
        }
        PartPose::Sphere(sphere) => {
            gizmos.sphere(
                Isometry3d::from_translation(to_vec3(sphere.center)),
                sphere.radius_m as f32,
                color,
            );
        }
    }
}
