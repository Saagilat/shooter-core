//! Scene loading and observation lookup tests.
use super::*;
use sim_core::protocol::ActionPacket;

fn root() -> PathBuf {
    workspace_root()
}

#[test]
fn scene_builds_non_empty_poses_and_parts() {
    let mut game =
        sim_bootstrap::load_match(&root(), "content/scenarios/basic3v3.json").expect("match loads");
    for _ in 0..10 {
        game.step(&vec![ActionPacket::default(); game.agents.len()]);
    }
    let scene = Scene::from_replay(game.replay(), &root()).expect("scene loads");
    assert_eq!(scene.agent_count(), game.agents.len());
    assert!(scene.snapshot_count() > 0);
    let pose = scene.pose_at(0, 0).expect("pose evaluates");
    assert!(!pose.parts.is_empty());
}

#[test]
fn scene_observation_lookup_and_visibility() {
    let mut game =
        sim_bootstrap::load_match(&root(), "content/scenarios/basic3v3.json").expect("match loads");
    game.step(&vec![ActionPacket::default(); game.agents.len()]);
    game.record_observations();
    let tick = game.tick();
    let scene = Scene::from_replay(game.replay(), &root()).expect("scene loads");
    let observation = scene.observation_at(0, tick).expect("observation recorded");
    let agent = &scene
        .replay
        .snapshots
        .last()
        .expect("snapshot recorded")
        .agents[0];
    assert_eq!(observation.me.state.pos, agent.state.pos);
    if let Some(enemy) = observation.enemies.first() {
        assert!(scene.observes(observation, enemy.pos));
    }
    assert!(!scene.observes(observation, [1.0e9, 0.0, 1.0e9]));
}

#[test]
fn scene_rejects_config_hash_mismatch() {
    let mut game =
        sim_bootstrap::load_match(&root(), "content/scenarios/basic3v3.json").expect("match loads");
    game.step(&vec![ActionPacket::default(); game.agents.len()]);
    let mut replay = game.replay();
    replay.meta.config_hash = "0000000000000000".to_string();
    let error = match Scene::from_replay(replay, &root()) {
        Ok(_) => panic!("hash mismatch must fail"),
        Err(error) => error,
    };
    assert!(error.contains("hash"), "unexpected error: {error}");
}
