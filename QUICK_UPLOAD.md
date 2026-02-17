# 🚀 快速上传步骤 - Bevy Jam 7

## 第1步：准备代码（5分钟）

```powershell
# 1. 进入项目目录
cd d:\code\rust\liminal_sokoban

# 2. 最终测试编译
cargo build --release

# 3. 提交到 Git
git add .
git commit -m "Final submission: Liminal Sokoban for Bevy Jam 7"
git push
```

## 第2步：构建 Web 版本（3分钟）

```powershell
# 1. 清理旧构建
Remove-Item -Recurse dist -Force -ErrorAction SilentlyContinue

# 2. 构建 WebAssembly
trunk build --release

# 这会在 dist/ 文件夹中生成可上传的文件
```

## 第3步：安装 butler 工具（2分钟）

```powershell
# 用 scoop 安装 butler（Windows）
scoop install butler

# 或者手动下载：
# https://github.com/itchio/butler/releases
```

## 第4步：登录 itch.io

```powershell
butler login
# 按照提示输入你的 itch.io 账户凭证
```

## 第5步：上传到 itch.io（2分钟）

```powershell
# 假设你的 itch.io 用户名是 "your_username"
# 将 your_username 替换为实际用户名

butler push dist your_username/liminal-sokoban/web --userversion 1.0
```

## 第6步：在 Bevy Jam 7 注册

访问：https://itch.io/jam/bevy-jam-7

1. 点击 "My submissions" 或 "Submit your game"
2. 输入你的游戏链接：`https://your_username.itch.io/liminal-sokoban`
3. 确认提交

## ✅ 完成！

你的游戏现在已上线！

---

## 📌 常见命令速查表

```powershell
# 登录 itch.io
butler login

# 查看 butler 信息
butler info

# 上传 Web 版本
butler push dist your_username/liminal-sokoban/web --userversion 1.0

# 上传 Windows 版本（可选）
butler push target\release your_username/liminal-sokoban/windows --userversion 1.0

# 查看上传进度
butler info your_username/liminal-sokoban
```

## 🎮 游戏链接格式

```
https://your_username.itch.io/liminal-sokoban
```

将此链接分享到：
- 🔗 Bevy Jam 7 提交
- 🐦 Twitter: #BevyJam7 #GameDev
- 💬 Bevy Discord
- 🔴 Reddit: r/rust_gamedev

## 📊 上传后检查清单

- [ ] 游戏在 itch.io 上显示
- [ ] Web 版本可以在浏览器中运行
- [ ] 游戏画面正确显示（不是黑屏）
- [ ] 输入响应正常（WASD 移动）
- [ ] 已在 Bevy Jam 7 上注册提交
- [ ] 链接已分享到社交媒体

## 🆘 故障排除

### Web 版本显示黑屏？
```powershell
# 检查浏览器控制台错误 (F12 > Console)
# 可能需要清除浏览器缓存 (Ctrl+Shift+Delete)
# 确保用的是 release 版本：trunk build --release
```

### butler 找不到？
```powershell
# 重新安装
scoop uninstall butler
scoop install butler
```

### 上传卡住了？
```powershell
# 显示详细日志
butler push dist your_username/liminal-sokoban/web --userversion 1.0 --verbose
```

---

**祝你的游戏在 Bevy Jam 7 大获成功！** 🎉
