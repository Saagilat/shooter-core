//! Session transitions: open a replay, run generation and hide the playback UI.
use crate::launcher::{Launcher, Mode, SceneSerial, WorkspaceRoot};
use crate::render;
use crate::scene::generate;
use crate::scene::Scene;
use crate::state::{Playback, ViewerConfig, ViewerState};
use bevy::prelude::*;

/// Load a replay requested by the launcher, replacing the whole session.
#[allow(clippy::too_many_arguments)]
pub fn open_pending(
    mut commands: Commands,
    root: Res<WorkspaceRoot>,
    config: Res<ViewerConfig>,
    mut launcher: ResMut<Launcher>,
    mut playback: ResMut<Playback>,
    mut state: ResMut<ViewerState>,
    mut serial: ResMut<SceneSerial>,
) {
    let Some(path) = launcher.pending_open.take() else {
        return;
    };
    match Scene::load(&root.0, &path) {
        Ok(scene) => {
            let (min, max) = render::scene_bounds(&scene);
            let center = (min + max) * 0.5;
            let extent = (max.x - min.x).max(max.z - min.z);
            let top_height = (extent * 1.2).clamp(12.0, 120.0);
            *playback = Playback::new(&config);
            *state = ViewerState::new(&config, center, top_height);
            launcher.mode = Mode::Viewing;
            launcher.status = format!("opened {}", path.display());
            launcher.dirty = true;
            serial.0 = serial.0.wrapping_add(1);
            commands.insert_resource(scene);
        }
        Err(error) => {
            launcher.status = format!("cannot open {}: {error}", path.display());
            launcher.mode = Mode::Browser;
            launcher.dirty = true;
        }
    }
}

/// Run `sim-cli match` for the current form and queue the new replay.
pub fn generate_pending(
    root: Res<WorkspaceRoot>,
    config: Res<ViewerConfig>,
    mut launcher: ResMut<Launcher>,
) {
    if !launcher.pending_generate {
        return;
    }
    launcher.pending_generate = false;
    let request = match launcher.build_request(&root.0) {
        Ok(request) => request,
        Err(error) => {
            launcher.status = error;
            launcher.dirty = true;
            return;
        }
    };
    let (args, out) = (generate::build_command(&request), request.out);
    let Some(cli) = generate::locate_cli(&root.0, &config.sim_cli) else {
        launcher.status = "cannot find sim-cli; build it or set sim_cli".to_string();
        launcher.dirty = true;
        return;
    };
    match generate::run(&cli, &args) {
        Ok(()) => {
            launcher.pending_open = Some(out.clone());
            launcher.status = format!("generated {}", out.display());
        }
        Err(error) => launcher.status = error,
    }
    launcher.dirty = true;
}

/// Hide the playback UI while a menu is open.
pub fn ui_visibility(
    launcher: Res<Launcher>,
    mut hud: Query<&mut Node, (With<crate::hud::Hud>, Without<crate::toolbar::Toolbar>)>,
    mut toolbars: Query<&mut Node, (With<crate::toolbar::Toolbar>, Without<crate::hud::Hud>)>,
) {
    let display = if launcher.mode.is_menu() {
        Display::None
    } else {
        Display::Flex
    };
    for mut node in hud.iter_mut() {
        node.display = display;
    }
    for mut node in toolbars.iter_mut() {
        node.display = display;
    }
}
