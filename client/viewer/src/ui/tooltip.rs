//! Floating tooltips for launcher controls.
use bevy::prelude::*;
use bevy::ui::FocusPolicy;
use bevy::window::PrimaryWindow;

/// Hover text attached to a launcher button.
#[derive(Component, Clone)]
pub struct Tip {
    pub text: String,
}

#[derive(Component)]
pub struct TipRoot;

#[derive(Component)]
pub struct TipText;

pub fn setup(mut commands: Commands) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                display: Display::None,
                max_width: Val::Px(360.0),
                padding: UiRect::all(Val::Px(7.0)),
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.06, 0.08, 0.11, 0.98)),
            BorderColor(Color::srgba(0.30, 0.72, 1.0, 0.75)),
            FocusPolicy::Pass,
            ZIndex(1000),
            TipRoot,
        ))
        .with_children(|root| {
            root.spawn((
                Text::new(""),
                TextFont {
                    font_size: 12.0,
                    ..default()
                },
                TextColor(Color::srgb(0.84, 0.90, 0.98)),
                TipText,
            ));
        });
}

#[allow(clippy::type_complexity)]
pub fn update(
    tips: Query<(&Interaction, &Tip)>,
    mut roots: Query<&mut Node, With<TipRoot>>,
    mut texts: Query<&mut Text, With<TipText>>,
    windows: Query<&Window, With<PrimaryWindow>>,
) {
    let Some((_, tip)) = tips
        .iter()
        .find(|(interaction, _)| **interaction == Interaction::Hovered)
    else {
        for mut node in roots.iter_mut() {
            if node.display != Display::None {
                node.display = Display::None;
            }
        }
        return;
    };
    let Some(window) = windows.iter().next() else {
        return;
    };
    for mut node in roots.iter_mut() {
        node.display = Display::Flex;
        if let Some(cursor) = window.cursor_position() {
            let max_x = (window.width() - 372.0).max(8.0);
            let max_y = (window.height() - 72.0).max(8.0);
            node.left = Val::Px((cursor.x + 14.0).min(max_x));
            node.top = Val::Px((cursor.y + 18.0).min(max_y));
        }
    }
    for mut text in texts.iter_mut() {
        if text.0 != tip.text {
            text.0 = tip.text.clone();
        }
    }
}
