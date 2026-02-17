use bevy::prelude::*;
use leafwing_input_manager::prelude::*;
use std::time::Duration;

use bevy_tweening::{Tween, TweenAnim}; 

use crate::graphics::animation::PositionLens;


use crate::grid::components::*; 
use crate::grid::resources::LevelMap;
use crate::core::input::Action;
use crate::mechanics::history::{MoveHistory, LevelStateSnapshot};
use crate::config::{GameConfig, LevelSettings};
use crate::core::state::{AppState, EntityMoved, BoxPushed};

pub fn input_handling(
    player_input_query: Query<&ActionState<Action>, With<Player>>,
    mut player_query: Query<(Entity, &mut GridPos, &mut Transform, &mut Player)>, 
    mut box_query: Query<(Entity, &mut GridPos, &mut Transform, &mut BoxImprint), (With<BoxObj>, Without<Player>)>, 
    mut level_map: ResMut<LevelMap>,
    floor_query: Query<&FloorType>,
    config: Res<GameConfig>,
    level_settings: Res<LevelSettings>,
    mut move_history: ResMut<MoveHistory>,
    mut move_count: ResMut<crate::mechanics::history::MoveCount>,
    mut next_state: ResMut<NextState<AppState>>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let Ok(action_state) = player_input_query.single() else { return; };
    
    if action_state.just_pressed(&Action::Reset) {
        move_count.count = 0;
        next_state.set(AppState::Game); 
        return;
    }

    if action_state.just_pressed(&Action::Menu) {
        next_state.set(AppState::Menu);
        return;
    }

    if action_state.just_pressed(&Action::Undo) {
        if let Some(snapshot) = move_history.stack.pop() {
            if let Ok((entity, mut p_pos, mut p_tf, _)) = player_query.single_mut() {
                *p_pos = snapshot.player_pos;
                let target_vec = grid_to_vec3(snapshot.player_pos, config.grid_size);
                p_tf.translation.x = target_vec.x;
                p_tf.translation.z = target_vec.z;
                commands.entity(entity).remove::<TweenAnim>();
            }

            for (_, b_pos, _, _) in box_query.iter() {
                level_map.occupants.remove(&(b_pos.x, b_pos.y));
            }

            for (box_ent, pos, _imprint) in snapshot.box_positions {
                if let Ok((_, mut b_pos, mut b_tf, _)) = box_query.get_mut(box_ent) {
                    *b_pos = pos;
                    let target_vec = grid_to_vec3(pos, config.grid_size);
                    b_tf.translation.x = target_vec.x;
                    b_tf.translation.z = target_vec.z;
                    commands.entity(box_ent).remove::<TweenAnim>();
                    level_map.occupants.insert((pos.x, pos.y), box_ent);
                }
            }
        }
        return;
    }

    let mut dx = 0;
    let mut dy = 0;
    let mut new_direction = None;

    // 严格检查：只允许一个方向被按下，多个方向时不处理
    let mut count = 0;
    
    if action_state.just_pressed(&Action::MoveUp) {
        count += 1;
        dx = 0;
        dy = -1;
        new_direction = Some(Direction::North);
    }
    if action_state.just_pressed(&Action::MoveDown) {
        count += 1;
        dx = 0;
        dy = 1;
        new_direction = Some(Direction::South);
    }
    if action_state.just_pressed(&Action::MoveLeft) {
        count += 1;
        dx = -1;
        dy = 0;
        new_direction = Some(Direction::West);
    }
    if action_state.just_pressed(&Action::MoveRight) {
        count += 1;
        dx = 1;
        dy = 0;
        new_direction = Some(Direction::East);
    }

    // 如果有多个方向键同时按下，不执行任何移动
    if count != 1 {
        return;
    }

    if let Ok((player_entity, mut player_pos, mut player_tf, mut player_comp)) = player_query.single_mut() {
        if let Some(dir) = new_direction {
            player_comp.facing = dir;
            player_tf.rotation = dir.to_quat();
        }
     // 1. 计算玩家的目标位置
        let target_x = if config.has_horizontal_loop {
            (player_pos.x + dx).rem_euclid(config.map_width)
        } else {
            player_pos.x + dx // 先不Clamp，后面判断是否出界
        };
        let target_y = if config.has_vertical_loop {
            (player_pos.y + dy).rem_euclid(config.map_height)
        } else {
            player_pos.y + dy
        };

        // 2. 检查玩家是否撞墙（边界或墙壁）
        if !is_in_bounds(target_x, target_y, &config) {
            return; // 撞边界
        }
        
        // 3. 检查是否有障碍物（墙或箱子）
        let mut move_success = false;
        let mut pushed_box_info = None;

        if let Some(&blocker_entity) = level_map.occupants.get(&(target_x, target_y)) {
            // 如果是箱子，尝试推动
          let push_data = if let Ok((e, p, tf, i)) = box_query.get(blocker_entity) {
                Some((e, *p, tf.translation, *i))
            } else {
                None
            };

            // 2. 这里的 push_data 已经和 box_query 没关系了，现在可以安全地借用 &mut box_query
            if let Some((box_entity, box_pos, box_trans, box_imprint)) = push_data {
                 if try_push_box(
                     box_entity, box_pos, box_trans, box_imprint, 
                     dx, dy, 
                     &mut box_query, &mut level_map, &floor_query, 
                     &config, &level_settings, &mut commands, &mut materials, &mut meshes
                 ) {
                    // 箱子推成功了，玩家跟进
                     update_position_with_tween(player_entity, &mut player_pos, player_tf.translation, target_x, target_y, &config, &mut commands, 0.5);
                     move_success = true;
                     pushed_box_info = Some((box_entity, box_imprint));
                 }
            }
            
            // 如果是墙 (Wall)，什么都不做，move_success 依然是 false
        } else {
            // 空地，直接走
            update_position_with_tween(player_entity, &mut player_pos, player_tf.translation, target_x, target_y, &config, &mut commands, 0.5);
            move_success = true;
        }

        if move_success {
            // 增加移动计数
            move_count.count += 1;
            
            // 记录历史
            let snapshot = LevelStateSnapshot {
                player_pos: *player_pos,
                box_positions: box_query.iter().map(|(e, p, _, i)| (e, *p, *i)).collect(),
            };
            move_history.stack.push(snapshot);
            
            if let Some((box_entity, imprint)) = pushed_box_info {
                commands.trigger(BoxPushed { box_entity, imprint });
            }
        }
    }
}

