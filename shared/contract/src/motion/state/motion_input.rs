//! Raw gameplay state passed to a motion provider.
use super::HandsState;
use glam::DVec3;

/// Raw gameplay state passed to a motion provider.
///
/// Deliberately contains no body yaw, gait or foot data: those are owned by
/// the provider and live in `MotionState`.
#[derive(Debug, Clone)]
pub struct MotionInput {
    pub pos: DVec3,
    pub velocity: DVec3,
    pub aim_yaw_deg: f64,
    pub aim_pitch_deg: f64,
    pub weapon_yaw_deg: f64,
    pub weapon_pitch_deg: f64,
    pub lean_side: i8,
    pub lean_amount: f64,
    pub ads_amount: f64,
    pub crouch_amount: f64,
    pub sprinting: bool,
    pub ads: bool,
    pub crouch: bool,
    pub sneak: bool,
    pub wants_move: bool,
    pub travelled_m: f64,
    pub dt: f64,
    pub alive: bool,
    pub weapon: String,
    pub hands: HandsState,
}

impl MotionInput {
    /// Minimal input for `initial` and `reset`: spawn position, facing and stance.
    pub fn at_spawn(
        pos: DVec3,
        yaw_deg: f64,
        crouch_amount: f64,
        ads_amount: f64,
        weapon: String,
    ) -> Self {
        Self {
            pos,
            velocity: DVec3::ZERO,
            aim_yaw_deg: yaw_deg,
            aim_pitch_deg: 0.0,
            weapon_yaw_deg: yaw_deg,
            weapon_pitch_deg: 0.0,
            lean_side: 0,
            lean_amount: 0.0,
            ads_amount,
            crouch_amount,
            sprinting: false,
            ads: false,
            crouch: false,
            sneak: false,
            wants_move: false,
            travelled_m: 0.0,
            dt: 0.0,
            alive: true,
            weapon,
            hands: HandsState::Idle,
        }
    }
}
