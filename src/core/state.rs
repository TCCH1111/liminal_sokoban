use bevy::prelude::*;

#[derive(Event)]
pub struct EntityMoved {
    pub entity: Entity,
    pub from: IVec2,
    pub to: IVec2,
}

#[derive(Event)]
pub struct LevelCompleted;

#[derive(Event)]
pub struct BoxPushed {
    pub box_entity: Entity,
    pub imprint: crate::grid::components::BoxImprint,
}

#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AppState {
    #[default]
    Boot,       // 或者 AssetLoading
    Menu,       // 主菜单
    WorldSelect,// 选世界
    LevelSelectByWorld,// 选世界里的关卡
    Loading,
    Game,
    Won,
}
