use glam::DVec3;
use sim_core::config::{read_json, SightTable, WeaponTable};
use sim_core::geom::ShotKind;
use sim_core::movement::try_move;
use sim_core::range::Range;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("sim-core is inside the workspace")
        .to_path_buf()
}

fn range() -> Range {
    sim_bootstrap::load_range(&root(), "content/ranges/basic.json").expect("range config loads")
}

fn target_aim(range: &Range) -> (f64, f64) {
    range.aim_at_target()
}

#[test]
fn ads_reduces_recoil_and_sway() {
    let table: WeaponTable =
        read_json(&root().join("server/core/configs/weapons.json")).expect("weapons load");
    let ar = table.get("ar").expect("ar exists");
    assert!(ar.sway_scale > 0.0);
    assert!(!ar.recoil_pattern.is_empty());
    assert!(ar.ads_recoil_multiplier < 1.0);
    let sights: SightTable =
        read_json(&root().join("server/core/configs/sights.json")).expect("sights load");
    assert!(sights["1x"].fov_scale < 1.0);
    assert!(ar.sights.iter().any(|name| name == "1x"));
}

#[test]
fn shot_aimed_at_head_hits_head() {
    let mut range = range();
    let (yaw, pitch) = target_aim(&range);
    let shot = range.shoot(yaw, pitch);
    assert_eq!(shot.damage_class.as_deref(), Some("head"));
    assert!(shot.distance > 11.0 && shot.distance < 12.0);
}

#[test]
fn slightly_down_hits_body() {
    let mut range = range();
    let shot = range.shoot(0.0, -3.0);
    assert_eq!(shot.damage_class.as_deref(), Some("torso"));
}

#[test]
fn shot_up_misses() {
    let mut range = range();
    let shot = range.shoot(0.0, 10.0);
    assert_eq!(shot.kind, ShotKind::Miss);
    assert_eq!(shot.damage, 0.0);
}

#[test]
fn side_shot_hits_wall() {
    let mut range = range();
    let shot = range.shoot(90.0, 0.0);
    assert_eq!(shot.kind, ShotKind::Wall);
    assert_eq!(shot.damage, 0.0);
}

#[test]
fn body_shot_breaks_shield_first() {
    let mut range = range();
    let shot = range.shoot(0.0, -3.0);
    assert_eq!(shot.damage_class.as_deref(), Some("torso"));
    assert!((shot.shield_after - 25.0).abs() < 1e-9);
    assert!((shot.hp_after - 150.0).abs() < 1e-9);
    assert!((shot.damage - 25.0).abs() < 1e-9);
}

#[test]
fn capsule_stops_at_wall() {
    let range = range();
    let body = range.body_contract.body_plan();
    let start = DVec3::new(9.0, 0.0, 0.0);
    let moved = try_move(
        start,
        DVec3::new(1.0, 0.0, 1.0),
        &range.walls,
        &body,
        body.collision.height_m,
    );
    assert!(moved.x < 9.75, "capsule crossed the wall: {}", moved.x);
    assert!(moved.z > start.z, "capsule did not slide along the wall");
}

#[test]
fn head_shot_with_full_shield_does_not_touch_hp() {
    let mut range = range();
    let (yaw, pitch) = target_aim(&range);
    let shot = range.shoot(yaw, pitch);
    assert_eq!(shot.damage_class.as_deref(), Some("head"));
    assert!((shot.shield_after - 25.0).abs() < 1e-9);
    assert!((shot.hp_after - 150.0).abs() < 1e-9);
}
