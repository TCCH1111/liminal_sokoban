use bevy::prelude::*;
use leafwing_input_manager::prelude::*;
use crate::grid::components::{GridPos, BoxImprint, BoxObj, Player};
use crate::core::input::Action;
use crate::grid::resources::LevelMap;
use crate::config::GameConfig;

#[derive(Resource, Default)]
pub struct RecallHistory {
    pub box_positions: Vec<(Entity, Vec<(GridPos, f32)>)>, // (箱子实体, 位置历史记录)
    pub max_history: usize, // 最大历史记录长度
    pub recall_cooldown: f32, // 回溯冷却时间
    pub time_since_last_recall: f32, // 上次回溯到现在的时间
}

impl RecallHistory {
    pub fn new() -> Self {
        Self {
            box_positions: Vec::new(),
            max_history: 50, // 大约5秒的历史记录
            recall_cooldown: 1.0, // 1秒冷却
            time_since_last_recall: 0.0,
        }
    }

    pub fn update_history(&mut self, entity: Entity, pos: GridPos, time: f32) {
        // 找到或创建箱子的历史记录
        let entry = self.box_positions.iter_mut()
            .find(|(e, _)| *e == entity);

        if let Some((_, history)) = entry {
            // 添加新位置
            history.push((pos, time));
            // 限制历史记录长度
            if history.len() > self.max_history {
                history.drain(0..(history.len() - self.max_history));
            }
        } else {
            // 创建新的历史记录
            self.box_positions.push((entity, vec![(pos, time)]));
        }
    }

    pub fn get_position_at_time(&self, entity: Entity, target_time: f32) -> Option<GridPos> {
        // 查找箱子的历史记录
        if let Some((_, history)) = self.box_positions.iter().find(|(e, _)| *e == entity) {
            // 找到目标时间最接近的位置
            let mut closest_pos = None;
            let mut closest_time_diff = f32::MAX;

            for (pos, time) in history {
                let time_diff = (time - target_time).abs();
                if time_diff < closest_time_diff {
                    closest_pos = Some(*pos);
                    closest_time_diff = time_diff;
                }
            }

            closest_pos
        } else {
            None
        }
    }

    pub fn reset_history(&mut self) {
        self.box_positions.clear();
    }

    pub fn has_history(&self) -> bool {
        // 检查是否有任何箱子有历史记录
        !self.box_positions.is_empty() && self.box_positions.iter().any(|(_, history)| !history.is_empty())
    }
}

pub fn update_recall_history(
    mut recall_history: ResMut<RecallHistory>,
    box_query: Query<(Entity, &GridPos, &BoxImprint), With<BoxObj>>,
    time: Res<Time>,
) {
    // 更新冷却时间
    recall_history.time_since_last_recall += time.delta_secs();

    // 更新回溯箱子的历史记录
    let current_time = time.elapsed_secs();
    for (entity, pos, imprint) in box_query.iter() {
        if *imprint == BoxImprint::Recall {
            recall_history.update_history(entity, *pos, current_time);
        }
    }
}

pub fn handle_recall_input(
    player_input_query: Query<&ActionState<Action>, With<Player>>,
    mut box_query: Query<(Entity, &mut GridPos, &mut Transform, &BoxImprint), (With<BoxObj>, Without<Player>)>,
    mut recall_history: ResMut<RecallHistory>,
    level_map: Res<LevelMap>,
    config: Res<GameConfig>,
    time: Res<Time>,
    _commands: Commands,
) {
    let Ok(action_state) = player_input_query.single() else { return; };

    if action_state.just_pressed(&Action::Recall) && recall_history.time_since_last_recall >= recall_history.recall_cooldown {
        let target_time = time.elapsed_secs() - 5.0; // 回到5秒前
        
        // 回溯所有回溯箱子
        for (entity, mut pos, mut transform, imprint) in box_query.iter_mut() {
            if *imprint == BoxImprint::Recall {
                if let Some(recall_pos) = recall_history.get_position_at_time(entity, target_time) {
                    // 检查目标位置是否可移动到
                    if !level_map.occupants.contains_key(&(recall_pos.x, recall_pos.y)) {
                        // 更新位置
                        *pos = recall_pos;
                        // 更新变换
                        transform.translation = Vec3::new(
                            recall_pos.x as f32 * config.grid_size,
                            0.4, // 箱子高度
                            recall_pos.y as f32 * config.grid_size
                        );
                    }
                }
            }
        }

        // 重置冷却时间
        recall_history.time_since_last_recall = 0.0;
    }
}
