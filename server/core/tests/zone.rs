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

fn charge_game() -> Match {
    sim_bootstrap::load_match(&root(), "content/scenarios/charge_zone3v3.json")
        .expect("charge match loads")
}

fn step_ticks(game: &mut Match, ticks: usize) {
    let actions = vec![ActionPacket::default(); game.agents.len()];
    for _ in 0..ticks {
        game.step(&actions);
    }
}

#[test]
fn charge_zone_is_in_observation() {
    let game = charge_game();
    let observation = game.observe(0);
    assert_eq!(observation.version, OBSERVATION_VERSION);
    assert!((observation.objective.charge_radius_m - 3.0).abs() < 1e-9);
    assert!((observation.objective.zone_radius_m - 14.0).abs() < 1e-9);
    assert!(!observation.objective.zone_active);
}

#[test]
fn point_hold_does_not_win_in_charge_mode() {
    let mut game = charge_game();
    for agent in game.agents.iter_mut().take(3) {
        agent.pos = glam::DVec3::ZERO;
    }
    step_ticks(&mut game, 1280);
    assert!(!game.is_finished(), "point hold must not end charge mode");
}

#[test]
fn charge_only_on_full_shield_inside_zone() {
    let mut game = charge_game();
    for agent in game.agents.iter_mut().take(3) {
        agent.pos = glam::DVec3::ZERO;
    }
    step_ticks(&mut game, 128);
    assert!(
        game.agents[0].shield > 50.0,
        "shield {}",
        game.agents[0].shield
    );

    let mut low = charge_game();
    for agent in low.agents.iter_mut().take(3) {
        agent.pos = glam::DVec3::ZERO;
        agent.shield = 49.0;
        agent.shield_regen_delay = 10.0;
    }
    step_ticks(&mut low, 128);
    assert!((low.agents[0].shield - 49.0).abs() < 1e-9);
}

#[test]
fn shrinking_zone_damages_agents_outside() {
    let mut game = charge_game();
    step_ticks(&mut game, 9000);
    let damaged = game
        .agents
        .iter()
        .any(|agent| agent.hp < 150.0 || agent.shield < 50.0 || !agent.alive);
    assert!(damaged, "zone did not damage stationary agents");
}
