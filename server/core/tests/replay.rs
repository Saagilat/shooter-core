//! Replay encode/decode, verification and failure cases share one
//! recorded-match fixture.

use glam::DVec3;
use sim_core::game::Match;
use sim_core::geom::{angles_to, vec3};
use sim_core::protocol::{ActionPacket, EventKind, MatchResult, MoveInput};
use sim_core::replay::{ReplayError, REPLAY_VERSION};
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

fn run_bots(game: &mut Match) -> MatchResult {
    let mut actions = vec![ActionPacket::default(); game.agents.len()];
    let mut next_decision = 0.0;
    while !game.is_finished() {
        if game.time() + 1e-9 >= next_decision {
            for (index, action) in actions.iter_mut().enumerate() {
                if game.agents[index].alive {
                    *action = bot(game, index);
                }
            }
            game.record_observations();
            next_decision += 0.1;
        }
        game.step(&actions);
    }
    game.result()
}

fn bot(game: &Match, index: usize) -> ActionPacket {
    let observation = game.observe(index);
    let eye = game.cam(index);
    let target = observation
        .enemies
        .iter()
        .min_by(|a, b| {
            vec3(a.pos)
                .distance(eye)
                .total_cmp(&vec3(b.pos).distance(eye))
        })
        .map(|enemy| (enemy.agent, vec3(enemy.pos)));
    let tick = observation.tick;
    if let Some((target_index, feet)) = target {
        let (yaw, pitch) = angles_to(eye, game.cam(target_index));
        ActionPacket {
            seq: tick,
            tick,
            input: MoveInput {
                forward: if feet.distance(eye) > 8.0 { 1.0 } else { 0.0 },
                ..MoveInput::default()
            },
            aim_yaw: yaw,
            aim_pitch: pitch,
            fire: true,
            ..ActionPacket::default()
        }
    } else {
        ActionPacket {
            seq: tick,
            tick,
            input: MoveInput {
                forward: 1.0,
                ..MoveInput::default()
            },
            aim_yaw: observation.me.state.yaw,
            ..ActionPacket::default()
        }
    }
}

#[test]
fn replay_verifies_by_resimulation() {
    let mut game = game();
    let result = run_bots(&mut game);
    let replay = game.replay();
    assert_eq!(replay.meta.version, REPLAY_VERSION);
    assert_eq!(replay.meta.config_hash.len(), 16);
    let report = sim_bootstrap::verify_replay(&replay, &root()).expect("replay verifies");
    assert_eq!(report.ticks, result.ticks);
    assert_eq!(report.snapshots, result.ticks as usize);
    assert_eq!(report.events, result.events.len());
    assert!(!replay.suggested_file_name().is_empty());
    assert!(replay.snapshot(report.ticks).is_some());
    assert!(replay.actions_at(1).is_some());
    assert!(replay.observations_at(0).count() > 0);
    assert_eq!(
        replay.events_at(report.ticks).count(),
        result
            .events
            .iter()
            .filter(|e| e.tick == report.ticks)
            .count()
    );
}

#[test]
fn replay_verifies_after_reset_seed() {
    let mut game = game();
    game.reset(100);
    run_bots(&mut game);
    let replay = game.replay();
    assert_eq!(replay.meta.seed, 100);
    sim_bootstrap::verify_replay(&replay, &root()).expect("replay with reset seed verifies");
}

#[test]
fn replay_detects_snapshot_mismatch() {
    let mut game = game();
    run_bots(&mut game);
    let mut replay = game.replay();
    replay.snapshots[0].agents[0].state.hp += 1.0;
    assert!(matches!(
        sim_bootstrap::verify_replay(&replay, &root()),
        Err(ReplayError::Mismatch { .. })
    ));
}

#[test]
fn replay_detects_config_hash_mismatch() {
    let mut game = game();
    run_bots(&mut game);
    let mut replay = game.replay();
    replay.meta.config_hash = "0000000000000000".to_string();
    assert!(matches!(
        sim_bootstrap::verify_replay(&replay, &root()),
        Err(ReplayError::Mismatch { .. })
    ));
}

#[test]
fn replay_rejects_old_version() {
    let mut game = game();
    game.step(&vec![ActionPacket::default(); game.agents.len()]);
    let mut replay = game.replay();
    for version in 1..REPLAY_VERSION {
        replay.meta.version = version;
        match sim_bootstrap::verify_replay(&replay, &root()) {
            Err(ReplayError::Version { found, expected }) => {
                assert_eq!(found, version);
                assert_eq!(expected, REPLAY_VERSION);
            }
            other => panic!("version {version} was not rejected: {other:?}"),
        }
    }
}

