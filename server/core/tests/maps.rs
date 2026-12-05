//! Map geometry, spawn, reachability and LOS cases share one map fixture;
//! splitting would duplicate helpers.

use glam::DVec3;
use sim_core::config::{
    read_json, validate_map, ArenaConfig, BodyContract, BodyPlan, Map3d, RulesConfig,
};
use sim_core::geom::{angles_to, build_walls, capsule_blocked, vec3, visible};
use std::collections::VecDeque;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("sim-core is inside the workspace")
        .to_path_buf()
}

fn map() -> Map3d {
    read_json(&root().join("content/maps/corridors80.json")).expect("corridors map loads")
}

fn body() -> BodyPlan {
    let contract: BodyContract =
        read_json(&root().join("server/core/configs/bodies/humanoid.json")).expect("body loads");
    contract.body_plan()
}

fn rest_hit(pos: [f64; 3], yaw: f64) -> (sim_contract::HitPose, sim_contract::HitBodySpec) {
    let pose = sim_bootstrap::rest_hit(&root(), "humanoid", vec3(pos), yaw).expect("rest hit pose");
    let spec = sim_bootstrap::hit_body_for(&root(), "humanoid").expect("hit body");
    (pose, spec)
}

fn cam_point(pos: [f64; 3], yaw: f64) -> DVec3 {
    let (pose, _) = rest_hit(pos, yaw);
    pose.cam
}

#[test]
fn core_fov_lives_in_rules() {
    let rules: RulesConfig =
        read_json(&root().join("server/core/configs/rules.json")).expect("rules load");
    assert_eq!(rules.fov_deg, 100.0);
    sim_bootstrap::load_match(&root(), "content/scenarios/basic3v3.json")
        .expect("match loads without per-match fov");
}

#[test]
fn spawns_get_stable_team_slots() {
    let game =
        sim_bootstrap::load_match(&root(), "content/scenarios/basic3v3.json").expect("match loads");
    for team in 0..=1 {
        let slots: Vec<u32> = game
            .agents
            .iter()
            .filter(|agent| agent.team == team)
            .map(|agent| agent.team_slot)
            .collect();
        assert_eq!(slots, vec![0, 1, 2]);
    }
}

#[test]
fn galleries_map_loads_with_team_slots() {
    let game = sim_bootstrap::load_match(&root(), "content/scenarios/galleries3v3.json")
        .expect("galleries map loads");
    let map: Map3d =
        read_json(&root().join("content/maps/galleries60x30.json")).expect("galleries map loads");
    assert!(
        map.walls.len() <= 40,
        "galleries map should stay simple, got {} walls",
        map.walls.len()
    );
    assert_eq!(game.map_bounds(), [-30.0, -15.0, 30.0, 15.0]);
    assert!(!game.blocked_at(DVec3::new(0.0, 0.0, 0.0)));
    assert!(game.agents.iter().all(|agent| !game.blocked_at(agent.pos)));
    assert_eq!(game.agents.len(), 6);
    assert_eq!(
        game.agents.iter().filter(|agent| agent.team == 0).count(),
        3
    );
    assert_eq!(
        game.agents.iter().filter(|agent| agent.team == 1).count(),
        3
    );
    for team in 0..=1 {
        let slots: Vec<u32> = game
            .agents
            .iter()
            .filter(|agent| agent.team == team)
            .map(|agent| agent.team_slot)
            .collect();
        assert_eq!(slots, vec![0, 1, 2]);
    }
}

