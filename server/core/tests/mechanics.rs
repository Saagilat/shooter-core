//! Combat, heal, shield and resource cases share one match fixture; splitting
//! would duplicate setup and timing helpers.

use sim_core::config::{read_json, Heals, RulesConfig};
use sim_core::game::Match;
use sim_core::hands::HandsAction;
use sim_core::protocol::{ActionPacket, MoveInput};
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
fn lean_reduces_speed() {
    let mut game = game();
    let mut actions = vec![ActionPacket::default(); game.agents.len()];
    actions[0] = ActionPacket {
        input: MoveInput {
            forward: 1.0,
            ..MoveInput::default()
        },
        lean: 1,
        ..ActionPacket::default()
    };
    for _ in 0..40 {
        game.step(&actions);
    }
    assert!(game.agents[0].lean_amount > 0.5);
    assert!(game.agents[0].vel.length() < 3.0);
}

#[test]
fn instant_heal_restores_hp_after_cast() {
    let mut game = game();
    game.agents[0].hp = 100.0;
    let mut actions = vec![ActionPacket::default(); game.agents.len()];
    actions[0] = ActionPacket {
        heal: 1,
        ..ActionPacket::default()
    };
    for _ in 0..320 {
        game.step(&actions);
    }
    assert_eq!(game.agents[0].hp, 150.0);
    assert_eq!(game.agents[0].heals_instant, 1);
}

#[test]
fn burst_heal_fills_a_separate_pool() {
    let mut game = game();
    let shield = game.agents[0].shield;
    let burst = game.agents[0].burst;
    let mut actions = vec![ActionPacket::default(); game.agents.len()];
    actions[0] = ActionPacket {
        heal: 3,
        ..ActionPacket::default()
    };
    for tick in 0..460 {
        if tick == 1 {
            actions[0] = ActionPacket::default();
        }
        game.step(&actions);
    }
    assert!(game.agents[0].burst > burst);
    assert_eq!(game.agents[0].shield, shield);
    assert_eq!(game.agents[0].heals_burst, 2);
}

#[test]
fn burst_recast_replaces_the_layer() {
    let heals: Heals =
        read_json(&root().join("server/core/configs/heals.json")).expect("heals load");
    let mut game = game();
    game.agents[0].burst = 20.0;
    game.agents[0].burst_left = 5.0;
    let mut actions = vec![ActionPacket::default(); game.agents.len()];
    actions[0] = ActionPacket {
        heal: 3,
        ..ActionPacket::default()
    };
    for tick in 0..460 {
        if tick == 1 {
            actions[0] = ActionPacket::default();
        }
        game.step(&actions);
    }
    assert!((game.agents[0].burst - heals.burst.shield).abs() < 1e-9);
}

#[test]
fn burst_expiry_leaves_the_shield_alone() {
    let mut game = game();
    let shield = game.agents[0].shield;
    game.agents[0].burst = 50.0;
    game.agents[0].burst_left = 0.01;
    let actions = vec![ActionPacket::default(); game.agents.len()];
    for _ in 0..2 {
        game.step(&actions);
    }
    assert_eq!(game.agents[0].burst, 0.0);
    assert_eq!(game.agents[0].shield, shield);
}

#[test]
fn stream_heal_restores_hp_while_held() {
    let mut game = game();
    game.agents[0].hp = 100.0;
    let mut actions = vec![ActionPacket::default(); game.agents.len()];
    actions[0] = ActionPacket {
        heal: 2,
        ..ActionPacket::default()
    };
    for _ in 0..128 {
        game.step(&actions);
    }
    assert!(game.agents[0].hp > 100.0);
    assert_eq!(game.agents[0].heal_kind, 2);
    assert_eq!(game.agents[0].heals_stream, 1);
}

