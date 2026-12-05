//! Headless 3D core for the balance range.
pub mod combat;
pub mod config;
pub mod game;
pub mod mechanics;
pub mod protocol;
pub mod range;
pub mod replay;
pub mod validation;
pub mod world;

pub(crate) use combat::damage;
pub use combat::{aim, visibility};
pub use mechanics::{drone, hands, heal, lean, movement, stance};
pub use world::{capabilities, geom, motion_world};

#[cfg(test)]
mod test_support;
