# 📤 上传 Liminal Sokoban 到 Bevy Jam 7

## 🔗 参赛链接
https://itch.io/jam/bevy-jam-7

## 📋 上传前清单

### ✅ 项目准备
- [ ] 确保所有代码已提交到 Git：`git add . && git commit -m "Final submission for Bevy Jam 7"`
- [ ] 清理构建产物：`cargo clean`
- [ ] 最后一次编译测试：`cargo build --release`
- [ ] 测试 WebAssembly 构建：`trunk build --release`
- [ ] 检查 `README.md` 是否清晰准确
- [ ] 创建 `.gitignore`（排除 `/target` 和 `/dist`）
- [ ] 添加许可证文件（`LICENSE`）

### 📝 文件检查清单
- [ ] `Cargo.toml` - 完整的依赖和元数据
- [ ] `README.md` - 项目描述和构建说明
- [ ] `Trunk.toml` - WebAssembly 构建配置
- [ ] `index.html` - Web 入口页面
- [ ] `src/` - 完整的源代码
- [ ] `assets/` - 游戏资源（如果有）

### 🎮 游戏功能检查
- [ ] 所有 15 个关卡可访问
- [ ] WASD/方向键移动正常
- [ ] R 键重置关卡正常
- [ ] T 键撤销正常
- [ ] M 键返回菜单正常
- [ ] 镜像箱子同步移动
- [ ] 没有明显的 bug 或崩溃
- [ ] 游戏在 60fps 流畅运行

## 📥 上传到 itch.io 的步骤

### 方法 1: 使用 butler（推荐）

#### 1. 安装 butler
```powershell
# 下载 butler (Windows)
# https://github.com/itchio/butler/releases
# 或使用 scoop：
scoop install butler
```

#### 2. 验证身份
```powershell
butler login
```
按照提示输入 itch.io 账户信息。

#### 3. 构建 Web 版本
```powershell
# 清理旧构建
Remove-Item -Recurse dist -Force -ErrorAction SilentlyContinue

# 构建 WebAssembly
trunk build --release

# 上传 Web 版本
butler push dist liminal-sokoban/web --userversion 1.0
```

#### 4. 构建 Windows 原生版本（可选）
```powershell
# 构建可执行文件
cargo build --release

# 打包成 ZIP
# 复制 target/release/liminal_sokoban.exe 到文件夹

# 上传 Windows 版本
butler push windows-build liminal-sokoban/windows --userversion 1.0
```

#### 5. 检查上传状态
```powershell
butler info liminal-sokoban
```

### 方法 2: 手动上传（通过网站）

#### 1. 登录 itch.io
访问 https://itch.io/login 用你的账户登录。

#### 2. 创建新游戏
- 点击你的头像 → "Create new project"
- 填写信息：
  - **Project Title**: Liminal Sokoban
  - **Project URL**: liminal-sokoban （这会变成 username/liminal-sokoban）
  - **Classification**: Game
  - **Kind of project**: HTML
  - **Uploads**: Web

#### 3. 上传 Web 版本
```powershell
# 生成构建
trunk build --release

# 打包 dist 文件夹为 ZIP
Compress-Archive -Path dist -DestinationPath liminal-sokoban-web.zip
```
然后在项目页面上传这个 ZIP 文件。

#### 4. 配置项目页面
- 上传游戏截图/GIF
- 添加游戏描述（见下方）
- 设置标签：`puzzle`, `sokoban`, `bevy`, `surreal`
- 如果是免费游戏，选择 "This game is free"
- 选中 "This game is made with Bevy"（在下方应用/引擎选项中）

#### 5. 发布
点击 "Save & view page" 发布游戏。

## 🎯 项目信息模板

### 游戏描述
```
Liminal Sokoban - A surreal puzzle game with mind-bending mechanics.

Navigate through 6 unsettling worlds where classic Sokoban rules are broken by reality-warping mechanics:

🌍 WORLDS:
• Awakening - Learn basics in liminal spaces
• Mirror - Control synchronized box pairs
• Memory - Record and undo your moves
• Entrance - Solve nested portal puzzles
• Twisted Space - Navigate looping boundaries
• Chaos Corridor - All mechanics collide

🎮 MECHANICS:
✓ Mirror Boxes - Two boxes moving in perfect sync
✓ Recall Boxes - Undo your moves with T key
✓ Loop Boundaries - Wrap-around level edges
✓ Entrance Portals - Nested puzzle dimensions
✓ Purification - Reset box states

🕹️ CONTROLS:
WASD/Arrows - Move | R - Reset | T - Undo | M - Menu | E - Portals

Made with Bevy 0.18 for Bevy Jam 7
```

### 标签
```
puzzle, sokoban, bevy, surreal, indie, atmospheric, turn-based, brain-teaser, 3d, pixel-art
```

### 截图建议
1. 标题屏幕截图
2. World 1 的关卡截图
3. World 2（镜像）的关卡截图
4. World 5（循环）的关卡截图
5. GIF 展示镜像箱子同步

## 🚀 完成后的步骤

### 在 Bevy Jam 7 上注册你的游戏
1. 访问 https://itch.io/jam/bevy-jam-7
2. 点击 "Submissions" 或 "My submission"
3. 添加你的游戏链接：`https://your-username.itch.io/liminal-sokoban`
4. 确保在 Jam 截止时间前提交！

### 分享你的作品
- 在 Bevy Discord 的 #showcase 频道分享
- Twitter/X: 加上 `#BevyJam7` 和 `#GameDev`
- Reddit: r/rust_gamedev 和 r/bevy
- 更新 GitHub repo：
  ```powershell
  git tag v1.0-jam7
  git push origin v1.0-jam7
  ```

## 🐛 常见问题

### Q: Web 版本在浏览器中不显示游戏
**A**: 检查浏览器控制台（F12 → Console）的错误。可能是 WebGL 不支持或 WASM 加载失败。

### Q: 游戏太慢/帧率低
**A**: 
```powershell
# 确保使用 release 模式
trunk build --release

# 在 main.rs 中添加：
# app.insert_resource(bevy::time::TimeUpdateStrategy::ManualInstant(instant));
```

### Q: 怎样包含游戏说明/教程
**A**: 在关卡 1-1 中添加屏幕提示，或创建 `CONTROLS.txt` 随 README 发布。

### Q: 能否支持多个平台（Windows、Mac、Linux）？
**A**: 是的！使用 butler：
```powershell
butler push linux-build username/liminal-sokoban/linux --userversion 1.0
butler push macos-build username/liminal-sokoban/macos --userversion 1.0
butler push windows-build username/liminal-sokoban/windows --userversion 1.0
```

## 📊 上传检查清单最终版

```
准备阶段:
□ 代码已提交到 Git
□ Cargo.toml 依赖完整
□ README.md 已创建
□ 游戏测试无误

构建阶段:
□ cargo build --release 成功
□ trunk build --release 成功
□ 没有编译警告（可选但推荐）

上传阶段:
□ 使用 butler 或网页上传到 itch.io
□ 填写完整的游戏信息
□ 选择正确的平台和标签
□ 添加了截图/描述

提交阶段:
□ 游戏已发布在 itch.io
□ 在 Bevy Jam 7 上注册了提交
□ 在社交媒体上分享了链接
```

## 🎊 祝你好运！

你已经创建了一个独特的游戏。现在就上传它并向全世界展示吧！

如有问题，查阅：
- Bevy 官方文档：https://bevyengine.org/learn/
- itch.io 帮助：https://itch.io/docs
- Bevy Discord：https://discord.gg/bevy