fn is_in_bounds(x: i32, y: i32, config: &GameConfig) -> bool {
    // 对于循环地图，我们不需要检查边界，因为前面已经用 rem_euclid 处理过了
    // 但我们仍然需要检查墙壁（在 level_map.occupants 中检查）
    if !config.has_horizontal_loop && (x < 0 || x >= config.map_width) { return false; }
    if !config.has_vertical_loop && (y < 0 || y >= config.map_height) { return false; }
    true
}

fn grid_to_vec3(pos: GridPos, size: f32) -> Vec3 {
    Vec3::new(pos.x as f32 * size, 0.0, pos.y as f32 * size)
}

fn try_push_box(
    primary_box: Entity,
    primary_grid: GridPos,
    start_pos: Vec3,
    primary_imprint: BoxImprint,
    dx: i32,
    dy: i32,
    box_query: &mut Query<(Entity, &mut GridPos, &mut Transform, &mut BoxImprint), (With<BoxObj>, Without<Player>)>,
    level_map: &mut LevelMap,
    floor_query: &Query<&FloorType>,
    config: &GameConfig,
    settings: &LevelSettings,
    commands: &mut Commands,
    materials: &mut Assets<StandardMaterial>,
    meshes: &mut Assets<Mesh>,
) -> bool {
    // 1. 收集所有受到影响的箱子
    let mut boxes_to_move = vec![(primary_box, primary_grid, start_pos, primary_imprint, dx, dy)];

    // 如果是镜像箱子，找到它的伙伴
    if primary_imprint == BoxImprint::Mirror {
        if let Some(mirror_pos) = get_mirror_pos(primary_grid, settings, config.map_width) {
            if let Some(&occupant) = level_map.occupants.get(&(mirror_pos.x, mirror_pos.y)) {
                if occupant != primary_box { 
                    if let Ok((sec_entity, sec_grid, sec_tf, sec_imprint)) = box_query.get(occupant) {
                        // 镜像箱子的移动方向是相反的（根据轴）
                        let mx = if settings.axis_x.is_some() { -dx } else { dx };
                        let my = if settings.axis_y.is_some() { -dy } else { dy };
                        boxes_to_move.push((sec_entity, *sec_grid, sec_tf.translation, *sec_imprint, mx, my));
                    }
                }
            }
        }
    }

    // 2. 预计算所有箱子的目标位置，并进行碰撞检测（连坐机制）
    let mut moves = Vec::new();
    let mut target_positions = std::collections::HashSet::new();

    for (entity, grid, s_pos, imprint, b_dx, b_dy) in &boxes_to_move {
        let tx = if config.has_horizontal_loop { (grid.x + b_dx).rem_euclid(config.map_width) } else { grid.x + b_dx };
        let ty = if config.has_vertical_loop { (grid.y + b_dy).rem_euclid(config.map_height) } else { grid.y + b_dy };

        // 边界检查
        if !is_in_bounds(tx, ty, config) { return false; } // 任何一个箱子撞边界，全部失败

        // 障碍物检查
        if let Some(&blocker) = level_map.occupants.get(&(tx, ty)) {
            // 如果撞到的障碍物不是“自己人”（即不是这次一起移动的箱子组），则视为撞墙
            let is_partner = boxes_to_move.iter().any(|(e, _,_,_,_,_)| *e == blocker);
            if !is_partner {
                return false; // 撞墙或其他死物，全部失败
            }
        }

        // 冲突检查：防止两个镜像箱子撞到同一个格子里
        if target_positions.contains(&(tx, ty)) {
            return false; // 对撞，全部失败
        }
        target_positions.insert((tx, ty));

        moves.push((*entity, *grid, tx, ty, *s_pos, *imprint));
    }

    // 3. 所有检查通过，开始执行移动
    // 先把旧位置清空
    for (_, old_grid, _, _, _, _) in &moves {
        level_map.occupants.remove(&(old_grid.x, old_grid.y));
    }

    for (entity, old_grid, new_x, new_y, s_pos, current_imprint) in moves {
        // 更新 Map
        level_map.occupants.insert((new_x, new_y), entity);

        // 检查旧位置是否是分裂祭坛
        let old_is_split_altar = if let Some(&floor_entity) = level_map.floors.get(&(old_grid.x, old_grid.y)) {
            if let Ok(floor_type) = floor_query.get(floor_entity) {
                matches!(floor_type, FloorType::ImprintAltar(BoxImprint::Split))
            } else {
                false
            }
        } else {
            false
        };

        // 分裂逻辑：只有在从分裂祭坛移动时才分裂
        if current_imprint == BoxImprint::Split && old_is_split_altar {
            let shadow_mat = materials.add(StandardMaterial {
                base_color: Color::srgba(0.5, 0.5, 1.0, 0.3),
                alpha_mode: AlphaMode::Blend,
                ..default()
            });
            let shadow_id = commands.spawn((
                Mesh3d(meshes.add(Cuboid::new(config.grid_size * 0.8, config.grid_size * 0.8, config.grid_size * 0.8))),
                MeshMaterial3d(shadow_mat),
                Transform::from_translation(s_pos),
                GridPos { x: old_grid.x, y: old_grid.y },
                ShadowBox,
                BoxObj,
                BoxImprint::None,
                LevelEntity,
            )).id();
            level_map.occupants.insert((old_grid.x, old_grid.y), shadow_id);
        }

        // 更新组件数据
        if let Ok((_, mut g, _, mut imprint_comp)) = box_query.get_mut(entity) {
            g.x = new_x;
            g.y = new_y;
            
            // 检查新地板（祭坛）
            let mut new_imprint = current_imprint;
            if let Some(&floor_entity) = level_map.floors.get(&(new_x, new_y)) {
                if let Ok(floor_type) = floor_query.get(floor_entity) {
                    match floor_type {
                        FloorType::ImprintAltar(altar) => new_imprint = *altar,
                        FloorType::PurificationPool => new_imprint = BoxImprint::None,
                        _ => {}
                    }
                }
            }
            if new_imprint != *imprint_comp {
                *imprint_comp = new_imprint;
                update_box_visual_by_imprint(entity, new_imprint, commands);
            }
        }

        // 播放动画
        apply_move_effects(entity, s_pos, new_x, new_y, config, commands);
    }

    true
}

