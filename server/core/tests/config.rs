use serde::de::DeserializeOwned;
use serde_json::{json, Value};
use sim_contract::{HitBodySpec, PartPose};
use sim_core::config::{
    read_json, validate_body, validate_hit_body_spec, validate_pose, validate_weapon, ArenaConfig,
    BodyContract, DroneConfig, Heals, Map3d, MovementConfig, RangeConfig, RulesConfig, SoundConfig,
    WeaponTable, WorldConfig,
};
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("sim-core is inside the workspace")
        .to_path_buf()
}

fn read_value(relative: &str) -> Value {
    let text = std::fs::read_to_string(root().join(relative)).expect("config file reads");
    serde_json::from_str(&text).expect("config file parses as JSON")
}

fn rejects_unknown<T: DeserializeOwned>(relative: &str) {
    let mut value = read_value(relative);
    value
        .as_object_mut()
        .expect("config root is an object")
        .insert("unknown_probe".to_string(), json!(true));
    let result = serde_json::from_value::<T>(value);
    assert!(
        result.is_err(),
        "{relative} accepted an unknown top-level field"
    );
}

#[test]
fn configs_reject_unknown_top_level_fields() {
    rejects_unknown::<RangeConfig>("content/ranges/basic.json");
    rejects_unknown::<BodyContract>("server/core/configs/bodies/humanoid.json");
    rejects_unknown::<Map3d>("content/maps/arena3d.json");
    rejects_unknown::<RulesConfig>("server/core/configs/rules.json");
    rejects_unknown::<MovementConfig>("server/core/configs/movement.json");
    rejects_unknown::<Heals>("server/core/configs/heals.json");
    rejects_unknown::<DroneConfig>("server/core/configs/drone.json");
    rejects_unknown::<SoundConfig>("server/core/configs/sound.json");
    rejects_unknown::<WorldConfig>("server/core/configs/world.json");
    rejects_unknown::<ArenaConfig>("content/scenarios/basic3v3.json");
}

#[test]
fn body_contract_and_character_hit_body_validate() {
    let body_path = root().join("server/core/configs/bodies/humanoid.json");
    let body: BodyContract = read_json(&body_path).expect("body loads");
    validate_body(&body, &body_path).expect("body validates");
    let spec = sim_bootstrap::hit_body_for(&root(), "humanoid").expect("provider hit body");
    validate_hit_body_spec(&spec, &body_path).expect("hit body validates");
}

fn rest_pose_and_parts() -> (sim_contract::HitPose, HitBodySpec) {
    let spec = sim_bootstrap::hit_body_for(&root(), "humanoid").expect("hit body");
    let parts = spec;
    let pose =
        sim_bootstrap::rest_hit(&root(), "humanoid", glam::DVec3::ZERO, 0.0).expect("rest pose");
    (pose, parts)
}

#[test]
fn pose_validation_accepts_the_placeholder_pose() {
    let (pose, parts) = rest_pose_and_parts();
    validate_pose(&pose, &parts).expect("rest pose is valid");
}

#[test]
fn pose_validation_rejects_a_missing_part() {
    let (mut pose, parts) = rest_pose_and_parts();
    pose.parts.pop();
    assert!(validate_pose(&pose, &parts).is_err());
}

#[test]
fn pose_validation_rejects_non_finite_geometry() {
    let (mut pose, parts) = rest_pose_and_parts();
    let part = pose
        .parts
        .iter_mut()
        .find(|part| matches!(part.shape, PartPose::Sphere(_)))
        .expect("sphere part");
    if let PartPose::Sphere(sphere) = &mut part.shape {
        sphere.radius_m = f64::NAN;
    }
    assert!(validate_pose(&pose, &parts).is_err());
}

#[test]
fn crouch_capability_requires_a_crouch_height() {
    let body_path = root().join("server/core/configs/bodies/humanoid.json");
    let mut body: BodyContract = read_json(&body_path).expect("body loads");
    body.collision.crouch_height_m = Some(0.1);
    let error = validate_body(&body, &body_path).expect_err("bad crouch height must be rejected");
    assert!(error.to_string().contains("crouch collision height"));
}

#[test]
fn weapon_entries_reject_unknown_fields() {
    let mut value = read_value("server/core/configs/weapons.json");
    let weapons = value.as_object_mut().expect("weapon table is an object");
    for weapon in weapons.values_mut() {
        weapon
            .as_object_mut()
            .expect("weapon is an object")
            .insert("unknown_probe".to_string(), json!(true));
    }
    let result = serde_json::from_value::<WeaponTable>(value);
    assert!(result.is_err(), "weapon accepted an unknown field");
}

