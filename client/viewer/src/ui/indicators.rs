//! Resource indicator cards: HP/shield/burst/reload bars and status per agent.
use crate::indicator_format::{ratio, status_text, team_color};
use crate::launcher::{Launcher, Mode, SceneSerial};
use crate::scene::Scene;
use crate::state::{Playback, ViewerState};
use bevy::prelude::*;

const CARD_WIDTH: f32 = 252.0;
const PANEL_TOP: f32 = 190.0;

#[derive(Component)]
pub(crate) struct IndicatorsRoot;

#[derive(Component)]
pub(crate) struct CardBackground {
    agent: usize,
}

#[derive(Component)]
pub(crate) struct CardText {
    agent: usize,
    status: bool,
}

#[derive(Component)]
pub(crate) struct BarFill {
    agent: usize,
    kind: BarKind,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum BarKind {
    Hp,
    Shield,
    Burst,
    Reload,
}

/// Rebuild the agent cards when a new replay scene is loaded.
pub fn sync(
    mut commands: Commands,
    scene: Option<Res<Scene>>,
    serial: Res<SceneSerial>,
    roots: Query<Entity, With<IndicatorsRoot>>,
    mut built: Local<Option<u64>>,
) {
    if *built == Some(serial.0) {
        return;
    }
    *built = Some(serial.0);
    for root in roots.iter() {
        commands.entity(root).despawn_recursive();
    }
    if let Some(scene) = scene {
        spawn_cards(&mut commands, &scene);
    }
}

fn spawn_cards(commands: &mut Commands, scene: &Scene) {
    let Some(snapshot) = scene.replay.snapshots.first() else {
        return;
    };
    for team in 0..=1u8 {
        let agents: Vec<(usize, u8)> = snapshot
            .agents
            .iter()
            .enumerate()
            .filter(|(_, agent)| agent.state.team == team)
            .map(|(index, agent)| (index, agent.state.team))
            .collect();
        if agents.is_empty() {
            continue;
        }
        let mut root = Node {
            position_type: PositionType::Absolute,
            top: Val::Px(PANEL_TOP),
            width: Val::Px(CARD_WIDTH),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(4.0),
            ..default()
        };
        if team == 0 {
            root.left = Val::Px(8.0);
        } else {
            root.right = Val::Px(8.0);
        }
        commands
            .spawn((root, IndicatorsRoot))
            .with_children(|panel| {
                for (index, team) in agents {
                    panel
                        .spawn((
                            card_node(),
                            BackgroundColor(Color::srgba(0.02, 0.03, 0.05, 0.82)),
                            BorderColor(team_color(team)),
                            CardBackground { agent: index },
                        ))
                        .with_children(|card| {
                            card.spawn((
                                Text::new(""),
                                TextFont {
                                    font_size: 13.0,
                                    ..default()
                                },
                                TextColor(team_color(team)),
                                CardText {
                                    agent: index,
                                    status: false,
                                },
                            ));
                            spawn_bar(card, index, BarKind::Hp, "HP", Color::srgb(0.3, 0.9, 0.5));
                            spawn_bar(
                                card,
                                index,
                                BarKind::Shield,
                                "SH",
                                Color::srgb(0.3, 0.65, 1.0),
                            );
                            spawn_bar(
                                card,
                                index,
                                BarKind::Burst,
                                "BR",
                                Color::srgb(1.0, 0.65, 0.2),
                            );
                            spawn_bar(
                                card,
                                index,
                                BarKind::Reload,
                                "RL",
                                Color::srgb(0.8, 0.8, 0.85),
                            );
                            card.spawn((
                                Text::new(""),
                                TextFont {
                                    font_size: 10.5,
                                    ..default()
                                },
                                TextColor(Color::srgb(0.78, 0.85, 0.95)),
                                CardText {
                                    agent: index,
                                    status: true,
                                },
                            ));
                        });
                }
            });
    }
}

fn card_node() -> Node {
    Node {
        width: Val::Percent(100.0),
        flex_direction: FlexDirection::Column,
        padding: UiRect::all(Val::Px(4.0)),
        border: UiRect::all(Val::Px(1.0)),
        row_gap: Val::Px(2.0),
        ..default()
    }
}

fn spawn_bar(card: &mut ChildBuilder, agent: usize, kind: BarKind, label: &str, color: Color) {
    card.spawn(Node {
        width: Val::Percent(100.0),
        align_items: AlignItems::Center,
        column_gap: Val::Px(4.0),
        ..default()
    })
    .with_children(|row| {
        row.spawn((
            Text::new(label),
            TextFont {
                font_size: 9.0,
                ..default()
            },
            TextColor(Color::srgb(0.6, 0.68, 0.8)),
            Node {
                width: Val::Px(20.0),
                ..default()
            },
        ));
        row.spawn((
            Node {
                flex_grow: 1.0,
                height: Val::Px(6.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.14, 0.18, 0.24, 0.9)),
        ))
        .with_children(|track| {
            track.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    ..default()
                },
                BackgroundColor(color),
                BarFill { agent, kind },
            ));
        });
    });
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn update(
    time: Res<Time>,
    scene: Option<Res<Scene>>,
    playback: Res<Playback>,
    state: Res<ViewerState>,
    launcher: Res<Launcher>,
    mut nodes: ParamSet<(
        Query<(&mut Node, &IndicatorsRoot)>,
        Query<(&mut Node, &BarFill)>,
    )>,
    mut texts: Query<(&mut Text, &mut TextColor, &CardText)>,
    mut cards: Query<(&mut BackgroundColor, &mut BorderColor, &CardBackground)>,
    mut last_update: Local<f32>,
) {
    let elapsed = time.elapsed_secs();
    let interval = if playback.playing { 1.0 / 30.0 } else { 0.0 };
    if interval > 0.0 && *last_update >= 0.0 && elapsed - *last_update < interval {
        return;
    }
    *last_update = elapsed;
    let display = if state.show_indicators && launcher.mode == Mode::Viewing {
        Display::Flex
    } else {
        Display::None
    };
    for (mut node, _) in nodes.p0().iter_mut() {
        node.display = display;
    }
    if launcher.mode != Mode::Viewing {
        return;
    }
    let Some(scene) = scene else {
        return;
    };
    let Some(snapshot) = scene.replay.snapshots.get(playback.index) else {
        return;
    };
    for (mut node, fill) in nodes.p1().iter_mut() {
        let Some(agent) = snapshot.agents.get(fill.agent) else {
            continue;
        };
        let value = match fill.kind {
            BarKind::Hp => ratio(agent.state.hp, scene.max_hp),
            BarKind::Shield => ratio(agent.state.shield, scene.max_shield),
            BarKind::Burst => ratio(agent.state.burst, scene.burst_cap),
            BarKind::Reload => ratio(agent.state.reload_left, scene.reload_s),
        };
        node.width = Val::Percent(value);
    }
    for (mut text, mut color, marker) in texts.iter_mut() {
        let Some(agent) = snapshot.agents.get(marker.agent) else {
            continue;
        };
        if marker.status {
            text.0 = status_text(&scene, agent);
            color.0 = if agent.state.alive {
                Color::srgb(0.78, 0.85, 0.95)
            } else {
                Color::srgb(0.45, 0.47, 0.52)
            };
        } else {
            text.0 = if agent.state.alive {
                format!(
                    "#{} T{}  HP {:.0}  SH {:.0}",
                    marker.agent + 1,
                    agent.state.team,
                    agent.state.hp,
                    agent.state.shield
                )
            } else {
                format!("#{} T{}  DEAD", marker.agent + 1, agent.state.team)
            };
            color.0 = if agent.state.alive {
                team_color(agent.state.team)
            } else {
                Color::srgb(0.45, 0.47, 0.52)
            };
        }
    }
    for (mut background, mut border, card) in cards.iter_mut() {
        let Some(agent) = snapshot.agents.get(card.agent) else {
            continue;
        };
        background.0 = if agent.state.alive {
            Color::srgba(0.02, 0.03, 0.05, 0.82)
        } else {
            Color::srgba(0.06, 0.06, 0.07, 0.68)
        };
        border.0 = if agent.state.alive {
            team_color(agent.state.team)
        } else {
            Color::srgb(0.25, 0.26, 0.29)
        };
    }
}
