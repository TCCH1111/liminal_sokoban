use bevy::prelude::*;
use crate::grid::components::*;
use crate::grid::resources::LevelMap;
use crate::core::events::LevelCompleted; 

pub fn check_win_condition(
    target_query: Query<&GridPos, With<TargetPoint>>,
    level_map: Res<LevelMap>,
    // [修复] 查询条件改为：是 BoxObj 或者 是 ShadowBox
    box_query: Query<Entity, Or<(With<BoxObj>, With<ShadowBox>)>>,
    mut commands: Commands,
) {
    let all_covered = target_query.iter().all(|t_pos| {
        if let Some(&entity) = level_map.occupants.get(&(t_pos.x, t_pos.y)) {
            // 只要占据该格子的实体是“箱子”或“影子”，就算覆盖成功
            box_query.contains(entity)
        } else {
            false
        }
    });

    if all_covered && !target_query.is_empty() {
        commands.trigger(LevelCompleted);
    }
}