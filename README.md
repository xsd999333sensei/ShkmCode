<p align="center">
  <img src="app/src/main/res/drawable/ic_shkm_foreground.xml" width="96" alt="ShkmCode icon" />
  <h1 align="center">ShkmCode</h1>
  <p align="center">运行在 Android 上的 Pi 路线 AI 编程工作站 · Rust 重写版 v3</p>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Platform-Android%2013--17-3DDC84?logo=android&logoColor=white" alt="Android 13–17" />
  <img src="https://img.shields.io/badge/Rust-1.100%2B-DEA584?logo=rust&logoColor=white" alt="Rust" />
  <img src="https://img.shields.io/badge/UI-egui%20%2F%20eframe-7F52FF" alt="egui/eframe" />
  <img src="https://img.shields.io/badge/APK-17MB%20(release)-success" alt="APK 17MB" />
  <img src="https://img.shields.io/badge/License-GPL--3.0-blue" alt="License GPL-3.0" />
</p>

---

## 简介

**ShkmCode v3.0.0** 是 ShkmCode 的 **纯 Rust 重写版**：以 `egui / eframe`（OpenGL）在 Android `NativeActivity` 中直接呈现原版 AiCode / ShkmCode 的液态玻璃星空界面，APK 内 **没有任何 Kotlin/Java 代码（无 classes.dex）**。

- 保留 v2.x 的 Pi 路线：无权限弹窗、无子代理、无计划模式；工作区沙箱即隔离边界，工具自动放行
- 完整聊天链路：OpenAI 兼容 / Anthropic / Gemini 三协议，SSE 流式输出、思考内容（reasoning）、工具调用循环
- 本地工作区工具：`list_files` / `read_file` / `write_file` / `edit_file` / `search_code` / `run_command`
- 液态玻璃 UI：星空 + 银河斜带 + 流星雨背景、Pi 浅/深色配色、宽屏双栏（左对话 + 右文件树）
- Codex 风格思考态：余弦钟形微光、拖尾流星、跳动三点、7 档思考流速光带
- 16 家供应商预设（OpenAI / Anthropic / Google / DeepSeek / xAI / Qwen / Z.AI / Kimi / MiniMax / OpenRouter / OpenCode Go / NVIDIA NIM / MiMo / AiCode / SiliconFlow / 七牛云 AI）+ 自定义 + 在线拉取模型
- 终端、文件与编辑器、Git、浏览器抓取、扩展与插件、MCP、备份还原、关于等完整页面

APK：`ShkmCode-v3.0.0-release.apk`（约 17MB，`arm64-v8a` + `x86_64`，Android 13–17；16KB 页对齐）

## 界面截图

| 对话（流式思考态） | 对话（Markdown + 工具卡片） | 浅色主题 |
| --- | --- | --- |
| ![chat](docs/screenshots/rust-v3/chat-streaming.png) | ![chat2](docs/screenshots/rust-v3/chat-markdown-tools.png) | ![light](docs/screenshots/rust-v3/chat-light.png) |

| 思考强度池 | 选择模型 | 会话抽屉 |
| --- | --- | --- |
| ![effort](docs/screenshots/rust-v3/reasoning-effort-sheet.png) | ![model](docs/screenshots/rust-v3/model-sheet.png) | ![drawer](docs/screenshots/rust-v3/drawer-sessions.png) |

| 宽屏双栏 | 供应商与模型 | 供应商编辑 |
| --- | --- | --- |
| ![wide](docs/screenshots/rust-v3/wide-two-pane.png) | ![providers](docs/screenshots/rust-v3/providers.png) | ![editor](docs/screenshots/rust-v3/provider-editor.png) |

| 设置 | 外观 | 工具授权 |
| --- | --- | --- |
| ![settings](docs/screenshots/rust-v3/settings.png) | ![appearance](docs/screenshots/rust-v3/appearance.png) | ![permissions](docs/screenshots/rust-v3/permissions.png) |

| 终端 | 文件与编辑器 | 扩展与插件 |
| --- | --- | --- |
| ![terminal](docs/screenshots/rust-v3/terminal.png) | ![files](docs/screenshots/rust-v3/files-editor.png) | ![plugins](docs/screenshots/rust-v3/plugins.png) |