#[test]
fn shield_regenerates_up_to_base_after_delay() {
    let rules: RulesConfig =
        read_json(&root().join("server/core/configs/rules.json")).expect("rules load");
    let mut game = game();
    game.agents[0].shield = 0.0;
    game.agents[0].shield_regen_delay = rules.regen_delay_s;
    let actions = vec![ActionPacket::default(); game.agents.len()];
    game.step(&actions);
    assert_eq!(game.agents[0].shield, 0.0, "delay must block regen");
    let ticks = (rules.regen_delay_s * 128.0).ceil() as usize + 2;
    for _ in 0..ticks {
        game.step(&actions);
    }
    assert!(game.agents[0].shield > 0.0, "regen did not start");
    for _ in 0..2000 {
        game.step(&actions);
    }
    assert!((game.agents[0].shield - rules.shield).abs() < 1e-9);
}

#[test]
fn reload_cancels_heal_without_spending_the_charge() {
    let mut game = game();
    game.agents[0].hp = 100.0;
    game.agents[0].ammo = 10;
    let mut actions = vec![ActionPacket::default(); game.agents.len()];
    actions[0] = ActionPacket {
        heal: 1,
        ..ActionPacket::default()
    };
    game.step(&actions);
    assert_eq!(game.agents[0].hands, HandsAction::Heal(1));
    assert_eq!(game.agents[0].heals_instant, 2);

    actions[0] = ActionPacket {
        reload: true,
        ..ActionPacket::default()
    };
    game.step(&actions);
    assert_eq!(game.agents[0].hands, HandsAction::Reload);
    assert_eq!(game.agents[0].heal_kind, 0);
    assert_eq!(game.agents[0].heals_instant, 2);

    for _ in 0..300 {
        game.step(&actions);
    }
    assert_eq!(game.agents[0].hands, HandsAction::Idle);
    assert_eq!(game.agents[0].ammo, 30);
}

#[test]
fn instant_heal_spends_charge_on_completion() {
    let mut game = game();
    game.agents[0].hp = 100.0;
    let mut actions = vec![ActionPacket::default(); game.agents.len()];
    actions[0] = ActionPacket {
        heal: 1,
        ..ActionPacket::default()
    };
    game.step(&actions);
    assert_eq!(game.agents[0].heals_instant, 2);
    for _ in 0..320 {
        game.step(&actions);
    }
    assert_eq!(game.agents[0].hp, 150.0);
    assert_eq!(game.agents[0].heals_instant, 1);
    assert_eq!(game.agents[0].hands, HandsAction::Idle);
}

#[test]
fn same_heal_request_does_not_restart_the_cast() {
    let mut game = game();
    game.agents[0].hp = 100.0;
    let mut actions = vec![ActionPacket::default(); game.agents.len()];
    actions[0] = ActionPacket {
        heal: 1,
        ..ActionPacket::default()
    };
    game.step(&actions);
    let left = game.agents[0].heal_left;
    game.step(&actions);
    assert!(game.agents[0].heal_left < left);
    assert_eq!(game.agents[0].hands, HandsAction::Heal(1));
}

#[test]
fn invalid_request_does_not_cancel_a_heal() {
    let mut game = game();
    game.agents[0].hp = 100.0;
    game.agents[0].ammo = 30;
    let mut actions = vec![ActionPacket::default(); game.agents.len()];
    actions[0] = ActionPacket {
        heal: 1,
        ..ActionPacket::default()
    };
    game.step(&actions);
    actions[0] = ActionPacket {
        reload: true,
        ..ActionPacket::default()
    };
    game.step(&actions);
    assert_eq!(game.agents[0].hands, HandsAction::Heal(1));
    assert_eq!(game.agents[0].heal_kind, 1);
}

#[test]
fn heal_has_priority_over_reload_and_drone() {
    let mut game = game();
    game.agents[0].hp = 100.0;
    game.agents[0].ammo = 10;
    game.agents[0].drone_pool = 2.0;
    let mut actions = vec![ActionPacket::default(); game.agents.len()];
    actions[0] = ActionPacket {
        heal: 1,
        reload: true,
        drone: true,
        ..ActionPacket::default()
    };
    game.step(&actions);
    assert_eq!(game.agents[0].hands, HandsAction::Heal(1));
}

