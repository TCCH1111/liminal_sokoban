use bevy::prelude::*;
use leafwing_input_manager::prelude::*;

// --- 输入动作定义 ---
#[derive(Actionlike, PartialEq, Eq, Clone, Copy, Hash, Debug, Reflect)]
pub enum Action {
    MoveUp,
    MoveDown,
    MoveLeft,
    MoveRight,
    Undo,
    Reset,
    Menu,
    Recall,
    EnterEntrance,
}
// 2.  InputMap 配置函数
pub fn get_default_input_map() -> InputMap<Action> {
    InputMap::new([
        // 移动控制：WASD + 方向键
        (Action::MoveUp, KeyCode::KeyW),
        (Action::MoveUp, KeyCode::ArrowUp),
        (Action::MoveDown, KeyCode::KeyS),
        (Action::MoveDown, KeyCode::ArrowDown),
        (Action::MoveLeft, KeyCode::KeyA),
        (Action::MoveLeft, KeyCode::ArrowLeft),
        (Action::MoveRight, KeyCode::KeyD),
        (Action::MoveRight, KeyCode::ArrowRight),
        
        // 功能键
        (Action::Undo, KeyCode::KeyZ),
        (Action::Reset, KeyCode::KeyR),
        (Action::Menu, KeyCode::KeyM),
        (Action::Recall, KeyCode::KeyT),
        (Action::EnterEntrance, KeyCode::KeyE),
    ])
}
// 定义 InputPlugin
pub struct CoreInputPlugin;

impl Plugin for CoreInputPlugin {
    fn build(&self, app: &mut App) {
        // 注册 Leafwing 的插件
        app.add_plugins(InputManagerPlugin::<Action>::default());
    }
}