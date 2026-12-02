//! Reusable settings screen.
//!
//! Open it from anywhere (main menu, pause menu, ...) with
//! `next.set(SettingsScreen::Root)`. It closes itself (Back on the root page,
//! or Esc) by moving to `SettingsScreen::Closed`; callers that need to react
//! can add a system on `OnEnter(SettingsScreen::Closed)`.
//!
//! The current values live in the `Settings` resource, which any game system
//! can read.

use bevy::audio::{GlobalVolume, Volume};
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button};
use bevy::window::{PresentMode, PrimaryWindow, WindowMode};

use super::ui;

pub struct SettingsPlugin;

impl Plugin for SettingsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Settings>()
            .init_state::<SettingsScreen>()
            .add_observer(on_activate)
            .add_systems(OnEnter(SettingsScreen::Root), spawn_root)
            .add_systems(OnEnter(SettingsScreen::Display), spawn_display)
            .add_systems(OnEnter(SettingsScreen::Sound), spawn_sound)
            .add_systems(OnEnter(SettingsScreen::Gameplay), spawn_gameplay)
            .add_systems(
                Update,
                (
                    back_on_escape,
                    refresh_values.run_if(resource_changed::<Settings>),
                )
                    .run_if(not(in_state(SettingsScreen::Closed))),
            )
            .add_systems(Update, apply_settings.run_if(resource_changed::<Settings>));
    }
}

// ---------------------------------------------------------------------------
// Data
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Default, Eq, PartialEq, Debug, Hash, States)]
pub enum SettingsScreen {
    #[default]
    Closed,
    Root,
    Display,
    Sound,
    Gameplay,
}

#[derive(Resource, Clone, Debug, Default)]
pub struct Settings {
    pub display: DisplaySettings,
    pub sound: SoundSettings,
    pub gameplay: GameplaySettings,
}

#[derive(Clone, Debug)]
pub struct DisplaySettings {
    pub fullscreen: bool,
    pub vsync: bool,
}

impl Default for DisplaySettings {
    fn default() -> Self {
        Self {
            fullscreen: false,
            vsync: true,
        }
    }
}

/// Volumes are 0..=10 steps.
#[derive(Clone, Debug)]
pub struct SoundSettings {
    pub master: u8,
    pub music: u8,
    pub effects: u8,
}

impl Default for SoundSettings {
    fn default() -> Self {
        Self {
            master: 8,
            music: 7,
            effects: 7,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Difficulty {
    Easy,
    #[default]
    Normal,
    Hard,
}

#[derive(Clone, Debug)]
pub struct GameplaySettings {
    pub difficulty: Difficulty,
    /// 1..=10
    pub mouse_sensitivity: u8,
}

impl Default for GameplaySettings {
    fn default() -> Self {
        Self {
            difficulty: Difficulty::Normal,
            mouse_sensitivity: 5,
        }
    }
}

/// One adjustable value; used to wire `<` / `>` buttons and value labels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SettingKey {
    Fullscreen,
    VSync,
    MasterVolume,
    MusicVolume,
    EffectsVolume,
    Difficulty,
    MouseSensitivity,
}

impl SettingKey {
    fn label(self) -> &'static str {
        match self {
            Self::Fullscreen => "Fullscreen",
            Self::VSync => "VSync",
            Self::MasterVolume => "Master volume",
            Self::MusicVolume => "Music volume",
            Self::EffectsVolume => "Effects volume",
            Self::Difficulty => "Difficulty",
            Self::MouseSensitivity => "Mouse sensitivity",
        }
    }

    fn value(self, s: &Settings) -> String {
        let on_off = |b: bool| if b { "On" } else { "Off" }.to_string();
        match self {
            Self::Fullscreen => on_off(s.display.fullscreen),
            Self::VSync => on_off(s.display.vsync),
            Self::MasterVolume => s.sound.master.to_string(),
            Self::MusicVolume => s.sound.music.to_string(),
            Self::EffectsVolume => s.sound.effects.to_string(),
            Self::Difficulty => format!("{:?}", s.gameplay.difficulty),
            Self::MouseSensitivity => s.gameplay.mouse_sensitivity.to_string(),
        }
    }

    fn step(self, s: &mut Settings, dir: i8) {
        let clamp = |v: u8, min: u8, max: u8| (v as i16 + dir as i16).clamp(min as i16, max as i16) as u8;
        match self {
            Self::Fullscreen => s.display.fullscreen = !s.display.fullscreen,
            Self::VSync => s.display.vsync = !s.display.vsync,
            Self::MasterVolume => s.sound.master = clamp(s.sound.master, 0, 10),
            Self::MusicVolume => s.sound.music = clamp(s.sound.music, 0, 10),
            Self::EffectsVolume => s.sound.effects = clamp(s.sound.effects, 0, 10),
            Self::Difficulty => {
                const ALL: [Difficulty; 3] = [Difficulty::Easy, Difficulty::Normal, Difficulty::Hard];
                let i = ALL.iter().position(|d| *d == s.gameplay.difficulty).unwrap_or(1) as i8;
                s.gameplay.difficulty = ALL[(i + dir).rem_euclid(3) as usize];
            }
            Self::MouseSensitivity => {
                s.gameplay.mouse_sensitivity = clamp(s.gameplay.mouse_sensitivity, 1, 10)
            }
        }
    }
}

#[derive(Component, Clone, Copy)]
enum SettingsAction {
    Open(SettingsScreen),
    Back,
    Adjust(SettingKey, i8),
}

/// Marks the text that shows a setting's current value.
#[derive(Component)]
struct SettingValue(SettingKey);

// ---------------------------------------------------------------------------
// Spawning pages
// ---------------------------------------------------------------------------

/// Dimmed full-screen overlay so the page works on top of the game, too.
fn overlay(screen: SettingsScreen) -> impl Bundle {
    (
        DespawnOnExit(screen),
        ui::fullscreen_center(),
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.6)),
        GlobalZIndex(100),
    )
}

