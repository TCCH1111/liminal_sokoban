use bevy::prelude::*;
use crate::grid::components::{GridPos, BoxImprint};

#[derive(Resource, Default)]
pub struct LevelHierarchy {
    pub current_level: usize,
    pub level_stack: Vec<LevelInfo>,
    pub max_depth: usize,
    pub is_inside: bool,
    pub inner_level_ref: Option<(u32, u32)>, // (world, level) for inner world
}

#[derive(Clone)]
pub struct LevelInfo {
    pub level_id: usize,
    pub entrance_pos: GridPos,
    pub player_pos: GridPos,
    pub player_transform: Transform,
    pub box_states: Vec<BoxState>,
}

#[derive(Clone)]
pub struct BoxState {
    pub entity: Entity,
    pub pos: GridPos,
    pub transform: Transform,
    pub imprint: BoxImprint,
}

#[derive(Clone)]
pub struct InnerLevelData {
    pub name: String,
    pub layout: Vec<String>,
}

impl LevelHierarchy {
    pub fn new() -> Self {
        Self {
            current_level: 0,
            level_stack: Vec::new(),
            max_depth: 3,
            is_inside: false,
            inner_level_ref: None,
        }
    }

    pub fn enter_level(&mut self, level_info: LevelInfo) -> bool {
        if self.level_stack.len() < self.max_depth {
            self.level_stack.push(level_info);
            self.current_level = self.level_stack.len() - 1;
            self.is_inside = true;
            true
        } else {
            false
        }
    }

    pub fn exit_level(&mut self) -> Option<LevelInfo> {
        if !self.level_stack.is_empty() {
            let level_info = self.level_stack.pop();
            self.current_level = self.level_stack.len().saturating_sub(1);
            self.is_inside = !self.level_stack.is_empty();
            level_info
        } else {
            self.is_inside = false;
            None
        }
    }

    pub fn get_current_level(&self) -> Option<&LevelInfo> {
        self.level_stack.get(self.current_level)
    }

    pub fn get_level_depth(&self) -> usize {
        self.level_stack.len()
    }

    pub fn reset(&mut self) {
        self.current_level = 0;
        self.level_stack.clear();
        self.is_inside = false;
    }
}

pub fn get_default_inner_level() -> InnerLevelData {
    InnerLevelData {
        name: "箱子内部".to_string(),
        layout: vec![
            "########".to_string(),
            "#P..B..#".to_string(),
            "#....T.#".to_string(),
            "########".to_string(),
        ],
    }
}
