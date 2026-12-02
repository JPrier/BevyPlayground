use bevy::prelude::*;

use crate::GameState;
use crate::service::menu::settings::SettingsScreen;

pub struct GameMenuPlugin;

#[derive(Clone, Copy, Default, Eq, PartialEq, Debug, Hash, States)]
pub enum GameMenuScreen {
    #[default]
    Closed,
    Root,
    Settings,
}

impl Plugin for GameMenuPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnEnter(SettingsScreen::Closed),
            resume.run_if(in_state(GameState::Game)),
        )
        .add_systems(
            Update,
            open_settings_on_escape
                .run_if(in_state(GameState::Game))
                .run_if(in_state(SettingsScreen::Closed)),
        );
    }
}

fn spawn_root(mut commands: Commands) {
    commands
        .spawn(overlay(SettingsScreen::Root))
        .with_children(|o| {
            o.spawn(ui::panel()).with_children(|p| {
                p.spawn(ui::title_text("Settings"));
                p.spawn(ui::button(
                    "Settings",
                    SettingsAction::Open(SettingsScreen::Display),
                ));
                p.spawn(ui::button(
                    "Quit",
                    SettingsAction::Open(SettingsScreen::Sound),
                ));
                p.spawn(ui::button("Back", SettingsAction::Back));
            });
        });
}

fn open_settings_on_escape(
    keys: Res<ButtonInput<KeyCode>>,
    mut settings: ResMut<NextState<SettingsScreen>>,
    mut time: ResMut<Time<Virtual>>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        settings.set(SettingsScreen::Root);
        time.pause();
    }
}

fn resume(mut time: ResMut<Time<Virtual>>) {
    time.unpause();
}
