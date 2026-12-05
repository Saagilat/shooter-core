//! Shared hit geometry consumed by the core.
use crate::motion::hit_body::PartId;
use glam::{DQuat, DVec3};
use serde::{Deserialize, Serialize};

/// A capsule part in world space.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CapsulePose {
    pub a: DVec3,
    pub b: DVec3,
    pub radius_m: f64,
}

/// A sphere used for a head, a weak point or a joint gap.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SpherePose {
    pub center: DVec3,
    pub radius_m: f64,
}

/// A rounded box part in world space.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RoundBoxPose {
    pub center: DVec3,
    pub rotation: DQuat,
    pub half: DVec3,
    pub radius_m: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum PartPose {
    Capsule(CapsulePose),
    RoundBox(RoundBoxPose),
    Sphere(SpherePose),
}

/// A posed hit part. `part_name` must match a key in the character's
/// `HitBodySpec`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HitPart {
    pub part_name: PartId,
    pub shape: PartPose,
}

/// Geometry used by hit resolution and visibility.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HitPose {
    /// Camera anchor used for FOV, LOS and sound.
    pub cam: DVec3,
    /// Muzzle anchor where a shot starts.
    pub muzzle: DVec3,
    pub parts: Vec<HitPart>,
}

impl HitPose {
    /// Approximate body extent from the posed parts.
    pub fn body_bounds(&self) -> (DVec3, DVec3) {
        let mut low = DVec3::splat(f64::INFINITY);
        let mut high = DVec3::splat(f64::NEG_INFINITY);
        for part in &self.parts {
            match part.shape {
                PartPose::Capsule(capsule) => {
                    low = low.min(capsule.a).min(capsule.b);
                    high = high.max(capsule.a).max(capsule.b);
                }
                PartPose::RoundBox(round_box) => {
                    low = low.min(round_box.center);
                    high = high.max(round_box.center);
                }
                PartPose::Sphere(sphere) => {
                    low = low.min(sphere.center - DVec3::splat(sphere.radius_m));
                    high = high.max(sphere.center + DVec3::splat(sphere.radius_m));
                }
            }
        }
        if !low.is_finite() || !high.is_finite() {
            (DVec3::ZERO, DVec3::ZERO)
        } else {
            (low, high)
        }
    }
}
