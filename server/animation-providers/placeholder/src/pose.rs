//! Placeholder pose placement at an agent position and yaw.
use glam::{DQuat, DVec3};
use sim_contract::{CapsulePose, HitPart, HitPose, PartPose, RoundBoxPose, SpherePose};

pub(crate) fn place(frame: &HitPose, pos: DVec3, yaw_deg: f64) -> HitPose {
    let q = DQuat::from_rotation_y(yaw_deg.to_radians());
    let point = |p: DVec3| pos + q * p;
    let parts = frame
        .parts
        .iter()
        .map(|part| HitPart {
            part_name: part.part_name.clone(),
            shape: match part.shape {
                PartPose::Capsule(capsule) => PartPose::Capsule(CapsulePose {
                    a: point(capsule.a),
                    b: point(capsule.b),
                    radius_m: capsule.radius_m,
                }),
                PartPose::RoundBox(round_box) => PartPose::RoundBox(RoundBoxPose {
                    center: point(round_box.center),
                    rotation: q * round_box.rotation,
                    half: round_box.half,
                    radius_m: round_box.radius_m,
                }),
                PartPose::Sphere(sphere) => PartPose::Sphere(SpherePose {
                    center: point(sphere.center),
                    radius_m: sphere.radius_m,
                }),
            },
        })
        .collect();
    HitPose {
        cam: point(frame.cam),
        muzzle: point(frame.muzzle),
        parts,
    }
}
