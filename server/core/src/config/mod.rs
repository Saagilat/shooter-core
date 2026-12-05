//! JSON config loading for the headless core.
use std::path::PathBuf;

mod abilities;
mod body;
mod character;
mod combat;
mod load;
mod movement;
mod world;

pub use abilities::*;
pub use body::*;
pub use character::*;
pub use combat::*;
pub use load::*;
pub use movement::*;
pub use world::*;

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("cannot read {path}: {source}")]
    Read {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("cannot parse {path}: {source}")]
    Parse {
        path: PathBuf,
        source: serde_json::Error,
    },
    #[error("invalid config {path}: {reason}")]
    Invalid { path: PathBuf, reason: String },
}
