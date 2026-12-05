//! Motion and animation-context boundary shared by core and clients.
pub mod body;
pub mod hit_body;
pub mod pose;
pub mod provider;
pub mod provider_meta;
pub mod state;

pub use body::BodyDimensions;
pub use hit_body::{HitBodySpec, HitPartSpec, PartId};
pub use pose::{CapsulePose, HitPart, HitPose, PartPose, RoundBoxPose, SpherePose};
pub use provider::{MotionProvider, MotionWorld, PoseDecoder, Surface, WorldHit};
pub use provider_meta::{
    MotionProviderFactory, ProviderCompatibility, ProviderIdentity, ProviderRequest,
    PROVIDER_PROTOCOL_VERSION,
};
pub use state::{
    AdvanceContext, HandsState, MotionEvent, MotionEventKind, MotionInput, MotionState,
};
