use bevy::prelude::*;

pub mod bundle;

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, _app: &mut App) {
        // 玩家相关系统在这里添加
    }
}
