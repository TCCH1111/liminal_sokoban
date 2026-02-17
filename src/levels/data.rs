use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::path::Path;
use ron::ser::PrettyConfig;

#[derive(Clone, Serialize, Deserialize)]
pub struct LevelData {
    pub world: u32,
    pub level: u32,
    pub name: String,
    pub description: String,
    pub layout: Vec<String>,
    pub has_horizontal_loop: bool,
    pub has_vertical_loop: bool,
    pub mirror_axis_x: Option<i32>,
    pub mirror_axis_y: Option<i32>,
    pub inner_level: Option<(u32, u32)>,
    pub is_hidden: bool,
}

impl LevelData {
    pub fn from_ron_file(path: impl AsRef<Path>) -> Result<Self, Box<dyn std::error::Error>> {
        let content = std::fs::read_to_string(path)?;
        let level_data = ron::from_str(&content)?;
        Ok(level_data)
    }

    pub fn to_ron(&self) -> Result<String, Box<dyn std::error::Error>> {
        Ok(ron::ser::to_string_pretty(self, PrettyConfig::default())?)
    }
}

pub fn get_all_levels() -> Vec<LevelData> {
    vec![
        // ===== WORLD 1: Introduction (Basic Push) =====
        LevelData {
            world: 1,
            level: 1,
            name: "苏醒".to_string(),
            description: "最简单的2x2推箱子入门".to_string(),
            layout: vec![
                "#######".to_string(),
                "#P.B.T#".to_string(),
                "#######".to_string(),
            ],
            has_horizontal_loop: false,
            has_vertical_loop: false,
            mirror_axis_x: None,
            mirror_axis_y: None,
            inner_level: None,
            is_hidden: false,
        },
        LevelData {
            world: 1,
            level: 2,
            name: "认知".to_string(),
            description: "学习在有障碍物的环境中推箱子".to_string(),
            layout: vec![
                "#########".to_string(),
                ".P.#.T.B.".to_string(),
                "#########".to_string(),
            ],
            has_horizontal_loop: true,
            has_vertical_loop: false,
            mirror_axis_x: None,
            mirror_axis_y: None,
            inner_level: None,
            is_hidden: false,
        },
        LevelData {
            world: 1,
            level: 3,
            name: "回忆".to_string(),
            description: "需要多步移动才能解决的puzzle".to_string(),
            layout: vec![
                "#########".to_string(),
                "#P......#".to_string(),
                "#..###..#".to_string(),
                "#...B.T.#".to_string(),
                "#..###..#".to_string(),
                "#########".to_string(),
            ],
            has_horizontal_loop: false,
            has_vertical_loop: false,
            mirror_axis_x: None,
            mirror_axis_y: None,
            inner_level: None,
            is_hidden: false,
        },
        
        // ===== WORLD 2: Mirror Introduction =====
        LevelData {
            world: 2,
            level: 1,
            name: "镜像入门".to_string(),
            description: "学习镜像箱子的同步推动".to_string(),
            layout: vec![
                "###########".to_string(),
                "#P..X....T#".to_string(),
                "#.........#".to_string(),
                "#...X....T#".to_string(),
                "###########".to_string(),
            ],
            has_horizontal_loop: false,
            has_vertical_loop: false,
            mirror_axis_x: None,
            mirror_axis_y: Some(2),
            inner_level: None,
            is_hidden: false,
        },
        LevelData {
            world: 2,
            level: 2,
            name: "镜像空间".to_string(),
            description: "利用镜像对称解决puzzle".to_string(),
            layout: vec![
                "#############".to_string(),
                "#P.....#.....#".to_string(),
                "#.#.#..#..###.#".to_string(),
                "#..X...#..#X#.#".to_string(),
                "#.#.#..#..#.#.#".to_string(),
                "#.....T#T.....#".to_string(),
                "#############".to_string(),
            ],
            has_horizontal_loop: false,
            has_vertical_loop: false,
            mirror_axis_x: Some(6),
            mirror_axis_y: None,
            inner_level: None,
            is_hidden: false,
        },
        LevelData {
            world: 2,
            level: 3,
            name: "双重反射".to_string(),
            description: "复杂的镜像对称puzzle".to_string(),
            layout: vec![
                "#############".to_string(),
                "#P.R.....R..#".to_string(),
                "#...#...#...#".to_string(),
                "#...R...R...#".to_string(),
                "#T.....T.....#".to_string(),
                "#############".to_string(),
            ],
            has_horizontal_loop: false,
            has_vertical_loop: false,
            mirror_axis_x: Some(6),
            mirror_axis_y: None,
            inner_level: None,
            is_hidden: false,
        },
        
        // ===== WORLD 3: Split & Recall Introduction =====
        LevelData {
            world: 3,
            level: 1,
            name: "分裂初现".to_string(),
            description: "学习分裂箱子的机制".to_string(),
            layout: vec![
                "#########".to_string(),
                "#P.S..#.#".to_string(),
                "#...#..#.#".to_string(),
                "#.T.#.T#.#".to_string(),
                "#########".to_string(),
            ],
            has_horizontal_loop: false,
            has_vertical_loop: false,
            mirror_axis_x: None,
            mirror_axis_y: None,
            inner_level: None,
            is_hidden: false,
        },
        LevelData {
            world: 3,
            level: 2,
            name: "时间回廊".to_string(),
            description: "使用回溯功能重放移动".to_string(),
            layout: vec![
                "#########".to_string(),
                "#P....B.#".to_string(),
                "#.C....T#".to_string(),
                "#########".to_string(),
            ],
            has_horizontal_loop: false,
            has_vertical_loop: false,
            mirror_axis_x: None,
            mirror_axis_y: None,
            inner_level: None,
            is_hidden: false,
        },
        LevelData {
            world: 3,
            level: 3,
            name: "梦境交织".to_string(),
            description: "结合镜像、分裂和回溯的综合puzzle".to_string(),
            layout: vec![
                "###########".to_string(),
                "#P.R...S..#".to_string(),
                "#.S.C...R.#".to_string(),
                "#....#....#".to_string(),
                "#T....T..T#".to_string(),
                "###########".to_string(),
            ],
            has_horizontal_loop: false,
            has_vertical_loop: false,
            mirror_axis_x: Some(5),
            mirror_axis_y: None,
            inner_level: None,
            is_hidden: false,
        },
        
        // ===== WORLD 4: Loop Mechanics =====
        LevelData {
            world: 4,
            level: 1,
            name: "环形边界".to_string(),
            description: "学习地图环形边界的机制".to_string(),
            layout: vec![
                ".......".to_string(),
                ".P.B.T.".to_string(),
                ".......".to_string(),
            ],
            has_horizontal_loop: true,
            has_vertical_loop: false,
            mirror_axis_x: None,
            mirror_axis_y: None,
            inner_level: None,
            is_hidden: false,
        },
        LevelData {
            world: 4,
            level: 2,
            name: "无限走廊".to_string(),
            description: "在循环地形中精确定位箱子".to_string(),
            layout: vec![
                ".........".to_string(),
                ".P..L..T.".to_string(),
                ".........".to_string(),
            ],
            has_horizontal_loop: true,
            has_vertical_loop: true,
            mirror_axis_x: None,
            mirror_axis_y: None,
            inner_level: None,
            is_hidden: false,
        },
        LevelData {
            world: 4,
            level: 3,
            name: "环形镜像".to_string(),
            description: "在循环地形中使用镜像对称".to_string(),
            layout: vec![
                "...........".to_string(),
                ".P...R....T".to_string(),
                ".......R...".to_string(),
                "...........".to_string(),
            ],
            has_horizontal_loop: true,
            has_vertical_loop: false,
            mirror_axis_x: Some(5),
            mirror_axis_y: None,
            inner_level: None,
            is_hidden: false,
        },
        
        // ===== WORLD 5: Entrance/Nesting =====
        LevelData {
            world: 5,
            level: 1,
            name: "嵌套之门".to_string(),
            description: "进入箱子中的内部关卡".to_string(),
            layout: vec![
                "#########".to_string(),
                "#P.E.B.T#".to_string(),
                "#########".to_string(),
            ],
            has_horizontal_loop: false,
            has_vertical_loop: false,
            mirror_axis_x: None,
            mirror_axis_y: None,
            inner_level: Some((6, 1)),
            is_hidden: false,
        },
        LevelData {
            world: 5,
            level: 2,
            name: "深度梦境".to_string(),
            description: "多层嵌套的puzzle".to_string(),
            layout: vec![
                "#########".to_string(),
                "#P.E...E#".to_string(),
                "#....B..#".to_string(),
                "#......T#".to_string(),
                "#########".to_string(),
            ],
            has_horizontal_loop: false,
            has_vertical_loop: false,
            mirror_axis_x: None,
            mirror_axis_y: None,
            inner_level: Some((6, 2)),
            is_hidden: false,
        },
        LevelData {
            world: 5,
            level: 3,
            name: "分层现实".to_string(),
            description: "在嵌套关卡中应用各种机制".to_string(),
            layout: vec![
                "###########".to_string(),
                "#P..E...E..".to_string(),
                "#.R...S...#".to_string(),
                "#B.E.C.E.T#".to_string(),
                "#..........".to_string(),
                "###########".to_string(),
            ],
            has_horizontal_loop: true,
            has_vertical_loop: false,
            mirror_axis_x: Some(5),
            mirror_axis_y: None,
            inner_level: Some((6, 3)),
            is_hidden: false,
        },
        
        // ===== WORLD 6: Final Synthesis =====
        LevelData {
            world: 6,
            level: 1,
            name: "群体共识".to_string(),
            description: "综合所有机制的终极puzzle".to_string(),
            layout: vec![
                "#############".to_string(),
                "#P.R...S...#".to_string(),
                "#.C...L...T#".to_string(),
                "#..........#".to_string(),
                "#E...B...E.#".to_string(),
                "#############".to_string(),
            ],
            has_horizontal_loop: false,
            has_vertical_loop: false,
            mirror_axis_x: Some(6),
            mirror_axis_y: None,
            inner_level: None,
            is_hidden: false,
        },
        LevelData {
            world: 6,
            level: 2,
            name: "意识碎片".to_string(),
            description: "利用净化池的高级puzzle".to_string(),
            layout: vec![
                "#############".to_string(),
                "#P.R...S...#".to_string(),
                "#.G...G...T#".to_string(),
                "#..........#".to_string(),
                "#.C...L...E#".to_string(),
                "#############".to_string(),
            ],
            has_horizontal_loop: false,
            has_vertical_loop: false,
            mirror_axis_x: Some(6),
            mirror_axis_y: None,
            inner_level: None,
            is_hidden: false,
        },
        LevelData {
            world: 6,
            level: 3,
            name: "你已经醒了".to_string(),
            description: "最终的觉醒——所有机制的完美融合".to_string(),
            layout: vec![
                "#############".to_string(),
                "#P...R.L.S.E".to_string(),
                "#.#...#...#.#".to_string(),
                "#.C...G...#.#".to_string(),
                "#.#...#...#.#".to_string(),
                "#.....B....T#".to_string(),
                "#############".to_string(),
            ],
            has_horizontal_loop: true,
            has_vertical_loop: false,
            mirror_axis_x: Some(6),
            mirror_axis_y: None,
            inner_level: None,
            is_hidden: false,
        },
    ]
}

