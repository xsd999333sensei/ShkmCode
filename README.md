# ShkmCode

运行在 Android 手机上的 AI 编程助手（APK）。项目位于 `D:/ruker/ShkmCode`，参考了同工作区中
AiCode、AndroidHarness、antiGem、DSHA、RikkaHub、Operit2、Taplet、termux-app、AndroidLiquidGlass、
Dhizuku、No-Root-Android-Flash-TooL 以及 MeowCode / opencode / deepseek-harness / rea / dsh-Go 等仓库的设计。

## v0.4 已实现

- **真实 PTY 终端**：引入 Termux `terminal-emulator` / `terminal-view`（通过 AiCode 模块化版本）与 `libtermux.so`，内置交互式 `/system/bin/sh`，支持 ESC / CTRL / ALT / TAB / 方向键 / 常用符号快捷键盘、清屏、重启、软键盘拉起。
- **AiCode 风格浅色 UI**：清爽白底、圆角卡片与 1dp 浅灰描边、蓝色主色、胶囊标签、悬浮胶囊底部导航、模型选择胶囊与圆形发送按钮。
- **多服务商流式对话**：任何 OpenAI 兼容的 `/chat/completions` 接口，内置 DeepSeek / OpenAI / OpenRouter / Ollama 预设；支持 SSE 流式输出与中途停止。
- **拉取模型列表**：服务商编辑弹窗里可一键请求 `/models`，列出并点选模型（参考 AiCode 模型管理页）。
- **Agent 工具循环**：模型可调用 `list_dir` / `read_file` / `write_file` / `replace_in_file` / `search_files` / `web_fetch` / `run_command`，路径受限在工作区内。
- **消息操作**：助手回复可一键复制，最后一条回复可重新生成。
- **Markdown 与代码块渲染**：标题、列表、粗体、行内代码、链接解析，代码块等宽显示并带一键复制。
- **项目约定注入**：自动读取工作区 `AGENTS.md` / `CLAUDE.md` / `.agents/AGENTS.md` / `.shkmcode/AGENTS.md` / `README.md`（共限 6000 字）注入系统提示词。
- **上下文预算裁剪**：单次请求按 48000 字符预算保留最近消息，并自动对齐到 user 消息边界。
- **工作区文件管理**：浏览目录、查看/编辑/保存文本文件、新建文件与文件夹、删除条目。
- **设置持久化**：服务商、API Key、当前模型、系统提示词、工作区路径保存在应用私有目录。
- **对话历史**：多会话、自动生成标题、删除、清空、历史列表切换。

## 技术栈

- Kotlin 2.2.21 · Jetpack Compose（BOM 2026.01.01）· Material 3
- AGP 8.9.3 · Gradle 8.14 · JDK 17
- `compileSdk 36` / `minSdk 26` / `targetSdk 34`
- 网络：纯 `HttpURLConnection` 手写 SSE，无 OkHttp 依赖
- 序列化：`kotlinx.serialization.json`
- 终端：`:terminal-emulator` + `:terminal-view`（Termux / GPL-3.0，含 `libtermux.so`）
- 包名：`com.shkmcode.app`

## 目录结构

```
app/src/main/java/com/shkmcode/app/
├─ MainActivity.kt
├─ core/Models.kt            # ChatMessage / ToolCall / ProviderConfig / Conversation / AppSettings
├─ data/AppRepository.kt     # JSON 文件持久化
├─ llm/OpenAiClient.kt       # OpenAI 兼容流式客户端 + tool_calls 拼接
├─ agent/Tools.kt            # 工作区工具集（路径越界校验、超时命令执行）
├─ agent/AgentEngine.kt      # Agent 循环（流式 -> 执行工具 -> 回填 -> 继续）
└─ ui/
   ├─ App.kt                 # 底部导航（对话 / 文件 / 终端 / 设置）
   ├─ AppViewModel.kt        # 全局状态、发送消息、终端命令、服务商与文件操作
   ├─ ChatScreen.kt          # 对话界面（AiCode 风格输入卡、模型胶囊、模型选择）
   ├─ Markdown.kt            # 轻量 Markdown 与代码块渲染
   ├─ FilesScreen.kt         # 工作区文件浏览与编辑器
   ├─ TerminalScreen.kt      # 真实 PTY 终端页（Termux 终端组件 + 功能键）
   ├─ TerminalCompat.kt      # 本地 sh 会话控制与终端客户端适配
   ├─ SettingsScreen.kt      # 服务商 / Agent / 工作区设置
   └─ theme/Theme.kt         # 配色与玻璃卡片样式
```

## 构建

```bash
cd D:/ruker/ShkmCode
export JAVA_HOME="/c/Program Files/Microsoft/jdk-17.0.20.101-hotspot"
# 调试包（不混淆，约 18MB）
./gradlew :app:assembleDebug
# 发布包（R8 代码/资源压缩，约 1.3MB）
./gradlew :app:assembleRelease
```

产物：
- `app/build/outputs/apk/debug/app-debug.apk`（约 18MB）
- `app/build/outputs/apk/release/app-release.apk`（约 1.3MB，已签名）

### 包体与签名说明

- release 开启了 `isMinifyEnabled = true` 与 `isShrinkResources = true`，并配置了 [`app/proguard-rules.pro`](app/proguard-rules.pro) 保留 `kotlinx.serialization` 与数据模型；`material-icons-extended` 的未使用图标会被 R8 剔除，`classes.dex` 从约 17MB 降到约 1.1MB。
- `abiFilters` 只保留 `arm64-v8a` 与 `x86_64`（两个平台各一个约 10KB 的 `libandroidx.graphics.path.so`）。
- 本地签名信息在 `keystore.properties` 与 `keystore/shkmcode-release.jks`（已加入 `.gitignore`，不入库）。若 `keystore.properties` 不存在，release 会回退用 debug 签名。
- 如需进一步缩小包体：将 `material-icons-extended` 替换为仅需要的图标/矢量资源，或使用 ABI / 语言 split。

> 注意：本机 `JAVA_HOME` 默认指向 `.rea/jdk-25.0.5.1+2`（JDK 25 EA），Kotlin 编译器解析版本号
> `25.0.5.1` 会抛 `IllegalArgumentException`，构建 ShkmCode 时必须显式使用 JDK 17。

## 首次使用

1. 打开「设置」→ 选择或添加服务商，填写 Base URL、API Key、模型名称。
2. 回到「对话」，直接描述任务；ShkmCode 会在私有工作区（`filesDir/workspace`，可在设置中修改）内读写文件并执行 shell 命令。
3. 「文件」页可查看和手动编辑工作区内容。

## 许可证

因引入 GPL-3.0 的 Termux 终端模块，本项目整体遵循 GPL-3.0，详见 `LICENSE` 与 `THIRD_PARTY_NOTICES.md`。

## 后续路线

见 [docs/ROADMAP.md](docs/ROADMAP.md)：PRoot Linux 环境与 CLI Agent、sora-editor 代码编辑器、Git 面板、MCP 与插件、SSH 远程开发、跨设备同步、无障碍自动化与 Shizuku 集成等。
