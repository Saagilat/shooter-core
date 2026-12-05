//! Crouch stance: interpolation, headroom check and collision height.
use crate::config::{BodyGeometry, StanceConfig};
use crate::game::Agent;
use crate::geom::{capsule_blocked, Wall};
use glam::DVec3;

/// Whether the agent can rise to a standing capsule at `feet`.
pub fn can_stand(feet: DVec3, walls: &[Wall], body: &dyn BodyGeometry) -> bool {
    !capsule_blocked(feet, walls, body)
}

/// Collision capsule height for the current stance.
pub fn collision_height(body: &dyn BodyGeometry, amount: f64) -> f64 {
    body.collision_height_m(amount)
}

/// Move `crouch_amount` toward the requested stance over enter/exit times.
///
/// Standing up is only allowed when there is headroom, so a crouched agent
/// stays crouched under a low ceiling even after releasing the button.
pub fn advance(agent: &mut Agent, wants_crouch: bool, headroom: bool, dt: f64, cfg: &StanceConfig) {
    let target = if wants_crouch || !headroom { 1.0 } else { 0.0 };
    let rate = if agent.crouch_amount < target {
        dt / cfg.enter_s.max(0.01)
    } else {
        -dt / cfg.exit_s.max(0.01)
    };
    agent.crouch_amount = (agent.crouch_amount + rate).clamp(0.0, 1.0);
    agent.crouch = agent.crouch_amount > 0.5;
}