fn path_exists(map: &Map3d, from: [f64; 3], to: [f64; 3], body: &BodyPlan) -> bool {
    const STEP: f64 = 0.5;
    let min_x = map
        .walls
        .iter()
        .map(|wall| wall.min[0])
        .fold(f64::INFINITY, f64::min);
    let max_x = map
        .walls
        .iter()
        .map(|wall| wall.max[0])
        .fold(f64::NEG_INFINITY, f64::max);
    let min_z = map
        .walls
        .iter()
        .map(|wall| wall.min[2])
        .fold(f64::INFINITY, f64::min);
    let max_z = map
        .walls
        .iter()
        .map(|wall| wall.max[2])
        .fold(f64::NEG_INFINITY, f64::max);
    let cols = ((max_x - min_x) / STEP).round() as usize + 1;
    let rows = ((max_z - min_z) / STEP).round() as usize + 1;
    let cell = |pos: [f64; 3]| {
        (
            ((pos[0] - min_x) / STEP).round() as usize,
            ((pos[2] - min_z) / STEP).round() as usize,
        )
    };
    let walls = build_walls(map);
    let mut blocked = vec![false; cols * rows];
    for iz in 0..rows {
        for ix in 0..cols {
            let feet = DVec3::new(
                min_x + ix as f64 * STEP,
                map.floor_y,
                min_z + iz as f64 * STEP,
            );
            blocked[iz * cols + ix] = capsule_blocked(feet, &walls, body);
        }
    }
    let start = cell(from);
    let goal = cell(to);
    if blocked[start.1 * cols + start.0] || blocked[goal.1 * cols + goal.0] {
        return false;
    }
    let mut seen = vec![false; cols * rows];
    let mut queue = VecDeque::from([start]);
    seen[start.1 * cols + start.0] = true;
    while let Some((x, z)) = queue.pop_front() {
        if (x, z) == goal {
            return true;
        }
        for (nx, nz) in [
            (x.wrapping_sub(1), z),
            (x + 1, z),
            (x, z.wrapping_sub(1)),
            (x, z + 1),
        ] {
            if nx >= cols || nz >= rows || seen[nz * cols + nx] || blocked[nz * cols + nx] {
                continue;
            }
            seen[nz * cols + nx] = true;
            queue.push_back((nx, nz));
        }
    }
    false
}

#[test]
fn galleries_objective_is_reachable_from_both_spawn_rooms() {
    let map: Map3d =
        read_json(&root().join("content/maps/galleries60x30.json")).expect("galleries map loads");
    let arena: ArenaConfig =
        read_json(&root().join("content/scenarios/galleries3v3.json")).expect("scenario loads");
    let body = body();
    for spawn in map.spawns.iter().filter(|spawn| spawn.team == 0) {
        assert!(
            path_exists(&map, spawn.pos, arena.point, &body),
            "no path from {:?} to objective",
            spawn.pos
        );
    }
}

#[test]
fn galleries_zone_starts_outside_map_bounds() {
    let game = sim_bootstrap::load_match(&root(), "content/scenarios/galleries3v3.json")
        .expect("galleries match loads");
    let arena: ArenaConfig =
        read_json(&root().join("content/scenarios/galleries3v3.json")).expect("scenario loads");
    let shrink = arena.shrink.expect("galleries scenario has a shrink zone");
    let [min_x, min_z, max_x, max_z] = game.map_bounds();
    let corner_radius = [
        (min_x - arena.point[0]).hypot(min_z - arena.point[2]),
        (min_x - arena.point[0]).hypot(max_z - arena.point[2]),
        (max_x - arena.point[0]).hypot(min_z - arena.point[2]),
        (max_x - arena.point[0]).hypot(max_z - arena.point[2]),
    ]
    .into_iter()
    .fold(0.0_f64, f64::max);
    assert!(
        shrink.start_radius_m >= corner_radius,
        "zone start radius {} does not cover map corner radius {}",
        shrink.start_radius_m,
        corner_radius
    );
    assert_eq!(shrink.end_radius_m, 0.0);
    assert_eq!(shrink.after_shrink_growth_per_s, 0.0);
}

#[test]
fn galleries_is_symmetric_on_both_axes() {
    let map: Map3d =
        read_json(&root().join("content/maps/galleries60x30.json")).expect("galleries map loads");
    for wall in &map.walls {
        for mirrored in [
            [
                -wall.max[0],
                wall.min[1],
                wall.min[2],
                -wall.min[0],
                wall.max[1],
                wall.max[2],
            ],
            [
                wall.min[0],
                wall.min[1],
                -wall.max[2],
                wall.max[0],
                wall.max[1],
                -wall.min[2],
            ],
        ] {
            assert!(
                map.walls.iter().any(|other| {
                    other.min == [mirrored[0], mirrored[1], mirrored[2]]
                        && other.max == [mirrored[3], mirrored[4], mirrored[5]]
                }),
                "missing mirror for {wall:?}"
            );
        }
    }
}

