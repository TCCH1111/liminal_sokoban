use bevy::prelude::*;

pub mod input;
pub mod state; 
pub mod events;

pub struct CorePlugin;

impl Plugin for CorePlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<state::AppState>();
        app.add_plugins(input::CoreInputPlugin);
    }
}