> 以上截图由桌面构建（WSLg）以调试演示数据实际运行截取（`SHKMCODE_DEMO=1`）；其余页面截图见 `docs/screenshots/rust-v3/`。

## 功能特性

### 界面（对齐 Kotlin v2.x / AiCode）
- **液态玻璃 + 星空流星**：流动主题光斑、银河斜带、闪烁星星、错峰流星雨、底部渐变蒙版；玻璃顶栏 / 输入卡 / 弹层 / 抽屉 / 设置卡片
- **Pi 配色**：浅色紫罗兰 / 蓝 / 绿 + 近白底，深色近黑底 + 紫罗兰强调；全界面等宽字体（终端/编码器质感）
- **宽屏双栏**：宽度 ≥ 840dp 自动左侧对话 + 右侧可拖拽文件树
- **侧栏抽屉**：会话 / 文件分段标签、搜索、会话列表（新建 / 删除）、工作区文件树、底部玻璃组（浏览器 / 设置）与 2×2 快捷入口（终端 / 编辑器 / Git / 插件）
- **更多菜单**：顶栏右上角弹出导航卡片

### 聊天
- 三协议：**OpenAI 兼容**（`chat/completions`）、**Anthropic**（`v1/messages`）、**Google Gemini**（`streamGenerateContent?alt=sse`）
- SSE 流式输出（可关闭）、取消生成（保留已输出的部分内容）、非流式兜底
- 思考内容折叠卡片、Codex 钟形微光 + 拖尾流星 + 跳动三点的思考态
- 工具调用自动循环（最多 8 轮）：助手调用 → 本地执行 → 工具结果卡片 → 继续生成
- Markdown 渲染：标题、段落、列表、引用、代码块（横向滚动）、行内代码、粗体、链接
- 用户气泡右对齐 + 元信息行（时间 / 复制 / 重试填入输入框 / 更多）
- 思考强度弹层：总开关 + 7 档（none / minimal / low / medium / high / xhigh / max），每档行底边带 Codex 风格流速光带，`medium` 标记「默认」
- 模型弹层：按供应商分组的模型列表、当前标记、切换即生效；「管理供应商」跳转设置

### 供应商与模型
- 16 家内置预设（来自 `data/providers.json` 与 `assets/providers.json` 并集），含推荐标签 / 标签 / 官网
- 自定义供应商：任意 OpenAI 兼容 / Anthropic / Gemini 端点
- 端点拼接与 Kotlin `joinUrl` 完全一致：兼容 base 末尾版本段（`/v1`、`/v4`、`/v1beta`）
- 「拉取模型」在线调用 `GET /v1/models`（Gemini 为 `v1beta/models`），可点击选用
- API Key 仅保存于应用私有目录 `settings.json`，输入框默认掩码显示

### 本地工作区工具（Pi 路线自动放行）
| 工具 | 说明 |
| --- | --- |
| `list_files` | 列出工作区目录（文件 / 目录 / 大小） |
| `read_file` | 读取工作区文本文件（≤ 256KB） |
| `write_file` | 创建 / 覆盖文件（自动建父目录） |
| `edit_file` | `old_text` 首次出现替换为 `new_text` |
| `search_code` | 关键词不区分大小写搜索（最多 100 条） |
| `run_command` | 工作区目录内 `sh -c` 执行，返回退出码 / stdout / stderr |

沙箱规则：拒绝绝对路径、`..` 与符号链接逃逸；`run_command` 默认保留灾难性 `rm` 防护（可在「工具授权」关闭）。

### 权限策略（保留 v2.x 修改）
- 宿主注入 `piRouteAutoApprove = true`：不弹权限窗，工具调用自动放行
- `ToolPermissionPolicyEngine` 保留完整三档评估：计划 / 工作区权限 / 完整权限（可注入开关、可单测）
- Shizuku 等设备级操作在 BUILD / PLAN 拦截、AUTO 放行；灾难性 `rm` 防护在 AUTO 默认开启
- 安全拦截开关写入设置，「工具授权」页实时展示三档示例裁决与内置工具清单

