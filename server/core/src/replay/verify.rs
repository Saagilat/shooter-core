//! Replay verification by deterministic re-simulation.
use super::{Replay, ReplayError};
use crate::game::Match;
use sim_contract::MotionProvider;
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifyReport {
    pub ticks: u64,
    pub snapshots: usize,
    pub observations: usize,
    pub events: usize,
}

impl Replay {
    /// Re-runs the recorded actions against the recorded config and compares
    /// snapshots, events and audit observations against the stored frames.
    pub fn verify(
        &self,
        root: &Path,
        providers: BTreeMap<String, Box<dyn MotionProvider>>,
    ) -> Result<VerifyReport, ReplayError> {
        self.check_version()?;
        let expected_core = env!("CARGO_PKG_VERSION");
        if self.meta.core_version != expected_core {
            return Err(ReplayError::CoreVersion {
                found: self.meta.core_version.clone(),
                expected: expected_core.to_string(),
            });
        }
        if self.meta.config_path.is_empty() {
            return Err(ReplayError::MissingConfig);
        }
        if self.meta.tick_hz <= 0.0 {
            return Err(ReplayError::Malformed(
                "non-positive replay rate".to_string(),
            ));
        }
        if self.actions.len() != self.snapshots.len() {
            return Err(ReplayError::Malformed(format!(
                "actions {} != snapshots {}",
                self.actions.len(),
                self.snapshots.len()
            )));
        }

        let mut game = Match::load(root, &self.meta.config_path, providers)?;
        if game.seed() != self.meta.seed {
            game.reset(self.meta.seed);
        }
        if game.seed() != self.meta.seed {
            return Err(ReplayError::Mismatch {
                tick: 0,
                detail: format!("seed {} != {}", game.seed(), self.meta.seed),
            });
        }
        if game.config_hash() != self.meta.config_hash {
            return Err(ReplayError::Mismatch {
                tick: 0,
                detail: format!(
                    "config hash {} != {}",
                    game.config_hash(),
                    self.meta.config_hash
                ),
            });
        }
        if game.map_name() != self.meta.map_name {
            return Err(ReplayError::Mismatch {
                tick: 0,
                detail: format!("map {} != {}", game.map_name(), self.meta.map_name),
            });
        }
        if game.character() != self.meta.character {
            return Err(ReplayError::Mismatch {
                tick: 0,
                detail: format!("character {} != {}", self.meta.character, game.character()),
            });
        }
        let providers = game.provider_identities();
        if providers != self.meta.providers {
            return Err(ReplayError::Mismatch {
                tick: 0,
                detail: "per-character provider identity differs".to_string(),
            });
        }
        if self.meta.pose_version != sim_contract::POSE_VERSION {
            return Err(ReplayError::Mismatch {
                tick: 0,
                detail: format!(
                    "pose version {} != {}",
                    self.meta.pose_version,
                    sim_contract::POSE_VERSION
                ),
            });
        }
        if (game.tick_hz() - self.meta.tick_hz).abs() > 1e-9 {
            return Err(ReplayError::Mismatch {
                tick: 0,
                detail: format!("tick_hz {} != config {}", self.meta.tick_hz, game.tick_hz()),
            });
        }

        let mut observation_cursor = 0;
        verify_observations(&game, self, &mut observation_cursor, 0)?;

        for (index, frame) in self.actions.iter().enumerate() {
            let expected_tick = index as u64 + 1;
            if frame.tick != expected_tick {
                return Err(ReplayError::Malformed(format!(
                    "action frame {} has tick {}, expected {}",
                    index, frame.tick, expected_tick
                )));
            }
            if frame.actions.len() != game.agents.len() {
                return Err(ReplayError::Malformed(format!(
                    "tick {} has {} actions for {} agents",
                    frame.tick,
                    frame.actions.len(),
                    game.agents.len()
                )));
            }
            game.step(&frame.actions);
            let snapshot =
                game.recorder.snapshots().last().ok_or_else(|| {
                    ReplayError::Malformed("replay continued past round end".into())
                })?;
            let expected = &self.snapshots[index];
            if snapshot != expected {
                return Err(ReplayError::Mismatch {
                    tick: frame.tick,
                    detail: snapshot_difference(expected, snapshot),
                });
            }
            verify_observations(&game, self, &mut observation_cursor, frame.tick)?;
        }

        if observation_cursor != self.observations.len() {
            return Err(ReplayError::Malformed(format!(
                "observation at tick {} is after the final tick",
                self.observations[observation_cursor].tick
            )));
        }
        if self.events != game.events {
            return Err(event_difference(self, &game));
        }

        Ok(VerifyReport {
            ticks: self.actions.len() as u64,
            snapshots: self.snapshots.len(),
            observations: self.observations.len(),
            events: self.events.len(),
        })
    }
}

fn verify_observations(
    game: &Match,
    replay: &Replay,
    cursor: &mut usize,
    tick: u64,
) -> Result<(), ReplayError> {
    let mut observations = None;
    while let Some(frame) = replay.observations.get(*cursor) {
        if frame.tick > tick {
            break;
        }
        if frame.tick < tick {
            return Err(ReplayError::Malformed(format!(
                "observation for tick {} was not consumed at tick {}",
                frame.tick, tick
            )));
        }
        if frame.agent >= game.agents.len() {
            return Err(ReplayError::Malformed(format!(
                "observation references agent {}",
                frame.agent
            )));
        }
        let actual = &observations.get_or_insert_with(|| game.observe_all())[frame.agent];
        if actual != &frame.observation {
            return Err(ReplayError::Mismatch {
                tick,
                detail: format!("observation for agent {} differs", frame.agent),
            });
        }
        *cursor += 1;
    }
    Ok(())
}

fn snapshot_difference(expected: &super::Snapshot, actual: &super::Snapshot) -> String {
    if expected.tick != actual.tick {
        return format!("snapshot tick {} != {}", expected.tick, actual.tick);
    }
    if expected.time.to_bits() != actual.time.to_bits() {
        return format!("time {} != {}", expected.time, actual.time);
    }
    if expected.hold != actual.hold {
        return "hold state differs".to_string();
    }
    if expected.winner != actual.winner || expected.finished != actual.finished {
        return "round state differs".to_string();
    }
    if expected.agents.len() != actual.agents.len() {
        return "agent count differs".to_string();
    }
    for (index, (expected, actual)) in expected.agents.iter().zip(&actual.agents).enumerate() {
        if expected != actual {
            return format!("agent {index} state differs");
        }
    }
    "snapshot differs".to_string()
}

fn event_difference(replay: &Replay, game: &Match) -> ReplayError {
    let tick = replay
        .events
        .iter()
        .zip(&game.events)
        .find(|(expected, actual)| expected != actual)
        .map(|(expected, _)| expected.tick)
        .or_else(|| replay.events.last().map(|event| event.tick))
        .unwrap_or(0);
    ReplayError::Mismatch {
        tick,
        detail: format!("events {} != {}", replay.events.len(), game.events.len()),
    }
}