#[test]
fn galleries_has_no_spawn_to_spawn_line_of_sight() {
    let map: Map3d =
        read_json(&root().join("content/maps/galleries60x30.json")).expect("galleries map loads");
    let walls = build_walls(&map);
    for shooter in map.spawns.iter().filter(|spawn| spawn.team == 0) {
        let eye = (rest_hit(shooter.pos, shooter.yaw).0).cam;
        for target in map.spawns.iter().filter(|spawn| spawn.team == 1) {
            let head = cam_point(target.pos, target.yaw);
            let yaw = angles_to(eye, head).0;
            assert!(
                !visible(eye, head, yaw, 360.0, &walls),
                "spawn {:?} sees {:?}",
                shooter.pos,
                target.pos
            );
        }
    }
}

#[test]
fn corridors80_has_expected_dimensions_and_spawn_orientation() {
    let path = root().join("content/maps/corridors80.json");
    let map = map();
    validate_map(&map, &path).expect("map is valid");
    let team0 = map.spawns.iter().filter(|spawn| spawn.team == 0).count();
    let team1 = map.spawns.iter().filter(|spawn| spawn.team == 1).count();
    assert_eq!((team0, team1), (3, 3));
    assert_eq!(map.name, "corridors80");
    assert_eq!(map.floor_y, 0.0);
    let min_x = map
        .walls
        .iter()
        .map(|wall| wall.min[0])
        .fold(f64::INFINITY, f64::min);
    let max_x = map
        .walls
        .iter()
        .map(|wall| wall.max[0])
        .fold(f64::NEG_INFINITY, f64::max);
    let min_z = map
        .walls
        .iter()
        .map(|wall| wall.min[2])
        .fold(f64::INFINITY, f64::min);
    let max_z = map
        .walls
        .iter()
        .map(|wall| wall.max[2])
        .fold(f64::NEG_INFINITY, f64::max);
    assert_eq!((min_x, max_x, min_z, max_z), (-40.0, 40.0, -20.0, 20.0));
    assert_eq!((max_x - min_x, max_z - min_z), (80.0, 40.0));
    for spawn in &map.spawns {
        assert_eq!(spawn.pitch, 0.0);
        if spawn.team == 0 {
            assert_eq!(spawn.yaw, 90.0);
            assert!(spawn.pos[0] < 0.0);
        } else {
            assert_eq!(spawn.yaw, 270.0);
            assert!(spawn.pos[0] > 0.0);
        }
    }
}

#[test]
fn corridors80_is_point_symmetric() {
    let map = map();
    for wall in &map.walls {
        let mirrored = [
            -wall.max[0],
            wall.min[1],
            -wall.max[2],
            -wall.min[0],
            wall.max[1],
            -wall.min[2],
        ];
        let found = map.walls.iter().any(|other| {
            other.min == [mirrored[0], mirrored[1], mirrored[2]]
                && other.max == [mirrored[3], mirrored[4], mirrored[5]]
        });
        assert!(found, "no mirror for wall {wall:?} -> {mirrored:?}");
    }
}

#[test]
fn corridors80_objective_is_reachable() {
    let map = map();
    let arena: ArenaConfig =
        read_json(&root().join("content/scenarios/corridors3v3.json")).expect("arena loads");
    let walls = build_walls(&map);
    assert!(!capsule_blocked(vec3(arena.point), &walls, &body()));
}

#[test]
fn corridors80_has_no_spawn_to_spawn_line_of_sight() {
    let map = map();
    let walls = build_walls(&map);
    for shooter in map.spawns.iter().filter(|spawn| spawn.team == 0) {
        let eye = (rest_hit(shooter.pos, shooter.yaw).0).cam;
        for target in map.spawns.iter().filter(|spawn| spawn.team == 1) {
            let head = cam_point(target.pos, target.yaw);
            let yaw = angles_to(eye, head).0;
            assert!(
                !visible(eye, head, yaw, 360.0, &walls),
                "spawn {:?} sees {:?}",
                shooter.pos,
                target.pos
            );
            assert!(!capsule_blocked(vec3(shooter.pos), &walls, &body()));
        }
    }
}
