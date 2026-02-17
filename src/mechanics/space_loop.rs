use crate::grid::resources::GameConfig;

/// 计算环形空间坐标
pub fn wrap_pos(x: i32, y: i32, config: &GameConfig) -> (i32, i32) {
    (
        x.rem_euclid(config.map_width),
        y.rem_euclid(config.map_height)
    )
}

/// 计算最短移动向量（解决环形边界处的动画瞬移问题）
/// 如果从 0 移动到 9 (地图宽10)，应该向左移动 -1，而不是向右移动 9
pub fn shortest_dist(from: f32, to: f32, map_size: f32, grid_size: f32) -> f32 {
    let diff = to - from;
    let half_map = (map_size * grid_size) / 2.0;
    
    if diff > half_map {
        diff - (map_size * grid_size)
    } else if diff < -half_map {
        diff + (map_size * grid_size)
    } else {
        diff
    }
}