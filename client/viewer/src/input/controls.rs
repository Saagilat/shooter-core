//! Playback, input handling and camera modes.
use crate::launcher::{Launcher, Mode};
use crate::scene::Scene;
use crate::state::{CameraMode, Playback, ViewerState};
use bevy::diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin};
use bevy::input::mouse::{MouseMotion, MouseWheel};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

pub fn keyboard(
    keys: Res<ButtonInput<KeyCode>>,
    scene: Option<Res<Scene>>,
    mut playback: ResMut<Playback>,
    mut state: ResMut<ViewerState>,
    mut launcher: ResMut<Launcher>,
) {
    if launcher.mode != Mode::Viewing {
        if keys.just_pressed(KeyCode::Escape) && launcher.mode != Mode::Menu {
            launcher.back();
        }
        return;
    }
    let Some(scene) = scene else {
        if keys.just_pressed(KeyCode::Escape) {
            launcher.back();
        }
        return;
    };
    let count = scene.snapshot_count();
    if keys.just_pressed(KeyCode::Space) {
        toggle_play(&scene, &mut playback);
    }
    if keys.just_pressed(KeyCode::ArrowLeft) {
        playback.step_back();
    }
    if keys.just_pressed(KeyCode::ArrowRight) {
        playback.step_forward(count);
    }
    if keys.just_pressed(KeyCode::Comma) || keys.just_pressed(KeyCode::Period) {
        playback.cycle_speed();
    }
    let digits = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
        KeyCode::Digit6,
    ];
    for (index, key) in digits.into_iter().enumerate() {
        if keys.just_pressed(key) {
            playback.selected = index.min(count.saturating_sub(1));
        }
    }
    if keys.just_pressed(KeyCode::KeyC) {
        state.camera = state.camera.next();
    }
    if keys.just_pressed(KeyCode::KeyH) {
        state.show_hitboxes = !state.show_hitboxes;
    }
    if keys.just_pressed(KeyCode::KeyR) {
        state.show_traces = !state.show_traces;
    }
    if keys.just_pressed(KeyCode::KeyZ) {
        state.show_zone = !state.show_zone;
    }
    if keys.just_pressed(KeyCode::KeyT) {
        state.show_labels = !state.show_labels;
    }
    if keys.just_pressed(KeyCode::KeyL) {
        state.show_lean = !state.show_lean;
    }
    if keys.just_pressed(KeyCode::KeyV) {
        state.view = state.view.next();
    }
    if keys.just_pressed(KeyCode::KeyI) {
        state.show_indicators = !state.show_indicators;
    }
    if keys.just_pressed(KeyCode::KeyF) {
        toggle_play(&scene, &mut playback);
    }
    if keys.just_pressed(KeyCode::BracketLeft) {
        jump_event(&scene, &mut playback, -1);
    }
    if keys.just_pressed(KeyCode::BracketRight) {
        jump_event(&scene, &mut playback, 1);
    }
    if keys.just_pressed(KeyCode::Escape) {
        launcher.back();
    }
}

pub(crate) fn toggle_play(scene: &Scene, playback: &mut Playback) {
    let count = scene.snapshot_count();
    playback.playing = !playback.playing;
    if playback.playing && count > 0 && playback.index + 1 >= count {
        playback.index = 0;
    }
}

pub(crate) fn cycle_agent(playback: &mut Playback, count: usize, direction: i32) {
    if count == 0 {
        return;
    }
    let selected = playback.selected.min(count - 1);
    playback.selected = if direction < 0 {
        (selected + count - 1) % count
    } else {
        (selected + 1) % count
    };
}

