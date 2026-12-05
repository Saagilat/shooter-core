//! Opaque per-agent motion state.
use serde::{Deserialize, Serialize};

/// Opaque provider-defined state, stored per agent and serialized into the replay.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct MotionState {
    pub bytes: Vec<u8>,
}
