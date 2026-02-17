## 🎮 Liminal Sokoban - 修复进度报告

### ✅ **已完成的修改**

#### 1. **注册缺失的插件** (lib.rs)
- ✅ 添加了 `GraphicsPlugin` - 负责摄像机和光源
- ✅ 添加了 `PlayerPlugin` - 玩家相关系统

#### 2. **改进摄像机和光源设置** (graphics/camera.rs)
- ✅ 添加了清晰的背景颜色（深蓝色） - `ClearColor`
- ✅ 大幅提高环境光亮度到 3000.0
- ✅ 保证定向光充足（20000 illuminance）
- ✅ 确保摄像机正确指向地图中心

#### 3. **增加调试信息**
- ✅ 在 lib.rs 中添加了 `diagnostic_system` 用于检查场景中的实体数量
- ✅ 在 loader.rs 中添加了详细的关卡加载日志
- ✅ 在 main.rs 中启用了 DEBUG 级别的日志输出

#### 4. **整理代码**
- ✅ 删除了 graphics/mod.rs 中未使用的导入
- ✅ 创建了基础的 PlayerPlugin

### 🔍 **当前的初始化流程**

```
main() 
  ↓
DefaultPlugins (包括 Rendering、Window 等)
  ↓
GameLibPlugin
  ↓
所有子插件 (Core, Grid, Graphics, Mechanics, Levels, Player)
  ↓
init_game() - 初始化，切换状态到 Game
  ↓
OnEnter(AppState::Game) 触发
  ↓
loader::spawn_level() 生成关卡
  ↓
diagnostic_system 运行，打印场景信息
```

### 📊 **检查清单 - 游戏为什么可能仍是灰白**

#### 可能原因 1: 关卡没有被加载
**症状**: 场景中只有光源和摄像机，没有地板/墙壁/箱子/玩家

**如何确认**: 运行游戏并查看控制台日志中的 `diagnostic_system` 输出：
```
=== 场景诊断信息 ===
摄像机数量: 1  ✓
玩家数量: 1    ✓
箱子数量: 3    ✓
墙壁数量: 12   ✓
====================
```

**如果数量都为 0（除摄像机）**: spawn_level 没有执行，可能的原因：
- OnEnter(AppState::Game) 没有被触发
- level_manager 没有被正确初始化

#### 可能原因 2: 光源不足
**症状**: 可以看到物体的轮廓但很暗

**解决**: 已提高环境光到 3000.0，应该足够了

#### 可能原因 3: 摄像机位置错误
**症状**: 可以看到天空/地板，但没看到游戏对象

**当前摄像机设置**:
- 位置: (10, 15, 10) - 等轴测视图
- 看向: (3.5, 0, 3.5) - 地图中心
- 朝向上方向: (0, 1, 0)

**世界第一关的大小**: 7x6 的网格
- X 范围: 0-6
- Z 范围: 0-5

摄像机应该能看到整个关卡。

#### 可能原因 4: 材质问题
**检查点**: 所有对象都使用了 `StandardMaterial`

```rust
// 地板: 灰色 (0.3, 0.3, 0.3)
// 墙壁: 棕色 (0.8, 0.7, 0.5)
// 玩家: 黑色 + unlit
// 箱子: 棕黄色 (0.6, 0.5, 0.3)
```

### 🎯 **调试步骤** (如果游戏仍是灰白)

1. **运行并检查日志**:
   ```bash
   cargo run 2>&1 | grep -E "摄像机数量|玩家数量|箱子数量|墙壁数量"
   ```

2. **如果数量都是 0（除摄像机）**:
   - 检查 `levels/data.rs` 中 LevelManager::new() 是否被调用
   - 确保 `LevelManager` 作为资源被初始化
   - 可能需要在 Startup 时就加载关卡，而不是等 OnEnter

3. **如果有对象但很暗**:
   - 这个版本的环境光应该足够了（3000.0）
   - 如果还是太暗，可以尝试更高的值（5000.0-10000.0）

4. **如果摄像机位置错误**:
   - 修改 camera.rs 中的位置:
   ```rust
   let iso_view = Transform::from_xyz(X, Y, Z)  // 调整这些值
       .looking_at(Vec3::new(A, B, C), Vec3::Y);
   ```

### 📝 **可能需要的额外修改**

#### Option A: 在 Startup 时加载关卡（最可靠）
修改 lib.rs:
```rust
fn init_game() {
    // 不切换状态，而是直接调用生成关卡
    // levels::loader::spawn_level(...) 
}
```

#### Option B: 增加额外的光源（点光源）
在 camera.rs 中添加：
```rust
// 在关卡中心添加点光源
commands.spawn((
    PointLight {
        intensity: 3000.0,
        radius: 50.0,
        ..default()
    },
    Transform::from_xyz(3.5, 5.0, 3.5),
));
```

#### Option C: 检查 AppState 状态机是否正确
在 core/state.rs 中确认状态已定义：
```rust
#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AppState {
    #[default]
    Loading,
    Game,
    Menu,
    Won,
}
```

### ✨ **下一步工作**

1. 运行游戏并检查日志
2. 根据诊断信息决定修改方向
3. 如果没有对象被生成，需要：
   - 重新审视 AppState 的初始化
   - 考虑在 Startup 时直接生成关卡
   - 添加更多的日志追踪状态变化

4. 如果有对象但显示问题，可能需要：
   - 调整光源
   - 调整摄像机位置
   - 检查材质渲染设置

---

**最后确认**: 代码已编译成功，没有错误！⭐
