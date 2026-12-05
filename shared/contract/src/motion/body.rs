//! Read-only collision dimensions passed to an animation provider.
use serde::{Deserialize, Serialize};

/// Body capsule used by movement and stance. The provider may use it for
/// ground contact, reach checks and collision-aware IK.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BodyDimensions {
    pub radius_m: f64,
    pub height_m: f64,
    /// Collision height at a full crouch; absent for bodies without crouch.
    #[serde(default)]
    pub crouch_height_m: Option<f64>,
}
