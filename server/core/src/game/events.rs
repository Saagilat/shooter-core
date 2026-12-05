//! Deterministic event ordering and state-transition events.
use super::{Agent, Match};
use crate::protocol::{Event, EventKind};

#[derive(Debug, Clone, Copy)]
pub(crate) struct AgentStatus {
    alive: bool,
    reloading: bool,
    heal_kind: u8,
    drone_cast: bool,
    drone_active: bool,
    leaning: bool,
    lean_side: i8,
    ads: bool,
    sprinting: bool,
}

fn status(agent: &Agent) -> AgentStatus {
    AgentStatus {
        alive: agent.alive,
        reloading: agent.reload_left > 0.0,
        heal_kind: agent.heal_kind,
        drone_cast: agent.drone_cast_left > 0.0,
        drone_active: agent.drone_active,
        leaning: agent.lean_amount > 0.0,
        lean_side: agent.lean_side,
        ads: agent.ads,
        sprinting: agent.sprinting,
    }
}

impl Match {
    pub(crate) fn push_event(&mut self, kind: EventKind) {
        let seq = self.event_seq;
        self.event_seq = self.event_seq.saturating_add(1);
        self.events.push(Event {
            tick: self.tick,
            seq,
            kind,
        });
    }

    pub(crate) fn statuses(&self) -> Vec<AgentStatus> {
        self.agents.iter().map(status).collect()
    }

    pub(crate) fn push_status_events(&mut self, before: &[AgentStatus]) {
        for (agent, before) in before.iter().copied().enumerate() {
            let after = status(&self.agents[agent]);
            if !before.alive || !after.alive {
                continue;
            }
            if before.reloading != after.reloading {
                let kind = if after.reloading {
                    EventKind::ReloadStart { agent }
                } else {
                    EventKind::ReloadEnd { agent }
                };
                self.push_event(kind);
            }
            if before.heal_kind != after.heal_kind {
                if before.heal_kind != 0 {
                    self.push_event(EventKind::HealEnd {
                        agent,
                        kind: before.heal_kind,
                    });
                }
                if after.heal_kind != 0 {
                    self.push_event(EventKind::HealStart {
                        agent,
                        kind: after.heal_kind,
                    });
                }
            }
            if !before.drone_cast && after.drone_cast {
                self.push_event(EventKind::DroneCast { agent });
            }
            if !before.drone_active && after.drone_active {
                self.push_event(EventKind::DroneActive { agent });
            }
            if before.drone_active && !after.drone_active {
                self.push_event(EventKind::DroneEnd { agent });
            }
            if !before.leaning && after.leaning {
                self.push_event(EventKind::LeanStart {
                    agent,
                    side: after.lean_side,
                });
            } else if before.leaning && !after.leaning {
                self.push_event(EventKind::LeanEnd { agent });
            } else if before.leaning && before.lean_side != after.lean_side {
                self.push_event(EventKind::LeanStart {
                    agent,
                    side: after.lean_side,
                });
            }
            if before.ads != after.ads {
                self.push_event(EventKind::Ads {
                    agent,
                    on: after.ads,
                });
            }
            if before.sprinting != after.sprinting {
                self.push_event(EventKind::Sprint {
                    agent,
                    on: after.sprinting,
                });
            }
        }
    }
}
