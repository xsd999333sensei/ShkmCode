# ShkmCode for Windows

ShkmCode 的 Windows 桌面端（Electron），以本机 **Pi CLI**（`pi --mode rpc`）为 Agent 内核；界面参考 **Xiaomi MiMo Desktop / MiMo-Code** 桌面体验（暖白纸面、浅灰侧栏、三色窗口圆点、圆角输入卡片、右侧文件/终端栏），但仅使用 Pi 作为后端，不包含 MiMo 引擎或模型绑定。

> 说明：Xiaomi MiMo Desktop 本身闭源，MiMo-Code 仓库开源的是其终端引擎；本目录是在参考其界面与交互后，使用现有的 Pi RPC 后端重新实现的桌面端，未复制 MiMo 代码。

## 功能

- **MiMo Desktop 风格界面**：暖白纸面（默认）/ Pi Dark / 跟随系统；三色无边框标题栏、浅灰侧栏、白色右侧文件/终端面板、圆角大输入框、橙色「思考等级」胶囊与模型选择
- **会话持久化与最近任务**：Pi 会话通过独立 `--session-dir` + `--session-id` 保存，侧栏「最近」显示历史任务；点击即可用 `get_messages` 回放完整对话（含思考/工具/结果）并继续对话；支持本地搜索
- **模型与思考等级切换**：底部输入栏模型胶囊列出 Pi 可用模型，点击发送 `set_model` 切换；思考胶囊列出模型支持的 `off/minimal/low/medium/high/xhigh/max`，点击发送 `set_thinking_level`
- **对话**：通过 Pi RPC 协议流式显示助手文本、思考过程（折叠）、工具调用卡片（参数/输出/耗时/错误）、系统重试与上下文压缩状态；支持流式期间追加 steer 指令与中止
- **插件页**：调用 Pi `get_commands` 列出扩展命令、提示词模板与技能（点击填入 `/命令`）；提供 Pi 配置目录入口
- **右侧文件 / 终端面板**：浏览工作区目录、打开文本文件查看/编辑/保存（1MB 限制，防止越出工作区）；Markdown 文件默认以文档排版预览（类似 MiMo 研究报告栏），可一键切换「编辑」/「预览」；在工作区目录下运行命令并流式查看输出，支持终止与清空
- **设置**：Pi 连接状态/版本/配置目录一键打开、主题切换、免责声明与文档链接
- **欢迎页建议卡片**：一键把探索项目、检查修复、实现新功能提示词填入输入框
- 工作区路径、主题偏好、最近会话标题本地记忆（localStorage）
- **启动优化**：窗口 `ready-to-show` 即刻显示；首屏绘制完成后的下一帧才异步启动 Pi 并拉取历史，不阻塞界面；移除首屏不必要的 `pi --version` 子进程探测

## 前置条件

1. Windows 10/11 x64
2. 已安装 **Pi CLI** 并确保 `pi` 在 PATH 中（`pi --version` 可运行）
   - 安装：`npm install -g @earendil-works/pi-coding-agent` 或 https://pi.dev
   - 模型登录/配置沿用 Pi：在命令行运行 `pi` 后输入 `/login`，或编辑 `%USERPROFILE%\.pi\agent\`（`settings.json` / `mcp.json`）
   - 启用 Codemode：`settings.json` 加入 `{"defaultTools":["+codemode"]}`

## 开发运行

```bash
cd windows
npm install
npm start
```

## 打包（单文件安装器，类似小米桌面端）

```bash
cd windows
npm install
npm run dist
```

产物：`windows/dist-installer/ShkmCode-Setup-0.3.0-x64.exe`（单个 NSIS 安装器 EXE，约 115MB）。双击后一键安装到当前用户目录（默认 `%LOCALAPPDATA%\Programs\shkmcode-windows`），创建桌面与开始菜单快捷方式；之后从快捷方式启动只需约 1–2 秒，不会再像便携版那样每次启动都解压 100MB+ 到临时目录。

> 早期版本使用 electron-builder portable 单文件，每次启动都要自解压，冷启动约 20–30 秒；v0.3.0 改为与小米桌面端一致的「单个安装器 EXE + 安装目录」模式。代码签名未配置，Windows 可能弹出 SmartScreen 未知发布者提示；选择「更多信息 → 仍要运行」即可。

## 架构说明

- `main.js`：Electron 主进程 —— 启动/停止 Pi RPC 子进程（`pi --mode rpc --session-id <id>`，会话目录为 `userData/pi-sessions`，严格校验 sessionId；按 LF 切分 JSONL）、文件读写 IPC、终端命令流式 IPC、外部链接打开、自定义窗口控制
- `preload.js`：`contextBridge` 暴露受限 API（`contextIsolation` 开启，`nodeIntegration` 关闭；窗口控制、Pi、文件、终端 IPC）
- `renderer/`：纯 HTML/CSS/JS 界面，无前端构建步骤；包含三色自定义标题栏、轻量 Markdown 渲染（安全转义）、流式消息/思考/工具卡片状态机、模型/思考等级菜单、会话列表与历史回放、插件列表、文件/终端右侧面板、Pi Dark 星空流星 Canvas
- 参考 Xiaomi MiMo Desktop / MiMo-Code 的界面与交互（暖白主题、布局、组件形态），后端完全使用 Pi；未复制 MiMo-Code 源码
- 与 Android 端一致：开源 GPL-3.0；上游 AiCode/Termux/Pi/PiKit 来源在仓库 `LICENSE`、`NOTICE`、`THIRD_PARTY_NOTICES.md` 与 README 中标注
