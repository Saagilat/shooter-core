//! Launcher data: replay list, scenarios and demo script names.
use sim_core::replay::Replay;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq)]
pub struct ReplayEntry {
    pub path: PathBuf,
    pub name: String,
    pub seed: u64,
    pub duration_s: f64,
    pub winner: Option<u8>,
    pub error: Option<String>,
}

impl ReplayEntry {
    pub fn label(&self) -> String {
        if let Some(error) = &self.error {
            return format!("{} — {error}", file_name(&self.path));
        }
        let winner = match self.winner {
            Some(0) => "A",
            Some(1) => "B",
            _ => "draw",
        };
        format!(
            "{} — seed {} — {:.1}s — {}",
            self.name, self.seed, self.duration_s, winner
        )
    }

    pub fn detail(&self) -> String {
        file_name(&self.path)
    }
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_else(|| path.display().to_string())
}

/// Scan `<root>/var/replays` for `.replay` and legacy `.bin` recordings.
pub fn scan_replays(root: &Path) -> Vec<ReplayEntry> {
    scan_dir(&root.join("var/replays"))
}

pub fn scan_dir(dir: &Path) -> Vec<ReplayEntry> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| path.is_file())
        .filter(|path| {
            matches!(
                path.extension().and_then(|value| value.to_str()),
                Some("replay") | Some("bin")
            )
        })
        .collect();
    files.sort();
    files.into_iter().map(|path| read_entry(&path)).collect()
}

fn read_entry(path: &Path) -> ReplayEntry {
    let mut entry = ReplayEntry {
        path: path.to_path_buf(),
        name: file_name(path),
        seed: 0,
        duration_s: 0.0,
        winner: None,
        error: None,
    };
    match Replay::load(path) {
        Ok(replay) => {
            entry.name = replay.meta.name.clone();
            entry.seed = replay.meta.seed;
            if let Some(last) = replay.snapshots.last() {
                entry.duration_s = last.time;
                entry.winner = last.winner;
            }
        }
        Err(error) => entry.error = Some(error.to_string()),
    }
    entry
}

/// Scenario file names under `<root>/content/scenarios`.
pub fn scan_scenarios(root: &Path) -> Vec<String> {
    let mut scenarios = json_stems(&root.join("content/scenarios"));
    scenarios.sort();
    scenarios
}

fn json_stems(dir: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| path.extension().and_then(|value| value.to_str()) == Some("json"))
        .filter_map(|path| {
            path.file_stem()
                .map(|stem| stem.to_string_lossy().to_string())
        })
        .collect()
}

pub fn scan_demos(root: &Path) -> Vec<String> {
    let mut demos = json_stems(&root.join("content/demos"));
    demos.sort();
    demos
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scans_only_recordings_and_survives_missing_dir() {
        let dir = std::env::temp_dir().join(format!("sim-viewer-scan-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("dir");
        std::fs::write(dir.join("a.replay"), b"not a replay").expect("file");
        std::fs::write(dir.join("b.bin"), b"not a replay").expect("file");
        std::fs::write(dir.join("notes.txt"), b"skip").expect("file");
        let entries = scan_dir(&dir);
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(entries.len(), 2);
        assert!(entries.iter().all(|entry| entry.error.is_some()));
        assert!(scan_dir(&dir).is_empty());
    }

    #[test]
    fn scenario_and_demo_scans_use_the_workspace() {
        let root = crate::scene::workspace_root();
        assert!(scan_scenarios(&root).contains(&"basic3v3".to_string()));
        assert!(scan_demos(&root).contains(&"basic".to_string()));
    }
}
