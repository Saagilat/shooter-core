//! Clickable playback toolbar and snapshot timeline.
use crate::controls;
use crate::launcher::{Launcher, Mode};
use crate::scene::Scene;
use crate::state::{Playback, ViewMode, ViewerState};
use bevy::prelude::*;
use bevy::ui::{FocusPolicy, RelativeCursorPosition};

const FONT_SIZE: f32 = 12.0;
const BUTTON_HEIGHT: f32 = 28.0;
const TIMELINE_HEIGHT: f32 = 14.0;
const IDLE_BG: Color = Color::srgba(0.08, 0.10, 0.14, 0.94);
const IDLE_BORDER: Color = Color::srgba(0.32, 0.40, 0.50, 0.85);
const ACTIVE_BG: Color = Color::srgba(0.10, 0.28, 0.42, 0.96);
const ACTIVE_BORDER: Color = Color::srgb(0.30, 0.72, 1.0);
const HOVER_BG: Color = Color::srgba(0.14, 0.18, 0.24, 0.98);
const PRESSED_BG: Color = Color::srgba(0.20, 0.34, 0.48, 0.98);
const TEXT_COLOR: Color = Color::srgb(0.82, 0.89, 0.98);

#[derive(Component)]
pub(crate) struct Toolbar;

#[derive(Component)]
pub(crate) struct Timeline;

#[derive(Component)]
pub(crate) struct TimelineFill;

#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Action {
    PrevTick,
    PlayPause,
    NextTick,
    Speed,
    PrevEvent,
    NextEvent,
    PrevAgent,
    AgentInfo,
    NextAgent,
    Camera,
    View,
    Hitboxes,
    Traces,
    Zone,
    Labels,
    Lean,
    Indicators,
}

#[derive(Component)]
pub(crate) struct ButtonLabel {
    pub(crate) action: Action,
}

pub fn setup(mut commands: Commands) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(8.0),
                right: Val::Px(8.0),
                bottom: Val::Px(8.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(3.0),
                ..default()
            },
            Toolbar,
        ))
        .with_children(|root| {
            root.spawn((
                Button,
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(TIMELINE_HEIGHT),
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.04, 0.06, 0.09, 0.95)),
                BorderColor(Color::srgba(0.32, 0.40, 0.50, 0.85)),
                RelativeCursorPosition::default(),
                FocusPolicy::Block,
                Timeline,
            ))
            .with_children(|timeline| {
                timeline.spawn((
                    Node {
                        width: Val::Percent(0.0),
                        height: Val::Percent(100.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.22, 0.62, 0.95)),
                    TimelineFill,
                ));
            });
            root.spawn((
                Node {
                    width: Val::Percent(100.0),
                    min_height: Val::Px(BUTTON_HEIGHT + 6.0),
                    flex_direction: FlexDirection::Row,
                    flex_wrap: FlexWrap::Wrap,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    padding: UiRect::all(Val::Px(3.0)),
                    column_gap: Val::Px(3.0),
                    row_gap: Val::Px(3.0),
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.02, 0.03, 0.05, 0.92)),
                BorderColor(Color::srgba(0.32, 0.40, 0.50, 0.85)),
            ))
            .with_children(|bar| {
                button(bar, Action::PrevTick, "<<");
                button(bar, Action::PlayPause, "Play");
                button(bar, Action::NextTick, ">>");
                button(bar, Action::Speed, "1.00x");
                button(bar, Action::PrevEvent, "Ev <");
                button(bar, Action::NextEvent, "Ev >");
                button(bar, Action::PrevAgent, "<");
                bar.spawn((
                    Text::new("#1/6"),
                    Node {
                        width: Val::Px(46.0),
                        ..default()
                    },
                    TextFont {
                        font_size: FONT_SIZE,
                        ..default()
                    },
                    TextColor(TEXT_COLOR),
                    ButtonLabel {
                        action: Action::AgentInfo,
                    },
                ));
                button(bar, Action::NextAgent, ">");
                button(bar, Action::Camera, "Cam Top");
                button(bar, Action::View, "View world");
                button(bar, Action::Hitboxes, "H off");
                button(bar, Action::Traces, "R on");
                button(bar, Action::Zone, "Z on");
                button(bar, Action::Labels, "T on");
                button(bar, Action::Lean, "L on");
                button(bar, Action::Indicators, "I on");
            });
        });
}