pub(crate) fn jump_event(scene: &Scene, playback: &mut Playback, direction: i32) {
    let count = scene.snapshot_count();
    if count == 0 {
        return;
    }
    let index = playback.index.min(count - 1);
    let current = scene
        .replay
        .snapshots
        .get(index)
        .map(|snapshot| snapshot.tick)
        .unwrap_or(0);
    let ticks = scene.event_ticks();
    let target = if direction < 0 {
        ticks.iter().rev().find(|&&tick| tick < current).copied()
    } else {
        ticks.iter().find(|&&tick| tick > current).copied()
    };
    if let Some(tick) = target {
        let position = scene
            .replay
            .snapshots
            .partition_point(|snapshot| snapshot.tick < tick);
        playback.index = position.min(count - 1);
        playback.playing = false;
        playback.acc = 0.0;
    }
}

pub fn pointer(
    mouse: Res<ButtonInput<MouseButton>>,
    mut motion: EventReader<MouseMotion>,
    mut wheel: EventReader<MouseWheel>,
    mut state: ResMut<ViewerState>,
) {
    let mut delta = Vec2::ZERO;
    for event in motion.read() {
        delta += event.delta;
    }
    if state.camera == CameraMode::Free && mouse.pressed(MouseButton::Right) {
        state.free_yaw -= delta.x * 0.003;
        state.free_pitch = (state.free_pitch - delta.y * 0.003).clamp(-1.5, 1.5);
    }
    let mut scroll = 0.0;
    for event in wheel.read() {
        scroll += event.y;
    }
    if state.camera == CameraMode::Top {
        state.top_height = (state.top_height - scroll * 2.0).clamp(4.0, 150.0);
    }
}

#[allow(clippy::too_many_arguments)]
pub fn title_system(
    time: Res<Time>,
    scene: Option<Res<Scene>>,
    playback: Res<Playback>,
    state: Res<ViewerState>,
    launcher: Res<Launcher>,
    diagnostics: Res<DiagnosticsStore>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    mut last_update: Local<f32>,
) {
    let elapsed = time.elapsed_secs();
    if *last_update >= 0.0 && elapsed - *last_update < 0.2 {
        return;
    }
    *last_update = elapsed;
    let Some(mut window) = windows.iter_mut().next() else {
        return;
    };
    let Some(scene) = scene else {
        window.title = format!("sim-viewer | {} | Esc", launcher.mode.title());
        return;
    };
    if launcher.mode != Mode::Viewing {
        window.title = "sim-viewer | menu | Esc".to_string();
        return;
    }
    let index = playback.index.min(scene.snapshot_count().saturating_sub(1));
    let snapshot = scene.replay.snapshots.get(index);
    let tick = snapshot.map(|snapshot| snapshot.tick).unwrap_or(0);
    let time = snapshot.map(|snapshot| snapshot.time).unwrap_or(0.0);
    let (hp, shield) = snapshot
        .and_then(|snapshot| snapshot.agents.get(playback.selected))
        .map(|agent| (agent.state.hp, agent.state.shield))
        .unwrap_or((0.0, 0.0));
    let play = if playback.playing { "play" } else { "pause" };
    let fps = diagnostics
        .get(&FrameTimeDiagnosticsPlugin::FPS)
        .and_then(|diagnostic| diagnostic.smoothed())
        .unwrap_or(0.0);
    window.title = format!(
        "sim-viewer | fps {fps:.0} | {play} {:.2}x | tick {tick} | {time:.2}s | agent {}/{} hp {hp:.0}/{:.0} shield {shield:.0}/{:.0} | {} | view {} | H:{} R:{} Z:{} T:{} L:{} I:{} | Space/F, arrows, 1-6, C, V, H, R, Z, T, L, I, [, ], Esc",
        playback.speed,
        playback.selected + 1,
        scene.agent_count(),
        scene.max_hp,
        scene.max_shield,
        state.camera.name(),
        state.view.name(),
        if state.show_hitboxes { "on" } else { "off" },
        if state.show_traces { "on" } else { "off" },
        if state.show_zone { "on" } else { "off" },
        if state.show_labels { "on" } else { "off" },
        if state.show_lean { "on" } else { "off" },
        if state.show_indicators { "on" } else { "off" },
    );
}
