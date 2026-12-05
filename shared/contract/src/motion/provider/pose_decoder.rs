//! Read-only pose view over provider state.
use crate::motion::hit_body::HitBodySpec;
use crate::motion::pose::HitPose;
use crate::motion::state::MotionState;

/// Read-only pose view over a provider-defined `MotionState`.
///
/// This is the client-facing half of a provider. It is pure: the same state
/// must always produce the same pose, without events, dt or mutable caches.
pub trait PoseDecoder: Send + Sync {
    fn pose(&self, state: &MotionState) -> HitPose;
    /// Static hit-body schema for this provider's character. The core validates
    /// it and never reads the provider's package files.
    fn hit_body_spec(&self) -> HitBodySpec;
}
