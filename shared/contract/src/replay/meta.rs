//! Replay metadata shared by core, tools and viewer.
use crate::motion::ProviderIdentity;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReplayMeta {
    pub version: u32,
    pub core_version: String,
    pub name: String,
    /// Character rig id and hit-pose contract version.
    pub character: String,
    pub pose_version: u32,
    /// Provider identity per character; a match may mix providers.
    pub providers: BTreeMap<String, ProviderIdentity>,
    pub seed: u64,
    pub config_path: String,
    pub config_hash: String,
    pub map_name: String,
    pub tick_hz: f64,
    pub noise_model: bool,
}
