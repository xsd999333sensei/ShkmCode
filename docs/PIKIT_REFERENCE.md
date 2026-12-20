# PiKit 参考说明（https://github.com/nekooy/PiKit）

PiKit 是一个基于 pi（pi.dev）和 Termux 运行时的简洁 Android AI Agent，GPL-3.0。ShkmCode 在 Pi 路线下参考了它的设计与工程经验，取长补短但不直接复制其运行时镜像。

## 已借鉴的设计

- **Pi 作为 Agent 内核**：pi CLI 负责对话与工具（MCP + Codemode），宿主 App 负责容器、终端、文件与设置
- **供应商与模型发现**：内置大品牌预设（OpenAI、Anthropic、Google、DeepSeek、xAI、Qwen、Z.AI、Kimi、MiniMax、OpenRouter + OpenCode Go + NVIDIA NIM）；拉取模型时按协议拼接 `/models`（Gemini `v1beta/models` + `models/` 前缀处理，OpenAI/Anthropic 各自路径）；注意部分供应商（OpenCode Go 等）没有公开 `/models` 路由，拉取失败属正常，需手动填写模型
- **基础 URL 规则**：OpenAI 兼容协议缺省 `/v1` 时自动补全；Anthropic 协议基址不重复 `/v1`（ShkmCode 的 `joinUrl` 已做版本段去重）
- **思考档位**：按模型能力提供可选档位与速度映射（NONE → MAX），流星动画速度随档位提升（0.55× → 3.4×），不向不支持思考的模型暴露无关选项
- **简洁界面**：对话页 + 抽屉式会话/文件、内置终端与文件管理，无 WebView 依赖
- **RPC 协议方向**：PiKit 通过 `pi --mode rpc` 的 JSONL 协议驱动对话；ShkmCode 当前用内置极简 Agent + 容器内 Pi CLI（安装场景）并行，后续可移植 Pi RPC 客户端以获得 PiKit 同款的回合折叠、思考档位热切换与模型目录同步

## 本轮新增（ShkmCode v2.3.0）

- **星空流星背景**：在液态玻璃渐变光斑基础上叠加确定性星空（120 颗，随机大小/闪烁相位，亮星带十字星芒）、银河斜带与 5 颗错峰流星（渐变拖尾 + 发光头部），帧时钟驱动、绘制阶段更新、不触发重组；浅色/深色主题自动适配对比度

## 与 PiKit 的差异

- PiKit 打包完整 Termux 运行时镜像（约 110MB APK），零下载开箱即用 pi；ShkmCode 基于 AiCode + PRoot 容器（17MB），按需通过 `shkmcode` 安装 Pi/REA/Node 等场景
- PiKit 使用 Miuix（MIUI/HyperOS 风格）UI；ShkmCode 使用 Material 3 + 液态玻璃材质
- PiKit 提供 Work / Chat 双模式与 Pi RPC 对话；ShkmCode 目前保留内置 Agent 的完整文件/终端/MCP 工具链，并支持容器内 Pi CLI

## 许可证

PiKit 为 GPL-3.0，与 ShkmCode（GPL-3.0）兼容；本仓库未复制其源码或运行时镜像。