fn spawn_root(mut commands: Commands) {
    commands.spawn(overlay(SettingsScreen::Root)).with_children(|o| {
        o.spawn(ui::panel()).with_children(|p| {
            p.spawn(ui::title_text("Settings"));
            p.spawn(ui::button("Display", SettingsAction::Open(SettingsScreen::Display)));
            p.spawn(ui::button("Sound", SettingsAction::Open(SettingsScreen::Sound)));
            p.spawn(ui::button("Gameplay", SettingsAction::Open(SettingsScreen::Gameplay)));
            p.spawn(ui::button("Back", SettingsAction::Back));
        });
    });
}

fn spawn_page(commands: &mut Commands, screen: SettingsScreen, title: &str, keys: &[SettingKey], settings: &Settings) {
    commands.spawn(overlay(screen)).with_children(|o| {
        o.spawn(ui::panel()).with_children(|p| {
            p.spawn(ui::title_text(title));
            for &key in keys {
                p.spawn(Node {
                    width: Val::Px(520.0),
                    align_items: AlignItems::Center,
                    margin: UiRect::vertical(Val::Px(6.0)),
                    column_gap: Val::Px(12.0),
                    ..default()
                })
                .with_children(|row| {
                    row.spawn((
                        ui::label_text(key.label(), 24.0),
                        Node {
                            flex_grow: 1.0,
                            ..default()
                        },
                    ));
                    row.spawn(ui::small_button("<", SettingsAction::Adjust(key, -1)));
                    row.spawn((
                        ui::label_text(key.value(settings), 24.0),
                        SettingValue(key),
                        TextLayout::justify(Justify::Center),
                        Node {
                            width: Val::Px(110.0),
                            ..default()
                        },
                    ));
                    row.spawn(ui::small_button(">", SettingsAction::Adjust(key, 1)));
                });
            }
            p.spawn(Node {
                height: Val::Px(16.0),
                ..default()
            });
            p.spawn(ui::button("Back", SettingsAction::Back));
        });
    });
}

fn spawn_display(mut commands: Commands, settings: Res<Settings>) {
    spawn_page(
        &mut commands,
        SettingsScreen::Display,
        "Display",
        &[SettingKey::Fullscreen, SettingKey::VSync],
        &settings,
    );
}

fn spawn_sound(mut commands: Commands, settings: Res<Settings>) {
    spawn_page(
        &mut commands,
        SettingsScreen::Sound,
        "Sound",
        &[SettingKey::MasterVolume, SettingKey::MusicVolume, SettingKey::EffectsVolume],
        &settings,
    );
}

fn spawn_gameplay(mut commands: Commands, settings: Res<Settings>) {
    spawn_page(
        &mut commands,
        SettingsScreen::Gameplay,
        "Gameplay",
        &[SettingKey::Difficulty, SettingKey::MouseSensitivity],
        &settings,
    );
}

// ---------------------------------------------------------------------------
// Behaviour
// ---------------------------------------------------------------------------

fn parent_of(screen: SettingsScreen) -> SettingsScreen {
    match screen {
        SettingsScreen::Root | SettingsScreen::Closed => SettingsScreen::Closed,
        _ => SettingsScreen::Root,
    }
}

fn on_activate(
    event: On<Activate>,
    actions: Query<&SettingsAction, With<Button>>,
    screen: Res<State<SettingsScreen>>,
    mut next: ResMut<NextState<SettingsScreen>>,
    mut settings: ResMut<Settings>,
) {
    let Ok(action) = actions.get(event.entity) else {
        return;
    };
    match *action {
        SettingsAction::Open(page) => next.set(page),
        SettingsAction::Back => next.set(parent_of(*screen.get())),
        SettingsAction::Adjust(key, dir) => key.step(&mut settings, dir),
    }
}

fn back_on_escape(
    keys: Res<ButtonInput<KeyCode>>,
    screen: Res<State<SettingsScreen>>,
    mut next: ResMut<NextState<SettingsScreen>>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        next.set(parent_of(*screen.get()));
    }
}

fn refresh_values(settings: Res<Settings>, mut texts: Query<(&SettingValue, &mut Text)>) {
    for (value, mut text) in &mut texts {
        text.0 = value.0.value(&settings);
    }
}

/// Pushes the settings into the engine whenever they change.
fn apply_settings(
    settings: Res<Settings>,
    mut window: Query<&mut Window, With<PrimaryWindow>>,
    mut volume: ResMut<GlobalVolume>,
) {
    if let Ok(mut window) = window.single_mut() {
        let mode = if settings.display.fullscreen {
            WindowMode::BorderlessFullscreen(MonitorSelection::Current)
        } else {
            WindowMode::Windowed
        };
        if window.mode != mode {
            window.mode = mode;
        }
        let present = if settings.display.vsync {
            PresentMode::AutoVsync
        } else {
            PresentMode::AutoNoVsync
        };
        if window.present_mode != present {
            window.present_mode = present;
        }
    }
    volume.volume = Volume::Linear(settings.sound.master as f32 / 10.0);
}
