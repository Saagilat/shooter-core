//! Persisted viewer settings and presentation helpers.
use crate::state::ViewerConfig;
use bevy::window::PresentMode;
use std::path::{Path, PathBuf};

pub const PRESENT_MODES: [&str; 4] = ["immediate", "auto", "nosync", "fifo"];
pub const CAMERAS: [&str; 3] = ["top", "fps", "free"];
pub const FPS_CAPS: [f32; 5] = [30.0, 60.0, 120.0, 144.0, 0.0];

pub fn config_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("configs/viewer.json")
}

pub fn load() -> ViewerConfig {
    load_from(&config_path())
}

pub fn load_from(path: &Path) -> ViewerConfig {
    let mut config: ViewerConfig = sim_core::config::read_json(path).unwrap_or_default();
    config.present_mode = present_mode_name(safe_present_mode(&config.present_mode)).to_string();
    config
}

pub fn save(config: &ViewerConfig) -> Result<(), String> {
    save_to(&config_path(), config)
}

pub fn save_to(path: &Path, config: &ViewerConfig) -> Result<(), String> {
    let json = serde_json::to_string_pretty(config)
        .map_err(|error| format!("cannot serialize viewer settings: {error}"))?;
    std::fs::write(path, format!("{json}\n"))
        .map_err(|error| format!("cannot write {}: {error}", path.display()))
}

pub fn parse_present_mode(value: &str) -> Result<PresentMode, String> {
    match value.to_ascii_lowercase().as_str() {
        "auto" | "vsync" => Ok(PresentMode::AutoVsync),
        "nosync" => Ok(PresentMode::AutoNoVsync),
        "immediate" => Ok(PresentMode::Immediate),
        "mailbox" => Ok(PresentMode::Mailbox),
        "fifo" => Ok(PresentMode::Fifo),
        "fifo_relaxed" => Ok(PresentMode::FifoRelaxed),
        other => Err(format!(
            "unknown present mode: {other}; use auto, immediate, nosync or fifo"
        )),
    }
}

/// The closest runtime mode that wgpu can always configure. `Mailbox` and
/// `FifoRelaxed` are raw surface modes and some drivers reject them.
pub fn safe_present_mode(value: &str) -> PresentMode {
    match parse_present_mode(value) {
        Ok(PresentMode::Immediate) => PresentMode::Immediate,
        Ok(PresentMode::AutoVsync) => PresentMode::AutoVsync,
        Ok(PresentMode::AutoNoVsync) => PresentMode::AutoNoVsync,
        Ok(PresentMode::Mailbox) => PresentMode::AutoNoVsync,
        Ok(PresentMode::FifoRelaxed) => PresentMode::Fifo,
        Ok(PresentMode::Fifo) => PresentMode::Fifo,
        Err(_) => PresentMode::Immediate,
    }
}

/// The closest stored name for a runtime present mode.
pub fn present_mode_name(mode: PresentMode) -> &'static str {
    match mode {
        PresentMode::AutoVsync => "auto",
        PresentMode::AutoNoVsync => "nosync",
        PresentMode::Immediate => "immediate",
        PresentMode::Mailbox => "mailbox",
        PresentMode::Fifo => "fifo",
        PresentMode::FifoRelaxed => "fifo_relaxed",
    }
}

pub fn cycle(value: &str, values: &[&str]) -> String {
    let index = values
        .iter()
        .position(|candidate| candidate.eq_ignore_ascii_case(value))
        .unwrap_or(0);
    values[(index + 1) % values.len()].to_string()
}

pub fn cycle_fps(value: f32) -> f32 {
    let index = FPS_CAPS
        .iter()
        .position(|candidate| (*candidate - value).abs() < 0.5)
        .unwrap_or(1);
    FPS_CAPS[(index + 1) % FPS_CAPS.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_roundtrip() {
        let path =
            std::env::temp_dir().join(format!("sim-viewer-settings-{}.json", std::process::id()));
        let config = ViewerConfig {
            start_camera: "fps".to_string(),
            present_mode: "nosync".to_string(),
            fps_cap: 120.0,
            default_hitboxes: true,
            sim_cli: "/tmp/sim-cli".to_string(),
            ..Default::default()
        };
        save_to(&path, &config).expect("settings save");
        let loaded = load_from(&path);
        let _ = std::fs::remove_file(&path);
        assert_eq!(loaded.start_camera, "fps");
        assert_eq!(loaded.present_mode, "nosync");
        assert_eq!(loaded.fps_cap, 120.0);
        assert!(loaded.default_hitboxes);
        assert_eq!(loaded.sim_cli, "/tmp/sim-cli");
    }

    #[test]
    fn unsupported_present_modes_fall_back() {
        assert_eq!(safe_present_mode("mailbox"), PresentMode::AutoNoVsync);
        assert_eq!(safe_present_mode("fifo_relaxed"), PresentMode::Fifo);
        assert_eq!(safe_present_mode("garbage"), PresentMode::Immediate);
        assert_eq!(safe_present_mode("immediate"), PresentMode::Immediate);
        assert!(!PRESENT_MODES.contains(&"mailbox"));
        assert!(!PRESENT_MODES.contains(&"fifo_relaxed"));
    }

    #[test]
    fn recommended_defaults_are_valid() {
        let defaults = ViewerConfig::default();
        assert!(PRESENT_MODES.contains(&defaults.present_mode.as_str()));
        assert!(CAMERAS.contains(&defaults.start_camera.as_str()));
        assert!(defaults.fps_cap > 0.0);
        assert_eq!(
            present_mode_name(safe_present_mode(&defaults.present_mode)),
            defaults.present_mode
        );
    }

    #[test]
    fn loading_sanitizes_an_existing_mailbox_setting() {
        let path =
            std::env::temp_dir().join(format!("sim-viewer-mailbox-{}.json", std::process::id()));
        std::fs::write(&path, r#"{"present_mode":"mailbox"}"#).expect("write");
        let loaded = load_from(&path);
        let _ = std::fs::remove_file(&path);
        assert_eq!(loaded.present_mode, "nosync");
    }

    #[test]
    fn cycles_wrap_and_parse_modes() {
        assert_eq!(cycle("top", &CAMERAS), "fps");
        assert_eq!(cycle("free", &CAMERAS), "top");
        assert_eq!(cycle_fps(60.0), 120.0);
        assert_eq!(cycle_fps(0.0), 30.0);
        assert_eq!(
            parse_present_mode("Immediate").unwrap(),
            PresentMode::Immediate
        );
        assert!(parse_present_mode("nope").is_err());
    }
}
