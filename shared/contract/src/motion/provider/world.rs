//! Read-only world access available to animation providers.
use super::world_data::WorldHit;
use glam::DVec3;

/// Read-only world queries for ground and occlusion.
///
/// `ground` returns the floor sample under a point; `distance` is the vertical
/// distance to the floor. `cast` returns the first hit along a swept sphere.
/// Radius `0.0` means a plain ray cast.
///
/// For a swept sphere, `WorldHit::point` is the contact point on the surface and
/// `WorldHit::distance` is the centre travel distance before contact.
pub trait MotionWorld: Send + Sync {
    fn ground(&self, at: DVec3) -> WorldHit;
    fn cast(
        &self,
        origin: DVec3,
        direction: DVec3,
        max_distance: f64,
        radius_m: f64,
    ) -> Option<WorldHit>;
}