fn apply_move_effects(
    entity: Entity,
    start_vec: Vec3,
    target_x: i32,
    target_y: i32,
    config: &GameConfig,
    commands: &mut Commands,
) {
    let target_vec = Vec3::new(
        target_x as f32 * config.grid_size,
        start_vec.y, 
        target_y as f32 * config.grid_size
    );

    if start_vec.distance(target_vec) > config.grid_size * 1.5 {
         commands.entity(entity).insert(Transform::from_translation(target_vec));
    } else {
        let tween = Tween::new(
            bevy::math::curve::easing::EaseFunction::QuadraticInOut, 
            Duration::from_millis(150),
            PositionLens { start: start_vec, end: target_vec },
        );
        commands.entity(entity).insert(TweenAnim::new(tween));
    }
}

fn update_box_visual_by_imprint(entity: Entity, imprint: BoxImprint, commands: &mut Commands) {
    match imprint {
        BoxImprint::Mirror => { commands.entity(entity).insert(crate::grid::components::MirrorActive); },
        BoxImprint::Split => { commands.entity(entity).insert(crate::grid::components::SplitActive); },
        BoxImprint::Recall => { commands.entity(entity).insert(crate::grid::components::RecallActive); },
        BoxImprint::Loop => { commands.entity(entity).insert(crate::grid::components::LoopActive); },
        BoxImprint::Entrance => { commands.entity(entity).insert(crate::grid::components::EntranceActive); },
        BoxImprint::None => {
            commands.entity(entity).remove::<crate::grid::components::MirrorActive>();
            commands.entity(entity).remove::<crate::grid::components::SplitActive>();
            commands.entity(entity).remove::<crate::grid::components::RecallActive>();
            commands.entity(entity).remove::<crate::grid::components::LoopActive>();
            commands.entity(entity).remove::<crate::grid::components::EntranceActive>();
        },
    }
}

