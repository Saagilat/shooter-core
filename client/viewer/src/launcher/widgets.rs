//! Shared launcher widgets: colors, buttons, aligned rows and sections.
use crate::tooltip::Tip;
use bevy::prelude::*;

pub(crate) const TEXT: Color = Color::srgb(0.84, 0.90, 0.98);
pub(crate) const DIM: Color = Color::srgb(0.58, 0.66, 0.78);
pub(crate) const ACCENT: Color = Color::srgb(0.30, 0.72, 1.0);
pub(crate) const BUTTON_BG: Color = Color::srgba(0.10, 0.14, 0.19, 1.0);
pub(crate) const BUTTON_BORDER: Color = Color::srgba(0.32, 0.40, 0.50, 1.0);

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum MenuAction {
    Browser,
    Settings,
    Generate,
    Back,
    Refresh,
    SelectReplay(usize),
    OpenReplay,
    Present,
    Fps,
    Camera,
    Ui(UiToggle),
    Source,
    Scenario,
    Demo(i8),
    Seed(i64),
    GenerateNow,
    ResetDefaults,
    Quit,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum UiToggle {
    Hitboxes,
    Traces,
    Zone,
    Labels,
    Lean,
    Indicators,
}

pub(crate) fn title(parent: &mut ChildBuilder, value: &str) {
    text(parent, value, ACCENT, 24.0);
}

pub(crate) fn status(parent: &mut ChildBuilder, value: &str) {
    if !value.is_empty() {
        text(parent, value, DIM, 12.0);
    }
}

pub(crate) fn text(parent: &mut ChildBuilder, value: &str, color: Color, size: f32) {
    parent.spawn((
        Text::new(value),
        TextFont {
            font_size: size,
            ..default()
        },
        TextColor(color),
    ));
}

pub(crate) fn button_tip(
    parent: &mut ChildBuilder,
    action: MenuAction,
    label: &str,
    width: f32,
    tip: &str,
) {
    spawn_button(parent, action, label, width, Some(tip));
}

fn spawn_button(
    parent: &mut ChildBuilder,
    action: MenuAction,
    label: &str,
    width: f32,
    tip: Option<&str>,
) {
    let mut entity = parent.spawn((
        Button,
        Node {
            width: Val::Px(width),
            min_height: Val::Px(30.0),
            padding: UiRect::all(Val::Px(6.0)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border: UiRect::all(Val::Px(1.0)),
            ..default()
        },
        BackgroundColor(BUTTON_BG),
        BorderColor(BUTTON_BORDER),
        action,
    ));
    if let Some(tip) = tip {
        entity.insert(Tip {
            text: tip.to_string(),
        });
    }
    entity.with_children(|button| text(button, label, TEXT, 13.0));
}

const LABEL_WIDTH: f32 = 190.0;
const FIELD_WIDTH: f32 = 300.0;
const ROW_WIDTH: f32 = 640.0;

/// A section header with breathing room above it.
pub(crate) fn section(parent: &mut ChildBuilder, label: &str) {
    parent
        .spawn(Node {
            width: Val::Px(ROW_WIDTH),
            margin: UiRect::top(Val::Px(12.0)),
            ..default()
        })
        .with_children(|row| text(row, label, ACCENT, 15.0));
}

/// A left-aligned dim hint under a section, matching `setting_row` width.
pub(crate) fn hint(parent: &mut ChildBuilder, value: &str) {
    parent
        .spawn(Node {
            width: Val::Px(ROW_WIDTH),
            ..default()
        })
        .with_children(|row| text(row, value, DIM, 11.0));
}

/// One aligned settings row: a fixed-width label and a value button.
pub(crate) fn setting_row(
    parent: &mut ChildBuilder,
    label: &str,
    value: &str,
    action: MenuAction,
    tip: &str,
) {
    parent
        .spawn(Node {
            width: Val::Px(ROW_WIDTH),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: Val::Px(10.0),
            ..default()
        })
        .with_children(|row| {
            row.spawn((
                Node {
                    width: Val::Px(LABEL_WIDTH),
                    ..default()
                },
                Text::new(label),
                TextFont {
                    font_size: 13.0,
                    ..default()
                },
                TextColor(DIM),
                Interaction::default(),
                Tip {
                    text: tip.to_string(),
                },
            ));
            button_tip(row, action, value, FIELD_WIDTH, tip);
        });
}

pub(crate) fn row(parent: &mut ChildBuilder, build: impl FnOnce(&mut ChildBuilder)) {
    parent
        .spawn(Node {
            width: Val::Px(ROW_WIDTH),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: Val::Px(8.0),
            row_gap: Val::Px(4.0),
            flex_wrap: FlexWrap::Wrap,
            justify_content: JustifyContent::Center,
            ..default()
        })
        .with_children(build);
}
