use crate::grid::components::GridPos;
use crate::grid::resources::LevelSettings;

/// 根据对称轴计算镜像位置
pub fn get_mirror_pos(pos: GridPos, settings: &LevelSettings, map_width: i32) -> Option<GridPos> {
    if let Some(axis_x) = settings.axis_x {
        // 逻辑坐标转浮点中心点 (0 -> 0.5)
        let center_x = pos.x as f32 + 0.5;
        // 镜像公式：x' = 2*axis - x
        let mirror_center_x = axis_x * 2.0 - center_x;
        // 转回逻辑坐标
        let mirror_x_index = (mirror_center_x - 0.5).round() as i32;
        // 处理环形边界
        let wrapped_x = mirror_x_index.rem_euclid(map_width);
        
        return Some(GridPos { x: wrapped_x, y: pos.y });
    }
    
    if let Some(axis_y) = settings.axis_y {
        // 逻辑坐标转浮点中心点 (0 -> 0.5)
        let center_y = pos.y as f32 + 0.5;
        // 镜像公式：y' = 2*axis - y
        let mirror_center_y = axis_y * 2.0 - center_y;
        // 转回逻辑坐标
        let mirror_y_index = (mirror_center_y - 0.5).round() as i32;
        
        return Some(GridPos { x: pos.x, y: mirror_y_index });
    }
    
    None
}