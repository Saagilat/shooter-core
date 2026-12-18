//! `sim-cli bots`: run deterministic synthetic-agent matches.
use crate::bot_metrics::BatchReport;
use crate::metrics;
use crate::util::workspace_root;
use sim_agents::{AgentProfile, MapGeometry, SyntheticAgentPipeline};
use sim_core::game::Match;
use sim_core::protocol::ActionPacket;
use sim_core::replay::Replay;
use std::path::{Path, PathBuf};
use std::sync::Arc;

const DEFAULT_SCENARIO: &str = "content/scenarios/basic3v3.json";
const DEFAULT_PROFILE: &str = "server/agents/configs/default.json";

struct Options {
    scenario: String,
    profile: PathBuf,
    seed: Option<u64>,
    rounds: u32,
    max_ticks: Option<u64>,
    replay: Option<PathBuf>,
    report: Option<PathBuf>,
}

pub fn run(args: &[String]) {
    let options = parse(args);
    let root = workspace_root();
    if let Err(error) = execute(&root, &options) {
        eprintln!("bots failed: {error}");
        std::process::exit(1);
    }
}

fn execute(root: &Path, options: &Options) -> Result<(), String> {
    if options.replay.is_some() && options.rounds != 1 {
        return Err("--replay requires --rounds 1".to_string());
    }
    let profile = AgentProfile::load(&root.join(&options.profile))?;
    let map = load_map_geometry(root, &options.scenario)?;
    let mut game = sim_bootstrap::load_match(root, &options.scenario)
        .map_err(|error| format!("cannot load scenario {}: {error}", options.scenario))?;
    let first_seed = options.seed.unwrap_or_else(|| game.seed());
    let mut batch = BatchReport::new(&options.scenario, &profile.name, first_seed);
    let mut last_replay = None;

    for round in 0..options.rounds {
        let seed = first_seed.wrapping_add(round as u64);
        let replay = run_round(&mut game, &profile, &map, seed, options.max_ticks);
        let report = metrics::compute(&replay, root);
        println!(
            "round {}: seed {}, winner {:?}, reason {:?}, shots {}, hits {}",
            round + 1,
            seed,
            report.round.winner,
            report.round.reason,
            report.combat.shots,
            report.combat.hits
        );
        batch.add(&report);
        last_replay = Some(replay);
    }
    batch.finish();

    if let Some(path) = &options.replay {
        save_replay(last_replay.as_ref().expect("one round ran"), path)?;
        println!("replay: {}", path.display());
    }
    if let Some(path) = &options.report {
        batch.save(path)?;
        println!("report: {}", path.display());
    }
    println!(
        "bots: {} rounds, wins {}/{}, draws {}, unfinished {}, timeouts {}",
        batch.rounds, batch.wins[0], batch.wins[1], batch.draws, batch.unfinished, batch.timeouts
    );
    println!(
        "combat: {} shots, {} hits, hitrate {:.3}, average TTK {:?}",
        batch.shots, batch.hits, batch.hit_rate, batch.average_ttk_s
    );
    Ok(())
}

fn load_map_geometry(root: &Path, scenario: &str) -> Result<Arc<MapGeometry>, String> {
    let path = root.join(scenario);
    let text = std::fs::read_to_string(&path)
        .map_err(|error| format!("cannot read scenario {}: {error}", path.display()))?;
    let config: sim_contract::ArenaConfig = serde_json::from_str(&text)
        .map_err(|error| format!("invalid scenario {}: {error}", path.display()))?;
    let map = MapGeometry::load(&root.join(config.map))?;
    Ok(Arc::new(map))
}

