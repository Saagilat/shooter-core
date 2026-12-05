//! Body visibility sampling.
use crate::geom::{visible, Wall};
use glam::DVec3;
use sim_contract::{HitBodySpec, HitPose, PartPose};

const PART_SAMPLES: usize = 3;

/// Whether any targetable part is visible from `cam` inside the horizontal FOV.
pub fn body_visible(
    cam: DVec3,
    yaw_deg: f64,
    fov_deg: f64,
    pose: &HitPose,
    hit_parts: &HitBodySpec,
    walls: &[Wall],
) -> bool {
    hit_parts
        .parts
        .keys()
        .filter(|name| hit_parts.targetable(name))
        .any(|name| {
            pose.parts
                .iter()
                .find(|posed| posed.part_name == *name)
                .is_some_and(|posed| {
                    part_samples(&posed.shape)
                        .into_iter()
                        .any(|sample| visible(cam, sample, yaw_deg, fov_deg, walls))
                })
        })
}

fn part_samples(shape: &PartPose) -> Vec<DVec3> {
    match shape {
        PartPose::Capsule(capsule) => (0..PART_SAMPLES)
            .map(|index| {
                let t = (index as f64 + 0.5) / PART_SAMPLES as f64;
                capsule.a + (capsule.b - capsule.a) * t
            })
            .collect(),
        PartPose::RoundBox(round_box) => (0..PART_SAMPLES)
            .map(|index| {
                let t = (index as f64 + 0.5) / PART_SAMPLES as f64 * 2.0 - 1.0;
                round_box.center + round_box.rotation * DVec3::new(0.0, t * round_box.half.y, 0.0)
            })
            .collect(),
        PartPose::Sphere(sphere) => {
            let offset = sphere.radius_m * 0.7;
            vec![
                sphere.center,
                sphere.center + DVec3::X * offset,
                sphere.center - DVec3::X * offset,
                sphere.center + DVec3::Y * offset,
                sphere.center - DVec3::Y * offset,
            ]
        }
    }
}
