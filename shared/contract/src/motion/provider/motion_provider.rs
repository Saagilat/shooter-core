//! Server-side motion provider trait.
use super::PoseDecoder;
use crate::motion::state::{AdvanceContext, MotionInput, MotionState};

/// Server-side motion transition service.
///
/// The provider is stateless. Per-agent state lives in `MotionState`, which the
/// core stores and passes to `advance`; one provider instance serves all agents
/// of its character.
/// `advance` is the only mutating operation, and `PoseDecoder::pose` reads the
/// resulting state.
pub trait MotionProvider: PoseDecoder {
    fn initial(&self, input: &MotionInput) -> MotionState;
    /// Advance provider state by one core tick. This is the only method that
    /// mutates `state`; call it once per tick before any `pose` query.
    fn advance(&self, state: &mut MotionState, ctx: &AdvanceContext<'_>);
}
