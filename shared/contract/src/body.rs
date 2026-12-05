//! Body plans, capabilities and core-owned body contracts.
use crate::motion::BodyDimensions;
use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Locomotion {
    Ground,
    Hover,
}

/// Gameplay capabilities of a creature. The core reads these instead of
/// branching on a character id.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BodyCapabilities {
    pub locomotion: Locomotion,
    pub crouch: bool,
    pub lean: bool,
    pub ads: bool,
    pub sprint: bool,
}

/// Core-facing body data: capabilities, collision and camera geometry. It does
/// not contain hittable parts; those belong to the imported character package.
#[derive(Debug, Clone, Copy)]
pub struct BodyPlan {
    pub capabilities: BodyCapabilities,
    pub collision: BodyDimensions,
    pub weapon_barrel_from_muzzle_m: f64,
}

impl BodyPlan {
    /// Interpolate the collision capsule between the standing and crouched
    /// heights. A body without a crouch keeps one height.
    pub fn collision_height_m(&self, amount: f64) -> f64 {
        let crouched = self
            .collision
            .crouch_height_m
            .unwrap_or(self.collision.height_m);
        let amount = amount.clamp(0.0, 1.0);
        self.collision.height_m + (crouched - self.collision.height_m) * amount
    }
}

/// Geometry the core needs for movement and stance.
pub trait BodyGeometry {
    fn collision(&self) -> BodyDimensions;
    fn collision_height_m(&self, amount: f64) -> f64;
}

impl BodyGeometry for BodyPlan {
    fn collision(&self) -> BodyDimensions {
        self.collision
    }

    fn collision_height_m(&self, amount: f64) -> f64 {
        BodyPlan::collision_height_m(self, amount)
    }
}

/// Core-owned gameplay contract for one body type.
///
/// It owns only the data rules need: capabilities, collision and barrel length;
/// pose geometry belongs to the animation package.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BodyContract {
    pub capabilities: BodyCapabilities,
    pub collision: BodyDimensions,
    pub weapon_barrel_from_muzzle_m: f64,
}

impl BodyContract {
    pub fn body_plan(&self) -> BodyPlan {
        BodyPlan {
            capabilities: self.capabilities,
            collision: self.collision,
            weapon_barrel_from_muzzle_m: self.weapon_barrel_from_muzzle_m,
        }
    }
}
