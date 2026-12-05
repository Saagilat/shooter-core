//! Lean state and camera-offset helpers.
use crate::config::LeanConfig;
use crate::game::Agent;

pub fn advance(agent: &mut Agent, dt: f64, lean: &LeanConfig) {
    let dir = agent.lean_dir;
    if dir != 0 && agent.lean_amount <= 0.0 {
        agent.lean_side = dir;
    }
    let side = agent.lean_side;
    if dir != 0 && dir == side {
        let rate = dt / lean.enter_s.max(0.01);
        agent.lean_amount = (agent.lean_amount + rate).min(1.0);
    } else {
        let rate = dt / lean.exit_s.max(0.01);
        let amount = (agent.lean_amount - rate).max(0.0);
        agent.lean_amount = amount;
        if amount <= 0.0 {
            agent.lean_side = dir;
        }
    }
}

pub fn advance_ads(agent: &mut Agent, dt: f64, ads_time_s: f64) {
    let rate = if agent.ads {
        dt / ads_time_s.max(0.01)
    } else {
        -dt / ads_time_s.max(0.01)
    };
    agent.ads_amount = (agent.ads_amount + rate).clamp(0.0, 1.0);
}
