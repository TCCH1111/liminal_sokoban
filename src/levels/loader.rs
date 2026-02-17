use bevy::prelude::*;
use leafwing_input_manager::prelude::*;
use crate::mechanics::history::MoveHistory;
use crate::grid::components::*;
use crate::grid::resources::LevelMap;
use crate::config::{GameConfig, LevelSettings};
use crate::core::input::{Action, get_default_input_map};
use crate::levels::data::LevelManager;

pub fn spawn_level(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut level_map: ResMut<LevelMap>,
    mut move_history: ResMut<MoveHistory>, 
    mut config: ResMut<GameConfig>,
    mut level_settings: ResMut<LevelSettings>,
    level_manager: ResMut<LevelManager>,
) {
    info!("==========================================");
    info!("正在生成关卡...");
    let level_data = level_manager.get_current_level();
    info!("当前关卡: 世界 {} - 第 {} 关: {}", level_data.world, level_data.level, level_data.name);
    info!("关卡描述: {}", level_data.description);
    info!("地图大小: {} x {}", level_data.layout[0].len(), level_data.layout.len());
    info!("==========================================");
    
    let size = config.grid_size;
    level_map.occupants.clear();
    level_map.floors.clear();
    move_history.stack.clear();

    let layout = &level_data.layout;
    let map_width = layout[0].len() as i32;
    let map_height = layout.len() as i32;

    level_settings.axis_x = level_data.mirror_axis_x.map(|x| x as f32);
    level_settings.axis_y = level_data.mirror_axis_y.map(|y| y as f32);
    level_settings.has_horizontal_loop = level_data.has_horizontal_loop;
    level_settings.has_vertical_loop = level_data.has_vertical_loop;

    config.map_width = map_width;
    config.map_height = map_height;
    config.has_horizontal_loop = level_data.has_horizontal_loop;
    config.has_vertical_loop = level_data.has_vertical_loop;

    let floor_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.3, 0.3, 0.3), 
        perceptual_roughness: 0.9,
        ..default()
    });
    
    let altar_mirror_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.9, 0.1, 0.1), 
        emissive: LinearRgba::new(0.5, 0.0, 0.0, 1.0),
        ..default()
    });

    // 蓝色祭坛材质 - 分裂
    let altar_split_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.1, 0.3, 0.9), 
        emissive: LinearRgba::new(0.0, 0.2, 0.5, 1.0),
        ..default()
    });

    // 紫色祭坛材质 - 回溯
    let altar_recall_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.7, 0.1, 0.9), 
        emissive: LinearRgba::new(0.4, 0.0, 0.5, 1.0),
        ..default()
    });

    // 绿色祭坛材质 - 循环
    let altar_loop_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.1, 0.7, 0.3), 
        emissive: LinearRgba::new(0.0, 0.4, 0.2, 1.0),
        ..default()
    });

    // 金色祭坛材质 - 入口
    let altar_entrance_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.9, 0.7, 0.1), 
        emissive: LinearRgba::new(0.5, 0.3, 0.0, 1.0),
        ..default()
    });

    let purify_pool_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.7, 0.7, 0.8), 
        perceptual_roughness: 0.2, // 像水一样光滑
        ..default()
    });

    let wall_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.8, 0.7, 0.5), 
        ..default()
    });

    let player_mat = materials.add(StandardMaterial {
        base_color: Color::BLACK, 
        unlit: true,
        ..default()
    });

    let box_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.6, 0.5, 0.3), 
        ..default()
    });

    for (y, row) in layout.iter().enumerate() {
        for (x, char) in row.chars().enumerate() {
            let x = x as i32;
            let y = y as i32;
            let pos = Vec3::new(x as f32 * size, 0.0, y as f32 * size);

            let (floor_type, floor_material) = match char {
                'R' => (FloorType::ImprintAltar(BoxImprint::Mirror), altar_mirror_mat.clone()),
                'S' => (FloorType::ImprintAltar(BoxImprint::Split), altar_split_mat.clone()),
                'C' => (FloorType::ImprintAltar(BoxImprint::Recall), altar_recall_mat.clone()),
                'L' => (FloorType::ImprintAltar(BoxImprint::Loop), altar_loop_mat.clone()),
                'E' => (FloorType::ImprintAltar(BoxImprint::Entrance), altar_entrance_mat.clone()),
                'G' => (FloorType::PurificationPool, purify_pool_mat.clone()),
                _ => (FloorType::Normal, floor_mat.clone()),
            };

            let floor_entity = commands.spawn((
                Mesh3d(meshes.add(Plane3d::default().mesh().size(size * 0.95, size * 0.95))),
                MeshMaterial3d(floor_material),
                Transform::from_translation(pos + Vec3::Y * -0.05),  // 地板略微下沉，与墙体对齐
                GridPos { x, y },
                floor_type.clone(),
                LevelEntity,
            )).id();
            
            level_map.floors.insert((x, y), floor_entity);

            // 根据地板类型和角色，决定箱子的初始 BoxImprint
            let get_imprint_for_box = |floor: &FloorType| -> BoxImprint {
                match floor {
                    FloorType::ImprintAltar(altar) => *altar,
                    _ => BoxImprint::None,
                }
            };

            match char {
                '#' => {
                    let id = commands.spawn((
                        Mesh3d(meshes.add(Cuboid::new(size, size * 0.8, size))),  // 缩小墙体高度：1.1 -> 0.8
                        MeshMaterial3d(wall_mat.clone()),
                        Transform::from_translation(pos + Vec3::Y * (size * 0.4)),  // 调整墙体位置使其与地板对齐
                        GridPos { x, y },
                        Wall,
                        LevelEntity,
                    )).id();
                    level_map.occupants.insert((x, y), id);
                }
                'P' => {
                    commands.spawn((
                        Mesh3d(meshes.add(Capsule3d::new(0.3, 1.0))),
                        MeshMaterial3d(player_mat.clone()),
                        Transform::from_translation(pos + Vec3::Y * 0.5),
                        GridPos { x, y },
                        Player { facing: Direction::South },
                        ActionState::<Action>::default(),
                        get_default_input_map(),
                        LevelEntity,
                    ));
                }
                'B'  => {
                    let initial_imprint = get_imprint_for_box(&floor_type);
                    let id = commands.spawn((
                        Mesh3d(meshes.add(Cuboid::new(size * 0.8, size * 0.8, size * 0.8))),
                        MeshMaterial3d(box_mat.clone()),
                        Transform::from_translation(pos + Vec3::Y * 0.4),
                        GridPos { x, y },
                        BoxObj,
                        initial_imprint,
                        LevelEntity,
                    )).id();
                    level_map.occupants.insert((x, y), id);
                }
                 'X' => {
                    let id = commands.spawn((
                        Mesh3d(meshes.add(Cuboid::new(size * 0.8, size * 0.8, size * 0.8))),
                        MeshMaterial3d(box_mat.clone()),
                        Transform::from_translation(pos + Vec3::Y * 0.4),
                        GridPos { x, y },
                        BoxObj,
                        BoxImprint::Mirror,
                        LevelEntity,
                    )).id();
                    level_map.occupants.insert((x, y), id);
                }

                'S' => {
                    let id = commands.spawn((
                        Mesh3d(meshes.add(Cuboid::new(size * 0.8, size * 0.8, size * 0.8))),
                        MeshMaterial3d(box_mat.clone()),
                        Transform::from_translation(pos + Vec3::Y * 0.4),
                        GridPos { x, y },
                        BoxObj,
                        BoxImprint::Split, // 关键：设置为 Split
                        LevelEntity,
                    )).id();
                    level_map.occupants.insert((x, y), id);
                }
                'T' => {
                    commands.spawn((
                        Mesh3d(meshes.add(Plane3d::default().mesh().size(size * 0.8, size * 0.8))),
                        MeshMaterial3d(materials.add(StandardMaterial {
                            base_color: Color::srgba(0.2, 0.8, 0.2, 0.5),
                            emissive: LinearRgba::new(0.0, 1.0, 0.0, 1.0),
                            alpha_mode: AlphaMode::Blend,
                            ..default()
                        })),
                        Transform::from_translation(pos + Vec3::Y * 0.01),
                        GridPos { x, y },
                        TargetPoint,
                        LevelEntity,
                    ));
                }
                _ => {}
            }
        }
    }
}
