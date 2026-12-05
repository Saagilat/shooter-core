//! Round lifecycle and determinism cases share one match fixture; splitting
//! would duplicate setup helpers.

use glam::DVec3;
use sim_core::game::Match;
use sim_core::geom::{angles_to, vec3};
use sim_core::protocol::{ActionPacket, EventKind, MatchResult, MoveInput};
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

fn run_test_bots(game: &mut Match) -> MatchResult {
    let mut actions = vec![ActionPacket::default(); game.agents.len()];
    let mut next_decision = 0.0;
    while !game.is_finished() {
        if game.time() + 1e-9 >= next_decision {
            for (index, action) in actions.iter_mut().enumerate() {
                if game.agents[index].alive {
                    *action = test_bot(game, index);
                }
            }
            game.record_observations();
            next_decision += 0.1;
        }
        game.step(&actions);
    }
    game.result()
}

fn test_bot(game: &Match, index: usize) -> ActionPacket {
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
        let aim = game.cam(target_index);
        let (yaw, pitch) = angles_to(eye, aim);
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
            ads: false,
            crouch: false,
            reload: false,
            lean: 0,
            heal: 0,
            drone: false,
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
            aim_pitch: 0.0,
            fire: false,
            ads: false,
            crouch: false,
            reload: false,
            lean: 0,
            heal: 0,
            drone: false,
        }
    }
}

#[test]
fn center_bot_sees_enemies_at_spawn() {
    let game = game();
    let observation = game.observe(1);
    assert!(!observation.enemies.is_empty());
    assert_eq!(observation.enemies.len(), 3);
}

#[test]
fn bots_finish_the_round() {
    let mut game = game();
    let result = run_test_bots(&mut game);
    assert!(result.duration > 0.0);
    assert!(result.shots > 0);
    assert!(result.hits > 0);
    assert!(result.deaths > 0);
    assert!(result
        .events
        .iter()
        .any(|event| matches!(event.kind, EventKind::RoundEnd { .. })));
}

#[test]
fn shooting_adds_and_recovers_recoil() {
    let mut game = game();
    let mut actions = vec![ActionPacket::default(); game.agents.len()];
    actions[0].fire = true;
    game.step(&actions);
    let recoil = game.agents[0].recoil_mrad;
    assert!(recoil > 0.0, "shot did not add recoil");
    for _ in 0..128 {
        game.step(&vec![ActionPacket::default(); game.agents.len()]);
    }
    assert!(
        game.agents[0].recoil_mrad < recoil,
        "recoil did not recover"
    );
}

#[test]
fn simultaneous_shots_can_kill_both_sides() {
    let mut game = game();
    for agent in game.agents.iter_mut() {
        agent.alive = false;
    }
    for (index, pos, yaw) in [
        (0, vec3([0.0, 0.0, -2.0]), 0.0),
        (3, vec3([0.0, 0.0, 2.0]), 180.0),
    ] {
        let agent = &mut game.agents[index];
        agent.alive = true;
        agent.pos = pos;
        agent.yaw = yaw;
        agent.pitch = 0.0;
        agent.hp = 1.0;
        agent.shield = 0.0;
        agent.ammo = 30;
        agent.cooldown = 0.0;
        agent.reload_left = 0.0;
        agent.lean_amount = 0.0;
    }
    let mut actions = vec![ActionPacket::default(); game.agents.len()];
    actions[0] = ActionPacket {
        aim_yaw: 0.0,
        aim_pitch: 0.0,
        fire: true,
        ..ActionPacket::default()
    };
    actions[3] = ActionPacket {
        aim_yaw: 180.0,
        aim_pitch: 0.0,
        fire: true,
        ..ActionPacket::default()
    };

    game.step(&actions);

    let result = game.result();
    assert_eq!(result.deaths, 2);
    assert_eq!(result.winner, None);
}

#[test]
fn blocked_barrel_consumes_shot_without_hit() {
    let mut game = game();
    for agent in game.agents.iter_mut() {
        agent.alive = false;
    }
    let agent = &mut game.agents[0];
    agent.alive = true;
    agent.pos = vec3([9.4, 0.0, 0.0]);
    agent.yaw = 90.0;
    agent.pitch = 0.0;
    agent.weapon_yaw = 90.0;
    agent.weapon_pitch = 0.0;
    agent.sway_slow_yaw = 0.0;
    agent.sway_slow_pitch = 0.0;
    agent.sway_fast_yaw = 0.0;
    agent.sway_fast_pitch = 0.0;
    agent.recoil_yaw = 0.0;
    agent.recoil_pitch = 0.0;
    agent.hp = 100.0;
    agent.shield = 0.0;
    agent.ammo = 30;
    agent.cooldown = 0.0;
    agent.reload_left = 0.0;
    agent.lean_amount = 0.0;
    agent.ads = false;
    agent.ads_amount = 0.0;
    let mut actions = vec![ActionPacket::default(); game.agents.len()];
    actions[0].fire = true;
    actions[0].aim_yaw = 90.0;

    game.step(&actions);

    assert_eq!(game.agents[0].ammo, 29);
    assert!(game
        .events
        .iter()
        .any(|event| matches!(event.kind, EventKind::ShotBlocked { from: 0, .. })));
    assert!(!game
        .events
        .iter()
        .any(|event| matches!(event.kind, EventKind::Hit { from: 0, .. })));
}

