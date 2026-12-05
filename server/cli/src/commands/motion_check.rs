//! `sim-cli motion-check`: deterministic provider pose check.
use crate::motion_check;
use crate::util::workspace_root;

pub fn run(args: &[String]) {
    let root = workspace_root();
    motion_check::run(&root, args).unwrap_or_else(|error| {
        eprintln!("motion check failed: {error}");
        std::process::exit(1);
    });
}
