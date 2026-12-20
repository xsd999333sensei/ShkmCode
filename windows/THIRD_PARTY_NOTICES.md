# Third-Party Notices

## MiMo-Code

- Source: https://github.com/XiaomiMiMo/MiMo-Code
- Version: v0.1.18 (official Windows x64 release binary, embedded as `mimo.exe`)
- License: MIT (`resources/MIMOCODE_LICENSE`)
- Copyright: Copyright (c) 2026 MiMo Code, Xiaomi Corporation; Copyright (c) 2025 opencode

ShkmCode Windows 端当前以官方开源 MiMo-Code TUI 作为底座运行；后续再按计划接入 Pi。

## xterm.js / @xterm/addon-fit

- Source: https://github.com/xtermjs/xterm.js
- License: MIT
- 文件位于 `renderer/vendor/`，用于在 Electron 中承载 MiMo-Code TUI。

## node-pty

- Source: https://github.com/microsoft/node-pty
- License: MIT
- 用于在 Windows 上通过 ConPTY 驱动官方 MiMo-Code 终端界面。

## Electron / electron-builder

- Electron: MIT
- electron-builder: MIT
