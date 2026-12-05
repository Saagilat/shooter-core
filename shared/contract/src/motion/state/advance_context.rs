//! Inputs for one provider advance call.
use super::{MotionEvent, MotionInput};
use crate::motion::provider::MotionWorld;

/// Inputs for one advance call.
pub struct AdvanceContext<'a> {
    pub input: &'a MotionInput,
    pub events: &'a [MotionEvent],
    pub world: &'a dyn MotionWorld,
}
