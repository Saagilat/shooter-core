//! Per-part damage classes and weapon multipliers.
use sim_core::config::{read_json, WeaponTable};
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("sim-core is inside the workspace")
        .to_path_buf()
}

#[test]
fn provider_hit_parts_map_to_shared_damage_classes() {
    let spec = sim_bootstrap::hit_body_for(&root(), "humanoid").expect("hit body");
    let parts = spec;
    assert_eq!(parts.damage_class("head"), "head");
    assert_eq!(parts.damage_class("chest"), "torso");
    assert_eq!(parts.damage_class("hand_r"), "hand");
    assert_eq!(parts.damage_class("foot_l"), "foot");
    assert_eq!(parts.damage_class("knee_l"), "limb");
}

#[test]
fn weapons_multiply_by_damage_class_and_fall_back_to_default() {
    let weapons: WeaponTable =
        read_json(&root().join("server/core/configs/weapons.json")).expect("weapons");
    let ar = &weapons["ar"];
    assert!(ar.damage_multiplier("head") > ar.damage_multiplier("torso"));
    assert!(ar.damage_multiplier("torso") > ar.damage_multiplier("limb"));
    assert_eq!(ar.damage_multiplier("unknown_class"), ar.default_multiplier);
}