#[derive(Resource)]
pub struct LevelManager {
    pub current_level_index: usize,
    pub total_levels: usize,
    pub unlocked_level: usize,
    levels_cache: Vec<LevelData>,
}

impl Default for LevelManager {
    fn default() -> Self {
        Self::new()
    }
}

impl LevelManager {
    pub fn new() -> Self {
        let mut manager = Self {
            current_level_index: 0,
            total_levels: 0,
            unlocked_level: 1,
            levels_cache: Vec::new(),
        };
        
        let levels_dir = std::path::Path::new("assets/levels");
        
        if levels_dir.exists() {
            info!("从 {:?} 加载关卡...", levels_dir);
            if let Err(e) = manager.load_from_directory(levels_dir) {
                warn!("从目录加载关卡失败: {}", e);
            }
        }
        
        if manager.levels_cache.is_empty() {
            info!("使用内置关卡作为后备");
            manager.levels_cache = get_all_levels();
            manager.total_levels = manager.levels_cache.len();
            
            info!("首次加载，将内置关卡保存到 {:?}", levels_dir);
            if let Err(e) = manager.save_all_to_directory(levels_dir) {
                warn!("保存关卡到目录失败: {}", e);
            }
        }
        
        manager.total_levels = manager.levels_cache.len();
        manager
    }

