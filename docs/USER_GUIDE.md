# ShkmCode 使用手册

ShkmCode 是运行在 Android 手机上的可扩展 AI 编程工作站：**内置 Pi 引擎（MCP + Codemode）**、PRoot Linux 容器、真实终端、代码编辑器、Git、MCP、REA 逆向工具、手机操控与液态玻璃 UI。

> 文档索引见 [docs/README.md](README.md)；与其他 Pi 风格文档一起，按「开始使用 / 自定义 / 自动化与嵌入 / 参考 / 安全」组织。

## Start using ShkmCode

- 安装 APK → 同意协议 → 配置模型供应商
- 进入终端完成镜像解压与基础环境安装
- 在终端运行 `shkmcode` 打开环境安装菜单（Pi 为第 1 项）
- 使用对话、文件、终端、Git 与手机操控

下文覆盖安装、权限、容器环境、Pi、Git、手机操控与常见问题。

> 代码仓库：https://github.com/xsd999333sensei/ShkmCode

---

## 1. 安装与首次启动

1. 下载 `ShkmCode-vX.Y.Z-release.apk`（要求 Android 13 及以上，支持到 Android 17；64 位 arm64-v8a）。
2. 安装后首次打开会显示用户协议/隐私政策（见 `docs/TERMS.md`、`docs/PRIVACY.md`），同意后进入主界面。
3. 主界面分为：**对话**、**文件**、**终端**、**设置**；宽屏（平板/横屏）为左对话 + 右文件双栏。

## 2. 权限与免责声明（重要）

设置 → **应用权限** 集中管理权限：

| 权限 | 用途 | 申请方式 |
|---|---|---|
| 所有文件访问权限（MANAGE_EXTERNAL_STORAGE） | 读写外部工作区/手机文件 | 点击「存储空间」跳转系统授权页（Android 11+） |
| 通知权限（Android 13+） | 后台保活、Agent 完成与实时通知 | 点击「通知权限」弹出系统弹窗；被拒后跳转应用通知设置 |
| 显示在其他应用上层（悬浮窗） | 插件悬浮页面、悬浮窗 | 点击「显示在其他应用上层」跳转系统授权 |
| 忽略电池优化 / 自启动 | 终端与容器后台保活 | 点击对应项跳转系统设置 |
| 安装未知应用 | 安装 APK 更新/插件 | 点击「安装未知应用」跳转系统设置 |
| Shizuku | 用 adb shell 身份执行宿主命令 | 安装并启动 Shizuku 后授予本应用权限 |
| **手机操控（无障碍）** | 查看界面控件、点击/输入/滑动/启动应用 | 见下文免责声明，阅读同意后跳转系统无障碍设置 |
| Root（su） | 可选：`Root` 工具执行宿主 root 命令 | 设备已 root（Magisk/KernelSU/APatch）并授权 su |

### 手机操控（无障碍）免责声明

本功能通过 Android 无障碍服务模拟点击、输入、滑动、系统导航及启动应用，可操控本机其他应用与界面。启用前请确认：你已获得设备使用与相关应用操作授权；使用过程遵守当地法律法规与平台规则，不得用于侵犯他人隐私、绕过安全验证、欺诈或其他非法用途；AI 自动操作可能因误识别导致误点击、误输入或数据变更，请自行评估风险。**启用后因使用本功能（包括 AI 自动操控）产生的一切后果由使用者自行承担，开发者不承担任何直接或间接责任。**

应用内「设置 → 应用权限 → 手机操控（无障碍）」会再次展示该声明；点击「我已阅读并知晓，前往开启」后，在系统无障碍列表开启 **ShkmCode 手机操控**。

> 为什么打开微信找不到软件？  
> Android 11+ 限制应用可见性。ShkmCode 已声明 `QUERY_ALL_PACKAGES` 权限，`phone` 工具的 `list_apps` 可列出所有启动器应用，`open_app` 支持 **应用名称（如 微信）或包名（com.tencent.mm）**。若仍找不到：确认微信已安装、有启动器入口，并检查是否被系统「权限管理/隐私」限制了应用列表查询；也可以在应用权限中确认相关权限已允许。

## 3. 内置容器与终端环境

首次进入「终端」会解压内置 Alpine Linux 镜像（几秒到几十秒），完成后自动显示**容器初始化菜单**：

1. **自动安装依赖（推荐）**：安装 bash/curl/ripgrep/git 等基础工具
2. **环境安装**：按场景选择安装（顺序：**Pi 编码智能体**、通用开发、Python、Node.js、**REA 逆向工具**、内核/C++ 编译、Android/Kotlin、Flutter、Java、Go、Rust、PHP、仅基础工具）
3. 手动安装（不再提示） 4. 退出

