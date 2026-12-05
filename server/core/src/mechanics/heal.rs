//! Heals: instant, stream, burst. Instant and stream restore HP; burst gives temporary shield.
use crate::config::{Heals, RulesConfig};
use crate::game::Agent;

pub const KIND_NONE: u8 = 0;
pub const KIND_INSTANT: u8 = 1;
pub const KIND_STREAM: u8 = 2;
pub const KIND_BURST: u8 = 3;

pub fn can_start(agent: &Agent, kind: u8, rules: &RulesConfig) -> bool {
    match kind {
        KIND_INSTANT => agent.heals_instant > 0 && agent.hp < rules.hp,
        KIND_STREAM => agent.heals_stream > 0 && agent.stream_pool > 0.0 && agent.hp < rules.hp,
        KIND_BURST => agent.heals_burst > 0,
        _ => false,
    }
}

/// Start a heal. Charges are spent on completion, not here.
pub fn request(agent: &mut Agent, kind: u8, heals: &Heals, rules: &RulesConfig) -> bool {
    if agent.heal_kind != KIND_NONE || !can_start(agent, kind, rules) {
        return false;
    }
    match kind {
        KIND_INSTANT => {
            agent.heal_kind = KIND_INSTANT;
            agent.heal_left = heals.instant.cast_s;
            agent.heal_total = heals.instant.cast_s;
        }
        KIND_STREAM => {
            agent.heal_kind = KIND_STREAM;
            agent.heal_left = 0.0;
            agent.heal_total = 0.0;
        }
        KIND_BURST => {
            agent.heal_kind = KIND_BURST;
            agent.heal_left = heals.burst.cast_s;
            agent.heal_total = heals.burst.cast_s;
        }
        _ => return false,
    }
    true
}

pub fn cancel(agent: &mut Agent) {
    stop(agent);
}

pub fn advance(agent: &mut Agent, dt: f64, heals: &Heals, rules: &RulesConfig) {
    if agent.heal_kind != KIND_NONE {
        if agent.heal_kind == KIND_STREAM {
            let can_heal = agent.hp < rules.hp && agent.stream_pool > 0.0;
            if !can_heal {
                stop(agent);
            } else {
                let heal = (heals.stream.hp_per_s * dt)
                    .min(agent.stream_pool)
                    .min(rules.hp - agent.hp);
                agent.hp += heal;
                agent.stream_pool -= heal;
                if agent.stream_pool <= 1e-9 {
                    agent.heals_stream = agent.heals_stream.saturating_sub(1);
                    agent.stream_pool = 0.0;
                    stop(agent);
                }
            }
        } else if agent.heal_left > 0.0 {
            agent.heal_left -= dt;
            if agent.heal_left <= 0.0 {
                match agent.heal_kind {
                    KIND_INSTANT => {
                        agent.heals_instant = agent.heals_instant.saturating_sub(1);
                        agent.hp = (agent.hp + heals.instant.hp).min(rules.hp);
                    }
                    KIND_BURST => {
                        agent.heals_burst = agent.heals_burst.saturating_sub(1);
                        // One layer: a recast replaces the old burst.
                        agent.burst = heals.burst.shield;
                        agent.burst_left = heals.burst.shield_time_s;
                        agent.burst_heal_left = heals.burst.hp;
                        agent.burst_heal_rate = heals.burst.hp / heals.burst.hp_over_s.max(0.1);
                    }
                    _ => {}
                }
                stop(agent);
            }
        }
    }
    if agent.burst_heal_left > 0.0 {
        let heal = (agent.burst_heal_rate * dt)
            .min(agent.burst_heal_left)
            .min(rules.hp - agent.hp);
        agent.hp += heal;
        agent.burst_heal_left -= heal;
        if agent.burst_heal_left <= 1e-9 {
            agent.burst_heal_left = 0.0;
        }
    }
}

fn stop(agent: &mut Agent) {
    agent.heal_kind = KIND_NONE;
    agent.heal_left = 0.0;
    agent.heal_total = 0.0;
}
