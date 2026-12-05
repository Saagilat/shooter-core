//! One hands slot: reload, heal and drone cast. Latest valid request wins.
use crate::config::{DroneConfig, Heals, RulesConfig};
use crate::game::Agent;
use crate::protocol::ActionPacket;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum HandsAction {
    #[default]
    Idle,
    Reload,
    Heal(u8),
    DroneCast,
}

impl HandsAction {
    pub fn blocks_fire(self) -> bool {
        self != HandsAction::Idle
    }

    pub fn blocks_ads_sprint(self) -> bool {
        matches!(self, HandsAction::Heal(_))
    }
}

pub fn transition(
    agent: &mut Agent,
    action: &ActionPacket,
    heals: &Heals,
    drone: &DroneConfig,
    rules: &RulesConfig,
    mag: u32,
    reload_s: f64,
) {
    let Some(requested) = requested_state(agent, action, drone, rules, mag) else {
        return;
    };
    if requested == agent.hands {
        return;
    }
    cancel(agent);
    match requested {
        HandsAction::Idle => {}
        HandsAction::Reload => start_reload(agent, reload_s),
        HandsAction::Heal(kind) => {
            if crate::heal::request(agent, kind, heals, rules) {
                agent.hands = HandsAction::Heal(kind);
            }
        }
        HandsAction::DroneCast => {
            if crate::drone::request(agent, drone) {
                agent.hands = HandsAction::DroneCast;
            }
        }
    }
}

fn requested_state(
    agent: &Agent,
    action: &ActionPacket,
    drone: &DroneConfig,
    rules: &RulesConfig,
    mag: u32,
) -> Option<HandsAction> {
    if action.heal != 0 && crate::heal::can_start(agent, action.heal, rules) {
        return Some(HandsAction::Heal(action.heal));
    }
    if action.reload && agent.reload_left <= 0.0 && agent.ammo < mag {
        return Some(HandsAction::Reload);
    }
    if action.drone && crate::drone::can_request(agent, drone) {
        return Some(HandsAction::DroneCast);
    }
    None
}

pub fn start_reload(agent: &mut Agent, reload_s: f64) {
    agent.reload_left = reload_s;
    agent.hands = HandsAction::Reload;
}

pub fn cancel(agent: &mut Agent) {
    match agent.hands {
        HandsAction::Idle => {}
        HandsAction::Reload => {
            agent.reload_left = 0.0;
        }
        HandsAction::Heal(_) => crate::heal::cancel(agent),
        HandsAction::DroneCast => {
            agent.drone_cast_left = 0.0;
        }
    }
    agent.hands = HandsAction::Idle;
}

/// Drop the state once its timer has finished.
pub fn sync(agent: &mut Agent) {
    let finished = match agent.hands {
        HandsAction::Idle => false,
        HandsAction::Reload => agent.reload_left <= 0.0,
        HandsAction::Heal(_) => agent.heal_kind == 0,
        HandsAction::DroneCast => agent.drone_cast_left <= 0.0,
    };
    if finished {
        agent.hands = HandsAction::Idle;
    }
}
