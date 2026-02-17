use bevy::prelude::*;
use leafwing_input_manager::prelude::*;
use crate::core::input::Action;
use crate::core::state::AppState;
use crate::grid::components::{BoxImprint, BoxObj, GridPos, LevelEntity, Player};
use crate::grid::resources::LevelMap;

pub mod loader;
pub mod data;
pub mod hierarchy;
pub mod progress;

pub struct LevelsPlugin;

impl Plugin for LevelsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<data::LevelManager>()
           .init_resource::<hierarchy::LevelHierarchy>()
           .add_plugins(progress::ProgressPlugin)
           .add_systems(OnEnter(AppState::Game), on_game_started)
           .add_systems(OnEnter(AppState::Game), loader::spawn_level)
           .add_systems(OnExit(AppState::Game), cleanup_level)
           .add_systems(Update, handle_entrance_input);
    }
}

fn on_game_started() {
    info!("=======================================");
    info!("✓ 进入 Game 状态");
    info!("现在应该开始生成关卡...");
    info!("=======================================");
}

fn cleanup_level(
    mut commands: Commands,
    query: Query<Entity, With<LevelEntity>>,
) {
    info!("正在清理关卡实体...");
    for entity in query.iter() {
        commands.entity(entity).despawn();
    }
}

fn handle_entrance_input(
    player_input_query: Query<&ActionState<Action>, With<Player>>,
    player_query: Query<(Entity, &GridPos, &Transform), With<Player>>,
    box_query: Query<(Entity, &GridPos, &Transform, &BoxImprint), (With<BoxObj>, Without<Player>)>,
    mut level_hierarchy: ResMut<hierarchy::LevelHierarchy>,
    level_map: Res<LevelMap>,
    _commands: Commands,
) {
    let Ok(action_state) = player_input_query.single() else { return; };

    if action_state.just_pressed(&Action::EnterEntrance) {
        let Ok((_player_entity, player_pos, player_tf)) = player_query.single() else { return; };

        // 检查玩家周围是否有入口箱子
        let directions = [
            IVec2::new(1, 0),
            IVec2::new(-1, 0),
            IVec2::new(0, 1),
            IVec2::new(0, -1),
        ];

        for dir in directions {
            let check_pos = GridPos {
                x: player_pos.x + dir.x,
                y: player_pos.y + dir.y,
            };

            // 检查该位置是否有入口箱子
            if let Some(&entity) = level_map.occupants.get(&(check_pos.x, check_pos.y)) {
                if let Ok((_, box_pos, _box_tf, imprint)) = box_query.get(entity) {
                    if *imprint == BoxImprint::Entrance {
                        // 收集所有箱子状态
                        let box_states = box_query.iter()
                            .map(|(e, pos, tf, imprint)| hierarchy::BoxState {
                                entity: e,
                                pos: *pos,
                                transform: *tf,
                                imprint: *imprint,
                            })
                            .collect();

                        // 进入入口箱子
                        let level_info = hierarchy::LevelInfo {
                            level_id: level_hierarchy.get_level_depth() + 1,
                            entrance_pos: *box_pos,
                            player_pos: *player_pos,
                            player_transform: *player_tf,
                            box_states,
                        };

                        if level_hierarchy.enter_level(level_info) {
                            // 这里应该加载内部关卡
                            // 暂时只打印信息
                            info!("Entering entrance box at level {}", level_hierarchy.get_level_depth());
                        }
                        break;
                    }
                }
            }
        }
    }
}
