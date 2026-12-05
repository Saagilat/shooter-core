//! World query data available to animation providers.
use glam::DVec3;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Surface {
    Floor,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorldHit {
    pub point: DVec3,
    pub normal: DVec3,
    pub distance: f64,
    pub surface: Surface,
}