### 其他页面
- **终端**：多标签、快捷按键（ESC / CTRL-C / TAB / ↑ / ↓ / CLEAR / HOME）、历史命令、本地 `sh` 执行与 `cd` 切换
- **文件与编辑器**：目录浏览、新建 / 打开 / 保存 / 删除文本文件、未保存标记、字体大小设置
- **Git**：仓库状态、分支、变更列表、最近 20 条提交时间线；无 `git` 命令时只读解析 `.git/HEAD`
- **浏览器**：HTTP 抓取网页正文并提取标题（不执行 JS）、快捷入口与历史
- **扩展与插件**：能力矩阵、`<data>/plugins/*/plugin.json` 扫描
- **设置**：通用（语言 / 工作区 / 系统提示词 / 流式 / 显示思考）、外观（主题 / 动画 / 字体步进器 / 实时预览）、供应商与模型、工具授权、MCP（`mcp.json` 编辑与校验）、备份与还原（导出 / 清空会话 / 重置）、关于
- **中英双语**：设置里一键切换简体中文 / English

## 安装与首次使用

1. 安装 `ShkmCode-v3.0.0-release.apk`（Android 13–17，`arm64-v8a` / `x86_64`）。
2. 首次打开进入「设置 → 供应商与模型 → 从预设添加」，选择供应商（如 DeepSeek / OpenAI / Anthropic / Kimi），填入 API Key；也可添加自定义供应商。
3. 在供应商编辑页点「拉取模型」或手动填写模型名，点击「保存」，再在供应商列表左侧圆点设为当前。
4. 回到对话页：可从输入栏模型按钮或顶栏模型行打开模型弹层；输入消息发送即可。
5. 终端 / 编辑器 / Git 等页面可通过抽屉底部快捷入口或顶栏右上角「更多」进入。

数据目录（应用私有，卸载即清除）：`<应用内部存储>/`，包含 `settings.json`、`sessions.json`、`mcp.json` 与 `workspace/` 工作区。

## 构建

### 环境要求
- **Rust**：1.85+（已验证 `cargo 1.100.1`），安装 Android 目标：
  ```bash
  rustup target add aarch64-linux-android x86_64-linux-android
  ```
- **Android NDK r28**（默认路径 `/mnt/e/Android/Sdk/ndk/28.2.13676358`，可用 `ANDROID_NDK_HOME` 覆盖）
- **WSL (Ubuntu 24.04) 系统 clang**：`scripts/linux-android-clang*.sh` 用系统 clang 充当链接器 / C 编译器（NDK 自带 sysroot，宿主机只需 clang 与 ar）
- **打包**：Windows Git Bash + Android SDK（build-tools 35.0.1、platform android-36）+ Python；签名读取 `app/keystore.properties` 与 `app/keystore/`

### 交叉编译（WSL）
```bash
./scripts/rust-build-android.sh
# 输出 build/rust-jniLibs/{arm64-v8a,x86_64}/libshkmcode.so
# 链接参数自动带 -Wl,-z,max-page-size=16384（Android 15+ 16KB 页设备必需）
```

### 打包 APK（Windows Git Bash）
```bash
./scripts/rust-package-apk.sh
# 读取 crates/shkmcode-core/src/identity.rs 的版本号 → build/rust-outputs/ShkmCode-v<版本>-release.apk
# 资源 app/src/main/res + 资产 app/src/main/assets + docs-site/docs 的 Markdown 文档
# zipalign -P 16 4（未压缩 .so 按 16KB 页对齐）→ apksigner 签名（口令经环境变量传递）
```

### 桌面调试（WSLg / Linux / macOS）
```bash
cargo run -p shkmcode-app
# 可选环境变量：
#   SHKMCODE_DATA_DIR=...   数据目录（默认 $HOME/.shkmcode-rust）
#   SHKMCODE_DEMO=1         注入演示供应商与会话
#   SHKMCODE_SCREEN=chat2|effort|model|drawer|settings|providers|editor|appearance|permissions|mcp|backup|about|terminal|files|git|browser|plugins|wide|welcome|light
#   SHKMCODE_SHOT=/path.bmp 渲染若干帧后截屏保存 BMP 并退出（调试用）
#   SHKMCODE_WIDTH / SHKMCODE_HEIGHT 窗口尺寸（默认 420x900）
```

