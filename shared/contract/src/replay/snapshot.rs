//! Replay snapshots shared by core, tools and viewer.
use crate::gameplay::PrivateAgentState;
use crate::motion::MotionState;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AgentSnapshot {
    pub state: PrivateAgentState,
    pub character: String,
    /// Provider-owned motion state: body yaw, turn, gait and foot plants.
    pub motion: MotionState,
    pub weapon_yaw: f64,
    pub weapon_pitch: f64,
    pub ads_amount: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Snapshot {
    pub tick: u64,
    pub time: f64,
    pub hold: [f64; 2],
    pub winner: Option<u8>,
    pub finished: bool,
    pub agents: Vec<AgentSnapshot>,
}
