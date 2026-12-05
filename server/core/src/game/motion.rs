//! Motion input and events for the provider.
use super::{Agent, Match};
use crate::config::MovementConfig;
use glam::DVec3;
use sim_contract::{AdvanceContext, HandsState, MotionEvent, MotionInput};

pub(super) fn collect_motion_events(game: &Match, from: usize) -> Vec<Vec<MotionEvent>> {
    let mut out = vec![Vec::new(); game.agents.len()];
    for event in game.events.get(from..).unwrap_or(&[]) {
        let seq = event.seq as u64;
        match &event.kind {
            crate::protocol::EventKind::Shot { from } => {
                if let Some(events) = out.get_mut(*from) {
                    events.push(MotionEvent {
                        seq,
                        kind: sim_contract::MotionEventKind::Fired,
                    });
                }
            }
            crate::protocol::EventKind::Hit { from, to, part, .. } => {
                let direction = game
                    .agents
                    .get(*to)
                    .zip(game.agents.get(*from))
                    .map(|(to, from)| (to.pos - from.pos).normalize_or_zero())
                    .unwrap_or(DVec3::ZERO);
                if let Some(events) = out.get_mut(*to) {
                    events.push(MotionEvent {
                        seq,
                        kind: sim_contract::MotionEventKind::Hit {
                            part: part.clone(),
                            direction,
                        },
                    });
                }
            }
            crate::protocol::EventKind::Death { id, killer } => {
                let direction = game
                    .agents
                    .get(*id)
                    .zip(game.agents.get(*killer))
                    .filter(|_| id != killer)
                    .map(|(victim, killer)| (victim.pos - killer.pos).normalize_or_zero())
                    .unwrap_or(DVec3::ZERO);
                if let Some(events) = out.get_mut(*id) {
                    events.push(MotionEvent {
                        seq,
                        kind: sim_contract::MotionEventKind::Died { direction },
                    });
                }
            }
            _ => {}
        }
    }
    out
}

pub(super) fn motion_input_for(
    agent: &Agent,
    movement: &MovementConfig,
    weapon_name: &str,
    reload_s: f64,
    wants_move: bool,
    travelled_m: f64,
    dt: f64,
) -> MotionInput {
    let (weapon_yaw, weapon_pitch) = crate::aim::direction(agent);
    MotionInput {
        pos: agent.pos,
        velocity: agent.vel,
        aim_yaw_deg: agent.yaw,
        aim_pitch_deg: agent.pitch,
        weapon_yaw_deg: weapon_yaw,
        weapon_pitch_deg: weapon_pitch,
        lean_side: agent.lean_side,
        lean_amount: agent.lean_amount,
        ads_amount: agent.ads_amount,
        crouch_amount: agent.crouch_amount,
        sprinting: agent.sprinting,
        ads: agent.ads,
        crouch: agent.crouch,
        sneak: agent.sneak,
        wants_move: wants_move || agent.vel.length() > movement.idle_speed_mps,
        travelled_m,
        dt,
        alive: agent.alive,
        weapon: weapon_name.to_string(),
        hands: hands_state(agent, reload_s),
    }
}

pub(super) fn hands_state(agent: &Agent, reload_s: f64) -> HandsState {
    match agent.hands {
        crate::hands::HandsAction::Idle => HandsState::Idle,
        crate::hands::HandsAction::Reload => HandsState::Reloading {
            progress: if reload_s > 1e-6 {
                (1.0 - agent.reload_left / reload_s).clamp(0.0, 1.0)
            } else {
                0.0
            },
        },
        crate::hands::HandsAction::Heal(_) => HandsState::Healing {
            progress: if agent.heal_total > 1e-6 {
                (1.0 - agent.heal_left / agent.heal_total).clamp(0.0, 1.0)
            } else {
                0.0
            },
        },
        crate::hands::HandsAction::DroneCast => HandsState::Drone {
            phase: if agent.drone_active { 1.0 } else { 0.0 },
        },
    }
}

impl Match {
    /// Rebuild provider state after direct agent edits (tests and tools only).
    #[doc(hidden)]
    pub fn sync_motion(&mut self) {
        let movement = &self.movement;
        let weapon_name = self.weapon_name.clone();
        let reload_s = self.weapon.reload_s;
        let world = &self.motion_world;
        for index in 0..self.agents.len() {
            let input = motion_input_for(
                &self.agents[index],
                movement,
                &weapon_name,
                reload_s,
                false,
                0.0,
                0.0,
            );
            let ctx = AdvanceContext {
                input: &input,
                events: &[],
                world,
            };
            let provider = self
                .characters
                .get(&self.agents[index].character)
                .expect("agent character was validated")
                .provider
                .as_ref();
            provider.advance(&mut self.agents[index].motion, &ctx);
        }
    }
}
