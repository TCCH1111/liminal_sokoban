pub mod config; // 新增
pub mod core;
pub mod grid;
pub mod mechanics;
pub mod graphics;
pub mod levels;
pub mod player;
pub mod ui;
pub mod audio; // 新增
use crate::core::state::AppState;
use bevy::prelude::*;

pub struct GameLibPlugin;

impl Plugin for GameLibPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<config::LevelSettings>();
        app.init_resource::<config::GameConfig>();
        app
            .add_plugins((
                core::CorePlugin,
                grid::GridPlugin,
                graphics::GraphicsPlugin,
                mechanics::MechanicsPlugin,
                levels::LevelsPlugin,
                player::PlayerPlugin,
                ui::UiPlugin,
                // audio::AudioPlugin,  // 临时禁用
                
            ))
            .add_systems(Startup, init_game)
            .add_systems(Update, diagnostic_system);
    }
}
fn init_game(mut next_state: ResMut<NextState<AppState>>) {
    info!("系统启动，进入主菜单...");
    // 2. 修改这里：不要直接进 Game，而是进 Menu
    next_state.set(AppState::Menu); 
}
fn diagnostic_system(
    query_camera: Query<&Transform, With<Camera3d>>,
    mut query_player: Query<(&Transform, &grid::components::Player), Without<Camera3d>>,
    query_boxes: Query<&Transform, (With<grid::components::BoxObj>, Without<Camera3d>, Without<grid::components::Player>)>,
    query_walls: Query<&Transform, (With<grid::components::Wall>, Without<Camera3d>, Without<grid::components::Player>, Without<grid::components::BoxObj>)>,
) {
    // 只在第一帧或特定条件下运行一次
    static mut PRINTED: bool = false;
    
    unsafe {
        if !PRINTED {
            PRINTED = true;
            
            let camera_count = query_camera.iter().count();
            let player_count = query_player.iter().count();
            let box_count = query_boxes.iter().count();
            let wall_count = query_walls.iter().count();
            
            info!("=== 场景诊断信息 ===");
            info!("摄像机数量: {}", camera_count);
            info!("玩家数量: {}", player_count);
            info!("箱子数量: {}", box_count);
            info!("墙壁数量: {}", wall_count);
            
            if camera_count > 0 {
                if let Some(cam_tf) = query_camera.iter().next() {
                    info!("摄像机位置: {:?}", cam_tf.translation);
                }
            }
            
            if player_count > 0 {
                if let Some((tf, player)) = query_player.iter_mut().next() {
                    info!("玩家位置: {:?}, 朝向: {:?}", tf.translation, player.facing);
                }
            }
            
            info!("====================");
        }
    }
}