//! The default motion runtime is built outside the core and recorded in replay.
use sim_core::protocol::ActionPacket;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("sim-core is inside the workspace")
        .to_path_buf()
}

#[test]
fn unknown_character_has_no_provider() {
    let root = root();
    assert!(sim_bootstrap::provider_for_character(&root, "missing").is_err());
}

#[test]
fn core_runs_with_the_default_motion_runtime() {
    let root = root();
    let mut game =
        sim_bootstrap::load_match(&root, "content/scenarios/basic3v3.json").expect("match");
    let actions = vec![ActionPacket::default(); game.agents.len()];
    for _ in 0..3 {
        game.step(&actions);
    }
    let identities = game.provider_identities();
    assert!(identities
        .values()
        .all(|provider| provider.id == "placeholder" && provider.version == 1));
    let replay = game.replay();
    assert_eq!(replay.meta.providers, identities);
    sim_bootstrap::verify_replay(&replay, &root).expect("replay verifies");
}
