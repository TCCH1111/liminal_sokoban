use bevy::prelude::*;

pub mod components;
pub mod resources;
pub mod systems;

pub struct GridPlugin;

impl Plugin for GridPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<resources::LevelMap>();
        // 注册 Grid 相关的组件类型（如果需要反射）
        app.register_type::<components::GridPos>();
    }
}