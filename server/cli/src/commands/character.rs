//! `sim-cli character`: validate character packages.
use crate::util::workspace_root;

pub fn run() {
    let root = workspace_root();
    let ids = sim_bootstrap::validate_characters(&root).unwrap_or_else(|error| {
        eprintln!("character validation failed: {error}");
        std::process::exit(1);
    });
    println!("characters: {}", ids.join(", "));
    println!("character packages: OK");
}
