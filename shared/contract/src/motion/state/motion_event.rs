//! Gameplay events that may drive animation.
use glam::DVec3;

/// Gameplay events that may drive animation. They flow from core to provider.
#[derive(Debug, Clone, PartialEq)]
pub struct MotionEvent {
    pub seq: u64,
    pub kind: MotionEventKind,
}

#[derive(Debug, Clone, PartialEq)]
pub enum MotionEventKind {
    Fired,
    Hit { part: String, direction: DVec3 },
    Died { direction: DVec3 },
}