### 测试
```bash
cargo test -p shkmcode-core        # 73 个核心单测：供应商 / 设置 / 会话 / 三协议聊天 / SSE / 工具 / 权限 / 思考动画 / 路径
cargo test -p shkmcode-app         # 网络辅助（HTML 提取、UTF-8 增量解码）等
```

### Kotlin 旧版（v2.x 参考）
仓库仍保留原 Kotlin + Compose 应用源码（`app/`、`terminal-emulator/`、`terminal-view/`、`plugins/` 等）作为参考与资源来源；Gradle 构建需 **JDK 21** 运行 Gradle（产物为 Java 17 字节码；JDK 17 跑不了 Robolectric SDK 36 测试，JDK 25 会让 Kotlin 2.2.21 编译失败）：
```bash
export JAVA_HOME="/path/to/jdk-21"
./gradlew :app:assembleArmsoloRelease      # 旧版 Kotlin APK 约 17MB
./gradlew :app:testArmsoloDebugUnitTest    # 旧版单测
```
发布产物以 Rust 重写版为准（根目录与 `build/rust-outputs/`）。

## 项目结构

```
crates/
  shkmcode-core/                 纯逻辑核心（可单测，不依赖 Android / UI）
    identity.rs                  包名 / 版本号 / minSdk / targetSdk 唯一事实源
    providers.rs                 16 家供应商预设、URL 拼接（join_url）、鉴权头
    settings.rs                  AppSettings / ProviderConfig / ThemeMode / Lang / JSON 持久化
    session.rs                   Session / Message / ToolCall / SessionStore
    chat.rs                      三协议请求构造、SSE 解析、流式增量、工具调用累积、模型列表
    tools.rs                     本地工作区工具（6 个）与路径沙箱
    permission.rs                Pi 路线权限策略引擎（可注入自动放行 / 安全开关 / 三档评估）
    reasoning.rs                 思考档位与流速倍率
    shimmer.rs / thinking.rs     Codex 钟形微光、流星 / 流速光带 / 跳动三点几何
    palette.rs / watch.rs         Pi 配色种子 / 相对路径解析
  shkmcode-app/                  Android NativeActivity + egui UI（也编译桌面调试版）
    lib.rs                       应用状态、屏幕导航、事件循环、主题、字体、Android 入口
    chat_ui.rs                   聊天页 / 弹层（思考强度、模型）/ 流式事件
    drawer_ui.rs                 侧栏抽屉与宽屏文件树
    settings_ui.rs               设置各页与供应商编辑
    terminal_ui.rs / files_ui.rs / git_ui.rs / browser_ui.rs / plugins_ui.rs
    net.rs                       ureq + rustls 后台线程（聊天流 / 拉取模型 / 网页抓取）
    widgets.rs / icons.rs / gfx.rs / backdrop.rs / theme.rs
native/AndroidManifest.xml       纯 Rust 应用清单（hasCode=false、minSdk 33、targetSdk 36）
scripts/
  rust-build-android.sh          交叉编译（含 16KB 页对齐）
  rust-package-apk.sh            aapt2 打包 + zipalign -P 16 + apksigner
  linux-android-clang{,-x86_64}.sh  WSL clang 包装脚本
  check_migrations.py            旧版数据库迁移对账（保留）
app/                             旧版 Kotlin 应用与资源 / 资产来源（字符串、图标、提示词、容器脚本、文档）
docs-site/                       用户文档站（Markdown 会随 APK 打包进 assets/docs）
docs/screenshots/rust-v3/        Rust 版界面截图
```

## 版本与发版

- **版本号唯一事实源**：`crates/shkmcode-core/src/identity.rs` 的 `VERSION_NAME` / `VERSION_CODE`（当前 `3.0.0` / `18`）。发版时同步递增；`scripts/rust-package-apk.sh` 会自动注入 manifest 与 APK，`Cargo.toml` 的 workspace version 也需同步。
- `native/AndroidManifest.xml` 保留相同数值用于人工核对；`aapt2 link --version-code/--version-name` 覆盖写入。
- **16KB 页对齐**：`rust-build-android.sh` 用 `-Wl,-z,max-page-size=16384` 链接（ELF `p_align=0x4000`），打包用 `zipalign -P 16 4`。
- **签名**：`app/keystore.properties` 指向 `app/keystore/` 下的 keystore（均被 gitignore）；脚本通过 `apksigner --ks-pass env:...` 传递口令，不出现在命令行参数中。

