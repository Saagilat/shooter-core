//! Player-legal observation: visibility, hearing and hidden-state guarantees.
use glam::DVec3;
use sim_core::game::Match;
use sim_core::protocol::{ActionPacket, OBSERVATION_VERSION};
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("sim-core is inside the workspace")
        .to_path_buf()
}

fn game() -> Match {
    sim_bootstrap::load_match(&root(), "content/scenarios/basic3v3.json")
        .expect("match config loads")
}

#[test]
fn observation_has_self_hud_and_objective() {
    let mut game = game();
    game.agents[0].hp = 100.0;
    let observation = game.observe(0);
    assert_eq!(observation.version, OBSERVATION_VERSION);
    assert_eq!(observation.me.mag, 30);
    assert_eq!(observation.me.state.ammo, 30);
    assert_eq!(observation.me.state.hp, 100.0);
    assert!(observation.teammates.len() <= 2);
    assert_eq!(observation.objective.round_time_s, game.round_time_s());
    assert!(observation.objective.radius_m > 0.0);
}

#[test]
fn stance_is_visible_in_self_and_contacts() {
    let mut game = game();
    game.agents[0].pos = DVec3::ZERO;
    game.agents[0].yaw = 0.0;
    game.agents[0].pitch = 0.0;
    game.agents[3].pos = DVec3::new(0.0, 0.0, 5.0);
    game.agents[3].crouch = true;
    game.agents[3].crouch_amount = 1.0;
    game.sync_motion();
    let observation = game.observe(0);
    assert_eq!(observation.me.state.crouch_amount, 0.0);
    let enemy = observation
        .enemies
        .iter()
        .find(|enemy| enemy.agent == 3)
        .expect("enemy is visible");
    assert!(enemy.crouch);
    assert_eq!(enemy.crouch_amount, 1.0);
}

#[test]
fn observation_only_lists_visible_teammates() {
    let mut game = game();
    game.agents[0].pos = DVec3::ZERO;
    game.agents[0].yaw = 0.0;
    game.agents[1].pos = DVec3::new(0.0, 0.0, 5.0);
    game.agents[2].pos = DVec3::new(0.0, 0.0, -5.0);
    game.sync_motion();
    let observation = game.observe(0);
    assert_eq!(observation.teammates.len(), 1);
    assert_eq!(observation.teammates[0].agent, 1);
}

#[test]
fn reset_is_deterministic_for_same_seed() {
    let mut first = game();
    let mut second = game();
    let actions = vec![ActionPacket::default(); first.agents.len()];
    for _ in 0..20 {
        first.step(&actions);
    }
    first.reset(7);
    second.reset(7);
    assert_eq!(first.tick(), 0);
    assert_eq!(first.result().events.len(), 1);
    assert_eq!(first.observe(0), second.observe(0));
    for _ in 0..30 {
        first.step(&actions);
        second.step(&actions);
    }
    assert_eq!(first.observe(0), second.observe(0));
    assert_eq!(first.tick(), second.tick());
}

#[test]
fn observation_reports_sound_sector() {
    let mut game = game();
    game.agents[0].pos = DVec3::ZERO;
    game.agents[0].yaw = 0.0;
    game.agents[1].pos = DVec3::new(0.0, 0.0, 5.0);
    game.agents[1].vel = DVec3::X * 5.0;
    game.agents[1].sprinting = true;
    game.sync_motion();
    let observation = game.observe(0);
    assert!(observation.sounds.iter().any(|cue| cue.sector == 0));
}

