use bevy::prelude::*;

use crate::GameState;
use crate::service::menu::settings::SettingsScreen;

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Game), spawn_scene)
            .add_systems(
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

fn spawn_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        DespawnOnExit(GameState::Game),
        Mesh3d(meshes.add(Circle::new(4.0))),
        MeshMaterial3d(materials.add(Color::WHITE)),
        Transform::from_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)),
    ));
    commands.spawn((
        DespawnOnExit(GameState::Game),
        PointLight {
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(4.0, 8.0, 4.0),
    ));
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
