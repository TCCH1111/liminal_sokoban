use bevy::prelude::*;

#[derive(Component, Clone, Copy, PartialEq, Eq, Hash, Debug, Reflect)] 
#[reflect(Component)] 
#[require(Transform, Visibility)] 
pub struct GridPos {
    pub x: i32,
    pub y: i32,
}

#[derive(Component, Reflect, Default)]
#[reflect(Component)]
pub struct MirrorActive;

#[derive(Component, Reflect, Default)]
#[reflect(Component)]
pub struct SplitActive;

#[derive(Component, Reflect, Default)]
#[reflect(Component)]
pub struct ShadowBox;

#[derive(Component, Reflect, Default)]
#[reflect(Component)]
pub struct RecallActive;

#[derive(Component, Reflect, Default)]
#[reflect(Component)]
pub struct LoopActive;

#[derive(Component, Reflect, Default)]
#[reflect(Component)]
pub struct EntranceActive;

#[derive(Component, Reflect)]
#[reflect(Component)]
pub struct BoxObj;

#[derive(Component, Reflect)]
#[reflect(Component)]
pub struct Wall;

#[derive(Component, Reflect)]
#[reflect(Component)]
pub struct TargetPoint;

#[derive(Component, Reflect)]
#[reflect(Component)]
pub struct LevelEntity;

// [新增] 玩家组件，不再是空结构体，而是包含朝向
#[derive(Component, Reflect, Default)]
#[reflect(Component)]
pub struct Player {
    pub facing: Direction,
}

// [新增] 朝向枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Reflect, Default)]
pub enum Direction {
    #[default]
    South,
    North,
    West,
    East,
}

impl Direction {
    pub fn to_vec2(self) -> IVec2 {
        match self {
            Direction::North => IVec2::new(0, -1), // 假设Y向下为正？通常2D网格Y向下。根据你之前的逻辑 dy=-1 是 Up，所以Y向上为负。
            Direction::South => IVec2::new(0, 1),
            Direction::West => IVec2::new(-1, 0),
            Direction::East => IVec2::new(1, 0),
        }
    }
    
    // 用于旋转模型
    pub fn to_quat(self) -> Quat {
        match self {
            Direction::North => Quat::from_rotation_y(std::f32::consts::PI),
            Direction::South => Quat::from_rotation_y(0.0),
            Direction::West => Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2),
            Direction::East => Quat::from_rotation_y(std::f32::consts::FRAC_PI_2),
        }
    }
}

// [新增] 箱子的印记状态
#[derive(Component, Reflect, Default, PartialEq, Eq, Clone, Copy,Debug)]
#[reflect(Component)]
pub enum BoxImprint {
    #[default]
    None,
    Mirror, // 红色印记 - 镜像
    Split,  // 蓝色印记 - 分裂
    Recall, // 紫色印记 - 回溯
    Loop,   // 绿色印记 - 循环
    Entrance, // 金色印记 - 入口
}

// [修改] 地板类型，支持祭坛和净化池
#[derive(Component, Reflect, PartialEq, Eq, Clone, Copy)]
#[reflect(Component)]
pub enum FloorType {
    Normal,
    ImprintAltar(BoxImprint), // 赋予印记的祭坛
    PurificationPool,         // 净化池
}