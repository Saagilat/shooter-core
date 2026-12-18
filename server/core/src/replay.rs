//! Full replay recording: actions, per-tick snapshots and events.
mod types;
mod verify;

pub use crate::config::ProviderIdentity;
pub use types::{AgentSnapshot, ReplayMeta, Snapshot};
pub use verify::VerifyReport;

use crate::game::{Agent, Match};
use crate::protocol::{ActionPacket, Event, Observation};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

pub const REPLAY_VERSION: u32 = 29;

#[derive(Debug, thiserror::Error)]
pub enum ReplayError {
    #[error("cannot read replay {path}: {source}")]
    Read {
        path: String,
        source: std::io::Error,
    },
    #[error("cannot write replay {path}: {source}")]
    Write {
        path: String,
        source: std::io::Error,
    },
    #[error("cannot encode replay: {0}")]
    Encode(#[from] postcard::Error),
    #[error("unsupported replay version {found}, expected {expected}")]
    Version { found: u32, expected: u32 },
    #[error("replay core version {found} != {expected}")]
    CoreVersion { found: String, expected: String },
    #[error("replay config is missing")]
    MissingConfig,
    #[error("replay config error: {0}")]
    Config(#[from] crate::config::ConfigError),
    #[error("replay is malformed: {0}")]
    Malformed(String),
    #[error("replay mismatch at tick {tick}: {detail}")]
    Mismatch { tick: u64, detail: String },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActionFrame {
    pub tick: u64,
    pub actions: Vec<ActionPacket>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ObservationFrame {
    pub tick: u64,
    pub agent: usize,
    pub observation: Observation,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Replay {
    pub meta: ReplayMeta,
    pub actions: Vec<ActionFrame>,
    pub snapshots: Vec<Snapshot>,
    pub observations: Vec<ObservationFrame>,
    pub events: Vec<Event>,
}

#[derive(Debug, Clone, Default)]
pub struct Recorder {
    actions: Vec<ActionFrame>,
    snapshots: Vec<Snapshot>,
    observations: Vec<ObservationFrame>,
}

impl Recorder {
    pub fn record_actions(&mut self, tick: u64, actions: &[ActionPacket]) {
        self.actions.push(ActionFrame {
            tick,
            actions: actions.to_vec(),
        });
    }

    #[allow(clippy::too_many_arguments)]
    pub fn record_snapshot(
        &mut self,
        tick: u64,
        time: f64,
        agents: &[Agent],
        hold: [f64; 2],
        winner: Option<u8>,
        finished: bool,
    ) {
        self.snapshots.push(Snapshot {
            tick,
            time,
            hold,
            winner,
            finished,
            agents: agents.iter().map(snapshot_agent).collect(),
        });
    }

    pub fn record_observations(&mut self, tick: u64, observations: &[Observation]) {
        for (agent, observation) in observations.iter().enumerate() {
            self.observations.push(ObservationFrame {
                tick,
                agent,
                observation: observation.clone(),
            });
        }
    }

    pub fn actions(&self) -> &[ActionFrame] {
        &self.actions
    }

    pub fn snapshots(&self) -> &[Snapshot] {
        &self.snapshots
    }

    pub fn observations(&self) -> &[ObservationFrame] {
        &self.observations
    }
}

fn snapshot_agent(agent: &Agent) -> AgentSnapshot {
    AgentSnapshot {
        state: agent.private_state(),
        character: agent.character.clone(),
        motion: agent.motion.clone(),
        weapon_yaw: agent.weapon_yaw,
        weapon_pitch: agent.weapon_pitch,
        ads_amount: agent.ads_amount,
    }
}

impl Replay {
    pub fn encode(&self) -> Result<Vec<u8>, ReplayError> {
        Ok(postcard::to_allocvec(self)?)
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, ReplayError> {
        // The first field of Replay is ReplayMeta.version, so read the prefix
        // before decoding the whole schema. This lets old incompatible schemas
        // report a version error instead of a random postcard decode error.
        if let Ok((version, _)) = postcard::take_from_bytes::<u32>(bytes) {
            if version != REPLAY_VERSION {
                return Err(ReplayError::Version {
                    found: version,
                    expected: REPLAY_VERSION,
                });
            }
        }
        Ok(postcard::from_bytes(bytes)?)
    }

    pub fn save(&self, path: &Path) -> Result<(), ReplayError> {
        let bytes = self.encode()?;
        fs::write(path, bytes).map_err(|source| ReplayError::Write {
            path: path.display().to_string(),
            source,
        })
    }

    pub fn load(path: &Path) -> Result<Self, ReplayError> {
        let bytes = fs::read(path).map_err(|source| ReplayError::Read {
            path: path.display().to_string(),
            source,
        })?;
        Self::decode(&bytes)
    }

    pub fn check_version(&self) -> Result<(), ReplayError> {
        if self.meta.version == REPLAY_VERSION {
            Ok(())
        } else {
            Err(ReplayError::Version {
                found: self.meta.version,
                expected: REPLAY_VERSION,
            })
        }
    }

    pub fn suggested_file_name(&self) -> String {
        format!("{}-{}.bin", self.meta.seed, self.meta.config_hash)
    }

    pub fn snapshot(&self, tick: u64) -> Option<&Snapshot> {
        self.snapshots
            .binary_search_by_key(&tick, |snapshot| snapshot.tick)
            .ok()
            .map(|index| &self.snapshots[index])
    }

    pub fn actions_at(&self, tick: u64) -> Option<&ActionFrame> {
        self.actions
            .binary_search_by_key(&tick, |frame| frame.tick)
            .ok()
            .map(|index| &self.actions[index])
    }

    pub fn events_at(&self, tick: u64) -> impl Iterator<Item = &Event> {
        self.events.iter().filter(move |event| event.tick == tick)
    }

    pub fn observations_at(&self, tick: u64) -> impl Iterator<Item = &ObservationFrame> {
        self.observations
            .iter()
            .filter(move |frame| frame.tick == tick)
    }
}

impl Match {
    pub fn replay(&self) -> Replay {
        Replay {
            meta: ReplayMeta {
                version: REPLAY_VERSION,
                core_version: env!("CARGO_PKG_VERSION").to_string(),
                name: self.name.clone(),
                character: self.character().to_string(),
                pose_version: sim_contract::POSE_VERSION,
                providers: self.provider_identities(),
                seed: self.seed(),
                config_path: self.config_path().to_string(),
                config_hash: self.config_hash().to_string(),
                map_name: self.map_name().to_string(),
                tick_hz: self.tick_hz(),
                noise_model: false,
            },
            actions: self.recorder.actions().to_vec(),
            snapshots: self.recorder.snapshots().to_vec(),
            observations: self.recorder.observations().to_vec(),
            events: self.events.clone(),
        }
    }

    /// Record observations already built for the current tick.
    pub fn record_observations_from(&mut self, observations: &[Observation]) {
        if !self.recording {
            return;
        }
        self.recorder.record_observations(self.tick(), observations);
    }

    pub fn record_observations(&mut self) {
        if !self.recording {
            return;
        }
        let observations = self.observe_all();
        self.record_observations_from(&observations);
    }
}
