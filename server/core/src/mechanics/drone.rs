//! Drone: pool charge, cast, feed, and an extra viewpoint.
use crate::config::{DroneConfig, MovementConfig};
use crate::game::Agent;
use crate::geom::{visible, Wall};
use glam::DVec3;

pub fn can_request(agent: &Agent, cfg: &DroneConfig) -> bool {
    !agent.drone_active && agent.drone_cast_left <= 0.0 && agent.drone_pool >= cfg.call_cost_pool_s
}

/// Start a cast. The pool cost is charged when the feed activates.
pub fn request(agent: &mut Agent, cfg: &DroneConfig) -> bool {
    if !can_request(agent, cfg) {
        return false;
    }
    agent.drone_cast_left = cfg.cast_s;
    true
}

pub fn advance(agent: &mut Agent, dt: f64, cfg: &DroneConfig, movement: &MovementConfig) {
    if agent.drone_cast_left > 0.0 {
        agent.drone_cast_left -= dt;
        if agent.drone_cast_left <= 0.0 {
            agent.drone_cast_left = 0.0;
            agent.drone_pool = (agent.drone_pool - cfg.call_cost_pool_s).max(0.0);
            agent.drone_active = true;
            agent.drone_pos = attached_pos(agent, cfg);
        }
        return;
    }
    if agent.drone_active {
        agent.drone_pos = attached_pos(agent, cfg);
        agent.drone_pool -= dt;
        if agent.drone_pool <= 0.0 {
            agent.drone_pool = 0.0;
            agent.drone_active = false;
        }
        return;
    }
    let walk = movement.speeds_mps.walk;
    let speed = agent.vel.length();
    let sprinting = agent.sprinting && speed > walk * 0.9;
    let rate = if sprinting {
        cfg.regen_s_per_s.sprint
    } else if speed > walk * 0.2 {
        cfg.regen_s_per_s.walk
    } else {
        cfg.regen_s_per_s.stand
    };
    agent.drone_pool += rate * dt;
    if speed <= walk * 0.2 && agent.drone_pool > cfg.base_cap_s {
        agent.drone_idle += dt;
        if agent.drone_idle >= cfg.idle_decay_after_s {
            agent.drone_pool -= cfg.idle_decay_s_per_s * dt;
        }
    } else {
        agent.drone_idle = 0.0;
    }
    let cap = if sprinting {
        cfg.sprint_cap_s
    } else {
        cfg.base_cap_s
    };
    if agent.drone_pool > cap {
        agent.drone_pool = (agent.drone_pool - cfg.idle_decay_s_per_s * dt).max(cap);
    }
}

fn attached_pos(agent: &Agent, cfg: &DroneConfig) -> DVec3 {
    let yaw = agent.yaw.to_radians();
    let right = DVec3::new(yaw.cos(), 0.0, -yaw.sin());
    agent.pos + right * (cfg.offset_m * agent.drone_side as f64)
}

pub fn sees(agent: &Agent, target: DVec3, fov_deg: f64, walls: &[Wall]) -> bool {
    if !agent.drone_active {
        return false;
    }
    visible(agent.drone_pos, target, agent.yaw, fov_deg, walls)
}
