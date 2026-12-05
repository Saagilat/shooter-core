//! Shared CLI helpers.
use std::path::{Path, PathBuf};

pub fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("sim-cli lives inside the workspace")
        .to_path_buf()
}
