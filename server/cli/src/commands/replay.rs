//! `sim-cli replay`: inspect, verify and measure a replay.
use crate::metrics;
use crate::util::workspace_root;
use sim_core::replay::Replay;
use std::path::{Path, PathBuf};

pub fn run(args: &[String]) {
    let root = workspace_root();
    let path = args.get(2).unwrap_or_else(|| {
        eprintln!("usage: sim-cli replay <replay_file> [--verify] [--metrics [file]]");
        std::process::exit(2);
    });
    let replay = Replay::load(Path::new(path)).unwrap_or_else(|error| {
        eprintln!("{error}");
        std::process::exit(1);
    });
    replay.check_version().unwrap_or_else(|error| {
        eprintln!("{error}");
        std::process::exit(1);
    });
    println!("replay: {}", path);
    println!("match: {}", replay.meta.name);
    println!(
        "version: {}, core: {}, seed: {}, map: {}",
        replay.meta.version, replay.meta.core_version, replay.meta.seed, replay.meta.map_name
    );
    println!(
        "config: {} ({})",
        replay.meta.config_path, replay.meta.config_hash
    );
    println!(
        "actions: {}, snapshots: {}, observations: {}, events: {}",
        replay.actions.len(),
        replay.snapshots.len(),
        replay.observations.len(),
        replay.events.len()
    );
    if let Some(last) = replay.snapshots.last() {
        println!("last tick: {}, time: {:.2} s", last.tick, last.time);
    }
    if args.iter().skip(3).any(|arg| arg == "--verify") {
        let provider =
            sim_bootstrap::provider_for(&root, &replay.meta.config_path).unwrap_or_else(|error| {
                eprintln!("cannot build motion provider: {error}");
                std::process::exit(1);
            });
        let report = replay.verify(&root, provider).unwrap_or_else(|error| {
            eprintln!("verification failed: {error}");
            std::process::exit(1);
        });
        println!(
            "verified: ticks {}, snapshots {}, observations {}, events {}",
            report.ticks, report.snapshots, report.observations, report.events
        );
    }
    if let Some(output) = metrics_output(args, &replay) {
        let report = metrics::compute(&replay, &root);
        metrics::save(&report, &output).unwrap_or_else(|error| {
            eprintln!("metrics failed: {error}");
            std::process::exit(1);
        });
        println!("metrics: {}", output.display());
    }
}

fn metrics_output(args: &[String], replay: &Replay) -> Option<PathBuf> {
    let index = args.iter().position(|arg| arg == "--metrics")? + 1;
    Some(
        args.get(index)
            .filter(|arg| !arg.starts_with("--"))
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                let name = replay.suggested_file_name();
                PathBuf::from("var/replays").join(Path::new(&name).with_extension("metrics.json"))
            }),
    )
}