fn get_mirror_pos(pos: GridPos, settings: &LevelSettings, _width: i32) -> Option<GridPos> {
    let mut mirror_x = pos.x;
    let mut mirror_y = pos.y;
    let mut has_mirror = false;

    // X轴镜像
    if let Some(axis_x) = settings.axis_x {
        let center_x = pos.x as f32 + 0.5;
        let mirror_center_x = axis_x * 2.0 - center_x;
        mirror_x = (mirror_center_x - 0.5).round() as i32;
        has_mirror = true;
    }

    // Y轴镜像
    if let Some(axis_y) = settings.axis_y {
        let center_y = pos.y as f32 + 0.5;
        let mirror_center_y = axis_y * 2.0 - center_y;
        mirror_y = (mirror_center_y - 0.5).round() as i32;
        has_mirror = true;
    }

    if has_mirror {
        return Some(GridPos { x: mirror_x, y: mirror_y });
    }
    None
}
fn update_position_with_tween(entity: Entity, pos: &mut GridPos, start_vec: Vec3, new_x: i32, new_y: i32, config: &GameConfig, commands: &mut Commands, height_offset: f32) {
    pos.x = new_x; pos.y = new_y;
    let target_vec = Vec3::new(new_x as f32 * config.grid_size, start_vec.y, new_y as f32 * config.grid_size);
    // ... Tween 逻辑
    // 简化的 Tween 调用
    let tween = Tween::new(
        bevy::math::curve::easing::EaseFunction::QuadraticInOut, 
        Duration::from_millis(150),
        PositionLens { start: start_vec, end: target_vec },
    );
    commands.entity(entity).insert(TweenAnim::new(tween));
}

