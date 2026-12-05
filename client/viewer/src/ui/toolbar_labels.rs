//! Dynamic labels for the playback toolbar.
use crate::launcher::{Launcher, Mode};
use crate::scene::Scene;
use crate::state::{Playback, ViewMode, ViewerState};
use crate::toolbar::{Action, ButtonLabel};
use bevy::prelude::*;

pub fn update(
    time: Res<Time>,
    scene: Option<Res<Scene>>,
    playback: Res<Playback>,
    state: Res<ViewerState>,
    launcher: Res<Launcher>,
    mut labels: Query<(&mut Text, &ButtonLabel)>,
    mut last_update: Local<f32>,
) {
    if launcher.mode != Mode::Viewing {
        return;
    }
    let Some(scene) = scene else {
        return;
    };
    let elapsed = time.elapsed_secs();
    if *last_update >= 0.0 && elapsed - *last_update < 0.1 {
        return;
    }
    *last_update = elapsed;
    for (mut text, label) in labels.iter_mut() {
        let value = match label.action {
            Action::PrevTick => "<<".to_string(),
            Action::PlayPause => {
                if playback.playing {
                    "Pause".to_string()
                } else {
                    "Play".to_string()
                }
            }
            Action::NextTick => ">>".to_string(),
            Action::Speed => format!("{:.2}x", playback.speed),
            Action::PrevEvent => "Ev <".to_string(),
            Action::NextEvent => "Ev >".to_string(),
            Action::PrevAgent => "<".to_string(),
            Action::AgentInfo => {
                format!("#{}/{}", playback.selected + 1, scene.agent_count())
            }
            Action::NextAgent => ">".to_string(),
            Action::Camera => format!("Cam {}", state.camera.name()),
            Action::View => match state.view {
                ViewMode::World => "View world".to_string(),
                ViewMode::Observation => "View obs".to_string(),
            },
            Action::Hitboxes => format!("H {}", on_off(state.show_hitboxes)),
            Action::Traces => format!("R {}", on_off(state.show_traces)),
            Action::Zone => format!("Z {}", on_off(state.show_zone)),
            Action::Labels => format!("T {}", on_off(state.show_labels)),
            Action::Lean => format!("L {}", on_off(state.show_lean)),
            Action::Indicators => format!("I {}", on_off(state.show_indicators)),
        };
        if text.0 != value {
            text.0 = value;
        }
    }
}

fn on_off(value: bool) -> &'static str {
    if value {
        "on"
    } else {
        "off"
    }
}
