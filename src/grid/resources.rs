use bevy::prelude::*;
use std::collections::HashMap;

#[derive(Resource, Default)]
pub struct LevelMap {
    // Key: (x, y), Value: 在该位置的阻挡物实体 (墙或箱子)
    pub occupants: HashMap<(i32, i32), Entity>,
    // Key: (x, y), Value: 地板类型实体 (用于检测红区)
    pub floors: HashMap<(i32, i32), Entity>,
}
