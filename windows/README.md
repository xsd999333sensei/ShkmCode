# ShkmCode for Windows（DeepSeek Harness UI + Pi 后端）

Windows 端使用官方开源 **DeepSeek Harness** 桌面端完整 UI/框架（MIT，`0.3.0-rc.4`），
**只替换需要连接模型/Agent 的部分为 Pi**：

```
ShkmCode.exe（C# 启动器）
  ├─ 启动 bridge/server.js（用 DSH 自带 Node 运行，127.0.0.1:17321）
  │    └─ 调用 pi-runtime/pi-coding-agent：pi --mode rpc --session-id <id>
  ├─ 运行 bridge/ensure-config.js：在 ~/.dsh 写入 pi-local provider 并设为默认模型
  └─ 启动 dsh-app/DeepSeek Harness.exe（官方完整 UI）
```

DeepSeek Harness 的界面、侧栏、会话、插件、插件市场、自动化任务、上下文洞察、设置等全部保留；
模型请求通过自定义 OpenAI 兼容 provider `pi-local` 转发给 Pi，由 Pi 执行真实的 Agent 循环与工具调用。

## 工作方式

- **界面/框架**：官方 DeepSeek Harness 桌面端（`dsh-app/`，未修改 UI 代码）
- **Pi 接入**：
  - `bridge/server.js` 暴露 `GET /v1/models`、`POST /v1/chat/completions`（支持 SSE 流式），
    解析 DSH 请求中的真实用户消息（过滤 `<system-reminder>` 等上下文注入）与工作目录；
    会话标题生成请求由桥接本地生成短标题；主对话请求以 `pi --mode rpc --session-id <hash>`
    调用 Pi（会话目录 `%LOCALAPPDATA%\ShkmCode\pi-sessions`），把 Pi 的 `text_delta` 实时转发为
    OpenAI 流式分片，结束后返回 usage 与 `[DONE]`。
  - `bridge/ensure-config.js` 每次启动前运行：在 `~/.dsh/cordis.patch.yml` 添加
    `@deepseek-ai/dsh-llm-pi-ai/provider` 的 `pi-local` 路由（`baseURL: http://127.0.0.1:17321/v1`），
    在 `~/.dsh/profiles/desktop/cordis.patch.yml` 把默认模型设为 `pi-local/pi`；首次修改前保存
    `.shkmcode.bak` 备份。
  - `launcher/ShkmCode.cs`：启动桥接（等待 17321 端口就绪）→ 启动 DSH → DSH 退出时结束桥接。
- **Pi 运行时**：安装包内置 `pi-runtime/pi-coding-agent`（v1.10.0，MIT）；模型登录/供应商配置沿用
  `%USERPROFILE%\.pi\agent`（与 Pi CLI 共用）。DSH 自带 Node 24 运行桥接与 Pi。
- **工作区**：Pi 使用 DSH 请求里系统提示的 `Current working directory`；无法识别时回退用户主目录。
- **已知边界**：当前桥接只把 Pi 的最终/流式文本映射给 DSH，DSH 界面不显示 Pi 的工具调用卡片；
  DSH 自带工具不会被执行（Pi 自己执行工具）。DSH 的插件/设置/会话管理等非模型功能保持原样。

## 目录结构

- `launcher/ShkmCode.cs`：C# 启动器源码（编译为 `payload/ShkmCode.exe`）
- `bridge/server.js`：Pi ↔ DSH 的 OpenAI 兼容桥接服务
- `bridge/ensure-config.js`：写入/修复 DSH 的 Pi provider 配置
- `installer/ShkmCode.nsi`：NSIS 安装器脚本（安装到 `%LOCALAPPDATA%\Programs\ShkmCode`）
- `scripts/fetch-dsh.ps1`：准备 `payload/`（复制官方 DSH、桥接脚本、Pi 运行时并编译启动器）
- `scripts/build-installer.ps1`：调用 `makensis` 生成单文件安装器
- `payload/`：打包载荷（约 1.4GB，`.gitignore` 忽略）
- `dist-installer/`：安装器产物（`.gitignore` 忽略）
- `DSH_LICENSE.txt`、`THIRD_PARTY_NOTICES.md`：许可与第三方声明

## 准备与打包

```powershell
cd windows
powershell -ExecutionPolicy Bypass -File scripts/fetch-dsh.ps1
powershell -ExecutionPolicy Bypass -File scripts/build-installer.ps1
```

产物：`windows/dist-installer/ShkmCode-Setup-0.6.0-x64.exe`（单文件 NSIS 安装器，约 420MB）。

## 使用说明

- 双击安装器安装到 `%LOCALAPPDATA%\Programs\ShkmCode`，桌面/开始菜单快捷方式为 `ShkmCode`
- 首次启动会通过 `ensure-config.js` 把 DSH 桌面 profile 默认模型切为 `Pi Agent`（`pi-local/pi`）；
  在 DSH 设置 → 模型中也可以看到 `Pi Agent`
- Pi 的模型/供应商登录在 `%USERPROFILE%\.pi\agent` 配置（与 `pi` CLI 共用）
- 日志：`%LOCALAPPDATA%\ShkmCode\pi-bridge.log`；Pi 会话：`%LOCALAPPDATA%\ShkmCode\pi-sessions`
- 卸载：`%LOCALAPPDATA%\Programs\ShkmCode\Uninstall ShkmCode.exe`
