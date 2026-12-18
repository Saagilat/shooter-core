//! Body visibility and exposed-part shooting.
use glam::DVec3;
use sim_core::config::{Map3d, Wall3d};
use sim_core::geom::{angles_to, build_walls, forward, resolve_targets, ShotKind, TargetBody};
use sim_core::visibility::body_visible;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("sim-core is inside the workspace")
        .to_path_buf()
}

fn hit_parts() -> sim_contract::HitBodySpec {
    sim_bootstrap::hit_body_for(&root(), "humanoid").expect("hit body")
}

fn upright_hit(feet: DVec3) -> sim_contract::HitPose {
    sim_bootstrap::rest_hit(&root(), "humanoid", feet, 0.0).expect("rest hit pose")
}

fn wall(min: [f64; 3], max: [f64; 3]) -> Vec<sim_core::geom::Wall> {
    let map = Map3d {
        name: "visibility".to_string(),
        floor_y: 0.0,
        walls: vec![Wall3d { min, max }],
        spawns: Vec::new(),
    };
    build_walls(&map)
}

#[test]
fn contact_is_visible() {
    let game =
        sim_bootstrap::load_match(&root(), "content/scenarios/basic3v3.json").expect("match loads");
    let observation = game.observe(0);
    let enemy = observation.enemies.first().expect("enemy is visible");
    assert!(game.visible(0, enemy.agent));
}

#[test]
fn wall_hides_the_body() {
    let hit_parts = hit_parts();
    let walls = wall([-2.0, 0.0, -1.5], [2.0, 4.0, -1.4]);
    let target = upright_hit(DVec3::ZERO);
    let cam = DVec3::new(0.0, 1.7, -3.0);
    assert!(!body_visible(cam, 0.0, 100.0, &target, &hit_parts, &walls));
}

#[test]
fn clear_line_exposes_the_body() {
    let hit_parts = hit_parts();
    let target = upright_hit(DVec3::ZERO);
    let cam = DVec3::new(0.0, 1.7, -3.0);
    assert!(body_visible(cam, 0.0, 100.0, &target, &hit_parts, &[]));
}

#[test]
fn exposed_lower_part_can_be_shot() {
    let hit_parts = hit_parts();
    let walls = wall([-2.0, 0.3, -0.25], [2.0, 4.0, -0.15]);
    let target = upright_hit(DVec3::ZERO);
    let cam = DVec3::new(0.0, 1.7, -3.0);
    assert!(body_visible(cam, 0.0, 100.0, &target, &hit_parts, &walls));

    let lower = target
        .parts
        .iter()
        .find(|part| part.part_name.as_str().starts_with("foot_"))
        .map(|part| match part.shape {
            sim_contract::PartPose::Capsule(capsule) => (capsule.a + capsule.b) * 0.5,
            sim_contract::PartPose::RoundBox(round_box) => round_box.center,
            sim_contract::PartPose::Sphere(sphere) => sphere.center,
        })
        .expect("foot part");

    let (yaw, pitch) = angles_to(cam, lower);
    let result = resolve_targets(
        cam,
        forward(yaw, pitch),
        100.0,
        &walls,
        std::slice::from_ref(&TargetBody::from_pose(target)),
        None,
    );
    assert_eq!(result.victim, Some(0));
    assert_eq!(result.shot.kind, ShotKind::Hit);
}
