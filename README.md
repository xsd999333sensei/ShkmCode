# ShkmCode

运行在 Android 手机上的 AI 编程工作站 APK。**基于开源项目 [AiCode](https://github.com/jieapi/aicode) 完整代码库作为底座**（保留其全部成熟能力），按 ShkmCode 品牌重新打包，后续继续融合同工作区其他项目的优点。

## 已包含的能力（继承自 AiCode 底座）

- **AI Agent**：多轮对话、工具调用循环、Plan/Build/Auto 模式、子代理、目标（Goal）自主运行、技能（Skills）、记忆、Todo、问询、检查点与回滚
- **多服务商**：Anthropic / OpenAI / Gemini / DeepSeek / OpenRouter / Ollama 等适配，模型管理、Token 统计、代理设置、用量趋势图
- **PRoot Linux 容器**：内置 Alpine rootfs、proot 全套（`libproot.so` 等），一键初始化 Debian / Ubuntu / Alpine 等容器镜像，容器内可运行 Node / Python / Git 等工具链
- **真实终端**：Termux `terminal-emulator` / `terminal-view` PTY 终端，多标签、功能键、字体与主题设置、后台保活
- **代码编辑**：sora-editor 语法高亮编辑器、TextMate 语法资源、查找替换、文件树
- **Git**：状态 / 提交时间线 / 分支 / 差异 / 凭据管理，GitHub 等远程操作
- **工作区**：应用私有工作区 + 外部本地目录，DocumentsProvider，SFTP / FTP 远程同步
- **远程 SSH**：sshj 引擎、远程终端、SFTP 文件访问、端口转发
- **MCP 与插件系统**：本地 stdio / 远程 HTTP MCP Server，插件 SDK、页面槽位、系统浮层、插件商店索引
- **浏览器**：内置多标签 WebView 浏览器与 Agent 浏览器自动化工具
- **其他**：Shizuku 支持、凭据保险箱（Keystore）、备份恢复、日志、保活、新手引导、插件与官方文档（`~/.aicode/docs`）
- **按 ABI 拆包**：universal / armsolo / x86solo 三个 flavor

## 本次改动（相对 AiCode 底座）

- 应用名改为 **ShkmCode**，包名 `com.shkmcode.app`，版本 `2.2.0`
- 新图标（自适应图标 + 启动页沿用）
- 中文 / 英文界面中的 "AiCode" 品牌文案替换为 "ShkmCode"
- 提示词资产与系统文档同步品牌为 ShkmCode（内部路径 `~/.aicode` 保持不变以保证兼容）；设置中隐藏 AiCode 赞助入口；使用手册入口标注为「AiCode 文档」
- 清理品牌链接：关于页标注「AiCode 上游仓库」、Star 提示改为支持上游 AiCode 原作者、默认关闭在线更新并禁用指向 AiCode Release 的检查（避免下载到不同包名的安装包）、MCP / LSP 客户端标识改为 ShkmCode
- 本地签名密钥配置：`app/keystore.properties` + `app/keystore/shkmcode-release.jks`（已 gitignore）
- 保留 `LICENSE`（GPL-3.0）与 `NOTICE`，补充 `THIRD_PARTY_NOTICES.md`

> 内部 Java 包名仍为 `com.aicode.*`（避免大规模重命名破坏插件、数据库迁移、AIDL 与容器路径），仅 `applicationId` 变更。

## 构建

```bash
cd D:/ruker/ShkmCode
export JAVA_HOME="/c/Program Files/Microsoft/jdk-17.0.20.101-hotspot"
# 单架构（arm64）release，约 17MB
./gradlew :app:assembleArmsoloRelease
# 通用包（arm64 + x86_64）
./gradlew :app:assembleUniversalRelease
```

产物：`app/build/outputs/apk/armsolo/release/app-armsolo-release.apk`

## v2.2.0 优化

- **去除防误触**：移除顶栏工作台菜单中的「防误触（触控锁）」入口
- **宽屏双栏布局**：平板/横屏下默认「左侧对话 + 右侧文件树」双栏（可拖动分隔条），窄屏仍用侧栏抽屉文件 Tab
- **终端与编译环境**：新增「内核与 C/C++ 编译」场景（GCC/Clang/Make/Bison/Flex/OpenSSL/ELF/kmod/cpio 等），配合已有 Android/Kotlin 场景用于编译 APK、内核；补充内核编译文档与 tmux 长构建建议
- **REA 全局集成**：新增「REA 逆向工具」场景与 `~/.aicode/scripts/install-rea.sh`，全局安装 `rea-agents`（把 npm 全局 bin 写入 shell profile），文档 `docs/guide/rea.md` 说明 CLI 用法与 Pi MCP 接入（`{"mcpServers":{"rea":{"command":"rea","args":["mcp"]}}}`）
- **供应商精简**：只保留大品牌预设：OpenAI、Anthropic、Google、DeepSeek、xAI、Qwen、Z.AI、Kimi、MiniMax、OpenRouter，并新增 **OpenCode Go** 与 **NVIDIA NIM** 预设
- **去除默认模型**：设置中隐藏「默认模型」入口
- **Shizuku + Root 权限**：保留 Shizuku 工具，新增 `Root` 工具（`su` 执行宿主命令，设备完整权限：读写全部设备文件含 /data、/system、/sdcard，修改系统设置/环境、管理应用与账号数据；未 root 提示改用 Shizuku）
- **Codex 风格流星思考动画**：`ThinkingBubble` 与实时思考折叠行改为「流星拖尾 + 光点头部 + 文字高光扫过 + 三点跳动」，速度随思考档位变化（NONE 0.55× → LOW 1× → MEDIUM 1.4× → HIGH 1.9× → XHIGH 2.6× → MAX 3.4×）
- **容器初始化脚本**：`PROVISION_VERSION` 升至 `v11`，运行时列表新增 REA/GCC 状态

## v2.1.0 优化

- **供应商支持对齐 Pi**：内置 `providers.json` 新增 OpenRouter / Groq / Cerebras / Mistral / Fireworks / Together / NVIDIA NIM / Vercel AI Gateway / Baseten / Hugging Face / OpenCode Zen / SiliconFlow / Ollama 等预设；禁用 AiCode 远程列表覆盖，始终使用 APK 内置列表；未知品牌不再误显示 OpenAI 图标（回退云朵图标）
- **按 Pi 精简设置**：供应商编辑页移除「自定义面板 DIY（余额脚本）」区块；隐藏子代理设置入口；移除 OpenAI Fast 模式开关
- **会话与文件显示修复**：侧栏使用更不透明的 dense 玻璃背景保证文字可读；侧栏底部适配系统导航栏避免设置入口被遮挡；会话行与文件树缩进收紧，窄屏可显示更多标题
- **思考动画（Codex 风格）**：新增渐变旋转呼吸圆环 `ThinkingOrb`，思考等待状态与实时思考折叠行使用「圆环 + 高光扫过文字 + 跳动点」动画
- **液态玻璃再优化**：设置页背景改为透明以透出全局液态光斑；`liquidGlassBar` 支持 dense 模式；顶栏玻璃透明度微调；用户消息气泡/插件入口/输入卡/弹层/设置卡片统一液态玻璃材质

## Pi 路线（v2.0.0 新路线）

参考 [Pi（pi.dev）](https://pi.dev/) 的极简可扩展设计调整内置 Agent 与设置：

- **无权限弹窗 / 无权限模式**：删除输入栏三种权限模式选择（计划 / 工作区权限 / 完整权限），权限策略引擎改为全部直接放行（PRoot 容器本身是隔离边界）；设置中隐藏「工具授权」页
- **无子代理**：不再注册 `task` / `messageParent` 工具；需要并行/隔离时用 `Bash` + `tmux` 启动多个 Pi 实例，或安装/编写 Pi 扩展与包
- **无计划模式**：不再注册 `planMode` 工具；计划直接写在回复或 `TODO.md`/方案文件中
- **无内置待办**：不再注册 `todo` 工具；改用工作区 `TODO.md`
- **无后台终端工具**：不再注册 `terminal` 后台工具；长时/后台/常驻任务用 `Bash` 内 `tmux` 管理（Pi 安装场景同时安装 tmux）
- **保留**：文件/搜索/编辑工具、`Bash`、Shizuku、MCP（`manageMcp`）、联网搜索/抓取、浏览器、图像、技能、记忆、Goal
- **MCP + Codemode**：通过容器内 Pi CLI 获得（`aicode` 菜单「Pi 编码智能体」或 `~/.aicode/scripts/install-pi.sh` 安装；Codemode 在 `~/.pi/agent/settings.json` 写入 `{"defaultTools":["+codemode"]}` 启用）
- **提示词重写**：`00-identity` / `40-approach` / `60-tools-and-paths` / `70-skills-and-mcp` / `99-runtime-context` 全部对齐 Pi 路线（Bash + tmux、TODO.md、Pi CLI、无子代理/计划模式/权限弹窗）

## Pi 编码智能体集成（v1.3.0）

- 容器环境安装菜单新增 **Pi 编码智能体（Node.js + Pi CLI）** 场景：自动安装 Node.js 并执行 `npm install -g --ignore-scripts @earendil-works/pi-coding-agent`，支持 [Pi](https://pi.dev/) 的 MCP + Codemode
- 新增内置脚本 `~/.aicode/scripts/install-pi.sh` 可随时在终端手动安装/更新 Pi
- 新增内置文档 `docs/guide/pi.md`（中文）与 `docs/en/guide/pi.md`（英文）：安装、登录、MCP 配置、Codemode 启用方式，以及 Pi 的设计取舍（无子代理 / 无权限弹窗 / 无计划模式 / 无内置待办 / 无后台 Bash，用 tmux、扩展与 Pi 包替代）
- `PROVISION_VERSION` 升至 `v10`，容器环境安装列表新增 Pi 状态显示

## 液态玻璃 UI（v1.2.0 新增）

参考 AndroidLiquidGlass 的视觉语言，在 `core/ui/LiquidGlass.kt` 实现无三方依赖的液态玻璃材质：

- **液态渐变背景**：全局缓慢流动的柔和主题色光斑（`LiquidBackdrop`），聊天页透明透出
- **玻璃顶栏**：半透明磨砂渐变 + 底部高光发丝线（`liquidGlassBar`）
- **玻璃输入卡**：输入栏主卡片、斜杠命令与 @ 文件提及弹层改为半透明渐变填充 + 高光描边 + 顶部柔光 + 彩色柔和投影（`liquidGlass`）
- **玻璃分组卡片**：设置页 `SettingsGroup` / `LazyGroupItem` 统一使用液态玻璃材质
- **悬浮底栏**：提高透明度与高光描边，透出下方内容
- **聊天侧栏**：对话抽屉改为玻璃磨砂背景并透出液态背景
- **欢迎页入口**：插件/快捷入口卡片使用液态玻璃材质
- **用户消息气泡**：浅色药丸改为液态玻璃材质（保留主题色填充 + 高光描边）
- 支持浅色/深色主题与多套预设色自动推导

## 权限模式（v1.1.0 新增）

输入栏左侧的权限徽标可点击切换三种模式：

| 模式 | 说明 |
|---|---|
| **计划**（PLAN） | 只读探索与制定方案，拦截文件修改、命令执行等写操作，需提交方案审批后退出 |
| **工作区权限**（BUILD，默认） | 只允许读写当前工作区与工作区容器环境；拦截 Shizuku 设备操作、应用/容器环境修改、外部 MCP 工具以及工作区之外的绝对路径 |
| **完整权限**（AUTO） | 拥有设备完整权限：自动修改工作文件、环境，放行命令、Shizuku 等设备级操作（仅灾难性删除仍受安全拦截，可在设置中关闭） |

详细说明见 [docs/PERMISSION_MODES.md](docs/PERMISSION_MODES.md)。

## 后续方向

- 继续参考同工作区项目（AndroidHarness、antiGem、DSHA、RikkaHub、Operit2、Taplet、AndroidLiquidGlass、Dhizuku、MOFLASH、MeowCode、opencode、deepseek-harness、rea、dsh-Go）完善体验
- 接入 REA（`npx rea-agents setup --client pi`）用于二进制 / APK 逆向与验证
- 进一步精简包体、替换品牌与官网/更新链接
