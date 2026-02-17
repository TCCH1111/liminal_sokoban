use bevy::prelude::*;

#[derive(Resource, Clone)]
pub struct GameConfig {
    pub grid_size: f32,
    pub map_width: i32,
    pub map_height: i32,
    pub has_horizontal_loop: bool, // 是否水平循环
    pub has_vertical_loop: bool,   // 是否垂直循环
}

impl Default for GameConfig {
    fn default() -> Self {
        Self {
            grid_size: 1.0,  // 根据你的模型大小调整，通常是 1.0 或 2.0
            map_width: 16,   // 默认地图宽度
            map_height: 16,  // 默认地图高度
            has_horizontal_loop: false,
            has_vertical_loop: false,
        }
    }
}
#[derive(Resource, Default)]
pub struct LevelSettings {
    pub axis_x: Option<f32>, // 对称轴 X 坐标
    pub axis_y: Option<f32>, // 对称轴 Y 坐标
    pub has_horizontal_loop: bool,
    pub has_vertical_loop: bool,
}
