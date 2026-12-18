//! Session transitions: open a replay, run generation and hide the playback UI.
use crate::launcher::{Launcher, Mode, SceneSerial, WorkspaceRoot};
use crate::render;
use crate::scene::generate;
use crate::scene::Scene;
use crate::state::{Playback, ViewerConfig, ViewerState};
use bevy::prelude::*;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::sync::Mutex;

#[derive(Resource, Default)]
pub struct GenerationState {
    pending: Mutex<Option<Receiver<Result<PathBuf, String>>>>,
}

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

/// Start `sim-cli demo` or `sim-cli bots` for the current form on a worker thread.
pub fn generate_pending(
    root: Res<WorkspaceRoot>,
    config: Res<ViewerConfig>,
    mut launcher: ResMut<Launcher>,
    generation: Res<GenerationState>,
) {
    if !launcher.pending_generate {
        return;
    }
    launcher.pending_generate = false;
    if launcher.generating {
        return;
    }
    let request = match launcher.build_request(&root.0) {
        Ok(request) => request,
        Err(error) => {
            launcher.status = error;
            launcher.dirty = true;
            return;
        }
    };
    let args = generate::build_command(&request);
    let out = request.output().to_path_buf();
    let Some(cli) = generate::locate_cli(&root.0, &config.sim_cli) else {
        launcher.status = "cannot find sim-cli; build it or set sim_cli".to_string();
        launcher.dirty = true;
        return;
    };
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let result = generate::run(&cli, &args).map(|()| out);
        let _ = sender.send(result);
    });
    *generation
        .pending
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(receiver);
    launcher.generating = true;
    launcher.status = "generating replay in background...".to_string();
    launcher.dirty = true;
}

/// Collect a completed background generation and queue the resulting replay.
pub fn poll_generation(generation: Res<GenerationState>, mut launcher: ResMut<Launcher>) {
    if !launcher.generating {
        return;
    }
    let result = {
        let mut pending = generation
            .pending
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let Some(receiver) = pending.as_ref() else {
            return;
        };
        let result = match receiver.try_recv() {
            Ok(result) => Some(result),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => {
                Some(Err("generation worker stopped unexpectedly".to_string()))
            }
        };
        if result.is_some() {
            *pending = None;
        }
        result
    };
    let Some(result) = result else {
        return;
    };
    launcher.generating = false;
    match result {
        Ok(out) => {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn background_generation_completes_without_blocking_the_launcher() {
        let (sender, receiver) = mpsc::channel();
        let mut launcher = Launcher::new(&crate::scene::workspace_root());
        launcher.generating = true;
        let mut app = App::new();
        app.insert_resource(GenerationState {
            pending: Mutex::new(Some(receiver)),
        })
        .insert_resource(launcher)
        .add_systems(Update, poll_generation);

        app.update();
        assert!(app.world().resource::<Launcher>().generating);

        let out = PathBuf::from("/tmp/generated.replay");
        sender.send(Ok(out.clone())).expect("worker result");
        app.update();
        let launcher = app.world().resource::<Launcher>();
        assert!(!launcher.generating);
        assert_eq!(launcher.pending_open, Some(out));
        assert!(launcher.status.starts_with("generated"));
    }
}
