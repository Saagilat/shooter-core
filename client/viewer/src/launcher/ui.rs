//! Bevy UI for the launcher: menu, replay browser, settings and generate panels.
use crate::launcher::panels::build_panel;
use crate::launcher::{Launcher, Mode};
use crate::settings::{self, CAMERAS, PRESENT_MODES};
use crate::state::ViewerConfig;
use bevy::app::AppExit;
use bevy::prelude::*;

pub use crate::launcher::widgets::{MenuAction, UiToggle};

#[derive(Component)]
pub struct MenuRoot;

pub fn setup(mut commands: Commands) {
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            padding: UiRect::all(Val::Px(24.0)),
            row_gap: Val::Px(8.0),
            ..default()
        },
        BackgroundColor(Color::srgba(0.03, 0.04, 0.06, 0.97)),
        MenuRoot,
    ));
}

pub fn rebuild(
    mut commands: Commands,
    mut launcher: ResMut<Launcher>,
    config: Res<ViewerConfig>,
    mut roots: Query<(&mut Node, Entity), With<MenuRoot>>,
    mut shown: Local<Option<Mode>>,
) {
    if !launcher.dirty && *shown == Some(launcher.mode) {
        return;
    }
    launcher.dirty = false;
    *shown = Some(launcher.mode);
    let Some((mut node, root)) = roots.iter_mut().next() else {
        return;
    };
    node.display = if launcher.mode.is_menu() {
        Display::Flex
    } else {
        Display::None
    };
    commands.entity(root).despawn_descendants();
    let mode = launcher.mode;
    commands.entity(root).with_children(|parent| {
        if mode.is_menu() {
            build_panel(parent, mode, &launcher, &config);
        }
    });
}

pub fn apply_clicks(
    mut clicks: Query<(&Interaction, &MenuAction), Changed<Interaction>>,
    root: Res<crate::launcher::WorkspaceRoot>,
    mut launcher: ResMut<Launcher>,
    mut config: ResMut<ViewerConfig>,
    mut exit: EventWriter<AppExit>,
) {
    for (interaction, action) in clicks.iter_mut() {
        if *interaction != Interaction::Pressed {
            continue;
        }
        match action {
            MenuAction::Browser => {
                launcher.refresh(&root.0);
                launcher.mode = Mode::Browser;
                launcher.dirty = true;
            }
            MenuAction::Settings => {
                launcher.mode = Mode::Settings;
                launcher.dirty = true;
            }
            MenuAction::Generate => {
                launcher.mode = Mode::Generate;
                launcher.dirty = true;
            }
            MenuAction::Back => launcher.back(),
            MenuAction::Refresh => launcher.refresh(&root.0),
            MenuAction::SelectReplay(index) => {
                launcher.selected_replay = *index;
                launcher.dirty = true;
            }
            MenuAction::OpenReplay => launcher.open_selected(),
            MenuAction::Present => {
                config.present_mode = settings::cycle(&config.present_mode, &PRESENT_MODES);
                persisted(&mut launcher, &config);
            }
            MenuAction::Fps => {
                config.fps_cap = settings::cycle_fps(config.fps_cap);
                persisted(&mut launcher, &config);
            }
            MenuAction::Camera => {
                config.start_camera = settings::cycle(&config.start_camera, &CAMERAS);
                persisted(&mut launcher, &config);
            }
            MenuAction::Ui(toggle) => {
                let value = match toggle {
                    UiToggle::Hitboxes => &mut config.default_hitboxes,
                    UiToggle::Traces => &mut config.default_traces,
                    UiToggle::Zone => &mut config.default_zone,
                    UiToggle::Labels => &mut config.default_labels,
                    UiToggle::Lean => &mut config.default_lean,
                    UiToggle::Indicators => &mut config.default_indicators,
                };
                *value = !*value;
                persisted(&mut launcher, &config);
            }
            MenuAction::Source => launcher.cycle_source(),
            MenuAction::Scenario => launcher.cycle_scenario(1),
            MenuAction::Demo(delta) => launcher.cycle_demo(*delta as isize),
            MenuAction::Seed(delta) => launcher.seed_delta(*delta),
            MenuAction::GenerateNow => launcher.request_generate(),
            MenuAction::ResetDefaults => {
                *config = ViewerConfig::default();
                launcher.status = match settings::save(&config) {
                    Ok(()) => "settings reset to defaults".to_string(),
                    Err(error) => error,
                };
                launcher.dirty = true;
            }
            MenuAction::Quit => {
                exit.send(AppExit::Success);
            }
        }
    }
}

fn persisted(launcher: &mut Launcher, config: &ViewerConfig) {
    launcher.status = match settings::save(config) {
        Ok(()) => "settings saved".to_string(),
        Err(error) => error,
    };
    launcher.dirty = true;
}

/// Apply settings that need live engine state (frame cap and present mode).
pub fn apply_runtime(
    config: Res<ViewerConfig>,
    mut cap: ResMut<crate::diag::FrameCap>,
    mut windows: Query<&mut Window>,
    mut applied: Local<Option<ViewerConfig>>,
) {
    let changed = applied.as_ref() != Some(&*config);
    if !changed {
        return;
    }
    *applied = Some(config.clone());
    cap.set_cap(config.fps_cap);
    let mode = settings::safe_present_mode(&config.present_mode);
    if let Some(mut window) = windows.iter_mut().next() {
        window.present_mode = mode;
    }
}

#[cfg(test)]
#[path = "ui_tests.rs"]
mod tests;
