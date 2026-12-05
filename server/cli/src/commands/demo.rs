//! `sim-cli demo`: generate a replay from a scripted action timeline.
use crate::util::workspace_root;
use serde::Deserialize;
use sim_core::protocol::{ActionPacket, MoveInput};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const DEFAULT_SCENARIO: &str = "content/scenarios/basic3v3.json";
const DEFAULT_SCRIPT: &str = "content/demos/basic.json";
const DEFAULT_OUT: &str = "var/replays/demo.replay";

#[derive(Debug, Clone, Copy, Deserialize, Default)]
#[serde(default)]
struct DemoAction {
    forward: f64,
    right: f64,
    sprint: bool,
    sneak: bool,
    aim_yaw: f64,
    aim_pitch: f64,
    fire: bool,
    ads: bool,
    crouch: bool,
    reload: bool,
    lean: i8,
    heal: u8,
    drone: bool,
}

impl DemoAction {
    fn packet(self, tick: u64) -> ActionPacket {
        ActionPacket {
            seq: tick,
            tick,
            input: MoveInput {
                forward: self.forward,
                right: self.right,
                sprint: self.sprint,
                sneak: self.sneak,
            },
            aim_yaw: self.aim_yaw,
            aim_pitch: self.aim_pitch,
            fire: self.fire,
            ads: self.ads,
            crouch: self.crouch,
            reload: self.reload,
            lean: self.lean,
            heal: self.heal,
            drone: self.drone,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
struct Keyframe {
    t: f64,
    #[serde(flatten)]
    action: DemoAction,
}

#[derive(Debug, Deserialize, Default)]
struct DemoScript {
    #[serde(default)]
    scenario: Option<String>,
    #[serde(default)]
    duration_s: Option<f64>,
    #[serde(default)]
    tracks: BTreeMap<usize, Vec<Keyframe>>,
}

struct Options {
    scenario: String,
    script: PathBuf,
    out: PathBuf,
    seed: Option<u64>,
    duration: Option<f64>,
}

pub fn run(args: &[String]) {
    let options = parse(args);
    let root = workspace_root();
    if let Err(error) = generate(&root, &options) {
        eprintln!("demo failed: {error}");
        std::process::exit(1);
    }
}

fn parse(args: &[String]) -> Options {
    let mut options = Options {
        scenario: DEFAULT_SCENARIO.to_string(),
        script: PathBuf::from(DEFAULT_SCRIPT),
        out: PathBuf::from(DEFAULT_OUT),
        seed: None,
        duration: None,
    };
    let mut index = 2;
    while index < args.len() {
        match args[index].as_str() {
            "--script" => {
                options.script = PathBuf::from(next(args, &mut index, "--script"));
            }
            "--out" => options.out = PathBuf::from(next(args, &mut index, "--out")),
            "--seed" => {
                options.seed = Some(
                    next(args, &mut index, "--seed")
                        .parse()
                        .unwrap_or_else(|_| fail("--seed requires an integer")),
                );
            }
            "--duration" => {
                options.duration = Some(
                    next(args, &mut index, "--duration")
                        .parse()
                        .unwrap_or_else(|_| fail("--duration requires seconds")),
                );
            }
            "--help" | "-h" => usage(),
            value if value.starts_with("--") => fail(&format!("unknown demo argument: {value}")),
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
        "usage: sim-cli demo [scenario] [--script FILE] [--out FILE] \
         [--seed N] [--duration SECONDS]"
    );
    std::process::exit(2)
}

fn fail(message: &str) -> ! {
    eprintln!("{message}");
    std::process::exit(2)
}

fn generate(root: &Path, options: &Options) -> Result<(), String> {
    let script_path = root.join(&options.script);
    let text = std::fs::read_to_string(&script_path)
        .map_err(|error| format!("cannot read {}: {error}", script_path.display()))?;
    let mut script: DemoScript =
        serde_json::from_str(&text).map_err(|error| format!("invalid demo script: {error}"))?;

    let scenario = script
        .scenario
        .clone()
        .unwrap_or_else(|| options.scenario.clone());
    let duration = options.duration.or(script.duration_s);
    if let Some(duration) = duration {
        if !duration.is_finite() || duration <= 0.0 {
            return Err("duration must be positive".to_string());
        }
    }

    let mut game = sim_bootstrap::load_match(root, &scenario)
        .map_err(|error| format!("cannot load scenario {scenario}: {error}"))?;
    if let Some(seed) = options.seed {
        game.reset(seed);
    }
    game.set_recording(true);

    for (agent, frames) in script.tracks.iter_mut() {
        if *agent >= game.agents.len() {
            return Err(format!("track {agent} is outside the match roster"));
        }
        frames.sort_by(|a, b| a.t.total_cmp(&b.t));
        if frames
            .first()
            .is_some_and(|frame| !frame.t.is_finite() || frame.t < 0.0)
        {
            return Err(format!("track {agent} has an invalid keyframe time"));
        }
    }

    while !game.is_finished() {
        if duration.is_some_and(|limit| game.time() >= limit) {
            break;
        }
        let mut actions = vec![ActionPacket::default(); game.agents.len()];
        for (agent, frames) in &script.tracks {
            let action = frames
                .iter()
                .rev()
                .find(|frame| frame.t <= game.time() + 1e-9)
                .map(|frame| frame.action)
                .unwrap_or_default();
            actions[*agent] = action.packet(game.tick());
        }
        game.step(&actions);
    }

    if let Some(parent) = options
        .out
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
    {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
    }
    game.replay()
        .save(&options.out)
        .map_err(|error| format!("cannot save replay: {error}"))?;
    println!(
        "demo: {} ticks, {:.2} s, {}",
        game.tick(),
        game.time(),
        options.out.display()
    );
    Ok(())
}
