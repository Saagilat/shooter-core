//! Bevy replay viewer for sim-core recordings.
#![recursion_limit = "256"]
mod diag;
mod input;
mod launcher;
mod render;

pub(crate) use render::{camera, effects, tracers};
mod scene;
mod settings;
mod state;
mod ui;

pub(crate) use input::{args, controls};
pub(crate) use ui::{
    hud, indicator_format, indicators, timeline, timeline_ui, toolbar, toolbar_labels, tooltip,
};

use args::{parse_args, Options};
use bevy::diagnostic::FrameTimeDiagnosticsPlugin;
use bevy::prelude::*;
use launcher::{Launcher, Mode, SceneSerial, WorkspaceRoot};
use std::process::exit;

fn main() {
    let options = match parse_args() {
        Ok(value) => value,
        Err(error) => {
            eprintln!("{error}");
            exit(2);
        }
    };
    let mut config = settings::load();
    let scene = match &options.replay {
        Some(path) => match scene::Scene::load(&options.root, path) {
            Ok(scene) => Some(scene),
            Err(error) => {
                eprintln!("{error}");
                exit(1);
            }
        },
        None => None,
    };
    if let Some(camera) = &options.camera {
        config.start_camera = camera.clone();
    }
    if let Some(speed) = options.speed {
        config.default_speed = speed;
    }
    if let Some(mode) = &options.present_mode {
        match settings::parse_present_mode(mode) {
            Ok(_) => {
                config.present_mode =
                    settings::present_mode_name(settings::safe_present_mode(mode)).to_string();
            }
            Err(error) => {
                eprintln!("{error}");
                exit(2);
            }
        }
    }
    if let Some(fps) = options.fps_cap {
        config.fps_cap = fps;
    }
    if let Some(path) = &options.sim_cli {
        config.sim_cli = path.display().to_string();
    }
    let present_mode = settings::safe_present_mode(&config.present_mode);
    let diag =
        diag::Diag::new(options.diag.clone(), options.quit_after_s).unwrap_or_else(|error| {
            eprintln!("{error}");
            exit(1);
        });
    let frame_cap = diag::FrameCap::new(Some(config.fps_cap));
    if let Some(path) = diag.path() {
        println!("diag: {}", path.display());
    }
    let (center, top_height) = match &scene {
        Some(scene) => bounds(scene),
        None => (Vec3::ZERO, 20.0),
    };
    let mut playback = state::Playback::new(&config);
    let mut viewer_state = state::ViewerState::new(&config, center, top_height);
    apply_cli_toggles(&options, &mut viewer_state);
    let mut launcher = Launcher::new(&options.root);
    launcher.mode = if scene.is_some() {
        Mode::Viewing
    } else {
        Mode::Menu
    };
    if let Some(scene) = &scene {
        launcher.status = format!(
            "opened {} ({})",
            scene.replay.meta.name, scene.replay.meta.seed
        );
    }
    playback.playing = !config.start_paused;

    let mut app = App::new();
    app.insert_resource(ClearColor(Color::srgb(0.04, 0.05, 0.07)))
        .insert_resource(config)
        .insert_resource(playback)
        .insert_resource(viewer_state)
        .insert_resource(diag)
        .insert_resource(frame_cap)
        .insert_resource(WorkspaceRoot(options.root.clone()))
        .insert_resource(SceneSerial::default())
        .init_resource::<scene::session::GenerationState>()
        .insert_resource(launcher);
    if let Some(scene) = scene {
        app.insert_resource(scene);
    }
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "sim-viewer".to_string(),
            resolution: (1280.0_f32, 720.0_f32).into(),
            present_mode,
            ..default()
        }),
        ..default()
    }))
    .add_plugins(FrameTimeDiagnosticsPlugin)
    .init_gizmo_group::<tracers::TracerGizmos>()
    .add_systems(
        Startup,
        (
            render::setup,
            hud::setup,
            toolbar::setup,
            tracers::setup,
            launcher::ui::setup,
            tooltip::setup,
        ),
    )
    .add_systems(
        Update,
        (
            (
                launcher::ui::apply_clicks,
                scene::session::generate_pending,
                scene::session::poll_generation,
                scene::session::open_pending,
                launcher::ui::rebuild,
                launcher::ui::apply_runtime,
                tooltip::update,
                scene::session::ui_visibility,
            )
                .chain(),
            (
                controls::keyboard,
                toolbar::interaction,
                timeline_ui::timeline,
                controls::pointer,
                camera::playback_system,
                camera::camera_system,
                render::draw,
                tracers::visibility,
                tracers::draw,
                hud::update,
                indicators::sync,
                indicators::update,
                toolbar_labels::update,
                toolbar::update_style,
                timeline_ui::update_timeline,
                controls::title_system,
                diag::log_system,
            )
                .chain(),
        )
            .chain(),
    )
    .add_systems(Last, diag::cap_frames)
    .run();
}

fn bounds(scene: &scene::Scene) -> (Vec3, f32) {
    let (min, max) = render::scene_bounds(scene);
    let center = (min + max) * 0.5;
    let extent = (max.x - min.x).max(max.z - min.z);
    let top_height = (extent * 1.2).clamp(12.0, 120.0);
    (center, top_height)
}

fn apply_cli_toggles(options: &Options, viewer_state: &mut state::ViewerState) {
    if options.no_traces {
        viewer_state.show_traces = false;
    }
    if options.no_indicators {
        viewer_state.show_indicators = false;
    }
    if options.no_labels {
        viewer_state.show_labels = false;
    }
    if options.no_hitboxes {
        viewer_state.show_hitboxes = false;
    }
    if options.no_zone {
        viewer_state.show_zone = false;
    }
}
