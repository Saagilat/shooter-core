//! Launcher panel layouts: menu, replay browser, settings and generation.
use crate::launcher::widgets::{button_tip, row, status, text, title, MenuAction, DIM};
use crate::launcher::{Launcher, Mode};
use crate::state::ViewerConfig;
use bevy::prelude::*;

pub(crate) fn build_panel(
    parent: &mut ChildBuilder,
    mode: Mode,
    launcher: &Launcher,
    config: &ViewerConfig,
) {
    title(parent, mode.title());
    match mode {
        Mode::Menu => build_menu(parent, launcher),
        Mode::Browser => build_browser(parent, launcher),
        Mode::Settings => crate::launcher::settings::build_settings(parent, config),
        Mode::Generate => crate::launcher::generate_panel::build_generate(parent, launcher),
        Mode::Viewing => {}
    }
    status(parent, &launcher.status);
}

fn build_menu(parent: &mut ChildBuilder, launcher: &Launcher) {
    text(
        parent,
        "Watch or generate a deterministic demo or scripted-agent replay.",
        DIM,
        14.0,
    );
    row(parent, |row| {
        button_tip(
            row,
            MenuAction::Browser,
            "Open replay",
            260.0,
            "Browse var/replays/, inspect the seed, duration and winner, then open one.",
        );
    });
    row(parent, |row| {
        button_tip(
            row,
            MenuAction::Generate,
            "Generate replay",
            260.0,
            "Run sim-cli demo or scripted bots with the selected scenario and open the replay.",
        );
    });
    row(parent, |row| {
        button_tip(
            row,
            MenuAction::Settings,
            "Settings",
            260.0,
            "Display options and the default UI toggles for newly opened replays.",
        );
    });
    row(parent, |row| {
        button_tip(row, MenuAction::Quit, "Quit", 260.0, "Close the viewer.");
    });
    text(
        parent,
        &format!("{} replay(s) in var/replays/", launcher.replays.len()),
        DIM,
        13.0,
    );
    text(parent, "Esc in the viewer returns here.", DIM, 12.0);
}

fn build_browser(parent: &mut ChildBuilder, launcher: &Launcher) {
    if launcher.replays.is_empty() {
        text(
            parent,
            "No replays yet. Generate one or copy a file to var/replays/.",
            DIM,
            14.0,
        );
    }
    for (index, entry) in launcher.replays.iter().enumerate().take(12) {
        let marker = if index == launcher.selected_replay {
            "> "
        } else {
            "  "
        };
        button_tip(
            parent,
            MenuAction::SelectReplay(index),
            &format!("{marker}{}", entry.label()),
            820.0,
            &format!("{} — select this replay.", entry.detail()),
        );
    }
    if launcher.replays.len() > 12 {
        text(
            parent,
            &format!("+{} more in var/replays/", launcher.replays.len() - 12),
            DIM,
            12.0,
        );
    }
    row(parent, |row| {
        button_tip(
            row,
            MenuAction::Refresh,
            "Refresh",
            150.0,
            "Rescan var/replays/ for new or removed recordings.",
        );
        button_tip(
            row,
            MenuAction::OpenReplay,
            "Open",
            150.0,
            "Load the selected replay without restarting the viewer.",
        );
        button_tip(
            row,
            MenuAction::Back,
            "Back",
            150.0,
            "Return to the main menu.",
        );
    });
}
