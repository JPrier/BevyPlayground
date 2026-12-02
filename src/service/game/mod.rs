use bevy::prelude::*;

pub mod game;
pub mod gamemenu;

use game::GamePlugin;
use gamemenu::GameMenuPlugin;

pub struct GamePlugins;

impl Plugin for GamePlugins {
    fn build(&self, app: &mut App) {
        app.add_plugins((GamePlugin, GameMenuPlugin));
    }
}
