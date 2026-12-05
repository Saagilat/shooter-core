//! Character catalog, body references and provider-visible package data.
use std::path::{Path, PathBuf};

use sim_core::config::{read_json, resolve, BodyContract, CharacterCatalog, CharacterManifest};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("sim-core is inside the workspace")
        .to_path_buf()
}

#[test]
fn catalog_lists_character_packages() {
    let catalog: CharacterCatalog =
        read_json(&root().join("content/characters.json")).expect("catalog");
    assert!(!catalog.is_empty());
    for manifest_rel in catalog.values() {
        let manifest_path = resolve(&root(), manifest_rel);
        let manifest: CharacterManifest = read_json(&manifest_path).expect("character manifest");
        let body_path = resolve(&root(), &manifest.body);
        let _body: BodyContract = read_json(&body_path).expect("body contract");
        assert_eq!(manifest.motion.identity.id, "placeholder");
        assert_eq!(manifest.motion.identity.version, 1);
    }
    let ids = sim_bootstrap::validate_characters(&root()).expect("packages validate");
    assert_eq!(ids.len(), catalog.len());
}

#[test]
fn drone_scenario_loads_with_hover_capabilities() {
    let root = root();
    let mut game = sim_bootstrap::load_match(&root, "content/scenarios/drone-demo.json")
        .expect("drone match loads");
    let mut action = sim_core::protocol::ActionPacket::default();
    action.input.sprint = true;
    action.crouch = true;
    action.ads = true;
    action.lean = 1;
    let actions = vec![action; game.agents.len()];
    game.step(&actions);
    assert!(!game.agents[0].sprinting);
    assert!(!game.agents[0].crouch);
    assert!(!game.agents[0].ads);
    assert_eq!(game.agents[0].lean_dir, 0);
    assert_eq!(game.agents[0].character, "drone");
}