    pub fn load_from_directory(&mut self, path: impl AsRef<Path>) -> Result<(), Box<dyn std::error::Error>> {
        let path = path.as_ref();
        if !path.exists() {
            std::fs::create_dir_all(path)?;
        }

        let mut levels = Vec::new();
        
        if let Ok(entries) = std::fs::read_dir(path) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().and_then(|e| e.to_str()) == Some("ron") {
                    if let Ok(level_data) = LevelData::from_ron_file(&path) {
                        levels.push(level_data);
                    }
                }
            }
        }

        if !levels.is_empty() {
            levels.sort_by(|a, b| {
                if a.world != b.world {
                    a.world.cmp(&b.world)
                } else {
                    a.level.cmp(&b.level)
                }
            });

            self.levels_cache = levels;
            self.total_levels = self.levels_cache.len();
            info!("从 {} 加载了 {} 个关卡", path.display(), self.total_levels);
        }

        Ok(())
    }

    pub fn save_all_to_directory(&self, path: impl AsRef<Path>) -> Result<(), Box<dyn std::error::Error>> {
        let path = path.as_ref();
        info!("保存关卡到: {}", path.display());
        
        if !path.exists() {
            info!("创建目录: {}", path.display());
            std::fs::create_dir_all(path)?;
        }

        for level in &self.levels_cache {
            let filename = format!("world_{}_level_{}.ron", level.world, level.level);
            let file_path = path.join(filename);
            info!("保存: {}", file_path.display());
            let content = level.to_ron()?;
            std::fs::write(&file_path, content)?;
            info!("已保存: {}", file_path.display());
        }

        info!("已保存 {} 个关卡到 {}", self.levels_cache.len(), path.display());
        Ok(())
    }

    pub fn get_current_level(&self) -> &LevelData {
        &self.levels_cache[self.current_level_index]
    }

    pub fn get_level(&self, index: usize) -> Option<&LevelData> {
        self.levels_cache.get(index)
    }

    pub fn select_level(&mut self, index: usize) {
        if index < self.levels_cache.len() {
            self.current_level_index = index;
        }
    }

    pub fn next_level(&mut self) -> bool {
        if self.current_level_index + 1 < self.levels_cache.len() {
            self.current_level_index += 1;
            self.unlock_level(self.current_level_index + 1);
            true
        } else {
            false
        }
    }

    pub fn unlock_level(&mut self, level: usize) {
        if level > self.unlocked_level {
            self.unlocked_level = level;
        }
    }

    pub fn all_levels(&self) -> &[LevelData] {
        &self.levels_cache
    }

    pub fn find_level_by_world_and_number(&self, world: u32, level: u32) -> Option<&LevelData> {
        self.levels_cache.iter().find(|l| l.world == world && l.level == level)
    }
}
