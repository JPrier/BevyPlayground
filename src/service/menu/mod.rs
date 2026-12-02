use bevy::prelude::*;

pub mod mainmenu;
pub mod settings;
pub mod ui;

use mainmenu::MainMenuPlugin;
use settings::SettingsPlugin;
use ui::MenuUiPlugin;

pub struct MenuPlugins;

impl Plugin for MenuPlugins {
    fn build(&self, app: &mut App) {
        app.add_plugins((MenuUiPlugin, SettingsPlugin, MainMenuPlugin));
    }
}
