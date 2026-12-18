//! Body visibility sampling.
use crate::geom::{forward, visible_with_forward, Wall};
use glam::DVec3;
use sim_contract::{HitBodySpec, HitPose, PartPose};

const PART_SAMPLES: usize = 3;
const SPHERE_SAMPLES: usize = 5;

/// Whether any targetable part is visible from `cam` inside the horizontal FOV.
pub fn body_visible(
    cam: DVec3,
    yaw_deg: f64,
    fov_deg: f64,
    pose: &HitPose,
    hit_parts: &HitBodySpec,
    walls: &[Wall],
) -> bool {
    let forward = forward(yaw_deg, 0.0);
    pose.parts
        .iter()
        .filter(|posed| hit_parts.targetable(&posed.part_name))
        .any(|posed| {
            let visible_sample =
                |sample: DVec3| visible_with_forward(cam, sample, forward, fov_deg, walls);
            match posed.shape {
                PartPose::Capsule(capsule) => (0..PART_SAMPLES).any(|index| {
                    let t = (index as f64 + 0.5) / PART_SAMPLES as f64;
                    visible_sample(capsule.a + (capsule.b - capsule.a) * t)
                }),
                PartPose::RoundBox(round_box) => (0..PART_SAMPLES).any(|index| {
                    let t = (index as f64 + 0.5) / PART_SAMPLES as f64 * 2.0 - 1.0;
                    let sample = round_box.center
                        + round_box.rotation * DVec3::new(0.0, t * round_box.half.y, 0.0);
                    visible_sample(sample)
                }),
                PartPose::Sphere(sphere) => {
                    let offset = sphere.radius_m * 0.7;
                    (0..SPHERE_SAMPLES).any(|index| {
                        let sample = match index {
                            0 => sphere.center,
                            1 => sphere.center + DVec3::X * offset,
                            2 => sphere.center - DVec3::X * offset,
                            3 => sphere.center + DVec3::Y * offset,
                            _ => sphere.center - DVec3::Y * offset,
                        };
                        visible_sample(sample)
                    })
                }
            }
        })
}
