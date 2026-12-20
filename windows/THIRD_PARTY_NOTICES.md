# Third-Party Notices

## DeepSeek Harness (dsh)

- Source: https://github.com/deepseek-ai/deepseek-harness
- Version: 0.3.0-rc.4 (official Windows x64 desktop build, MIT)
- License: MIT (`DSH_LICENSE.txt`)
- Copyright: DeepSeek AI / Hangzhou DeepSeek Artificial Intelligence Co., Ltd.

Windows 端保留官方 DeepSeek Harness 完整 UI/框架/插件系统，仅通过自定义 provider（`pi-local`）
将模型与 Agent 调用切换到本机 Pi。

## Pi coding agent (@earendil-works/pi-coding-agent)

- Source: https://github.com/earendil-works/pi / https://pi.dev
- Version: 1.10.0
- License: MIT
- 随安装包打包在 `pi-runtime/pi-coding-agent/`，由 `bridge/server.js` 通过
  `pi --mode rpc --session-id <id>` 调用，执行模型/工具循环。

## ShkmCode Pi Bridge / Launcher

- `bridge/server.js`、`bridge/ensure-config.js`：ShkmCode 自有代码，GPL-3.0（与仓库一致）
- `launcher/ShkmCode.cs`：ShkmCode 自有启动器，GPL-3.0

## Electron / Chromium / 其他依赖

官方 DeepSeek Harness 发行包内已包含 Electron、Chromium 及依赖的许可文件
（`LICENSE.electron.txt`、`LICENSES.chromium.html`、`THIRD_PARTY_NOTICES.md` 等），
安装目录中一并保留。
