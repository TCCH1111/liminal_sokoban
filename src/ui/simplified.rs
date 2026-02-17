use bevy::prelude::*;
use crate::core::state::AppState;
use crate::levels::data::LevelManager;

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app
            // 暂时禁用所有UI，只保持游戏状态
            .add_systems(OnEnter(AppState::Menu), setup_menu)
            .add_systems(OnExit(AppState::Menu), cleanup_menu);
    }
}

fn setup_menu(mut commands: Commands) {
    commands.spawn((
        Text::new("主菜单 - 按任意键开始游戏"),
        TextFont { font_size: 40.0, ..default() },
    ));
}

fn cleanup_menu(mut commands: Commands, query: Query<Entity>) {
    for entity in query.iter() {
        commands.entity(entity).despawn();
    }
}
