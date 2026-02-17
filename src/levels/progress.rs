use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Resource, Clone, Serialize, Deserialize, Default)]
pub struct LevelProgress {
    pub completed_levels: Vec<(u32, u32)>, // 世界, 关卡
    pub current_world: u32,
    pub current_level: u32,
}

impl LevelProgress {
    pub fn new() -> Self {
        Self {
            completed_levels: Vec::new(),
            current_world: 1,
            current_level: 1,
        }
    }

    pub fn is_completed(&self, world: u32, level: u32) -> bool {
        self.completed_levels.contains(&(world, level))
    }

    pub fn complete_level(&mut self, world: u32, level: u32) {
        if !self.is_completed(world, level) {
            self.completed_levels.push((world, level));
        }
    }

    pub fn save_to_file(&self, path: impl AsRef<Path>) -> Result<(), Box<dyn std::error::Error>> {
        let dir = path.as_ref().parent().unwrap_or_else(|| Path::new("."));
        if !dir.exists() {
            fs::create_dir_all(dir)?;
        }
        
        let ron = ron::to_string(self)?;
        fs::write(path, ron)?;
        info!("✓ 进度保存成功！");
        Ok(())
    }

    pub fn load_from_file(path: impl AsRef<Path>) -> Result<Self, Box<dyn std::error::Error>> {
        if !path.as_ref().exists() {
            info!("进度文件不存在，使用默认进度");
            return Ok(Self::new());
        }
        
        let content = fs::read_to_string(path)?;
        let progress: LevelProgress = ron::from_str(&content)?;
        info!("✓ 进度加载成功！完成关卡数: {}", progress.completed_levels.len());
        Ok(progress)
    }
}

pub struct ProgressPlugin;

impl Plugin for ProgressPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LevelProgress>()
           .add_systems(Startup, load_progress);
    }
}

fn load_progress(mut progress: ResMut<LevelProgress>) {
    match LevelProgress::load_from_file("saves/progress.ron") {
        Ok(loaded) => {
            *progress = loaded;
        }
        Err(e) => {
            warn!("加载进度失败: {}", e);
            *progress = LevelProgress::new();
        }
    }
}
