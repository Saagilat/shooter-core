//! Horizontal movement and wall sliding for the flat range arena.
use crate::config::{BodyGeometry, MovementConfig};
use crate::geom::Wall;
use crate::protocol::MoveInput;
use glam::DVec3;

pub fn target_velocity(
    input: MoveInput,
    yaw_deg: f64,
    ads: bool,
    lean_amount: f64,
    crouch_amount: f64,
    cfg: &MovementConfig,
) -> DVec3 {
    let mut forward = input.forward.clamp(-1.0, 1.0);
    let mut right = input.right.clamp(-1.0, 1.0);
    let raw_length = (forward * forward + right * right).sqrt();
    if raw_length < 1e-9 {
        return DVec3::ZERO;
    }
    if cfg.diagonal_normalized {
        forward /= raw_length;
        right /= raw_length;
    }
    let sprinting = input.sprint
        && !ads
        && !input.sneak
        && (!cfg.sprint_requires_forward || forward > 0.0)
        && right.abs() < 1e-9;
    let base = if sprinting {
        cfg.speeds_mps.sprint
    } else if input.sneak {
        cfg.speeds_mps.sneak
    } else if forward < -0.1 {
        cfg.speeds_mps.back
    } else if forward > 0.1 {
        cfg.speeds_mps.walk
    } else {
        cfg.speeds_mps.strafe
    };
    let speed = base
        * if ads { cfg.ads_multiplier } else { 1.0 }
        * (1.0 - (1.0 - cfg.lean.speed_factor) * lean_amount.clamp(0.0, 1.0))
        * if sprinting {
            1.0
        } else {
            1.0 - (1.0 - cfg.stance.speed_factor) * crouch_amount.clamp(0.0, 1.0)
        };
    let yaw = yaw_deg.to_radians();
    let forward_axis = DVec3::new(yaw.sin(), 0.0, yaw.cos());
    let right_axis = DVec3::new(yaw.cos(), 0.0, -yaw.sin());
    let dir = forward_axis * forward + right_axis * right;
    dir.normalize_or_zero() * speed
}

pub fn accelerate(velocity: DVec3, target: DVec3, cfg: &MovementConfig, dt: f64) -> DVec3 {
    let k = if target.length() > velocity.length() {
        cfg.exponential.k_accel
    } else {
        cfg.exponential.k_decel
    };
    velocity + (target - velocity) * (1.0 - (-k * dt).exp())
}

pub fn try_move(
    pos: DVec3,
    delta: DVec3,
    walls: &[Wall],
    body: &dyn BodyGeometry,
    height_m: f64,
) -> DVec3 {
    let full = pos + delta;
    if !crate::geom::capsule_blocked_height(full, walls, body, height_m) {
        return full;
    }
    let x_only = pos + DVec3::new(delta.x, 0.0, 0.0);
    if !crate::geom::capsule_blocked_height(x_only, walls, body, height_m) {
        return x_only;
    }
    let z_only = pos + DVec3::new(0.0, 0.0, delta.z);
    if !crate::geom::capsule_blocked_height(z_only, walls, body, height_m) {
        return z_only;
    }
    pos
}
