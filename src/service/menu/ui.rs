//! Shared look-and-feel for menu UI (main menu, settings, later a pause menu).

use bevy::prelude::*;
use bevy::ui_widgets::Button;

pub const TEXT_COLOR: Color = Color::srgb(0.9, 0.9, 0.9);
pub const PANEL_COLOR: Color = Color::srgb(0.12, 0.12, 0.15);
pub const NORMAL_BUTTON: Color = Color::srgb(0.2, 0.2, 0.25);
pub const HOVERED_BUTTON: Color = Color::srgb(0.3, 0.3, 0.38);
pub const PRESSED_BUTTON: Color = Color::srgb(0.35, 0.55, 0.4);

pub struct MenuUiPlugin;

impl Plugin for MenuUiPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(on_over)
            .add_observer(on_out)
            .add_observer(on_press)
            .add_observer(on_release);
    }
}

fn recolor(buttons: &mut Query<&mut BackgroundColor, With<Button>>, entity: Entity, color: Color) {
    if let Ok(mut bg) = buttons.get_mut(entity) {
        bg.0 = color;
    }
}

fn on_over(e: On<PointerOver>, mut q: Query<&mut BackgroundColor, With<Button>>) {
    recolor(&mut q, e.entity, HOVERED_BUTTON);
}

fn on_out(e: On<PointerOut>, mut q: Query<&mut BackgroundColor, With<Button>>) {
    recolor(&mut q, e.entity, NORMAL_BUTTON);
}

fn on_press(e: On<PointerPress>, mut q: Query<&mut BackgroundColor, With<Button>>) {
    recolor(&mut q, e.entity, PRESSED_BUTTON);
}

fn on_release(e: On<PointerRelease>, mut q: Query<&mut BackgroundColor, With<Button>>) {
    recolor(&mut q, e.entity, HOVERED_BUTTON);
}

/// A full-width menu button tagged with an action component.
pub fn button<A: Component>(label: impl Into<String>, action: A) -> impl Bundle {
    (
        Button,
        action,
        Node {
            width: Val::Px(280.0),
            height: Val::Px(56.0),
            margin: UiRect::all(Val::Px(6.0)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(NORMAL_BUTTON),
        children![label_text(label, 26.0)],
    )
}

/// A small square button (used for `<` / `>` arrows in option rows).
pub fn small_button<A: Component>(label: impl Into<String>, action: A) -> impl Bundle {
    (
        Button,
        action,
        Node {
            width: Val::Px(44.0),
            height: Val::Px(44.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(NORMAL_BUTTON),
        children![label_text(label, 26.0)],
    )
}

pub fn label_text(label: impl Into<String>, size: f32) -> impl Bundle {
    (
        Text::new(label),
        TextFont {
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(TEXT_COLOR),
    )
}

pub fn title_text(label: impl Into<String>) -> impl Bundle {
    (
        label_text(label, 48.0),
        Node {
            margin: UiRect::bottom(Val::Px(24.0)),
            ..default()
        },
    )
}

/// Full-screen root node that centers its content.
pub fn fullscreen_center() -> Node {
    Node {
        width: Val::Percent(100.0),
        height: Val::Percent(100.0),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        ..default()
    }
}

/// A vertical, padded panel.
pub fn panel() -> impl Bundle {
    (
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            padding: UiRect::all(Val::Px(32.0)),
            ..default()
        },
        BackgroundColor(PANEL_COLOR),
    )
}