#[test]
fn sound_elevation_uses_world_height() {
    let mut game = game();
    for index in 2..game.agents.len() {
        game.agents[index].pos = DVec3::new(100.0, 0.0, 100.0);
    }
    game.agents[0].pos = DVec3::ZERO;
    game.agents[0].yaw = 0.0;
    game.agents[1].pos = DVec3::new(0.0, 4.0, 5.0);
    game.agents[1].sprinting = true;
    game.sync_motion();
    let high = game.observe(0);
    assert!(
        high.sounds.iter().any(|cue| cue.elevation == 2),
        "raised source must use the high band"
    );

    game.agents[1].pos = DVec3::new(0.0, -2.0, 5.0);
    game.sync_motion();
    let low = game.observe(0);
    assert!(
        low.sounds.iter().any(|cue| cue.elevation == 0),
        "lowered source must use the low band"
    );
}

#[test]
fn sound_sector_wraps_around_zero() {
    let mut game = game();
    for index in 3..game.agents.len() {
        game.agents[index].pos = DVec3::new(100.0, 0.0, 100.0);
    }
    game.agents[0].pos = DVec3::ZERO;
    game.agents[0].yaw = 0.0;
    for (index, angle) in [(1, 354.0_f64), (2, 6.0)] {
        let radians = angle.to_radians();
        game.agents[index].pos = DVec3::new(radians.sin() * 5.0, 0.0, radians.cos() * 5.0);
        game.agents[index].sprinting = true;
    }
    game.sync_motion();
    let observation = game.observe(0);
    let sectors: Vec<u8> = observation.sounds.iter().map(|cue| cue.sector).collect();
    assert!(
        sectors.contains(&15),
        "354 degrees must wrap to the last sector"
    );
    assert!(sectors.contains(&0), "6 degrees must use the first sector");
    assert!(sectors.iter().all(|sector| *sector < 16));
}

#[test]
fn observation_marks_sound_through_wall() {
    let mut game = game();
    game.agents[0].pos = DVec3::ZERO;
    game.agents[0].yaw = 0.0;
    game.agents[1].pos = DVec3::new(-5.0, 0.0, 0.0);
    game.agents[1].vel = DVec3::X * 5.0;
    game.agents[1].sprinting = true;
    game.sync_motion();
    let observation = game.observe(0);
    assert!(observation.sounds.iter().any(|cue| cue.through_wall));
}

#[test]
fn observation_only_lists_visible_enemies() {
    let mut game = game();
    game.agents[0].pos = DVec3::ZERO;
    game.agents[0].yaw = 0.0;
    game.agents[3].pos = DVec3::new(0.0, 0.0, 5.0);
    game.agents[4].pos = DVec3::new(0.0, 0.0, -5.0);
    game.agents[5].pos = DVec3::new(0.0, 0.0, -6.0);
    game.sync_motion();
    let observation = game.observe(0);
    assert!(
        observation.enemies.iter().any(|enemy| enemy.agent == 3),
        "enemy in front must be visible"
    );
    assert!(
        !observation.enemies.iter().any(|enemy| enemy.agent == 4),
        "enemy behind must stay hidden"
    );
    assert!(
        !observation.enemies.iter().any(|enemy| enemy.agent == 5),
        "enemy behind must stay hidden"
    );
}

#[test]
fn visible_contacts_do_not_expose_hidden_state() {
    let mut game = game();
    game.agents[0].pos = DVec3::ZERO;
    game.agents[0].yaw = 0.0;
    game.agents[3].pos = DVec3::new(0.0, 0.0, 5.0);
    game.sync_motion();
    let observation = game.observe(0);
    let enemy = observation
        .enemies
        .iter()
        .find(|enemy| enemy.agent == 3)
        .expect("enemy is visible");
    let value = serde_json::to_value(enemy).expect("contact serializes");
    for hidden in ["hp", "shield", "vel", "ammo", "cooldown"] {
        assert!(
            value.get(hidden).is_none(),
            "contact must not expose {hidden}"
        );
    }
}

#[test]
fn ads_narrows_the_eye_fov() {
    let mut game = game();
    let hip = game.effective_fov(0);
    game.agents[0].ads_amount = 1.0;
    let ads = game.effective_fov(0);
    assert!(ads < hip, "ADS FOV {ads} must be narrower than hip {hip}");
}
