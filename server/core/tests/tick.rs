//! Tick profiles: time, replay metadata and RPM independence.
use sim_core::config::{read_json, WeaponTable};
use sim_core::game::Match;
use sim_core::protocol::{ActionPacket, EventKind};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("sim-core is inside the workspace")
        .to_path_buf()
}

/// A copy of basic3v3 with another tick rate and absolute config paths.
fn load_at(tick_hz: f64) -> (Match, PathBuf) {
    let root = root();
    let text = std::fs::read_to_string(root.join("content/scenarios/basic3v3.json"))
        .expect("scenario reads");
    let mut value: serde_json::Value = serde_json::from_str(&text).expect("scenario parses");
    value["tick_hz"] = serde_json::json!(tick_hz);
    for key in ["map", "world"] {
        let relative = value[key].as_str().expect("path").to_string();
        value[key] = serde_json::json!(root.join(relative));
    }
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!(
        "sim-tick-{}-{id}-{tick_hz}.json",
        std::process::id()
    ));
    std::fs::write(
        &path,
        serde_json::to_string_pretty(&value).expect("scenario serializes"),
    )
    .expect("scenario writes");
    let game = sim_bootstrap::load_match(&root, &path.to_string_lossy()).expect("match loads");
    (game, path)
}

#[test]
fn time_advances_by_one_over_tick_hz() {
    for tick_hz in [128.0, 60.0, 30.0] {
        let (mut game, path) = load_at(tick_hz);
        let actions = vec![ActionPacket::default(); game.agents.len()];
        for _ in 0..10 {
            game.step(&actions);
        }
        let _ = std::fs::remove_file(path);
        assert!((game.tick_hz() - tick_hz).abs() < 1e-12);
        assert!((game.dt() - 1.0 / tick_hz).abs() < 1e-12);
        assert!(
            (game.time() - 10.0 / tick_hz).abs() < 1e-9,
            "time {} at {tick_hz} Hz",
            game.time()
        );
    }
}

fn shot_interval(tick_hz: f64) -> f64 {
    let (mut game, path) = load_at(tick_hz);
    let mut actions = vec![ActionPacket::default(); game.agents.len()];
    actions[0].fire = true;
    actions[0].aim_pitch = 80.0;
    let ticks = (tick_hz * 1.5) as usize;
    for _ in 0..ticks {
        game.step(&actions);
    }
    let _ = std::fs::remove_file(path);
    let shots: Vec<u64> = game
        .events
        .iter()
        .filter(|event| matches!(event.kind, EventKind::Shot { from: 0 }))
        .map(|event| event.tick)
        .collect();
    assert!(shots.len() > 5, "not enough shots at {tick_hz} Hz");
    let first = shots.first().copied().expect("first shot");
    let last = shots.last().copied().expect("last shot");
    (last - first) as f64 / (shots.len() - 1) as f64 / tick_hz
}

#[test]
fn cooldown_accumulator_keeps_rpm_tick_independent() {
    let root = root();
    let weapons: WeaponTable =
        read_json(&root.join("server/core/configs/weapons.json")).expect("weapons load");
    let expected = 60.0 / weapons.get("ar").expect("ar weapon").rpm;
    let mut intervals = Vec::new();
    for tick_hz in [128.0, 60.0, 30.0] {
        let interval = shot_interval(tick_hz);
        assert!(
            (interval - expected).abs() <= 1.0 / tick_hz,
            "interval {interval:.4} s at {tick_hz} Hz, expected {expected:.4}"
        );
        intervals.push(interval);
    }
    let spread = intervals.iter().copied().fold(f64::NEG_INFINITY, f64::max)
        - intervals.iter().copied().fold(f64::INFINITY, f64::min);
    assert!(spread <= 2.0 / 30.0, "cross-tick spread {spread:.4} s");
}

#[test]
fn invalid_tick_hz_is_rejected() {
    let root = root();
    let (game, path) = load_at(128.0);
    drop(game);
    let text = std::fs::read_to_string(&path).expect("temp scenario");
    let mut value: serde_json::Value = serde_json::from_str(&text).expect("parses");
    value["tick_hz"] = serde_json::json!(0.0);
    std::fs::write(&path, serde_json::to_string(&value).expect("serializes")).expect("writes");
    let error = match sim_bootstrap::load_match(&root, &path.to_string_lossy()) {
        Ok(_) => panic!("invalid tick must be rejected"),
        Err(error) => error,
    };
    let _ = std::fs::remove_file(path);
    assert!(error.to_string().contains("tick_hz"), "unexpected: {error}");
}
