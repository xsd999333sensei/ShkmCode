# ShkmCode Pi 路线说明（v2.0.0）

参考 Pi（https://pi.dev/）的极简内核与可扩展哲学调整 ShkmCode：

| Pi 设计取舍 | ShkmCode 对应调整 |
|---|---|
| MCP + Codemode | 容器内 Pi CLI 提供（`shkmcode` 菜单「Pi 编码智能体」/ `~/.shkmcode/scripts/install-pi.sh`；`~/.pi/agent/settings.json` 加 `{"defaultTools":["+codemode"]}`）；内置 Agent 保留 MCP（`manageMcp`） |
| 无子代理 | 不注册 `task` / `messageParent`；用 `Bash` + `tmux` 启动多个 Pi 实例，或安装/编写 Pi 扩展与包 |
| 无权限弹窗 | 权限策略引擎全部直接放行；删除输入栏权限模式选择器；隐藏设置中「工具授权」页；容器隔离作为边界 |
| 无计划模式 | 不注册 `planMode`；计划写在回复 / `TODO.md` / 方案文件中 |
| 无内置待办 | 不注册 `todo`；改用工作区 `TODO.md` |
| 无后台 bash | 不注册后台 `terminal` 工具；用 `Bash` 内 `tmux` 管理长时/后台/常驻会话（Pi 场景自动安装 tmux） |

## 保留能力
- 文件读写/编辑/搜索、`Bash`、Shizuku 宿主调试、MCP 配置管理（`manageMcp`）、联网搜索/抓取、内置浏览器、图像生成、技能、记忆、Goal
- PRoot Linux 容器、真实 PTY 终端、sora-editor 编辑器、Git 面板、SSH 远程、插件系统、备份与设置
- 液态玻璃 UI（流动背景、玻璃顶栏/输入卡/弹层/侧栏/用户气泡/设置卡片/悬浮底栏）

## 与 Pi CLI 配合
- 在 ShkmCode 终端运行 `pi` 使用 Pi 的 MCP + Codemode + 扩展 + Pi 包；`Bash` 工具内可用 `pi -p "..."` 非交互调用
- 文档：`~/.shkmcode/docs/guide/pi.md`
