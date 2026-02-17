use bevy::prelude::*;
use bevy::window::WindowResolution;
use bevy::log::LogPlugin;
use bevy_tweening::TweeningPlugin;

use liminal_sokoban::GameLibPlugin;


fn main() {
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Liminal Sokoban".to_string(),
                        resolution: WindowResolution::new(1280, 720), 
                        ..default()
                    }),
                    ..default()
                })
                .set(LogPlugin {
                
                    ..default()
                })
        )
        .add_plugins(TweeningPlugin)
        .add_plugins(GameLibPlugin)
        .run();
}
