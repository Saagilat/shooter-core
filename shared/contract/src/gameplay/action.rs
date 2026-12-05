//! Action packets sent from controllers to the core.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct MoveInput {
    pub forward: f64,
    pub right: f64,
    pub sprint: bool,
    pub sneak: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ActionPacket {
    pub seq: u64,
    pub tick: u64,
    pub input: MoveInput,
    pub aim_yaw: f64,
    pub aim_pitch: f64,
    pub fire: bool,
    pub ads: bool,
    pub crouch: bool,
    pub reload: bool,
    pub lean: i8,
    pub heal: u8,
    pub drone: bool,
}

impl Default for ActionPacket {
    fn default() -> Self {
        Self {
            seq: 0,
            tick: 0,
            input: MoveInput::default(),
            aim_yaw: 0.0,
            aim_pitch: 0.0,
            fire: false,
            ads: false,
            crouch: false,
            reload: false,
            lean: 0,
            heal: 0,
            drone: false,
        }
    }
}
