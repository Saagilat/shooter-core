//! Generate panel: scenario, demo script, seed and the generate action.
use crate::launcher::widgets::{
    button_tip, row, section, setting_row, text, MenuAction, DIM, TEXT,
};
use crate::launcher::Launcher;
use bevy::prelude::*;

pub(crate) fn build_generate(parent: &mut ChildBuilder, launcher: &Launcher) {
    let form = &launcher.form;
    section(parent, "Demo");
    setting_row(
        parent,
        "Scenario",
        launcher.scenario_name(),
        MenuAction::Scenario,
        "Match preset from content/scenarios: map, objective, weapons and round rules.",
    );
    setting_row(
        parent,
        "Demo script",
        launcher.demo_name(),
        MenuAction::Demo(1),
        "Scripted action timeline from content/demos. It moves, aims, fires, reloads, heals and leans without a controller.",
    );
    section(parent, "Seed");
    seed_row(parent, form.seed);
    row(parent, |row| {
        button_tip(
            row,
            MenuAction::GenerateNow,
            "Generate",
            220.0,
            "Run sim-cli demo, save a replay under var/replays/ and open it.",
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

fn seed_row(parent: &mut ChildBuilder, seed: u64) {
    parent
        .spawn(Node {
            width: Val::Px(640.0),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: Val::Px(8.0),
            ..default()
        })
        .with_children(|row| {
            row.spawn(Node {
                width: Val::Px(190.0),
                ..default()
            })
            .with_children(|label| text(label, "Seed", DIM, 13.0));
            row.spawn(Node {
                width: Val::Px(84.0),
                ..default()
            })
            .with_children(|value| text(value, &format!("{seed}"), TEXT, 14.0));
            button_tip(row, MenuAction::Seed(-10), "-10", 60.0, "Seed minus 10.");
            button_tip(row, MenuAction::Seed(-1), "-1", 60.0, "Seed minus 1.");
            button_tip(row, MenuAction::Seed(1), "+1", 60.0, "Seed plus 1.");
            button_tip(row, MenuAction::Seed(10), "+10", 60.0, "Seed plus 10.");
        });
}
