# ShkmCode

ShkmCode 是运行在 Android 上的可扩展 AI 编程工作站，内置 **Pi** 引擎（MCP + Codemode）、PRoot Linux 容器与真实终端。给它一个目标和一个工作目录，它可以检查文件、运行命令、编辑内容并完成多步骤任务。

它可以用于软件开发、资料研究、文档写作、数据文件与日常自动化；也可以直接使用、按自己的工作流调整，或在容器中运行完整 Pi CLI 与扩展。详细操作见 [USER_GUIDE.md](USER_GUIDE.md)。

## Start using ShkmCode

刚安装？先读 [使用手册](USER_GUIDE.md)，完成安装、权限与环境初始化，并执行第一个任务。

如果已经安装，按需要选择：

- [使用手册](USER_GUIDE.md)：对话、文件、终端、Git、手机操控、权限与常见问题
- [Pi 引擎与 MCP + Codemode](PI_ROUTE.md)：内置 Pi 的配置、`pi` 命令、MCP 服务器与 Codemode 脚本
- [供应商与模型](docs-site/docs/guide/providers.md)：选择模型、连接订阅/API Key/本地模型或兼容端点
- [容器与终端](docs-site/docs/guide/container.md)：Alpine/Debian/Ubuntu 镜像、环境安装场景（Pi/REA/内核/Android）
- [Git 使用](docs-site/docs/guide/git.md)：提交、分支、差异与凭据（需先在终端完成基础环境安装）
- [手机操控](docs-site/docs/guide/phone-control.md)：无障碍服务、`phone` 工具与免责声明

## Customize ShkmCode

ShkmCode 支持复用提示词、加载技能、MCP 扩展、插件包、主题/外观与内置 Pi 扩展/包：参考 [PiKit 参考记录](PIKIT_REFERENCE.md)、[Pi 说明](docs-site/docs/guide/pi.md)、[REA 逆向工具](docs-site/docs/guide/rea.md)、[插件文档](docs-site/docs/guide/plugins.md)。

## Windows desktop

- [Windows 桌面端说明](../windows/README.md)：Electron + 本机 Pi CLI（RPC 模式）的 Windows 便携版
- 功能：流式对话、思考折叠、工具调用卡片、工作区文件编辑、终端命令、Pi 主题（Dark/Light/跟随系统）与星空背景

## Automate or embed ShkmCode

- 在容器内直接使用 **Pi CLI**：`pi`（交互）、`pi -p "..."`（打印模式）
- 通过 MCP / Codemode 让 Pi 与 ShkmCode 内置 Agent 协作
- 使用 `tmux` 保持可观测的后台会话
- 手机操控 `phone` 工具与 Shizuku/Root 工具实现设备自动化（使用前请阅读免责声明）

## Find reference and setup information

- [使用手册 USER_GUIDE.md](USER_GUIDE.md)
- [用户协议 TERMS.md](TERMS.md) / [隐私政策 PRIVACY.md](PRIVACY.md)
- [Pi 路线说明 PI_ROUTE.md](PI_ROUTE.md)
- [PiKit 参考 PIKIT_REFERENCE.md](PIKIT_REFERENCE.md)
- 内置文档会随 APK 同步到 `~/.shkmcode/docs/`，AI 可直接查阅；文档站源码位于 `docs-site/`

## Work safely

ShkmCode 的终端、容器工具、Root/Shizuku、无障碍手机操控与 AI 自动操作都以你的授权为边界。容器与工具按运行权限执行，**不构成沙箱保证**；审阅 [用户协议](TERMS.md)、[隐私政策](PRIVACY.md) 与使用手册中的免责声明后再使用不可信文件、仓库或无人值守自动化。

**手机操控免责声明摘要**：使用无障碍服务操控其他应用产生的一切后果由使用者自行承担，开发者不承担任何直接或间接责任；请仅在合法合规、已获授权的前提下使用。
