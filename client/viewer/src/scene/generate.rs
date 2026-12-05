//! Replay generation: command-line building and the `sim-cli` subprocess.
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, PartialEq)]
pub struct GenerateRequest {
    pub scenario: String,
    pub demo: String,
    pub seed: u64,
    pub out: PathBuf,
}

/// The `sim-cli demo` argument list (without the binary itself).
pub fn build_command(request: &GenerateRequest) -> Vec<String> {
    vec![
        "demo".to_string(),
        scenario_path(&request.scenario),
        "--script".to_string(),
        demo_path(&request.demo),
        "--seed".to_string(),
        request.seed.to_string(),
        "--out".to_string(),
        request.out.display().to_string(),
    ]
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
pub fn output_path(root: &Path, scenario: &str, demo: &str, seed: u64) -> PathBuf {
    let stem = Path::new(scenario)
        .file_stem()
        .map(|value| value.to_string_lossy().to_string())
        .unwrap_or_else(|| scenario.to_string());
    let demo_stem = Path::new(demo)
        .file_stem()
        .map(|value| value.to_string_lossy().to_string())
        .unwrap_or_else(|| demo.to_string());
    let base = format!("gen-{stem}-{demo_stem}-{seed}");
    let dir = root.join("var/replays");
    let mut path = dir.join(format!("{base}.replay"));
    let mut counter = 2;
    while path.exists() {
        path = dir.join(format!("{base}-{counter}.replay"));
        counter += 1;
    }
    path
}

/// Explicit config path, the binary next to the viewer, or a workspace build.
pub fn locate_cli(root: &Path, explicit: &str) -> Option<PathBuf> {
    if !explicit.is_empty() {
        let path = PathBuf::from(explicit);
        return path.is_file().then_some(path);
    }
    let mut candidates = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("sim-cli"));
        }
    }
    candidates.push(root.join("target/debug/sim-cli"));
    candidates.push(root.join("target/release/sim-cli"));
    candidates.into_iter().find(|path| path.is_file())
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

    fn request() -> GenerateRequest {
        GenerateRequest {
            scenario: "basic3v3".to_string(),
            demo: "basic".to_string(),
            seed: 42,
            out: PathBuf::from("var/replays/gen.replay"),
        }
    }

    #[test]
    fn command_contains_every_generation_flag() {
        let args = build_command(&request());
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
    fn command_keeps_explicit_scenario_paths() {
        let mut request = request();
        request.scenario = "content/scenarios/charge_zone3v3.json".to_string();
        let args = build_command(&request);
        assert_eq!(args[1], "content/scenarios/charge_zone3v3.json");
    }

    #[test]
    fn output_paths_do_not_overwrite() {
        let root = std::env::temp_dir().join(format!("sim-viewer-gen-{}", std::process::id()));
        std::fs::remove_dir_all(&root).ok();
        let first = output_path(&root, "basic3v3", "basic", 7);
        std::fs::create_dir_all(first.parent().unwrap()).expect("dir");
        std::fs::write(&first, b"x").expect("file");
        let second = output_path(&root, "basic3v3", "basic", 7);
        let _ = std::fs::remove_dir_all(&root);
        assert_ne!(first, second);
        assert!(second.to_string_lossy().ends_with("-2.replay"));
    }
}
