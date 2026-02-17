use bevy::prelude::*;
use crate::grid::components::{GridPos, BoxImprint};

#[derive(Resource, Default)]
pub struct MoveHistory {
    pub stack: Vec<LevelStateSnapshot>,
}

#[derive(Resource, Default)]
pub struct MoveCount {
    pub count: u32,
}

#[derive(Clone)]
pub struct LevelStateSnapshot {
    pub player_pos: GridPos,
    pub box_positions: Vec<(Entity, GridPos, BoxImprint)>,
}
