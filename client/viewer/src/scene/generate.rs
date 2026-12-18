//! Replay generation: command-line building and the `sim-cli` subprocess.
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, PartialEq)]
pub enum GenerateRequest {
    Demo {
        scenario: String,
        demo: String,
        seed: u64,
        out: PathBuf,
    },
    Bots {
        scenario: String,
        seed: u64,
        out: PathBuf,
    },
}

impl GenerateRequest {
    pub fn output(&self) -> &Path {
        match self {
            Self::Demo { out, .. } | Self::Bots { out, .. } => out,
        }
    }
}

/// The `sim-cli` argument list (without the binary itself).
pub fn build_command(request: &GenerateRequest) -> Vec<String> {
    match request {
        GenerateRequest::Demo {
            scenario,
            demo,
            seed,
            out,
        } => vec![
            "demo".to_string(),
            scenario_path(scenario),
            "--script".to_string(),
            demo_path(demo),
            "--seed".to_string(),
            seed.to_string(),
            "--out".to_string(),
            out.display().to_string(),
        ],
        GenerateRequest::Bots {
            scenario,
            seed,
            out,
        } => vec![
            "bots".to_string(),
            scenario_path(scenario),
            "--seed".to_string(),
            seed.to_string(),
            "--replay".to_string(),
            out.display().to_string(),
        ],
    }
}

pub fn scenario_path(scenario: &str) -> String {
    if scenario.contains('/') || scenario.ends_with(".json") {
        scenario.to_string()
    } else {
        format!("content/scenarios/{scenario}.json")
    }
}

pub fn demo_path(demo: &str) -> String {
    if demo.contains('/') || demo.ends_with(".json") {
        demo.to_string()
    } else {
        format!("content/demos/{demo}.json")
    }
}

/// An unused output path under `<root>/var/replays`.
pub fn output_path(root: &Path, scenario: &str, demo: Option<&str>, seed: u64) -> PathBuf {
    let scenario = Path::new(scenario)
        .file_stem()
        .map(|value| value.to_string_lossy().to_string())
        .unwrap_or_else(|| scenario.to_string());
    let base = match demo {
        Some(demo) => {
            let demo = Path::new(demo)
                .file_stem()
                .map(|value| value.to_string_lossy().to_string())
                .unwrap_or_else(|| demo.to_string());
            format!("gen-{scenario}-{demo}-{seed}")
        }
        None => format!("gen-{scenario}-bots-{seed}"),
    };
    let dir = root.join("var/replays");
    let mut path = dir.join(format!("{base}.replay"));
    let mut counter = 2;
    while path.exists() {
        path = dir.join(format!("{base}-{counter}.replay"));
        counter += 1;
    }
    path
}

pub fn cli_candidates(root: &Path) -> Vec<PathBuf> {
    let mut candidates = vec![root.join("target/release/sim-cli")];
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("sim-cli"));
        }
    }
    candidates.push(root.join("target/debug/sim-cli"));
    candidates
}

/// Explicit config path, the release build, or a fallback development binary.
pub fn locate_cli(root: &Path, explicit: &str) -> Option<PathBuf> {
    if !explicit.is_empty() {
        let path = PathBuf::from(explicit);
        return path.is_file().then_some(path);
    }
    cli_candidates(root).into_iter().find(|path| path.is_file())
}

pub fn run(cli: &Path, args: &[String]) -> Result<(), String> {
    let output = Command::new(cli)
        .args(args)
        .output()
        .map_err(|error| format!("cannot start {}: {error}", cli.display()))?;
    if output.status.success() {
        return Ok(());
    }
    let stderr = String::from_utf8_lossy(&output.stderr);
    let stdout = String::from_utf8_lossy(&output.stdout);
    let detail = if stderr.trim().is_empty() {
        stdout.trim()
    } else {
        stderr.trim()
    };
    Err(format!(
        "generation failed ({}): {}",
        output.status,
        if detail.is_empty() {
            "no output"
        } else {
            detail
        }
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn demo_request() -> GenerateRequest {
        GenerateRequest::Demo {
            scenario: "basic3v3".to_string(),
            demo: "basic".to_string(),
            seed: 42,
            out: PathBuf::from("var/replays/gen.replay"),
        }
    }

    fn bots_request() -> GenerateRequest {
        GenerateRequest::Bots {
            scenario: "basic3v3".to_string(),
            seed: 42,
            out: PathBuf::from("var/replays/gen-bots.replay"),
        }
    }

    #[test]
    fn demo_command_contains_every_generation_flag() {
        let args = build_command(&demo_request());
        assert_eq!(args[0], "demo");
        assert_eq!(args[1], "content/scenarios/basic3v3.json");
        assert!(args
            .windows(2)
            .any(|pair| pair == ["--script", "content/demos/basic.json"]));
        assert!(args.windows(2).any(|pair| pair == ["--seed", "42"]));
        assert!(args
            .windows(2)
            .any(|pair| pair == ["--out", "var/replays/gen.replay"]));
    }

    #[test]
    fn bots_command_uses_scripted_agent_generation() {
        let args = build_command(&bots_request());
        assert_eq!(args[0], "bots");
        assert_eq!(args[1], "content/scenarios/basic3v3.json");
        assert!(args.windows(2).any(|pair| pair == ["--seed", "42"]));
        assert!(args
            .windows(2)
            .any(|pair| pair == ["--replay", "var/replays/gen-bots.replay"]));
    }

    #[test]
    fn command_keeps_explicit_scenario_paths() {
        let mut request = demo_request();
        if let GenerateRequest::Demo { scenario, .. } = &mut request {
            *scenario = "content/scenarios/charge_zone3v3.json".to_string();
        }
        let args = build_command(&request);
        assert_eq!(args[1], "content/scenarios/charge_zone3v3.json");
    }

    #[test]
    fn release_cli_is_preferred_over_debug_builds() {
        let root = Path::new("/workspace");
        let candidates = cli_candidates(root);
        let release = candidates
            .iter()
            .position(|path| path == &root.join("target/release/sim-cli"))
            .expect("release candidate");
        let debug = candidates
            .iter()
            .position(|path| path == &root.join("target/debug/sim-cli"))
            .expect("debug candidate");
        assert!(release < debug);
    }

    #[test]
    fn output_paths_do_not_overwrite() {
        let root = std::env::temp_dir().join(format!("sim-viewer-gen-{}", std::process::id()));
        std::fs::remove_dir_all(&root).ok();
        let first = output_path(&root, "basic3v3", Some("basic"), 7);
        std::fs::create_dir_all(first.parent().unwrap()).expect("dir");
        std::fs::write(&first, b"x").expect("file");
        let second = output_path(&root, "basic3v3", Some("basic"), 7);
        let bots = output_path(&root, "basic3v3", None, 7);
        let _ = std::fs::remove_dir_all(&root);
        assert_ne!(first, second);
        assert!(second.to_string_lossy().ends_with("-2.replay"));
        assert!(bots
            .to_string_lossy()
            .ends_with("gen-basic3v3-bots-7.replay"));
    }
}
