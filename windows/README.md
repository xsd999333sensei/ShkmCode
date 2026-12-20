# ShkmCode for Windows

ShkmCode 的 Windows 桌面端（Electron），以本机 **Pi CLI**（`pi --mode rpc`）为 Agent 内核，沿用 Pi 的深色/浅色配色、等宽字体、星空流星背景与文档风格。

## 功能

- **拟物化自定义窗口**：无边框标题栏（拖动/最小化/最大化/关闭），标题栏状态同步 Pi 连接；近期工作区快捷切换
- **模型与思考等级切换**：标题栏模型胶囊列出 Pi 可用模型，点击即 `set_model` 切换；思考胶囊列出模型支持的 `off/minimal/low/medium/high/xhigh/max` 等级，点击即 `set_thinking_level`
- **对话**：通过 Pi RPC 协议流式显示助手文本、思考过程（折叠）、工具调用卡片（参数/输出/耗时/错误）、系统重试与上下文压缩状态；支持流式期间追加 steer 指令与中止
- **文件**：浏览工作区目录、打开文本文件查看/编辑/保存（1MB 限制，防止越出工作区）
- **终端**：在工作区目录下运行命令并流式查看输出，支持终止与清空
- **设置**：Pi 连接状态/版本/配置目录一键打开、主题切换（Pi Dark / Pi Light / 跟随系统）、免责声明与文档链接
- **Pi 风格界面**：等宽字体、紫罗兰强调色、蓝色用户消息、绿色工具成功卡片、Canvas 星空 + 循环流星背景（按 CPU/内存自适应数量，支持 reduced-motion 静态星空）
- 工作区路径、主题偏好本地记忆（localStorage）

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

## 打包（单文件 EXE）

```bash
cd windows
npm install
npm run dist
```

产物：`windows/dist-single/ShkmCode-0.1.0-win-x64.exe`（单个自解压便携 EXE，约 105MB，无需附带文件夹；启动时自动解压到临时目录运行）。

> 代码签名未配置，Windows 可能弹出 SmartScreen 未知发布者提示；选择「更多信息 → 仍要运行」即可。

## 架构说明

- `main.js`：Electron 主进程 —— 启动/停止 Pi RPC 子进程（`pi --mode rpc --no-session`，按 LF 严格切分 JSONL）、文件读写 IPC、终端命令流式 IPC、外部链接打开
- `preload.js`：`contextBridge` 暴露受限 API（`contextIsolation` 开启，`nodeIntegration` 关闭；窗口控制、Pi、文件、终端 IPC）
- `renderer/`：纯 HTML/CSS/JS 界面，无前端构建步骤；包含自定义标题栏、轻量 Markdown 渲染（安全转义）、流式消息/思考/工具卡片状态机、模型/思考等级菜单、星空流星 Canvas（Pi 配色）
- 与 Android 端一致：开源 GPL-3.0；上游 AiCode/Termux/Pi/PiKit 来源在仓库 `LICENSE`、`NOTICE`、`THIRD_PARTY_NOTICES.md` 与 README 中标注
