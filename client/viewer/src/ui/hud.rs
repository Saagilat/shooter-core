//! Debug HUD: tick/time, selected agent, lean, labels and timeline.
use crate::launcher::{Launcher, Mode};
use crate::scene::Scene;
use crate::state::{Playback, ViewMode, ViewerState};
use bevy::prelude::*;

#[derive(Component)]
pub(crate) struct Hud;

pub fn setup(mut commands: Commands) {
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(8.0),
            left: Val::Px(8.0),
            padding: UiRect::all(Val::Px(6.0)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.02, 0.03, 0.05, 0.72)),
        Text::new(""),
        TextFont {
            font_size: 14.0,
            ..default()
        },
        TextColor(Color::srgb(0.85, 0.92, 1.0)),
        Hud,
    ));
}

pub fn update(
    time: Res<Time>,
    scene: Option<Res<Scene>>,
    playback: Res<Playback>,
    state: Res<ViewerState>,
    launcher: Res<Launcher>,
    mut hud: Query<&mut Text, With<Hud>>,
    mut last_update: Local<f32>,
) {
    if launcher.mode != Mode::Viewing {
        return;
    }
    let Some(scene) = scene else {
        return;
    };
    let elapsed = time.elapsed_secs();
    let interval = if playback.playing { 1.0 / 30.0 } else { 0.0 };
    if interval > 0.0 && *last_update >= 0.0 && elapsed - *last_update < interval {
        return;
    }
    *last_update = elapsed;
    let Some(mut text) = hud.iter_mut().next() else {
        return;
    };
    let count = scene.snapshot_count();
    if count == 0 {
        text.0 = "no snapshots".to_string();
        return;
    }
    let index = playback.index.min(count - 1);
    let Some(snapshot) = scene.replay.snapshots.get(index) else {
        return;
    };
    let mut out = String::new();
    out.push_str(&format!(
        "tick {} | {:.2}s | {} | view {} | {:.2}x | {} | H:{} R:{} Z:{} T:{} L:{} I:{}\n",
        snapshot.tick,
        snapshot.time,
        state.camera.name(),
        state.view.name(),
        playback.speed,
        if playback.playing { "play" } else { "pause" },
        on_off(state.show_hitboxes),
        on_off(state.show_traces),
        on_off(state.show_zone),
        on_off(state.show_labels),
        on_off(state.show_lean),
        on_off(state.show_indicators),
    ));
    if let Some(agent) = snapshot.agents.get(playback.selected) {
        out.push_str(&format!(
            "agent {}/{} T{} hp {:.0}/{:.0} shield {:.0}/{:.0}",
            playback.selected + 1,
            scene.agent_count(),
            agent.state.team,
            agent.state.hp,
            scene.max_hp,
            agent.state.shield,
            scene.max_shield,
        ));
        if state.show_lean {
            out.push_str(&format!(
                " lean {:.2}{}",
                agent.state.lean,
                side_name(agent.state.lean_side)
            ));
        }
        out.push_str(&format!(" ads {:.2}\n", agent.ads_amount));
        if scene.zone.mode {
            let radius = crate::scene::zone_radius(&scene.zone, snapshot.time);
            let dx = agent.state.pos[0] - scene.zone.point[0];
            let dz = agent.state.pos[2] - scene.zone.point[2];
            let outside = dx * dx + dz * dz > radius * radius;
            out.push_str(&format!(
                "zone r {:.1} | dmg {:.0}/{:.0} | {}\n",
                radius,
                scene.zone.damage_per_s[0],
                scene.zone.damage_per_s[1],
                if outside { "OUTSIDE" } else { "inside" },
            ));
        }
    }
    let ticks = scene.event_ticks();
    if ticks.is_empty() {
        out.push_str("events 0 | [ ] jump\n");
    } else {
        let prev = ticks.iter().rev().find(|&&tick| tick < snapshot.tick);
        let next = ticks.iter().find(|&&tick| tick > snapshot.tick);
        out.push_str(&format!(
            "events {} | prev {} | next {} | [ ] jump\n",
            ticks.len(),
            tick_text(prev),
            tick_text(next),
        ));
    }
    if state.show_labels {
        let observation = if state.view == ViewMode::Observation {
            scene.observation_at(playback.selected, snapshot.tick)
        } else {
            None
        };
        for (agent_index, agent) in snapshot.agents.iter().enumerate() {
            if !agent.state.alive {
                continue;
            }
            if let Some(observation) = observation {
                if agent_index != playback.selected && !scene.observes(observation, agent.state.pos)
                {
                    continue;
                }
            }
            out.push_str(&format!(
                "#{} T{} {:.0}/{:.0}",
                agent_index + 1,
                agent.state.team,
                agent.state.hp,
                agent.state.shield,
            ));
            if state.show_lean {
                out.push_str(&format!(
                    " L{:.2}{}",
                    agent.state.lean,
                    side_name(agent.state.lean_side)
                ));
            }
            out.push('\n');
        }
    }
    text.0 = out;
}

fn on_off(value: bool) -> &'static str {
    if value {
        "on"
    } else {
        "off"
    }
}

fn side_name(side: i8) -> &'static str {
    match side {
        -1 => "L",
        1 => "R",
        _ => "-",
    }
}

fn tick_text(tick: Option<&u64>) -> String {
    tick.map(|tick| tick.to_string())
        .unwrap_or_else(|| "-".to_string())
}
