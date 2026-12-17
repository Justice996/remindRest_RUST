# <img src="assets/icon-64.png" width="40" height="40" alt=""> RemindRest 休息提醒助手

一个用 Rust 和 egui 编写的智能番茄工作法休息提醒工具，帮助你管理工作时间，提醒定时休息，保护健康。

## ✨ 特性

- 🍅 **番茄工作法支持**: 可自定义工作和休息时长
- 🖥️ **智能全屏提醒**: 工作时间结束后自动全屏显示，确保你不会错过休息
- 🌟 **蒙层休息模式**: 半透明全屏蒙层，既醒目又不完全遮挡视线
- 🎨 **动态表情动画**: 休息时有可爱的表情符号掉落动画
- 📱 **用户友好控制**: 支持暂停、跳过、提前结束休息等操作
- ⚡ **自动最小化**: 休息结束后程序自动最小化，让你决定何时开始新工作
- 🎯 **智能状态管理**: 自动在工作和休息模式间切换，支持手动控制

## 🚀 快速开始

### Windows 发布版

在[最新发布页](https://github.com/Justice996/remindRest_RUST/releases/latest)下载名称以 `-windows-x64.zip` 结尾的压缩包，解压后运行 `RemindRest.exe`。程序从 Windows 字体目录加载微软雅黑，应用图标、其他默认字体和表情均已内嵌。

从 v0.1.0 升级时，请先从托盘菜单退出旧版。如果原来启用了“开机自启”，请把新版放在固定目录，在设置中取消并重新勾选一次，让 Windows 记录新的程序路径。

### 从源码构建

在 Windows 上安装稳定版 Rust（MSVC 工具链）和 Visual Studio Build Tools，选择 C++ 桌面开发组件及 Windows SDK。构建时会用到 SDK 中的资源编译器 `rc.exe`。

解压源码包，在包含 `Cargo.toml` 和 `build.rs` 的目录打开 PowerShell，执行以下命令。

```powershell
cargo build --release --locked
.\target\release\RemindRest.exe
```

双击 `build.bat` 也可以构建发布版。开发时使用 `cargo run --locked`。

### 自动发布 Windows 版本

在准备发布的提交上创建并推送一个新的正式版本标签。假设下个版本是 `v0.1.2`，执行以下命令。

```powershell
git tag v0.1.2
git push origin v0.1.2
```

[Windows release 工作流](https://github.com/Justice996/remindRest_RUST/actions/workflows/release.yml) 会运行测试、编译 Windows x64 版本、检查 EXE 的版本信息，并将 ZIP 和 SHA-256 校验值发布到 GitHub Releases。压缩包内含程序和字体许可文件。发布时使用标签里的版本号，本地直接构建默认使用 `Cargo.toml` 里的版本号。

普通分支推送不会触发发布。若只想验证构建，在工作流页面点击 **Run workflow**，完成后从该次运行的 **Artifacts** 下载 `windows-x64`。本地也可在编译后用 PowerShell 7 执行 `./scripts/package.ps1`，产物位于 `dist/`。

## 📖 使用指南

### 基本工作流程

1. **启动程序**: 运行程序后会显示控制面板
2. **开始专注**: 点击"开始专注"按钮开始计时
3. **工作时间**: 程序以正常窗口显示，倒计时剩余工作时间
4. **自动休息**: 工作时间结束后自动进入全屏休息模式
5. **休息时间**: 显示半透明蒙层和大字体倒计时
6. **自动最小化**: 休息结束后程序自动最小化到任务栏
7. **重新开始**: 从任务栏恢复程序，手动开始新的工作周期

### 界面模式

#### 工作模式
- 正常窗口显示
- 完整的控制面板
- 工作时长和休息时长设置
- 倒计时显示和控制按钮

#### 休息模式
- 全屏半透明蒙层
- 大字体休息倒计时
- 表情符号掉落动画
- "跳过休息"按钮

### 控制选项

- **开始专注** 开始新一轮工作，默认 25 分钟。
- **暂停** 保留当前进度。使用“继续专注”从剩余时间开始，或点击“重置”回到完整时长。
- **休息一下** 立即显示全屏休息提醒，默认 5 分钟。休息结束或点击“跳过休息”后，窗口最小化，等待手动开始下一轮。
- **隐藏到托盘** 点击此按钮或窗口关闭按钮即可隐藏。专注结束后会自动唤起全屏提醒。左键单击托盘图标恢复窗口，右键菜单可以显示窗口或退出程序。
- **设置** 专注和休息时长以正整数分钟输入，修改后从下一次进入对应阶段生效。时长只在本次运行期间保留。Windows 上可单独勾选开机自启。

## 🛠️ 构建与实现

- 用 Rust 2021、eframe / egui 0.29 和 tray-icon 0.19 实现。
- `assets/RemindRest.svg` 是图标源文件。Windows 文件图标来自多尺寸的 `assets/RemindRest.ico`，窗口和托盘共用 `assets/icon-64.png`。更新图标时请同步导出这两份文件。
- 发布构建用 `opt-level = "z"`、LTO、单代码生成单元和符号剥离缩小 EXE。链接时间会增加。发布版遇到 panic 时直接终止，开发版保留正常调试行为。
- `build.rs` 通过 miniz_oxide 无损压缩 egui 的四套字体。启动时在内存中还原，测试会比对原始字节、缩放参数和回退顺序。升级 egui 后请重新跑测试。
- `src/timer.rs` 用单调时钟计算剩余时长，前台专注按秒刷新，暂停时停止定时刷新。仅在可见的休息界面播放表情动画。
- `src/tray.rs` 通过事件回调处理托盘菜单。`src/wake.rs` 为 Windows 后台倒计时安排唤醒，主线程统一控制窗口状态。
- `src/main.rs` 负责控制面板、全屏提醒、开机自启和界面事件。`src/fonts.rs` 配置字体。

## 🎯 使用场景

### 适合人群
- **办公室工作者**: 长时间电脑工作需要定时休息
- **程序员/开发者**: 遵循番茄工作法提高效率
- **学生**: 学习时间管理，定时休息保护视力
- **远程工作者**: 在家工作时的健康提醒

### 工作模式建议
- **标准番茄钟**: 工作25分钟 + 休息5分钟
- **长时间专注**: 工作50分钟 + 休息10分钟
- **轻度休息**: 工作15分钟 + 休息3分钟

## 🔧 开发

### 本地检查

```powershell
cargo fmt --all -- --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo build --release --locked
(Get-Item .\target\release\RemindRest.exe).Length
```

### Windows 手动回归

确认资源管理器中的 `RemindRest.exe`、应用窗口、任务栏和系统托盘均显示带暂停符号的番茄图标。

1. 将专注和休息设为 1 分钟。开始后暂停，等待几秒再继续，核对剩余时间。
2. 隐藏到托盘，确认到点后恢复全屏、中文数字和表情显示正常。
3. 分别测试“跳过休息”和自然结束。两种情况都应退出全屏并最小化，下一轮等待手动启动。
4. 测试左键恢复、右键显示窗口、从隐藏状态退出，确认托盘图标随进程消失。

## 🤝 贡献

欢迎提交 Issue 和 Pull Request！

### 贡献指南
1. Fork 本项目
2. 创建功能分支 (`git checkout -b feature/AmazingFeature`)
3. 提交更改 (`git commit -m 'Add some AmazingFeature'`)
4. 推送到分支 (`git push origin feature/AmazingFeature`)
5. 开启 Pull Request

## 📄 许可证

本项目采用 MIT 许可证 - 查看 [LICENSE](LICENSE) 文件了解详情

## 🙏 致谢

- [egui](https://github.com/emilk/egui) - 优秀的即时模式GUI库
- [Rust](https://www.rust-lang.org/) - 高性能系统编程语言

---

**休息提醒助手** - 让你更健康地工作 💪✨
