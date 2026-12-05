//! Settings panel: display options and default UI toggles.
use crate::launcher::widgets::{button_tip, hint, row, section, setting_row, MenuAction, UiToggle};
use crate::state::ViewerConfig;
use bevy::prelude::*;

pub(crate) fn build_settings(parent: &mut ChildBuilder, config: &ViewerConfig) {
    let fps = if config.fps_cap <= 0.0 {
        "off".to_string()
    } else {
        format!("{:.0}", config.fps_cap)
    };
    section(parent, "Display");
    setting_row(
        parent,
        "Present mode",
        &config.present_mode,
        MenuAction::Present,
        "How frames reach the screen. immediate = lowest latency, auto/nosync = no vsync with driver fallback, fifo = vsync. Unsupported modes fall back safely.",
    );
    setting_row(
        parent,
        "FPS cap",
        &fps,
        MenuAction::Fps,
        "Caps the viewer frame rate; off means uncapped. A lower cap makes automated playback runs more predictable.",
    );
    setting_row(
        parent,
        "Start camera",
        &config.start_camera,
        MenuAction::Camera,
        "Camera used when a replay is opened: top, fps or free. Toggle in the viewer with C.",
    );

    section(parent, "Default UI toggles");
    hint(
        parent,
        "Applied to newly opened replays; the viewer keys change them live.",
    );
    toggle_row(
        parent,
        "Hitboxes",
        config.default_hitboxes,
        UiToggle::Hitboxes,
        "Draw hitbox parts and joint balls on open.",
    );
    toggle_row(
        parent,
        "Traces",
        config.default_traces,
        UiToggle::Traces,
        "Show shot tracers with muzzle and impact flashes.",
    );
    toggle_row(
        parent,
        "Zone",
        config.default_zone,
        UiToggle::Zone,
        "Show the objective point and shrinking zone.",
    );
    toggle_row(
        parent,
        "Labels",
        config.default_labels,
        UiToggle::Labels,
        "Show per-agent HP/shield labels in the HUD.",
    );
    toggle_row(
        parent,
        "Lean",
        config.default_lean,
        UiToggle::Lean,
        "Show lean amount and side in the HUD.",
    );
    toggle_row(
        parent,
        "Indicators",
        config.default_indicators,
        UiToggle::Indicators,
        "Show the HP/shield/burst/reload cards.",
    );

    hint(
        parent,
        "Saved to viewer/configs/viewer.json. CLI flags win on launch.",
    );
    row(parent, |row| {
        button_tip(
            row,
            MenuAction::ResetDefaults,
            "Reset to defaults",
            220.0,
            "Restore every viewer setting to its recommended default and save.",
        );
        button_tip(
            row,
            MenuAction::Back,
            "Back",
            120.0,
            "Return to the main menu.",
        );
    });
}

fn toggle_row(parent: &mut ChildBuilder, label: &str, value: bool, toggle: UiToggle, tip: &str) {
    setting_row(
        parent,
        label,
        if value { "on" } else { "off" },
        MenuAction::Ui(toggle),
        tip,
    );
}
