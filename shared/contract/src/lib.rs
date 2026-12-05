//! Shared contracts and data types for core, animation providers and clients.
pub mod abilities;
pub mod body;
pub mod character;
pub mod combat;
pub mod gameplay;
pub mod match_config;
pub mod motion;
pub mod movement;
pub mod replay;

pub use abilities::*;
pub use body::*;
pub use character::*;
pub use combat::*;
pub use gameplay::*;
pub use match_config::*;
pub use motion::*;
pub use movement::*;
pub use replay::*;

/// Version of the hit-pose contract. Bumped when the pose changes hits.
pub const POSE_VERSION: u32 = 13;