#[test]
fn replay_v6_file_is_rejected_after_version_bump() {
    let mut game = game();
    game.step(&vec![ActionPacket::default(); game.agents.len()]);
    let mut replay = game.replay();
    assert_eq!(replay.meta.version, REPLAY_VERSION);
    replay.meta.version = 6;
    let bytes = replay.encode().expect("v6 replay encodes");
    let error = sim_core::replay::Replay::decode(&bytes).expect_err("v6 must be rejected");
    assert!(matches!(
        error,
        ReplayError::Version {
            found: 6,
            expected: REPLAY_VERSION
        }
    ));
    assert_eq!(
        error.to_string(),
        format!("unsupported replay version 6, expected {REPLAY_VERSION}")
    );
}

#[test]
fn replay_rejects_other_core_version() {
    let mut game = game();
    game.step(&vec![ActionPacket::default(); game.agents.len()]);
    let mut replay = game.replay();
    replay.meta.core_version = "0.0.0".to_string();
    assert!(matches!(
        sim_bootstrap::verify_replay(&replay, &root()),
        Err(ReplayError::CoreVersion { .. })
    ));
}

#[test]
fn event_sequence_is_deterministic_inside_tick() {
    let mut game = game();
    let mut actions = vec![ActionPacket::default(); game.agents.len()];
    for action in actions.iter_mut() {
        action.fire = true;
    }
    for _ in 0..30 {
        game.step(&actions);
    }
    let replay = game.replay();
    let mut next_tick = None;
    let mut expected_seq = 0;
    for event in &replay.events {
        if next_tick != Some(event.tick) {
            next_tick = Some(event.tick);
            expected_seq = 0;
        }
        assert_eq!(event.seq, expected_seq);
        expected_seq += 1;
    }
    assert!(replay
        .events
        .iter()
        .any(|event| matches!(event.kind, EventKind::Shot { .. })));
}

#[test]
fn snapshot_contains_round_state() {
    let mut game = game();
    for agent in game.agents.iter_mut() {
        agent.pos = if agent.team == 0 {
            DVec3::ZERO
        } else {
            DVec3::new(5.0, 0.0, 5.0)
        };
    }
    let actions = vec![ActionPacket::default(); game.agents.len()];
    for _ in 0..20 {
        game.step(&actions);
    }
    let replay = game.replay();
    let snapshot = replay.snapshots.last().expect("snapshot exists");
    assert!(snapshot.hold[0] > 0.0);
    assert!(!snapshot.finished);
}

#[test]
fn verify_rejects_another_tick_rate() {
    let mut game = game();
    let actions = vec![ActionPacket::default(); game.agents.len()];
    for _ in 0..3 {
        game.step(&actions);
    }
    let mut replay = game.replay();
    replay.meta.tick_hz = 60.0;
    let error =
        sim_bootstrap::verify_replay(&replay, &root()).expect_err("another tick must be rejected");
    match error {
        ReplayError::Mismatch { detail, .. } => {
            assert!(detail.contains("tick_hz"), "unexpected: {detail}");
        }
        other => panic!("unexpected error: {other}"),
    }
}

#[test]
fn replay_has_one_snapshot_per_tick() {
    let mut game = game();
    let actions = vec![ActionPacket::default(); game.agents.len()];
    for _ in 0..3 {
        game.step(&actions);
    }
    let replay = game.replay();
    assert_eq!(replay.snapshots.len(), replay.actions.len());
    for (index, snapshot) in replay.snapshots.iter().enumerate() {
        assert_eq!(snapshot.tick, index as u64 + 1);
    }
}

#[test]
fn replay_records_character_and_pose_version() {
    let mut game = game();
    let actions = vec![ActionPacket::default(); game.agents.len()];
    game.step(&actions);
    let replay = game.replay();
    assert_eq!(replay.meta.character, "humanoid");
    assert_eq!(replay.meta.pose_version, sim_contract::POSE_VERSION);
}

#[test]
fn verify_rejects_another_pose_version() {
    let mut game = game();
    let actions = vec![ActionPacket::default(); game.agents.len()];
    game.step(&actions);
    let mut replay = game.replay();
    replay.meta.pose_version += 1;
    let error = sim_bootstrap::verify_replay(&replay, &root())
        .expect_err("another pose version must be rejected");
    match error {
        ReplayError::Mismatch { detail, .. } => {
            assert!(detail.contains("pose version"), "unexpected: {detail}");
        }
        other => panic!("unexpected error: {other}"),
    }
}