#[test]
fn healing_blocks_ads_and_sprint() {
    let mut game = game();
    game.agents[0].hp = 100.0;
    let mut actions = vec![ActionPacket::default(); game.agents.len()];
    actions[0] = ActionPacket {
        heal: 1,
        ads: true,
        input: MoveInput {
            forward: 1.0,
            sprint: true,
            ..MoveInput::default()
        },
        ..ActionPacket::default()
    };
    game.step(&actions);
    assert!(!game.agents[0].ads);
    assert!(!game.agents[0].sprinting);
    assert_eq!(game.agents[0].hands, HandsAction::Heal(1));
}

#[test]
fn reload_allows_ads_and_sprint() {
    let mut game = game();
    game.agents[0].ammo = 10;
    let mut actions = vec![ActionPacket::default(); game.agents.len()];
    actions[0] = ActionPacket {
        reload: true,
        ads: true,
        ..ActionPacket::default()
    };
    game.step(&actions);
    assert_eq!(game.agents[0].hands, HandsAction::Reload);
    assert!(game.agents[0].ads);

    let mut sprint_game = sim_bootstrap::load_match(&root(), "content/scenarios/basic3v3.json")
        .expect("match config loads");
    sprint_game.agents[0].ammo = 10;
    actions[0] = ActionPacket {
        reload: true,
        input: MoveInput {
            forward: 1.0,
            sprint: true,
            ..MoveInput::default()
        },
        ..ActionPacket::default()
    };
    sprint_game.step(&actions);
    assert_eq!(sprint_game.agents[0].hands, HandsAction::Reload);
    assert!(sprint_game.agents[0].sprinting);
}

#[test]
fn drone_cast_charges_on_activation_and_blocks_fire() {
    let mut game = game();
    game.agents[0].drone_pool = 2.0;
    let mut actions = vec![ActionPacket::default(); game.agents.len()];
    actions[0] = ActionPacket {
        drone: true,
        ..ActionPacket::default()
    };
    game.step(&actions);
    assert_eq!(game.agents[0].hands, HandsAction::DroneCast);
    assert_eq!(game.agents[0].drone_pool, 2.0);

    let shots = game.result().shots;
    actions[0] = ActionPacket {
        fire: true,
        ..ActionPacket::default()
    };
    game.step(&actions);
    assert_eq!(game.result().shots, shots, "cast must block fire");

    for _ in 0..30 {
        game.step(&actions);
        if game.agents[0].drone_active {
            break;
        }
    }
    assert!(game.agents[0].drone_active);
    assert!((game.agents[0].drone_pool - 1.5).abs() < 1e-9);
    assert_eq!(game.agents[0].hands, HandsAction::Idle);
}

#[test]
fn canceled_drone_cast_does_not_spend_pool() {
    let mut game = game();
    game.agents[0].drone_pool = 2.0;
    game.agents[0].ammo = 10;
    let mut actions = vec![ActionPacket::default(); game.agents.len()];
    actions[0] = ActionPacket {
        drone: true,
        ..ActionPacket::default()
    };
    game.step(&actions);
    actions[0] = ActionPacket {
        reload: true,
        ..ActionPacket::default()
    };
    game.step(&actions);
    assert_eq!(game.agents[0].hands, HandsAction::Reload);
    assert_eq!(game.agents[0].drone_cast_left, 0.0);
    assert!(
        game.agents[0].drone_pool > 1.9,
        "cancel must not charge the pool: {}",
        game.agents[0].drone_pool
    );
}

#[test]
fn active_drone_blocks_shooting() {
    let mut game = game();
    let mut actions = vec![ActionPacket::default(); game.agents.len()];
    actions[0] = ActionPacket {
        drone: true,
        ..ActionPacket::default()
    };
    for _ in 0..20 {
        game.step(&actions);
    }
    assert!(game.agents[0].drone_active);
    let shots = game.result().shots;
    actions[0] = ActionPacket {
        fire: true,
        ..ActionPacket::default()
    };
    game.step(&actions);
    assert_eq!(game.result().shots, shots);
}