#[test]
fn ads_amount_ramps_into_snapshot() {
    let mut game = game();
    let mut actions = vec![ActionPacket::default(); game.agents.len()];
    actions[0].ads = true;
    for _ in 0..30 {
        game.step(&actions);
    }
    assert!(game.agents[0].ads_amount > 0.9);
    let replay = game.replay();
    let last = replay.snapshots.last().expect("snapshot");
    assert!(last.agents[0].ads_amount > 0.9);
}

#[test]
fn invalid_numeric_action_is_sanitized() {
    let mut game = game();
    let mut actions = vec![ActionPacket::default(); game.agents.len()];
    actions[0] = ActionPacket {
        aim_yaw: f64::NAN,
        aim_pitch: f64::INFINITY,
        input: MoveInput {
            forward: f64::NAN,
            right: f64::INFINITY,
            sprint: true,
            ..MoveInput::default()
        },
        ads: true,
        ..ActionPacket::default()
    };
    game.step(&actions);
    assert!(game.agents[0].yaw.is_finite());
    assert!(game.agents[0].pitch.is_finite());
    assert!(game.agents[0].pos.x.is_finite());
    assert!(game.agents[0].pos.z.is_finite());
}

#[test]
fn bodies_do_not_overlap() {
    let mut game = game();
    game.agents[0].pos = DVec3::new(0.0, 0.0, 0.0);
    game.agents[1].pos = DVec3::new(0.1, 0.0, 0.0);
    let actions = vec![ActionPacket::default(); game.agents.len()];
    game.step(&actions);
    let distance = game.agents[0].pos.distance(game.agents[1].pos);
    assert!(distance > 0.5, "bodies overlap: {distance}");
}

#[test]
fn point_hold_wins() {
    let mut game = game();
    for agent in game.agents.iter_mut() {
        agent.pos = if agent.team == 0 {
            DVec3::ZERO
        } else {
            DVec3::new(5.0, 0.0, 5.0)
        };
    }
    let actions = vec![ActionPacket::default(); game.agents.len()];
    let ticks = (game.tick_hz() * 8.0).ceil() as usize + 2;
    for _ in 0..ticks {
        if game.is_finished() {
            break;
        }
        game.step(&actions);
    }
    let result = game.result();
    assert_eq!(result.winner, Some(0));
    assert_eq!(result.reason, "point");
}

#[test]
fn future_action_is_ignored() {
    let mut game = game();
    let ammo = game.agents[0].ammo;
    let action = ActionPacket {
        tick: u64::MAX,
        fire: true,
        ..ActionPacket::default()
    };
    game.step(&vec![action; game.agents.len()]);
    assert_eq!(game.agents[0].ammo, ammo);
    assert_eq!(game.result().shots, 0);
}

#[test]
fn stale_sequence_is_ignored() {
    let mut game = game();
    game.agents[0].last_seq = 5;
    let ammo = game.agents[0].ammo;
    let action = ActionPacket {
        seq: 4,
        fire: true,
        ..ActionPacket::default()
    };
    let mut actions = vec![ActionPacket::default(); game.agents.len()];
    actions[0] = action;
    game.step(&actions);
    assert_eq!(game.agents[0].ammo, ammo);
    assert_eq!(game.result().shots, 0);
}

#[test]
fn match_is_deterministic_without_rng() {
    let mut first = game();
    let mut second = game();
    let a = run_test_bots(&mut first);
    let b = run_test_bots(&mut second);
    assert_eq!(a.winner, b.winner);
    assert_eq!(a.reason, b.reason);
    assert_eq!(a.ticks, b.ticks);
    assert_eq!(a.shots, b.shots);
    assert_eq!(a.hits, b.hits);
    assert_eq!(a.deaths, b.deaths);
}

#[test]
fn seed_is_stored_in_replay_meta() {
    let mut game = game();
    assert_eq!(game.seed(), 1);
    run_test_bots(&mut game);
    assert_eq!(game.replay().meta.seed, 1);
}

#[test]
fn replay_roundtrip_keeps_actions_and_snapshots() {
    let mut game = game();
    let result = run_test_bots(&mut game);
    let replay = game.replay();
    let bytes = replay.encode().expect("replay encodes");
    let decoded = sim_core::replay::Replay::decode(&bytes).expect("replay decodes");
    assert_eq!(decoded.meta.version, sim_core::replay::REPLAY_VERSION);
    assert_eq!(decoded.actions.len(), result.ticks as usize);
    assert_eq!(decoded.snapshots.len(), result.ticks as usize);
    assert!(!decoded.observations.is_empty());
    assert_eq!(decoded.events.len(), result.events.len());
    let path = std::env::temp_dir().join(format!("sim-replay-{}.bin", std::process::id()));
    replay.save(&path).expect("replay saves");
    let loaded = sim_core::replay::Replay::load(&path).expect("replay loads");
    let _ = std::fs::remove_file(path);
    assert_eq!(loaded.actions.len(), replay.actions.len());
    assert_eq!(loaded.snapshots.len(), replay.snapshots.len());
    assert_eq!(loaded.observations.len(), replay.observations.len());
}
