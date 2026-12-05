//! Validation of incoming action packets before they reach the world.
use crate::game::{Agent, Match};
use crate::protocol::ActionPacket;

pub fn sanitize(m: &mut Match, actions: &[ActionPacket]) -> Vec<ActionPacket> {
    let tick = m.tick();
    (0..m.agents.len())
        .map(|index| {
            let agent = &mut m.agents[index];
            let mut candidate = actions
                .get(index)
                .copied()
                .unwrap_or_else(|| no_action(agent, tick));
            if candidate.tick > tick || candidate.seq < agent.last_seq {
                return no_action(agent, tick);
            }
            if !candidate.aim_yaw.is_finite() {
                candidate.aim_yaw = agent.yaw;
            }
            if !candidate.aim_pitch.is_finite() {
                candidate.aim_pitch = agent.pitch;
            }
            candidate.input.forward = finite_or_zero(candidate.input.forward);
            candidate.input.right = finite_or_zero(candidate.input.right);
            if candidate.ads {
                candidate.input.sprint = false;
            }
            if candidate.input.sneak {
                candidate.input.sprint = false;
            }
            candidate.lean = candidate.lean.clamp(-1, 1);
            candidate.heal = candidate.heal.min(3);
            agent.last_seq = candidate.seq;
            candidate
        })
        .collect()
}

fn finite_or_zero(value: f64) -> f64 {
    if value.is_finite() {
        value
    } else {
        0.0
    }
}

fn no_action(agent: &Agent, tick: u64) -> ActionPacket {
    ActionPacket {
        seq: agent.last_seq,
        tick,
        aim_yaw: agent.yaw,
        aim_pitch: agent.pitch,
        ..ActionPacket::default()
    }
}
