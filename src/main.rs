use bevy::prelude::*;

mod service;

use service::game::GamePlugins;
use service::menu::MenuPlugins;

#[derive(Clone, Copy, Default, Eq, PartialEq, Debug, Hash, States)]
pub enum GameState {
    #[default]
    MainMenu,
    Game,
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .init_state::<GameState>()
        .add_plugins((MenuPlugins, GamePlugins))
        .add_systems(Startup, setup_camera)
        .run();
}

/// One camera for the whole app: it renders both the 3D scene and the UI.
fn setup_camera(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(-2.5, 4.5, 9.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}