#[test]
fn dead_config_keys_are_removed() {
    let rules = read_value("server/core/configs/rules.json");
    for key in [
        "shield_modifier",
        "burst_cap",
        "burst_bonus",
        "reaction_s",
        "reaction_sigma_ln",
        "reaction_fail_chance",
        "reaction_fail_extra_s",
        "strafe_mps",
        "walk_mps",
        "sprint_mps",
        "accel_mps2",
        "decel_mps2",
        "overcharge_rate",
        "overcharge_min_shield",
        "ads_recoil_recovery_multiplier",
        "ads_aim_error_multiplier",
        "fire_align_slack_m",
        "aim_drift_mrad",
        "aim_drift_tau_s",
        "friendly_hold_m",
    ] {
        assert!(rules.get(key).is_none(), "rules still has {key}");
    }
    for key in [
        "regen_per_s",
        "regen_delay_s",
        "weapon_follow_hip_hz",
        "weapon_follow_ads_hz",
        "sway_slow_mrad",
        "sway_fast_mrad",
        "sway_ads_multiplier",
        "recoil_reset_s",
        "hip_move_penalty_mrad_per_mps",
        "ads_move_penalty_mrad_per_mps",
        "speed_penalty_ref_m",
        "crouch_sway_multiplier",
    ] {
        assert!(rules.get(key).is_some(), "rules is missing {key}");
    }

    let movement = read_value("server/core/configs/movement.json");
    for key in ["model", "linear", "ads_requires_no_sprint", "ads_timing"] {
        assert!(movement.get(key).is_none(), "movement still has {key}");
    }

    let sound = read_value("server/core/configs/sound.json");
    for key in ["zone_audio", "zone_tick_s"] {
        assert!(sound.get(key).is_none(), "sound still has {key}");
    }

    let drone = read_value("server/core/configs/drone.json");
    for key in ["destructible", "visible_in_flight", "shared_info"] {
        assert!(drone.get(key).is_none(), "drone still has {key}");
    }

    let weapons = read_value("server/core/configs/weapons.json");
    for (name, weapon) in weapons.as_object().expect("weapon table") {
        assert!(weapon.get("name").is_none(), "weapon {name} still has name");
        assert!(
            weapon.get("falloff").is_some(),
            "weapon {name} has no falloff"
        );
        for key in [
            "spread_hip_mrad",
            "spread_ads_mrad",
            "recoil_per_shot_mrad",
            "recoil_max_mrad",
            "ads_fov_scale",
        ] {
            assert!(weapon.get(key).is_none(), "weapon {name} still has {key}");
        }
        assert!(
            weapon.get("recoil_pattern").is_some(),
            "weapon {name} has no recoil pattern"
        );
        assert!(
            weapon.get("sights").is_some(),
            "weapon {name} has no sights"
        );
    }

    let heals = read_value("server/core/configs/heals.json");
    for (name, heal) in heals.as_object().expect("heals table") {
        assert!(heal.get("name").is_none(), "heal {name} still has name");
    }
}

#[test]
fn bundled_scenarios_and_ranges_reference_parseable_maps() {
    for path in json_files("content/scenarios") {
        let arena: ArenaConfig =
            read_json(&path).unwrap_or_else(|error| panic!("{path:?}: {error}"));
        let map_path = root().join(&arena.map);
        let _: Map3d = read_json(&map_path).unwrap_or_else(|error| panic!("{map_path:?}: {error}"));
    }
    for path in json_files("content/ranges") {
        let range: RangeConfig =
            read_json(&path).unwrap_or_else(|error| panic!("{path:?}: {error}"));
        let map_path = root().join(&range.map);
        let _: Map3d = read_json(&map_path).unwrap_or_else(|error| panic!("{map_path:?}: {error}"));
    }
}

fn json_files(relative: &str) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(root().join(relative))
        .expect("config directory reads")
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
        .collect();
    files.sort();
    files
}

#[test]
fn every_weapon_validates_and_falloff_is_piecewise_linear() {
    let path = root().join("server/core/configs/weapons.json");
    let table: WeaponTable = read_json(&path).expect("weapons load");
    for (name, weapon) in &table {
        validate_weapon(name, weapon, &path).expect("weapon validates");
    }
    let ar = table.get("ar").expect("ar exists");
    assert!((ar.falloff_multiplier(0.0) - 1.0).abs() < 1e-9);
    assert!((ar.falloff_multiplier(20.0) - 1.0).abs() < 1e-9);
    assert!((ar.falloff_multiplier(35.0) - 0.85).abs() < 1e-9);
    assert!((ar.falloff_multiplier(50.0) - 0.55).abs() < 1e-9);
    assert!((ar.falloff_multiplier(90.0) - 0.22).abs() < 1e-9);
    assert!((ar.falloff_multiplier(200.0) - 0.22).abs() < 1e-9);
    let middle = ar.falloff_multiplier(27.5);
    assert!(middle < 1.0 && middle > 0.85, "mid falloff {middle}");
}