## 权限与安全说明

- **最小权限**：APK 只声明 `INTERNET` 与 `ACCESS_NETWORK_STATE`（网络请求与连通性）。无存储、无前台服务、无悬浮窗、无无障碍、无 Shizuku/Root 权限。
- **网络**：所有模型请求直连用户配置的 Base URL；应用不内置中转服务器。`usesCleartextTraffic` 允许自定义供应商配置本地 `http://` 端点。
- **凭据**：API Key 保存在应用私有目录 `settings.json`；界面默认掩码显示并提供显示切换。
- **工具沙箱**：文件工具限制在工作区目录内并校验符号链接逃逸；`run_command` 默认拦截根目录 / 系统目录 / 用户目录 / 全局通配的 `rm`、以及含命令替换的可疑破坏性命令。
- **Pi 路线**：工具调用默认自动放行（不弹权限窗），这是与 v2.x 一致的产品决策；需要人工审核的场景可在 `shkmcode-core::permission` 中以 `with_auto_approve(false)` 复用完整策略引擎。

## 与 Kotlin v2.x 的关系与已知限制

- Rust 版复刻了 v2.x 的核心对话 / 设置 / 液态玻璃 / 思考动画体验，并用**应用内本地工具**替代了 PRoot 容器内 Pi CLI / Termux PTY / 插件 WebView 宿主。因此以下 Kotlin 版能力**未在 Rust v3 中实现**：PRoot 容器与 Linux rootfs 环境安装菜单、MCP/Codemode 的客户端执行、Shizuku/Root/手机操控工具、插件 WebView 与插件市场、SSH/SFTP 远程工作区、编辑器 LSP/TextMate、备份 ZIP 导入、Git 凭据与 GitHub 登录。MCP 页面仅维护 `mcp.json` 供外部 Pi CLI 使用；插件页展示能力矩阵与 `plugins/*/plugin.json` 清单。
- Kotlin 应用源码仍完整保留在 `app/`（v2.8.0 行为 + 此前修复），可用于对照功能或在补齐上述能力时参考。

## 来源与许可

整体遵循 **GPL-3.0**（见 `LICENSE` / `NOTICE` / `THIRD_PARTY_NOTICES.md`）。

- [AiCode](https://github.com/jieapi/aicode)：上游底座与设计来源（GPL-3.0）
- [Termux](https://github.com/termux/termux-app)：终端组件与 PTY 参考（GPL-3.0）
- [Pi（pi.dev）](https://pi.dev/)：极简 Agent 设计哲学（MIT）
- [REA](https://github.com/morluto/rea)：逆向工具（容器场景保留）
- [PiKit](https://github.com/nekooy/PiKit)：Pi 路线 Android 设计参考（GPL-3.0）
- [AndroidLiquidGlass](https://github.com/Kyant0/AndroidLiquidGlass)：液态玻璃视觉参考
- Rust 生态：`egui` / `eframe`（MIT/Apache-2.0）、`winit`（Apache-2.0）、`ureq`（MIT/Apache-2.0）、`rustls`（Apache-2.0/ISC/MIT）、`ring`、`serde` / `serde_json`（MIT/Apache-2.0）、`android-activity` / `android_logger` 等，详见 `THIRD_PARTY_NOTICES.md`。

## 更新记录

- **v3.0.0（Rust 重写版）**：纯 Rust（egui/eframe + NativeActivity）复刻 AiCode/ShkmCode 液态玻璃星空界面；三协议流式聊天（OpenAI / Anthropic / Gemini）与工具循环；本地工作区工具与 Pi 路线权限策略；16 家供应商预设 + 拉取模型；终端 / 文件编辑器 / Git / 浏览器 / 插件 / MCP / 备份 / 关于；宽屏双栏与思考强度流速光带；16KB 页对齐；最小权限清单。
- **v2.8.0（Kotlin 旧版）**：Pi 配色与思考动画对齐 Codex 微光；移除 Windows 桌面端；版本自动化清理。
- 更早记录见 `docs/` 与 git 历史。
