# ShkmCode for Windows（DeepSeek Harness 官方 UI 底座）

按“Windows 使用 DeepSeek Harness 的 UI 界面等写，重写”的要求，Windows 端已完全切换为：

**官方开源 DeepSeek Harness（`deepseek-ai/deepseek-harness`，MIT）桌面端完整 UI + 运行时**

不再使用之前的自研 Electron 界面，也不再使用 MiMo-Code TUI 外壳。当前安装包直接运行官方
DeepSeek Harness 桌面端（版本 `0.3.0-rc.4`），仅将主程序重命名为 `ShkmCode.exe` 并用 NSIS
重新封装为 ShkmCode 单文件安装器；完整保留官方界面、侧栏工作区/会话、插件、插件市场、
自动化任务、上下文洞察、模型/权限选择、终端、浏览器等全部能力。

> 后续按计划再把后端/界面改造为 Pi。

## 功能（全部来自官方 DeepSeek Harness UI）

- **完整官方界面**：左侧会话/工作区栏、插件、插件市场、自动化任务、上下文洞察、更多；中间对话区与底部输入框（模式、完全权限、模型、思考档位）
- **官方运行时**：内置 Host、插件系统、Python/Node/pnpm 运行时、Office/LibreOffice 能力等
- **官方桌面壳**：窗口菜单、托盘、快捷键、自动更新检查、浏览器/内嵌视图等
- **工作区/会话**：沿用 `%USERPROFILE%\.dsh` 与 `%APPDATA%\DeepSeek Harness` 中的现有配置、登录与会话数据
- **单文件安装器**：NSIS 安装器 `ShkmCode-Setup-0.5.0-x64.exe`，安装到 `%LOCALAPPDATA%\Programs\ShkmCode`，创建桌面与开始菜单快捷方式

## 目录结构

- `installer/ShkmCode.nsi`：NSIS 安装器脚本（安装/卸载/快捷方式/注册表）
- `scripts/fetch-dsh.ps1`：准备官方 DeepSeek Harness 底座：优先复制本机已安装的 `%LOCALAPPDATA%\Programs\DeepSeek Harness`，未安装则下载官方安装包静默安装后复制，并将主程序重命名为 `ShkmCode.exe`
- `scripts/build-installer.ps1`：调用 `makensis` 生成单文件安装器
- `dsh-app/`：官方 DeepSeek Harness 完整程序目录（约 1.2GB，`.gitignore` 忽略，不提交仓库；安装包内已包含）
- `dist-installer/`：安装器产物（`.gitignore` 忽略）
- `DSH_LICENSE.txt`、`THIRD_PARTY_NOTICES.md`：官方 MIT 许可与第三方声明

## 准备与打包

```powershell
cd windows
powershell -ExecutionPolicy Bypass -File scripts/fetch-dsh.ps1
powershell -ExecutionPolicy Bypass -File scripts/build-installer.ps1
```

产物：`windows/dist-installer/ShkmCode-Setup-0.5.0-x64.exe`（约 271MB，单个 NSIS 安装器 EXE）。

> 说明：官方 DeepSeek Harness 桌面端本身冷启动需要加载 Host 与插件（本机实测约 15–25 秒），
> 这是官方发行版行为；后续改造 Pi/精简插件时可优化。未配置代码签名，SmartScreen 可能提示未知发布者。

## 卸载

使用桌面/开始菜单中的「卸载 ShkmCode」，或 `%LOCALAPPDATA%\Programs\ShkmCode\Uninstall ShkmCode.exe`。
