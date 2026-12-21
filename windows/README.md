# ShkmCode Windows 桌面端（Pi Desktop）

ShkmCode Windows 桌面端是基于 **[pi coding agent](https://www.npmjs.com/package/@earendil-works/pi-coding-agent)** 的本地 AI 编程工作台：Electron + React + TypeScript 的纯 Node 实现，不依赖 DSH（DeepSeek Harness），也不复用其 UI/框架。

界面与代码底座来自开源项目 **[xiaoliu10/pi-desktop](https://github.com/xiaoliu10/pi-desktop)**（Apache License 2.0），本项目在其之上完成 ShkmCode 品牌化与打包适配；完整修改声明见 [NOTICE](NOTICE)。

## 功能

- **Pi 引擎**：应用内置 `@earendil-works/pi-coding-agent` 1.10.0 与 Node 22 运行时，开箱即用；同时自动发现本机 `pi` CLI，与本机 `~/.pi/agent` 的模型、认证、会话、技能、扩展完全共享
- **会话工作台**：流式对话、思考折叠、工具调用卡片、逐动作审批（仅此一次 / 本会话总是允许 / 拒绝）、计划模式、子代理、上下文压缩、会话分组搜索与归档
- **编辑与审查**：行级变更审查（Review）、文件浏览与预览（代码高亮 / Mermaid / KaTeX / PDF / Word）、多标签终端（node-pty + xterm）
- **模型与扩展**：供应商与模型切换（OpenAI / Anthropic / 订阅登录 / 任意 OpenAI 兼容端点）、MCP（stdio 与 Streamable HTTP）、技能与插件市场、子代理编排、记忆、自动化任务
- **远程与渠道**：局域网扫码手机远程控制、Telegram / 飞书 / 钉钉机器人渠道
- **界面**：中英双语、明暗主题、字体可选；侧栏会话与项目分组

## 与上游/官方的关系

- 本目录不是 DSH 桌面端，也不跟随 DSH 上游合并；界面、协议与目录均为独立实现
- 底座为开源 `xiaoliu10/pi-desktop`（Apache-2.0），本项目修改点：
  - 产品名、应用 ID（`com.shkmcode.desktop`）、图标、窗口/托盘/菜单/通知文案更名为 **ShkmCode**
  - 更新检查指向 ShkmCode 仓库，且仅识别 `desktop-v*` 桌面端发布标签，忽略 Android 端发布
  - 打包配置改为 Windows x64 NSIS 单文件安装器 `ShkmCode-Setup-<version>-x64.exe`，移除只适用于 macOS 的发版脚本步骤
  - 关闭 electron-builder 的原生模块重编译（使用 node-pty 自带的 win32 预编译产物），无需 Visual Studio 即可打包

## 目录结构

- `src/main`：Electron 主进程（pi RPC 看门狗、会话索引、权限、更新检查、远程/渠道）
- `src/preload`：contextBridge 类型化 IPC
- `src/renderer`：React UI
- `src/shared`：主/渲染进程共享类型与纯函数
- `extensions/`：随会话装载的 pi 扩展（策略、审批、记忆、Codemode、定时任务等）
- `resources/pi-runtime/`：内置 pi + Node 运行时（`pnpm runtime:prepare` 生成，不入库）
- `scripts/`：运行时准备、打包前后钩子与清理脚本

## 构建（Windows x64）

环境要求：Node.js ≥ 20、pnpm 11。

```bash
cd windows
pnpm install
pnpm runtime:prepare     # 安装内置 Node 22 + pi 1.10.0 到 resources/pi-runtime
pnpm build               # 编译主进程（tsc）与渲染进程（vite）
pnpm dist                # runtime:prepare + build + electron-builder --win + 产物校验
```

产物：`windows/dist/ShkmCode-Setup-<version>-x64.exe`（NSIS 单文件安装器，约 190MB，未签名）。

开发调试：

```bash
pnpm dev                 # Vite + tsc + Electron 热更新开发
pnpm typecheck
pnpm test
```

## 数据与兼容

- 桌面设置与界面偏好保存在 `%APPDATA%/ShkmCode`（可用 `PI_DESKTOP_DATA_DIR` 覆盖）
- 模型、认证、会话、技能、扩展仍保存在 `~/.pi/agent`，与 pi CLI 互通（`pi -r` 可直接继续桌面端会话）
- 内置运行时与版本兼容区间见 `src/main/pi/environment.ts`

## 许可证与致谢

- 本项目遵循 [Apache License 2.0](LICENSE)
- 底座：[xiaoliu10/pi-desktop](https://github.com/xiaoliu10/pi-desktop)（Apache-2.0），Copyright 2026 xiaoliu10
- Agent 内核：[pi coding agent](https://github.com/earendil-works/pi)（MIT）
- 界面形态参考 [vastsa/PI-Desktop](https://github.com/vastsa/PI-Desktop)（LGPL-3.0，未复用代码）；文件类型图标来自 Material Icon Theme（MIT）
- 详细第三方声明见 [NOTICE](NOTICE)
