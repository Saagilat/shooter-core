//! Clickable timeline: jump by click and redraw the progress fill.
use crate::launcher::{Launcher, Mode};
use crate::scene::Scene;
use crate::state::Playback;
use crate::timeline::{fraction_from_index, index_from_fraction};
use crate::toolbar::{Timeline, TimelineFill};
use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;

pub fn timeline(
    mouse: Res<ButtonInput<MouseButton>>,
    timelines: Query<&RelativeCursorPosition, With<Timeline>>,
    scene: Option<Res<Scene>>,
    launcher: Res<Launcher>,
    mut playback: ResMut<Playback>,
) {
    if !mouse.pressed(MouseButton::Left) || launcher.mode != Mode::Viewing {
        return;
    }
    let Some(scene) = scene else {
        return;
    };
    let Some(relative) = timelines.iter().next() else {
        return;
    };
    if !relative.mouse_over() {
        return;
    }
    let Some(position) = relative.normalized else {
        return;
    };
    playback.index = index_from_fraction(position.x, scene.snapshot_count());
    playback.playing = false;
    playback.acc = 0.0;
}

pub fn update_timeline(
    scene: Option<Res<Scene>>,
    playback: Res<Playback>,
    mut fills: Query<&mut Node, With<TimelineFill>>,
    mut last_fraction: Local<f32>,
) {
    let count = scene.as_ref().map_or(0, |scene| scene.snapshot_count());
    let fraction = fraction_from_index(playback.index, count);
    if (*last_fraction - fraction).abs() < 1e-4 {
        return;
    }
    *last_fraction = fraction;
    for mut node in fills.iter_mut() {
        node.width = Val::Percent(fraction * 100.0);
    }
}
