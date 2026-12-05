//! Current hands action mapped from gameplay state.

/// Current hands action, mapped from core gameplay state.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum HandsState {
    #[default]
    Idle,
    Reloading {
        progress: f64,
    },
    Healing {
        progress: f64,
    },
    Drone {
        phase: f64,
    },
}
