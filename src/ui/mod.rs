use bevy::prelude::*;
use bevy::app::AppExit;

use crate::core::state::AppState;
use crate::levels::data::LevelManager;

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app
            // --- 初始化资源 ---
            .init_resource::<SelectedWorld>()
            
            // --- 注册观察者 (核心逻辑) ---
            .add_observer(handle_menu_actions)
            
            // --- 注册交互系统 (检测点击并触发观察者) ---
            // 这个系统对所有状态下的 MenuButton 生效
            .add_systems(Update, trigger_button_interactions)

            // --- 主菜单系统 ---
            .add_systems(OnEnter(AppState::Menu), setup_main_menu)
            .add_systems(OnExit(AppState::Menu), cleanup_ui::<MenuRoot>)
            
            // --- 世界选择系统 ---
            .add_systems(OnEnter(AppState::WorldSelect), setup_world_select)
            .add_systems(OnExit(AppState::WorldSelect), cleanup_ui::<WorldSelectRoot>)
            
            // --- 关卡选择系统 ---
            .add_systems(OnEnter(AppState::LevelSelectByWorld), setup_level_select_by_world)
            .add_systems(OnExit(AppState::LevelSelectByWorld), cleanup_ui::<LevelSelectRoot>)

            // --- 游戏内 HUD 系统 ---
            .add_systems(OnEnter(AppState::Game), setup_game_hud)
            .add_systems(Update, update_level_display.run_if(in_state(AppState::Game)))
            .add_systems(OnExit(AppState::Game), cleanup_ui::<GameHudRoot>)
    
            // --- 胜利界面系统 ---
            .add_systems(OnEnter(AppState::Won), setup_win_menu)
            .add_systems(OnExit(AppState::Won), cleanup_ui::<WinRoot>);
    }
}

// --- 定义事件 (用于触发 Observer) ---

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum MenuButtonAction {
    Quit,
    BackToMenu,
    ToLevelSelect,
    SelectWorld(u32),
    StartLevel(usize), // 携带关卡索引
    NextLevel,
    BackToWorldSelect,
}

// [FIX] 新增：定义触发器事件
#[derive(Event)]
pub struct TriggerMenuAction(pub MenuButtonAction);

// --- 组件定义 ---

#[derive(Component)] pub struct MenuRoot;
#[derive(Component)] pub struct LevelSelectRoot;
#[derive(Component)] pub struct WorldSelectRoot;
#[derive(Component)] pub struct GameHudRoot;
#[derive(Component)] pub struct WinRoot;

// --- 资源定义 ---

#[derive(Resource, Default)]
pub struct SelectedWorld {
    pub world: Option<u32>,
}

#[derive(Component)] 
pub struct MenuButton(MenuButtonAction);

// --- 交互系统 ---

// [FIX] 1. 触发器系统：将底层的“交互”转换为高层的“事件”
fn trigger_button_interactions(
    interaction_query: Query<(&Interaction, &MenuButton), (Changed<Interaction>, With<Button>)>,
    mut commands: Commands,
) {
    for (interaction, button) in interaction_query.iter() {
        if *interaction == Interaction::Pressed {
            // 使用 commands.trigger 触发 Observer
            commands.trigger(TriggerMenuAction(button.0));
        }
    }
}

// [FIX] 2. 观察者处理函数：集中处理所有 UI 逻辑
fn handle_menu_actions(
    trigger: On<TriggerMenuAction>, // 使用 Trigger<T> 包装器
    mut commands: Commands,
    mut next_state: ResMut<NextState<AppState>>,
    mut exit_writer: MessageWriter<AppExit>,
    mut level_manager: ResMut<LevelManager>,
    mut progress: ResMut<crate::levels::progress::LevelProgress>,
    mut selected_world: ResMut<SelectedWorld>,
) {
    let action = trigger.event().0;
    info!("UI 动作触发: {:?}", action);

    match action {
        MenuButtonAction::Quit => {
            // [FIX] AppExit 是 Message，使用 .write() 而不是 .send()
            exit_writer.write(AppExit::Success);
        }
        MenuButtonAction::ToLevelSelect => {
            next_state.set(AppState::WorldSelect);
        }
        MenuButtonAction::BackToMenu => {
            next_state.set(AppState::Menu);
        }
        MenuButtonAction::SelectWorld(world_num) => {
            selected_world.world = Some(world_num);
            next_state.set(AppState::LevelSelectByWorld);
        }
        MenuButtonAction::BackToWorldSelect => {
            next_state.set(AppState::WorldSelect);
        }
        MenuButtonAction::StartLevel(level_idx) => {
            info!("进入第 {} 关", level_idx);
            level_manager.select_level(level_idx - 1);
            next_state.set(AppState::Game);
        }
        MenuButtonAction::NextLevel => {
            let current_level = level_manager.get_current_level();
            info!("关卡完成: 世界 {} - 第 {} 关", current_level.world, current_level.level);
            progress.complete_level(current_level.world, current_level.level);
            
            if let Err(e) = progress.save_to_file("saves/progress.ron") {
                warn!("保存进度失败: {}", e);
            }
            
            info!("进入下一关");
            if level_manager.next_level() {
                next_state.set(AppState::Game); 
            } else {
                info!("已经是最后一关了！");
                next_state.set(AppState::Menu);
            }
        }
    }
}

