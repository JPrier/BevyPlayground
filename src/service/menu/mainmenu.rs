use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button};

use super::settings::SettingsScreen;
use super::ui;
use crate::GameState;

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct MainMenuSystems;

pub struct MainMenuPlugin;

#[derive(Clone, Copy, Default, Eq, PartialEq, Debug, Hash, SubStates)]
#[source(GameState = GameState::MainMenu)]
enum MenuState {
    #[default]
    Main,
    Settings,
}

#[derive(Component, Clone, Copy)]
enum MainMenuAction {
    Play,
    Settings,
    Quit,
}

impl Plugin for MainMenuPlugin {
    fn build(&self, app: &mut App) {
        app.add_sub_state::<MenuState>()
            .add_systems(OnEnter(MenuState::Main), spawn_main_menu)
            .add_systems(
                OnEnter(SettingsScreen::Closed),
                back_to_main.run_if(in_state(MenuState::Settings)),
            )
            .configure_sets(
                Update,
                MainMenuSystems.run_if(in_state(GameState::MainMenu)),
            )
            .add_observer(on_activate);
    }
}

fn spawn_main_menu(mut commands: Commands) {
    commands
        .spawn((DespawnOnExit(MenuState::Main), ui::fullscreen_center()))
        .with_children(|root| {
            root.spawn(ui::panel()).with_children(|p| {
                p.spawn(ui::title_text("Trial"));
                p.spawn(ui::button("Play", MainMenuAction::Play));
                p.spawn(ui::button("Settings", MainMenuAction::Settings));
                p.spawn(ui::button("Quit", MainMenuAction::Quit));
            });
        });
}

fn on_activate(
    event: On<Activate>,
    actions: Query<&MainMenuAction, With<Button>>,
    mut game: ResMut<NextState<GameState>>,
    mut menu: ResMut<NextState<MenuState>>,
    mut settings: ResMut<NextState<SettingsScreen>>,
    mut exit: MessageWriter<AppExit>,
) {
    let Ok(action) = actions.get(event.entity) else {
        return;
    };
    match action {
        MainMenuAction::Play => game.set(GameState::Game),
        MainMenuAction::Settings => {
            menu.set(MenuState::Settings);
            settings.set(SettingsScreen::Root);
        }
        MainMenuAction::Quit => {
            exit.write(AppExit::Success);
        }
    }
}

/// The settings screen closed itself; show the main menu again.
fn back_to_main(mut menu: ResMut<NextState<MenuState>>) {
    menu.set(MenuState::Main);
}