以后随时在终端运行 `shkmcode` 可重新打开环境安装菜单。

### 常用场景

- **Pi 编码智能体（内置）**：安装 Node.js + `@earendil-works/pi-coding-agent`，并在 `/root/.shkmcode/bin/pi` 写入启动脚本，新开终端直接运行 `pi` 即可（`/login` 登录模型或配 API Key）
- **REA 逆向工具**：安装 `rea-agents`，全局 `rea` 命令；可接入 Pi MCP
- **内核 / C/C++ 编译**：GCC/Clang、Make/CMake、Bison/Flex、OpenSSL、ELF 工具等
- **Android / Kotlin 开发**：JDK + Android SDK/build-tools，用于编译 APK（建议 Debian/Ubuntu 镜像）

## 4. Pi 编码智能体（内置引擎）

- 安装：终端运行 `shkmcode` → 选择第 1 项 **Pi 编码智能体**（或执行 `~/.shkmcode/scripts/install-pi.sh`）
- 启动：终端执行 `pi`；首次输入 `/login` 配置模型
- 配置目录：`~/.pi/agent/settings.json`、`~/.pi/agent/mcp.json`
- 启用 Codemode：`~/.pi/agent/settings.json` 写入 `{"defaultTools":["+codemode"]}`，或 `pi --tools +codemode`
- MCP 配置示例：
  ```json
  {
    "mcpServers": {
      "rea": { "command": "rea", "args": ["mcp"] }
    }
  }
  ```
- Pi 设计取舍：无内置子代理、无权限弹窗、无计划模式、无内置待办、无后台 Bash；需要时用 `tmux`、扩展、Pi 包与 `TODO.md` 替代。详见 `docs/guide/pi.md`。

## 5. Git 使用说明

**Git 依赖终端基础环境**：容器里必须先通过终端初始化菜单安装基础环境（含 git 基础工具），未安装环境时 Git 页会提示并显示「已安装环境，刷新」，不会自动联网安装。

步骤：
1. 进入「终端」完成镜像解压 → 选择「1. 自动安装依赖」（安装 bash/curl/ripgrep/git）。
2. 返回「Git」页，点击刷新/初始化仓库即可正常使用。
3. 其余操作（提交、分支、差异、远程、凭据）在 Git 页进行。

## 6. Pi 风格界面

- 默认主题为 Pi 配色：浅色近白底 + 紫罗兰/蓝/绿强调，深色近黑底 + 紫罗兰强调、蓝色用户消息、绿色工具成功
- 全界面使用等宽字体，贴近 Pi 终端/编码器质感
- 背景为低饱和紫蓝绿液态光晕 + 星空与循环流星（按设备性能自适应数量，系统关闭动画时仅保留静态星空）
- 其他配色仍可在「设置 → 外观」切换（Pi 默认 / 咖啡 / 石墨 / 森林）

## 7. 文件、编辑器与手机操控

- **文件**：侧栏/右栏文件树标题随当前项目名更新，切换工作区自动刷新；支持预览/编辑/新建/上传/复制/剪切/重命名/删除。
- **编辑器**：sora-editor，支持语法高亮、查找替换、Git 差异跳转。
- **手机操控（`phone` 工具）**：`dump` 查看界面、`tap_text`/`tap_desc`/`tap_id`/`tap_xy` 点击、`swipe` 滑动、`input_text` 输入、`back`/`home`/`recents` 导航、`open_app` 启动应用、`list_apps` 应用列表。详细见 `docs/guide/phone-control.md`。

## 8. 常见问题

- **终端报 `provision.sh: not found` / 语法错误**：旧版本 CRLF 行尾问题已在 v2.4.1 修复；覆盖安装后彻底重启 App（会重新提取脚本）。仍异常可进入终端手动执行 `shkmcode`。
- **Git 无法初始化/一直转圈**：先按第 5 节完成终端基础环境安装；页面会显示未就绪提示并提供刷新按钮。
- **找不到应用（微信等）**：确认应用已安装且有桌面图标；ShkmCode 已声明 `QUERY_ALL_PACKAGES`，可用 `phone` 的 `list_apps` 检查，再用 `open_app` 传应用名（如 微信）或包名。
- **APK 包体**：release 约 17MB（R8 + 资源压缩 + dex 压缩 + arm64/x86_64 双 64 位 ABI）。
- **升级/重置**：覆盖安装保留数据；终端「重置容器」会清除容器内安装的工具与 SDK。