// --- 通用系统 ---

fn update_level_display(
    level_manager: Res<LevelManager>,
    move_count: Res<crate::mechanics::history::MoveCount>,
    level_hierarchy: Res<crate::levels::hierarchy::LevelHierarchy>,
    mut level_info_query: Query<&mut Text, (With<LevelInfoDisplay>, Without<MoveCounter>, Without<LevelHierarchyDisplay>)>,
    mut move_counter_query: Query<&mut Text, (With<MoveCounter>, Without<LevelInfoDisplay>, Without<LevelHierarchyDisplay>)>,
    mut hierarchy_query: Query<&mut Text, (With<LevelHierarchyDisplay>, Without<LevelInfoDisplay>, Without<MoveCounter>)>,
) {
    for mut text in level_info_query.iter_mut() {
        let current = level_manager.get_current_level();
        let display_str = format!("World {} - Level {}: {}", current.world, current.level, current.name);
        
        if text.0 != display_str {
            text.0 = display_str;
        }
    }

    for mut text in move_counter_query.iter_mut() {
        let display_str = format!("Moves: {}", move_count.count);
        
        if text.0 != display_str {
            text.0 = display_str;
        }
    }

    for mut text in hierarchy_query.iter_mut() {
        let display_str = if level_hierarchy.is_inside {
            format!("Depth: {}", level_hierarchy.get_level_depth())
        } else {
            "".to_string()
        };
        
        if text.0 != display_str {
            text.0 = display_str;
        }
    }
}

// 通用的清除 UI 系统
fn cleanup_ui<T: Component>(mut commands: Commands, query: Query<Entity, With<T>>) {
    for entity in query.iter() {
        commands.entity(entity).despawn();
    }
}

// --- 界面构建逻辑 ---

fn setup_main_menu(mut commands: Commands) {
    let text_font = TextFont {
        font_size: 40.0,
        ..default()
    };

    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: Val::Px(20.0),
                ..default()
            },
            BackgroundColor(Color::srgb(0.1, 0.1, 0.15)),
            MenuRoot,
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new("Liminal Sokoban"),
                TextFont { font_size: 80.0, ..default() },
                TextColor(Color::WHITE),
                Node { margin: UiRect::bottom(Val::Px(50.0)), ..default() },
            ));

            spawn_button(parent, "Start Game", MenuButtonAction::ToLevelSelect, text_font.clone());
            spawn_button(parent, "Quit", MenuButtonAction::Quit, text_font.clone());
        });
}

fn setup_world_select(mut commands: Commands, level_manager: Res<LevelManager>) {
    commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            padding: UiRect::all(Val::Px(20.0)),
            ..default()
        },
        BackgroundColor(Color::srgb(0.1, 0.1, 0.15)),
        WorldSelectRoot,
    )).with_children(|parent| {
        parent.spawn((
            Text::new("Select World"),
            TextFont { font_size: 60.0, ..default() },
            TextColor(Color::WHITE),
            Node { margin: UiRect::bottom(Val::Px(30.0)), ..default() },
        ));

        let mut worlds: Vec<u32> = Vec::new();
        for level in level_manager.all_levels().iter() {
            if !level.is_hidden && !worlds.contains(&level.world) {
                worlds.push(level.world);
            }
        }
        worlds.sort();
        
        for world_num in worlds {
            let button_text = format!("World {}", world_num);
            spawn_button(
                parent, 
                &button_text, 
                MenuButtonAction::SelectWorld(world_num), 
                TextFont { font_size: 35.0, ..default() }
            );
        }

        spawn_button(parent, "Back", MenuButtonAction::BackToMenu, TextFont { font_size: 30.0, ..default() });
    });
}