fn button(parent: &mut ChildBuilder, action: Action, label: &str) {
    parent
        .spawn((
            Button,
            Node {
                width: Val::Px(width_for(action)),
                height: Val::Px(BUTTON_HEIGHT),
                padding: UiRect::all(Val::Px(4.0)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(IDLE_BG),
            BorderColor(IDLE_BORDER),
            action,
        ))
        .with_children(|button| {
            button.spawn((
                Text::new(label),
                TextFont {
                    font_size: FONT_SIZE,
                    ..default()
                },
                TextColor(TEXT_COLOR),
                ButtonLabel { action },
            ));
        });
}

fn width_for(action: Action) -> f32 {
    match action {
        Action::PrevTick | Action::NextTick | Action::PrevAgent | Action::NextAgent => 30.0,
        Action::PlayPause | Action::Speed => 52.0,
        Action::PrevEvent | Action::NextEvent | Action::AgentInfo => 46.0,
        Action::Camera => 72.0,
        Action::View => 110.0,
        Action::Hitboxes
        | Action::Traces
        | Action::Zone
        | Action::Labels
        | Action::Lean
        | Action::Indicators => 56.0,
    }
}

pub fn interaction(
    mut buttons: Query<(&Interaction, &Action), Changed<Interaction>>,
    scene: Option<Res<Scene>>,
    launcher: Res<Launcher>,
    mut playback: ResMut<Playback>,
    mut state: ResMut<ViewerState>,
) {
    if launcher.mode != Mode::Viewing {
        return;
    }
    let Some(scene) = scene else {
        return;
    };
    for (interaction, action) in buttons.iter_mut() {
        if *interaction != Interaction::Pressed {
            continue;
        }
        apply(*action, &scene, &mut playback, &mut state);
    }
}

fn apply(action: Action, scene: &Scene, playback: &mut Playback, state: &mut ViewerState) {
    match action {
        Action::PrevTick => playback.step_back(),
        Action::PlayPause => controls::toggle_play(scene, playback),
        Action::NextTick => playback.step_forward(scene.snapshot_count()),
        Action::Speed => playback.cycle_speed(),
        Action::PrevEvent => controls::jump_event(scene, playback, -1),
        Action::NextEvent => controls::jump_event(scene, playback, 1),
        Action::PrevAgent => controls::cycle_agent(playback, scene.agent_count(), -1),
        Action::NextAgent => controls::cycle_agent(playback, scene.agent_count(), 1),
        Action::AgentInfo => {}
        Action::Camera => state.camera = state.camera.next(),
        Action::View => state.view = state.view.next(),
        Action::Hitboxes => state.show_hitboxes = !state.show_hitboxes,
        Action::Traces => state.show_traces = !state.show_traces,
        Action::Zone => state.show_zone = !state.show_zone,
        Action::Labels => state.show_labels = !state.show_labels,
        Action::Lean => state.show_lean = !state.show_lean,
        Action::Indicators => state.show_indicators = !state.show_indicators,
    }
}

fn is_active(action: Action, state: &ViewerState) -> bool {
    match action {
        Action::View => state.view != ViewMode::World,
        Action::Hitboxes => state.show_hitboxes,
        Action::Traces => state.show_traces,
        Action::Zone => state.show_zone,
        Action::Labels => state.show_labels,
        Action::Lean => state.show_lean,
        Action::Indicators => state.show_indicators,
        _ => false,
    }
}

pub fn update_style(
    state: Res<ViewerState>,
    mut buttons: Query<(
        &Interaction,
        &Action,
        &mut BackgroundColor,
        &mut BorderColor,
    )>,
) {
    for (interaction, action, mut background, mut border) in buttons.iter_mut() {
        let active = is_active(*action, &state);
        let idle_background = if active { ACTIVE_BG } else { IDLE_BG };
        let next_background = match *interaction {
            Interaction::Pressed => PRESSED_BG,
            Interaction::Hovered => HOVER_BG,
            Interaction::None => idle_background,
        };
        let next_border = if active { ACTIVE_BORDER } else { IDLE_BORDER };
        if background.0 != next_background {
            background.0 = next_background;
        }
        if border.0 != next_border {
            border.0 = next_border;
        }
    }
}
