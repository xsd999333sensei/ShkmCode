# 第三方代码与许可证声明

ShkmCode 使用或改写了以下开源项目的代码：

## Termux terminal-emulator / terminal-view

- 来源：termux/termux-app（通过同工作区 AiCode 的 `terminal-emulator` / `terminal-view` 模块引入）
- 许可证：GPL-3.0
- 用途：真实 PTY 终端模拟与渲染（`com.termux.terminal.*`、`com.termux.view.*`、`libtermux.so`）

## 参考项目（未直接拷贝源码）

- AiCode（GPL-3.0）：UI 布局风格、模型管理交互、Agent 工具与工作区设计思路
- AndroidHarness（MIT）：上下文压缩与 Agent 运行时思路
- antiGem（GPL-3.0）：多 CLI Agent / 浏览器工具思路
- DSHA（MIT）：DeepSeek Harness 启动器思路
- RikkaHub：Material 3 Expressive 导航与卡片质感
- Operit2、Taplet、AndroidLiquidGlass、Dhizuku、No-Root-Android-Flash-TooL、MeowCode、opencode、deepseek-harness、rea、dsh-Go：功能与架构参考

本项目因包含 GPL-3.0 的 Termux 终端模块，整体遵循 GPL-3.0 许可证，详见根目录 `LICENSE`。