fn setup_level_select_by_world(mut commands: Commands, level_manager: Res<LevelManager>, selected_world: Res<SelectedWorld>) {
    let Some(current_world_num) = selected_world.world else {
        return;
    };

    commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::FlexStart,
            padding: UiRect::all(Val::Px(20.0)),
            ..default()
        },
        BackgroundColor(Color::srgb(0.1, 0.1, 0.15)),
        LevelSelectRoot,
    )).with_children(|parent| {
        parent.spawn((
            Text::new(format!("World {}", current_world_num)),
            TextFont { font_size: 60.0, ..default() },
            TextColor(Color::srgb(0.8, 0.8, 0.2)),
            Node { margin: UiRect::bottom(Val::Px(20.0)), ..default() },
        ));

        for (idx, level) in level_manager.all_levels().iter().enumerate() {
            if !level.is_hidden && level.world == current_world_num {
                let button_text = format!("Level {}: {}", level.level, level.name);
                spawn_button(
                    parent, 
                    &button_text, 
                    MenuButtonAction::StartLevel(idx + 1), 
                    TextFont { font_size: 25.0, ..default() }
                );
            }
        }

        parent.spawn(Node {
            height: Val::Px(20.0),
            ..default()
        });

        spawn_button(parent, "Back to Worlds", MenuButtonAction::BackToWorldSelect, TextFont { font_size: 30.0, ..default() });
    });
}

fn setup_game_hud(mut commands: Commands) {
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::FlexStart,
            padding: UiRect::all(Val::Px(10.0)),
            ..default()
        },
        GameHudRoot,
    )).with_children(|parent| {
        parent.spawn(Node { 
            flex_direction: FlexDirection::Column,
            ..default() 
        }).with_children(|p| {
            p.spawn((
                Text::new(""), // 初始占位符
                TextFont { font_size: 30.0, ..default() },
                TextColor(Color::srgb(1.0, 0.84, 0.0)),
                LevelInfoDisplay, 
            ));
            p.spawn((
                Text::new("Moves: 0"), 
                TextFont { font_size: 24.0, ..default() },
                TextColor(Color::WHITE),
                MoveCounter,
            ));
            p.spawn((
                Text::new(""), 
                TextFont { font_size: 20.0, ..default() },
                TextColor(Color::srgb(0.8, 0.5, 0.8)),
                LevelHierarchyDisplay,
            ));
        });

        spawn_button(
            parent, 
            "Menu", 
            MenuButtonAction::BackToMenu, 
            TextFont { font_size: 20.0, ..default() }
        );
    });
}

fn setup_win_menu(mut commands: Commands) {
    let text_font = TextFont {
        font_size: 40.0,
        ..default()
    };

    commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            row_gap: Val::Px(20.0),
            // 半透明黑色背景，覆盖在游戏画面上
            ..default()
        },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.8)), 
        WinRoot,
    )).with_children(|parent| {
        parent.spawn((
            Text::new("Level Completed!"),
            TextFont { font_size: 60.0, ..default() },
            TextColor(Color::srgb(0.0, 1.0, 0.0)), // 绿色文字
            Node { margin: UiRect::bottom(Val::Px(40.0)), ..default() },
        ));

        spawn_button(parent, "Next Level", MenuButtonAction::NextLevel, text_font.clone());
        spawn_button(parent, "Back to Menu", MenuButtonAction::BackToMenu, text_font.clone());
    });
}

// 辅助函数：生成按钮
fn spawn_button(
    parent: &mut ChildSpawnerCommands,
    text: &str,
    action: MenuButtonAction,
    font: TextFont,
) {
    parent
        .spawn((
            Button,
            Node {
                width: Val::Px(210.0),
                height: Val::Px(50.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                margin: UiRect::all(Val::Px(5.0)),
                ..default()
            },
            BackgroundColor(Color::srgb(0.25, 0.25, 0.25)),
            MenuButton(action),
        ))
        .with_children(|p| {
            p.spawn((
                Text::new(text),
                font,
                TextColor(Color::WHITE),
            ));
        });
}

#[derive(Component)]
pub struct WinText;

#[derive(Component)]
pub struct LevelInfoDisplay;

#[derive(Component)]
pub struct MoveCounter;

#[derive(Component)]
pub struct LevelHierarchyDisplay;

#[derive(Component)]
pub struct RecallCounter;

#[derive(Component)]
pub struct BoxStateDisplay;

#[derive(Component)]
pub struct BackToMenuButton;

#[derive(Component)]
pub struct NextLevelButton;