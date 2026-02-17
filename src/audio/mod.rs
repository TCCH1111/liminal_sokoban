use bevy::prelude::*;

/// Audio 模块 - 暂时禁用，待后续开发
#[derive(Resource)]
pub struct GameAudio {
    pub push_volume: f32,
    pub win_volume: f32,
    pub step_volume: f32,
}

impl Default for GameAudio {
    fn default() -> Self {
        Self {
            push_volume: 0.5,
            win_volume: 0.7,
            step_volume: 0.3,
        }
    }
}

pub struct AudioPlugin;

impl Plugin for AudioPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GameAudio>();
    }
}