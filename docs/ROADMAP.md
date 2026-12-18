# ShkmCode 路线图与参考仓库对照

本文件记录每个参考仓库可复用的能力，以及 ShkmCode 的分阶段计划。

## 参考仓库能力映射

| 参考仓库 | 关键能力 / 可借鉴点 | ShkmCode 中的落点 |
|---|---|---|
| AiCode | PRoot Linux 容器、Termux 终端组件、sora-editor、git、MCP、插件系统、多 provider、远程 SSH、Flavor 分包 | v0.2 终端与编辑器；v0.3 容器与 MCP；v0.4 插件与 SSH |
| AndroidHarness | 原生 Kotlin/Compose Agent、上下文压缩、Shizuku 状态、本地离线模型、运行管理 | Agent 体验、上下文压缩、本地模型 |
| antiGem | 多 CLI Agent（Claude Code / Codex / OpenCode / DSH）、Go bridge、内置浏览器控制、终端与编辑器一体化 | v0.3 CLI Agent 部署与浏览器工具 |
| DSHA | DeepSeek Harness 安卓启动器、内嵌 rootfs/proot、Rust 运行时、完整启动契约 | v0.3 一键部署 DeepSeek Harness |
| RikkaHub | Material 3 Expressive UI、多 provider 搜索与配置、proot workspace、TTS/多模态 | UI 质感、Provider 管理增强 |
| Operit2 | CoreNode / Host / Space 跨设备 Agent、同步、工具审批 | v0.4 跨设备同步 |
| Taplet | 无障碍自动化驱动、Applet 脚本、LLM 规划 | v0.5 手机自动化工具 |
| termux-app | `terminal-emulator` / `terminal-view` 终端组件 | v0.2 内置终端 |
| AndroidLiquidGlass | Compose Multiplatform 液态玻璃效果（Backdrop） | UI 特效与动效 |
| Dhizuku | Device Owner / 特权 API | v0.5 高权限工具 |
| No-Root-Android-Flash-TooL | USB Host / 免 Root 刷机 | v0.5 扩展工具箱 |
| MeowCode / opencode / deepseek-harness / rea / dsh-Go | Agent 运行时、工具协议、提示词与上下文管理、MCP/CLI 规范 | 协议与提示词参考 |

> 说明：参考仓库仅用于学习设计与接口形态；ShkmCode v0.1 为全新原创实现，未直接拷贝 GPL 代码。
> 若后续直接引入某仓库源码，需要同时遵守其许可证（AiCode / antiGem 为 GPL-3.0，RikkaHub、Dhizuku 等各有许可证）。

## 阶段计划

### v0.1（已完成）
- [x] Compose + Material 3 深色液态玻璃风 UI
- [x] OpenAI 兼容流式对话（SSE）+ tool_calls 增量拼接
- [x] 服务商预设与自定义、模型/温度/API Key 配置
- [x] Agent 循环：list_dir / read_file / write_file / replace_in_file / search_files / run_command
- [x] 工作区内路径限制、命令超时与输出截断
- [x] 工作区文件浏览、编辑、新建文件夹、删除
- [x] 多会话历史、标题自动生成、清空/删除
- [x] 设置与对话 JSON 持久化

### v0.2 体验与终端（已完成）
- [x] Markdown 渲染与代码块高亮（自研轻量渲染 + 代码块复制）
- [x] 内置命令终端（工作区 shell、cd、超时保护、清空）
- [x] AGENTS.md / CLAUDE.md / README.md 项目约定自动注入
- [x] 上下文预算裁剪（48000 字符，对齐 user 边界）
- [x] 工作区新建文件
- [ ] 集成 termux `terminal-emulator` / `terminal-view` 真实 PTY 终端（需引入 GPL-3.0 模块并声明许可证）
- [ ] 集成 sora-editor 代码编辑器与语法高亮
- [ ] 模型列表自动拉取、连接测试、Token 统计
- [ ] 消息复制、重新生成、编辑重发、对话导出
- [ ] 图片/文件附件与多模态输入
- [ ] 工作区切换外部目录（SAF / MANAGE_EXTERNAL_STORAGE）

### v0.3 Linux 环境与 Agent 运行时
- [ ] PRoot / rootfs 一键安装（参照 AiCode `LinuxContainerEngine`、DSHA 启动契约）
- [ ] 在容器中部署 Node/Python/Git 与 CLI Agent（DeepSeek Harness / OpenCode / Claude Code / Codex）
- [ ] MCP 客户端（stdio + HTTP）
- [ ] 上下文压缩与记忆（参考 AndroidHarness / MeowCode）
- [ ] 内置浏览器面板与 Agent 浏览器工具（参考 antiGem / AiCode）

### v0.4 扩展与同步
- [ ] 插件系统与页面 SDK（参考 AiCode 插件架构）
- [ ] SSH / SFTP 远程工作区（参考 AiCode RemoteSshEngine）
- [ ] Operit2 式跨设备 CoreNode / Space 同步
- [ ] 液态玻璃（Backdrop）动效组件（参考 AndroidLiquidGlass）
- [ ] Git 面板与提交/差异视图

### v0.5 设备能力
- [ ] 无障碍自动化（参考 Taplet）
- [ ] Shizuku / Dhizuku 集成（特权命令、安装等）
- [ ] USB 设备工具（参考 MOFLASH）
- [ ] 定时任务、通知与后台保活
