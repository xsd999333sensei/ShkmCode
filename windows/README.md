# ShkmCode for Windows（MiMo-Code 官方开源底座）

按“全部重启写、先全部使用小米模型桌面端开源、先照着官方写，后面再改 Pi”的要求，Windows 端已完全重写为：

**Electron 外壳 + xterm.js + node-pty + 官方开源 `XiaomiMiMo/MiMo-Code` v0.1.18 Windows 二进制（`mimo.exe`）**

界面就是官方 MiMo-Code 完整 TUI（会话、模型与供应商登录、主题、插件、MCP、技能、记忆、任务等全部由官方二进制提供），没有自定义仿制 UI；后续再把后端切换为 Pi。

## 功能

- **官方 MiMo-Code TUI**：直接运行官方 v0.1.18 发行版 `mimo.exe`，完整保留官方界面、配色（`#0a0a0a` + `#FF6A00` 橙）、快捷键与交互
- **工作目录**：标题栏显示当前工作目录，点击可切换目录并重启 MiMo-Code；也可点「重启」重新启动
- **终端承载**：xterm.js + node-pty（Windows ConPTY），支持窗口缩放自适应、滚动回看、鼠标事件、中文/UTF-8 渲染
- **复制粘贴**：`Ctrl+Shift+C` 复制选中内容、`Ctrl+Shift+V` 粘贴、`Ctrl+Shift+A` 全选（右键选择也受支持）
- **窗口**：无边框三色圆点标题栏（关闭 / 最小化 / 最大化），单实例锁，窗口关闭自动结束 `mimo.exe`
- **单文件安装器**：NSIS 一键安装 EXE，安装后从快捷方式启动约 1–2 秒
- 本地记忆上次工作目录（localStorage）

## 前置与文件

官方 `mimo.exe`（约 130MB）来自：
`https://github.com/XiaomiMiMo/MiMo-Code/releases/download/v0.1.18/mimocode-windows-x64.zip`

仓库不直接提交 130MB 二进制（`.gitignore` 忽略 `resources/mimo.exe`），拉取源码后执行一次：

```powershell
cd windows
powershell -ExecutionPolicy Bypass -File scripts/fetch-mimo.ps1
```

（本机已有 `resources/mimo.exe` 时脚本会跳过下载。）

## 开发运行

```bash
cd windows
npm install
npm start
```

## 打包（单文件安装器）

```bash
cd windows
npm install
npm run dist
```

产物：`windows/dist-installer/ShkmCode-Setup-0.4.0-x64.exe`（单个 NSIS 安装器 EXE，一键安装到当前用户目录并创建桌面/开始菜单快捷方式）。

> 未配置代码签名，SmartScreen 可能提示未知发布者，选择「更多信息 → 仍要运行」即可。

## 架构说明

- `main.js`：Electron 主进程 —— 创建无边框窗口；通过 `node-pty` 在指定工作目录启动官方 `mimo.exe`；转发 PTY 输入输出与窗口缩放；选择目录、窗口控制、单实例锁
- `preload.js`：`contextBridge` 暴露受限 API（PTY、目录选择、窗口控制）
- `renderer/`：xterm.js 终端页面 + 细窄标题栏（品牌 / 工作目录 / 重启）；`renderer/vendor/` 内置 xterm.js、addon-fit 与 CSS
- `resources/mimo.exe`：官方 MiMo-Code v0.1.18 Windows x64 二进制（MIT，见 `resources/MIMOCODE_LICENSE`）
- `resources/MIMOCODE_LICENSE`、`THIRD_PARTY_NOTICES.md`：上游许可与第三方声明
- `scripts/fetch-mimo.ps1`：下载/解压官方二进制；`scripts/make-icon.ps1`：生成应用图标

## 后续（Pi）

当前阶段按官方开源 MiMo-Code 原样运行；下一步再把 `main.js` 中启动 `mimo.exe` 的 PTY 目标替换/桥接为 Pi，并按需调整 UI。旧的 v0.3.0 自研仿 MiMo 桌面 UI 已从 `windows/` 移除（保留在 Git 历史 `5dfd122`）。
