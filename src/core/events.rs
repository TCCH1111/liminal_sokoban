use bevy::prelude::*;

#[derive(Resource, Default,Event)]
pub struct LevelCompleted;

#[derive(Event)]
pub struct EntityMoved {
    pub entity: Entity,
    pub from: IVec2,
    pub to: IVec2,
}



