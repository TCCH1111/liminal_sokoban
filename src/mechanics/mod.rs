use bevy::prelude::*;

pub mod history;
pub mod interaction;
pub mod movement;
pub mod recall;

use crate::core::state::AppState; 
use crate::core::events::LevelCompleted; 

pub struct MechanicsPlugin;

impl Plugin for MechanicsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<history::MoveHistory>()
           .init_resource::<history::MoveCount>()
           .init_resource::<recall::RecallHistory>();
        // 注册输入处理系统
        app.add_systems(Update, (
            movement::input_handling,
            interaction::check_win_condition,
            recall::update_recall_history,
            recall::handle_recall_input,
        ).run_if(in_state(AppState::Game)));

        // [新增] 监听胜利事件，切换到 Won 状态
        app.add_observer(handle_level_completion);
    }
}

fn handle_level_completion(
    _trigger: On<LevelCompleted>, // 接收触发器，如果不需要读取事件内容，加下划线前缀
    mut next_state: ResMut<NextState<AppState>>,
) {
    // Observer 会在事件触发时立即执行，不需要循环读取
    info!("关卡完成！进入胜利结算界面。");
    next_state.set(AppState::Won);
}