<p align="center">
  <img src="app/src/main/res/drawable/ic_shkm_foreground.xml" width="96" alt="ShkmCode icon" />
  <h1 align="center">ShkmCode</h1>
  <p align="center">运行在 Android 上的 Pi 路线 AI 编程工作站<br/>PRoot Linux 容器 · 真实终端 · MCP + Codemode · Git · SSH · 逆向工具</p>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Platform-Android%208.0%2B-3DDC84?logo=android&logoColor=white" alt="Android 8.0+" />
  <img src="https://img.shields.io/badge/Kotlin-2.2-7F52FF?logo=kotlin&logoColor=white" alt="Kotlin" />
  <img src="https://img.shields.io/badge/UI-Jetpack%20Compose-4285F4?logo=jetpackcompose&logoColor=white" alt="Jetpack Compose" />
  <img src="https://img.shields.io/badge/APK-17MB%20(release)-success" alt="APK 17MB" />
  <img src="https://img.shields.io/badge/License-GPL--3.0-blue" alt="License GPL-3.0" />
</p>

---

## 简介

**ShkmCode** 是一个面向 Android 手机的 AI 编程工作站。它基于开源项目 [AiCode](https://github.com/jieapi/aicode) 的完整代码库作为底座，按照 [Pi（pi.dev）](https://pi.dev/) 的极简可扩展哲学重新调整：**Pi 是发动机 Agent，ShkmCode 是移动端宿主外壳**，容器、终端、编辑器、文件与 Git 管理、MCP、逆向工具、液态玻璃 UI 全部整合在一个 APK 中。

APK：`ShkmCode-v2.8.0-release.apk`（约 17MB，arm64-v8a，Android 13–17）

## 功能特性

### AI 与 Agent
- **Pi 路线极简内核**：无权限弹窗、无子代理、无计划模式、无内置待办、无后台终端工具；容器是隔离边界
  - 并行/隔离 → `Bash` + `tmux` 启动多个会话或 Pi 实例，或安装/编写 Pi 扩展与包
  - 待办 → 工作区 `TODO.md`
  - 计划 → 直接写在回复或方案文件中
  - 后台任务 → `Bash` 内 `tmux`
- **MCP + Codemode**：容器内 Pi CLI（`@earendil-works/pi-coding-agent`）提供 MCP 工具与 QuickJS Codemode 脚本；内置 Agent 保留 MCP 配置管理（`manageMcp`）
- **12 个主流供应商预设**：OpenAI、Anthropic、Google、DeepSeek、xAI、Qwen、Z.AI、Kimi、MiniMax、OpenRouter、**OpenCode Go**、**NVIDIA NIM**；支持自定义服务商与 `/models` 拉取模型
- **Codex 风格流星思考动画**：拖尾流星 + 头部光点 + 文字高光扫过 + 跳动三点，速度随思考档位从 `NONE 0.55×` 到 `MAX 3.4×` 递增

### 开发环境与工具链
- **PRoot Linux 容器**：内置 Alpine rootfs，支持 Debian / Ubuntu / Alpine 等镜像，虚拟 root 身份
- **环境安装菜单**（终端执行 `shkmcode`）：通用开发、Python、Node.js、**Pi 编码智能体**、**REA 逆向工具**、**内核与 C/C++ 编译**、Android/Kotlin、Flutter、Java、Go、Rust、PHP
- **真实终端**：Termux PTY，多标签、功能键行、字体/主题、长按选择复制、后台保活
- **代码编辑**：sora-editor + TextMate 语法高亮、文件树、搜索替换；聊天 Markdown 内置渲染与代码块高亮
- **Git**：提交时间线、分支/差异、凭据管理、GitHub 快速登录、克隆/储藏/推送
- **远程 SSH / SFTP 工作区**：sshj 终端、文件访问、端口转发、SFTP/FTP 同步
- **逆向工具 REA**：全局安装 `rea-agents`，支持 APK/JS/ELF/PE 分析与 MCP 接入 Pi
- **手机操控（无障碍服务，参考 DSH Go）**：`phone` 工具查看控件树、点击文字/坐标、输入文本、滑动、系统导航、启动应用；使用前必须在应用内确认免责声明，所有后果由使用者自行承担
- **宿主设备工具**：`Shizuku` 工具（adb 权限），以及 **`Root` 工具**（su 完整设备权限：读写 `/data`、`/system`、`/sdcard` 等，修改系统设置/环境、管理应用数据与账号；未 root 自动提示改用 Shizuku）
- **其他**：内置浏览器与 Agent 浏览器自动化、联网搜索/抓取、图像生成、技能、记忆、持久化会话与检查点、备份还原、MCP、插件系统、Token 统计

### UI
- **液态玻璃（Liquid Glass）+ 星空流星**：流动渐变光斑、120 颗闪烁星星、银河斜带、错峰流星（拖尾+光点）背景，玻璃顶栏/输入卡/弹层/侧栏/用户气泡/设置卡片/悬浮底栏
- **宽屏双栏**：平板/横屏默认左侧对话 + 右侧文件树（可拖动分隔条）；窄屏使用侧栏抽屉
- Material 3 · 深色/浅色主题 · 多套配色与自定义背景

## 安装与首次使用

1. 下载并安装 `ShkmCode-v2.8.0-release.apk`（Android 13–17，arm64-v8a）。
2. 打开应用，同意协议后进入「设置 → 供应商与模型」：
   - 选择或新增供应商，填写 API Key / Base URL / 模型（支持「拉取模型」自动发现）。
3. 首次进入「终端」会弹出容器初始化菜单：
   - 选「自动安装依赖」安装基础工具（bash/curl/ripgrep/git）；
   - 选「环境安装」按场景安装 Pi / REA / 内核编译 / Android SDK 等；
   - 以后随时可在终端执行 `shkmcode` 重新打开环境安装菜单。
4. 在终端安装并使用 Pi（MCP + Codemode）：
   ```sh
   # 环境安装菜单选择「Pi 编码智能体」，或：
   ~/.shkmcode/scripts/install-pi.sh
   cd ~/workspace/<项目>
   pi   # 首次输入 /login 配置模型
   ```
   Codemode 开关：在 `~/.pi/agent/settings.json` 加入 `{"defaultTools":["+codemode"]}`。
5. 安装 REA（逆向工具）：
   ```sh
   ~/.shkmcode/scripts/install-rea.sh   # 或环境安装菜单选择「REA 逆向工具」
   rea --version
   ```
   Pi 接入 REA MCP：`~/.pi/agent/mcp.json` 加入 `{"mcpServers":{"rea":{"command":"rea","args":["mcp"]}}}`。
6. 编译 APK / 内核：环境安装菜单分别选择「Kotlin / Android 开发」或「内核与 C/C++ 编译」，长构建建议使用 `tmux`。

## Windows 桌面端（windows/）

ShkmCode 同时提供 Windows 桌面端（Electron，`windows/` 目录），以本机 **Pi CLI**（`pi --mode rpc`）为 Agent 内核；界面参考 **Xiaomi MiMo Desktop / MiMo-Code**（暖白纸面、浅灰侧栏、三色标题栏、圆角输入卡片、右侧文件/终端栏），后端完全为 Pi：

- 流式对话（助手文本 / 思考折叠 / 工具调用卡片），支持追加 steer 与停止
- Pi 会话持久化（独立 `--session-id`）与侧栏「最近任务」历史回放、本地搜索
- 底部模型/思考等级切换（`set_model` / `set_thinking_level`）
- 插件页列出 Pi 扩展命令 / 提示词模板 / 技能（`get_commands`）
- 工作区文件浏览与文本编辑保存（Markdown 支持文档预览/编辑切换）；工作区内终端命令流式执行
- Pi 状态/配置目录/主题设置（MiMo 纸白 / Pi Dark / 跟随系统）与免责声明

前置：本机已安装 Pi CLI 并加入 PATH（`pi --version` 可用，模型配置沿用 `%USERPROFILE%\.pi\agent`）。  
构建/运行：`cd windows && npm install && npm start`；打包单文件便携 EXE：`npm run dist`（产物 `windows/dist-installer/ShkmCode-Setup-0.3.0-x64.exe`：单个安装器 EXE，约 115MB，一键安装后从快捷方式启动约 1–2 秒，类似小米桌面端）。详见 [windows/README.md](windows/README.md)。

## 构建

环境要求：JDK 17、Android SDK（platform 36 / build-tools 35.0.1+）、Gradle 8.14（wrapper 自带）。

```bash
export JAVA_HOME="/path/to/jdk-17"
# 单架构（arm64-v8a）release，约 17MB
./gradlew :app:assembleArmsoloRelease
# 通用包（arm64-v8a + x86_64）
./gradlew :app:assembleUniversalRelease
# x86_64 单架构
./gradlew :app:assembleX86soloRelease
```

产物：`app/build/outputs/apk/<flavor>/release/app-<flavor>-release.apk`

> 本地 release 签名由 `app/keystore.properties` 与 `app/keystore/` 提供（已 gitignore，不入库）；缺失时产出的包为未签名，需自行配置签名。

## 项目结构

```
app/                               Android 应用（Compose + Hilt + Room + KSP）
  src/main/java/com/aicode/
    feature/agent/                 Agent 工具循环、供应商适配、权限、容器、MCP
    feature/terminal/              终端会话与 Termux 终端 UI
    feature/editor/                sora-editor 编辑器
    feature/git/                   Git 面板
    feature/workspace/             工作区与文件访问
    feature/settings/              供应商/模型/设置/外观
    feature/plugin/                插件系统
    core/ui/LiquidGlass.kt         液态玻璃材质（背景、玻璃卡片、玻璃栏、高光）
  src/main/assets/
    shkmcode/                        容器初始化脚本、环境安装场景、内置脚本
    prompts/                       内置 Agent 提示词（Pi 路线）
    providers.json                 供应商预设
terminal-emulator/                 Termux 终端模拟器模块
terminal-view/                     Termux 终端视图模块
docs-site/docs/                    内置文档（同步进 APK，AI 可查阅）
website/                           官网演示
```

## 权限与安全说明

- **容器隔离**：AI 工具调用默认直接放行、不弹权限确认；PRoot 容器（虚拟 root）是隔离边界。容器文件位于应用私有目录，删除应用即清除。
- **Shizuku**：通过用户授权的 Shizuku 服务以 adb shell 身份执行宿主 Android 命令。
- **Root 工具**：通过 `su -c` 以 root 身份执行宿主命令。需要设备已 root（Magisk / KernelSU / APatch）并授权 su；未 root 时会返回提示，可改用 Shizuku。
- **凭据**：API Key、Git/SSH 凭据保存在应用私有存储（部分使用 Android Keystore 加密）；本仓库不包含任何真实密钥或签名文件。
- **网络**：所有模型请求直接发送至用户配置的供应商 Base URL；应用不内置中转服务器。

## 文档

- [文档索引（Pi 风格）](docs/README.md)
- [使用手册](docs/USER_GUIDE.md)
- [用户协议](docs/TERMS.md) / [隐私政策](docs/PRIVACY.md)
- [Pi 路线](docs/PI_ROUTE.md) / [PiKit 参考](docs/PIKIT_REFERENCE.md)

## 来源与命名

ShkmCode 以上游 [AiCode](https://github.com/jieapi/aicode)（GPL-3.0）为底座并参考 Pi / Termux / AndroidLiquidGlass 等开源项目，按 GPL-3.0 保留全部版权与来源声明。

为区分 ShkmCode 自有环境，v2.7.0 起将终端与容器内面向用户的命名从上游 `aicode` 重命名：

- 配置目录：`~/.shkmcode`（原 `~/.aicode`，首次启动自动迁移旧目录）
- 容器命令：`shkmcode`（原 `aicode`）
- 资产目录：`assets/shkmcode/`、`git-credential-shkmcode`
- 环境变量/提示词占位符：`SHKMCODE_*`（原 `AICODE_*`）
- 代码内部 Java 包名与插件 SDK 路径（`com.aicode.*`、`/__aicode/`、`window.aicode`）为兼容既有数据库与插件生态暂未改动，仅作内部标识，不代表上游品牌

上游 AiCode、Termux 等项目的版权、许可证与贡献仍在 `LICENSE`、`NOTICE`、`THIRD_PARTY_NOTICES.md` 与 README 致谢中明确标注。

## 许可证与致谢

本项目整体遵循 **GPL-3.0**（见 [LICENSE](LICENSE) 与 [NOTICE](NOTICE)）。

- [AiCode](https://github.com/jieapi/aicode)：底座代码库（GPL-3.0）
- [Termux](https://github.com/termux/termux-app)：`terminal-emulator` / `terminal-view` 终端组件（GPL-3.0）
- [Pi（pi.dev）](https://pi.dev/)：极简 Agent 设计哲学与容器内 CLI（MIT）
- [REA](https://github.com/morluto/rea)：逆向工程 CLI / MCP 工具
- [AndroidLiquidGlass](https://github.com/Kyant0/AndroidLiquidGlass)：液态玻璃视觉参考
- [PiKit](https://github.com/nekooy/PiKit)：Pi 路线 Android 设计参考（GPL-3.0，仅借鉴设计，未复制源码/运行时镜像）
- 其他参考：AndroidHarness、antiGem、DSHA、RikkaHub、Operit2、Taplet、Dhizuku、No-Root-Android-Flash-TooL、MeowCode、opencode、deepseek-harness、dsh-Go

## 更新记录

- **v2.8.0**：界面背景与风格对齐 Pi：默认主题改为 Pi 配色（浅色紫罗兰/蓝/绿 + 近白底，深色近黑底 + 紫罗兰强调/蓝色用户消息/绿色工具成功），全界面等宽字体（终端/编码器质感），用户消息改为 Pi 蓝色消息背景，星空/流星背景收敛为 Pi 风格的低饱和紫蓝绿光晕与星点；使用手册补充 Pi 视觉风格说明
- **v2.7.1**：修复 Git 页加载策略：整体 30s 超时兜底 + 只探测当前仓库/工作区根（不再逐个扫描子目录启动容器），不会再永久转圈；新增 Pi 文档风格的文档索引 `docs/README.md` 并同步完善使用手册；使用手册链接保持 `docs/USER_GUIDE.md`
- **v2.7.0**：修复 Git 页因初始 loading=true 与防重入判断叠加导致的永久转圈（默认 loading=false）；将容器配置目录/命令/资产从 `.aicode`/`aicode` 全面改为 ShkmCode 自有 `.shkmcode`/`shkmcode`（含 `/root/.shkmcode`、`shkmcode` 命令、`shkmcode` 资产目录、`SHKMCODE_*` 环境变量与提示词占位符、`git-credential-shkmcode`），并在 `ContainerInstaller` 启动时自动把旧 `filesDir/aicode` 迁移到 `filesDir/shkmcode`；开源来源与 GPL-3.0 归属继续保留在 LICENSE/NOTICE/README（详见「来源与命名」）；后续网站与文档站更新中
- **v2.6.0**：新增完整使用手册 `docs/USER_GUIDE.md`（并同步内置文档）；关于页/星标/用户协议/隐私政策链接全部改为 ShkmCode（GitHub），文案突出内置 Pi 引擎；`QUERY_ALL_PACKAGES` 权限修复手机操控找不到微信等应用（`open_app` 支持应用名称或包名）；权限页新增通知权限申请，存储/通知/悬浮窗/无障碍/Shizuku/Root 说明完善；Git 改为严格依赖终端基础环境（不自动安装，未就绪显示引导与刷新按钮）；Pi/REA 场景提升优先级并在 `/root/.shkmcode/bin` 写入 `pi`/`rea` 全局启动脚本
- **v2.5.0**：侧栏文件页标题/标签随当前项目名实时更新并切换项目自动刷新文件树；Git 页修复未就绪时永久卡加载（无法打开）问题，点初始化/克隆自动准备容器并确保 git 已安装；移除「扩展与插件」Beta 标记；新增**手机操控**（参考 DSH Go）：无障碍服务 + `phone` 工具（dump/tap_text/tap_desc/tap_id/tap_xy/swipe/input_text/back/home/recents/open_app/list_apps），设置→应用权限内展示免责声明（使用后果自负）
- **v2.4.2**：全新应用图标（深空渐变 + 星点流星背景 + 玻璃终端窗口 + 渐变 `>_` 提示符与星芒，支持圆形/主题图标 monochrome），移除旧 AiCode 遗留 webp 图标
- **v2.4.1**：修复容器脚本 `provision.sh` / `env-common.sh` / `pi.sh` 因 Windows CRLF 行尾导致终端报 `syntax error: unexpected word (expecting do)` / `: not found`，初始化菜单与基础包安装恢复；提取脚本时强制把 CRLF 规整为 LF（运行时兜底）；终端启动前对 `provision.sh` 做 `sh -n` 语法校验；侧栏抽屉清除 ModalDrawerSheet 重复状态栏内边距修复顶部显示问题；终端容器镜像解压/基础安装提示文案优化
- **v2.4.0**：支持 **Android 13（API 33）– Android 17（API 37）**（targetSdk 36，manifest `maxSdkVersion=37` 排除未发布的 Android 18）；Android 11+ 存储改用 `MANAGE_EXTERNAL_STORAGE` 引导授权；扇出侧栏宽度自适应窗口并收紧内边距修复显示不全；终端底部按键栏适配导航栏/IME 并新增 HOME/END/PGUP/PGDN/PASTE 与更大触控区；Git 页自动初始化容器并缺 git 时自动安装，返回页面自动刷新，修复无法初始化；插件 UI 去除子代理能力展示并对齐「扩展与插件」命名；星空流星背景按设备低内存/屏幕面积自适应数量与帧率并循环播放
- **v2.3.0**：参考 PiKit 进一步优化移动端体验；液态玻璃背景升级为**星空 + 流星雨**（120 颗闪烁星星、亮星十字星芒、银河斜带、5 颗错峰流星拖尾/光点，帧时钟绘制不触发重组，浅色/深色自适应）；新增 `docs/PIKIT_REFERENCE.md` 记录可借鉴方向（Pi RPC、Work/Chat 双模式、模型目录/思考档位同步）
- **v2.2.0**：宽屏左对话右文件布局；REA 全局场景与文档；内核/C++ 编译场景；Root 工具；精简供应商并新增 OpenCode Go / NVIDIA NIM；隐藏默认模型；去除防误触入口；Codex 流星思考动画（速度随思考档位）
- **v2.1.0**：供应商对齐 Pi 大品牌；精简供应商 DIY 面板/子代理设置/Fast 模式；会话与文件显示修复；思考圆环动画；液态玻璃优化（透明设置背景、dense 侧栏）
- **v2.0.0**：切换 Pi 路线（无权限弹窗/无子代理/无计划模式/无内置待办/无后台终端工具，Bash + tmux、TODO.md、MCP + Codemode 文档）
- **v1.3.0**：Pi CLI 容器安装场景与文档（MCP + Codemode + tmux）；液态玻璃扩展到抽屉/欢迎入口/用户气泡
- **v1.2.0**：液态玻璃 UI 初版（流动背景、玻璃顶栏/输入卡/弹层/设置卡片/悬浮底栏）
- **v1.1.0**：三种权限模式（已于 v2.0.0 按 Pi 路线移除）
- **v1.0.x**：以 AiCode 完整底座切换 ShkmCode 品牌并清理上游遗留链接
