//! Synthetic agents: perception, policy, mechanical execution and control.
//!
//! The crate depends on the player-legal contract only. Core state and training
//! types never cross this boundary.
mod controller;
mod decision;
mod map;
mod mechanical;
mod perception;
mod pipeline;
mod policy;
mod profile;
mod rng;

pub use controller::{Controller, MotorCommand};
pub use decision::{Decision, Focus};
pub use map::MapGeometry;
pub use mechanical::MechanicalLayer;
pub use perception::{PerceptionLayer, SyntheticObservation};
pub use pipeline::SyntheticAgentPipeline;
pub use policy::{Policy, ScriptedPolicy};
pub use profile::{AgentProfile, MechanicalProfile, PerceptionProfile, PolicyProfile};

#[cfg(test)]
mod test_support;