fn run_round(
    game: &mut Match,
    profile: &AgentProfile,
    map: &Arc<MapGeometry>,
    seed: u64,
    max_ticks: Option<u64>,
) -> Replay {
    game.reset(seed);
    game.set_recording(true);
    let mut agents: Vec<SyntheticAgentPipeline> = (0..game.agents.len())
        .map(|agent| SyntheticAgentPipeline::scripted(seed, agent, profile, map.clone()))
        .collect();
    let decision_every = (game.tick_hz() / profile.mechanical.decision_hz)
        .round()
        .max(1.0) as u64;
    let decision_hz = game.tick_hz() / decision_every as f64;
    let mut actions = vec![ActionPacket::default(); game.agents.len()];
    while !game.is_finished() && max_ticks.is_none_or(|limit| game.tick() < limit) {
        if game.tick().is_multiple_of(decision_every) {
            let observations = game.observe_all();
            game.record_observations_from(&observations);
            actions = agents
                .iter_mut()
                .zip(&observations)
                .map(|(agent, observation)| agent.act(observation, decision_hz))
                .collect();
        } else {
            for action in &mut actions {
                action.tick = game.tick();
                action.seq = game.tick();
            }
        }
        game.step(&actions);
    }
    let final_observations = game.observe_all();
    game.record_observations_from(&final_observations);
    game.replay()
}

fn save_replay(replay: &Replay, path: &Path) -> Result<(), String> {
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
    }
    replay
        .save(path)
        .map_err(|error| format!("cannot save replay: {error}"))
}

fn parse(args: &[String]) -> Options {
    let mut options = Options {
        scenario: DEFAULT_SCENARIO.to_string(),
        profile: PathBuf::from(DEFAULT_PROFILE),
        seed: None,
        rounds: 1,
        max_ticks: None,
        replay: None,
        report: None,
    };
    let mut index = 2;
    while index < args.len() {
        match args[index].as_str() {
            "--profile" => options.profile = PathBuf::from(next(args, &mut index, "--profile")),
            "--seed" => {
                options.seed = Some(
                    next(args, &mut index, "--seed")
                        .parse()
                        .unwrap_or_else(|_| fail("--seed requires an integer")),
                );
            }
            "--rounds" => {
                options.rounds = next(args, &mut index, "--rounds")
                    .parse()
                    .unwrap_or_else(|_| fail("--rounds requires a positive integer"));
                if options.rounds == 0 {
                    fail("--rounds requires a positive integer");
                }
            }
            "--max-ticks" => {
                options.max_ticks = Some(
                    next(args, &mut index, "--max-ticks")
                        .parse()
                        .unwrap_or_else(|_| fail("--max-ticks requires a positive integer")),
                );
                if options.max_ticks == Some(0) {
                    fail("--max-ticks requires a positive integer");
                }
            }
            "--replay" => options.replay = Some(PathBuf::from(next(args, &mut index, "--replay"))),
            "--report" => options.report = Some(PathBuf::from(next(args, &mut index, "--report"))),
            "--help" | "-h" => usage(),
            value if value.starts_with("--") => fail(&format!("unknown bots argument: {value}")),
            value => {
                options.scenario = value.to_string();
                index += 1;
            }
        }
    }
    options
}

fn next<'a>(args: &'a [String], index: &mut usize, flag: &str) -> &'a str {
    let value = args
        .get(*index + 1)
        .map(String::as_str)
        .unwrap_or_else(|| fail(&format!("{flag} requires a value")));
    *index += 2;
    value
}

fn usage() -> ! {
    eprintln!(
        "usage: sim-cli bots [scenario] [--profile FILE] [--seed N] [--rounds N] \
         [--max-ticks N] [--replay FILE] [--report FILE]"
    );
    std::process::exit(2)
}

fn fail(message: &str) -> ! {
    eprintln!("{message}");
    std::process::exit(2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_match_is_deterministic_and_verifiable() {
        let root = workspace_root();
        let profile = AgentProfile::load(&root.join(DEFAULT_PROFILE)).expect("profile loads");
        let map = load_map_geometry(&root, DEFAULT_SCENARIO).expect("map geometry loads");
        let mut game = sim_bootstrap::load_match(&root, DEFAULT_SCENARIO).expect("match loads");
        let first = run_round(&mut game, &profile, &map, 11, Some(96));
        let second = run_round(&mut game, &profile, &map, 11, Some(96));
        assert_eq!(first.actions, second.actions);
        assert_eq!(first.observations, second.observations);
        assert_eq!(first.snapshots, second.snapshots);
        assert_eq!(first.events, second.events);
        assert_eq!(
            first.encode().expect("first replay encodes"),
            second.encode().expect("second replay encodes")
        );
        assert!(first
            .actions
            .iter()
            .any(|frame| { frame.actions.iter().any(|action| action.fire) }));
        sim_bootstrap::verify_replay(&first, &root).expect("bot replay verifies");
    }
}
