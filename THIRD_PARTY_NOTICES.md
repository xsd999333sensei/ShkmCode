# 第三方代码与许可证声明

## 当前发布主线：Rust 重写版 v3

Rust 依赖（Cargo.lock 锁定版本）主要许可证：

| crate | 许可证 | 用途 |
| --- | --- | --- |
| eframe / egui / epaint / ecolor | MIT OR Apache-2.0 | 窗口集成与立即模式 UI |
| winit、android-activity、android_logger | Apache-2.0 / MIT | Android NativeActivity 事件循环与日志 |
| glutin、glutin-winit、glow | Apache-2.0 / MIT | OpenGL 上下文（eframe glow 后端） |
| ureq | MIT OR Apache-2.0 | 同步 HTTP 客户端（聊天 / 模型列表 / 网页抓取） |
| rustls、rustls-pki-types、rustls-webpki、webpki-roots | Apache-2.0 / ISC / MIT | TLS 与根证书 |
| ring | ISC 及 OpenSSL 衍生许可 | rustls 密码学实现 |
| serde、serde_json | MIT OR Apache-2.0 | 设置 / 会话 / 协议 JSON |
| flate2 / miniz_oxide | MIT OR Apache-2.0 / Zlib | HTTP gzip 解压 |
| url、percent-encoding、http、httparse 等 | MIT OR Apache-2.0 | HTTP 基础设施传递依赖 |

完整依赖树与版本见 `Cargo.lock`；许可证文本随各 crate 分发（crates.io 包内 `LICENSE*`）。
Rust 版 APK 同时打包了 `app/src/main/res` 的资源（图标 / 字符串 / 主题）与 `app/src/main/assets` 的资产
（提示词、容器脚本、文档站 Markdown），这些内容继承下表所列上游许可。

## AiCode（底座）

- 来源：https://github.com/jieapi/aicode
- 许可证：GPL-3.0
- ShkmCode 以 AiCode 完整代码库为底座，保留其全部源码与资源（内部包名 `com.aicode.*`）；Rust 版沿用其界面设计语言与资源

## Termux terminal-emulator / terminal-view

- 来源：termux/termux-app（经 AiCode 模块化版本引入）
- 许可证：GPL-3.0
- 用途：Kotlin 旧版的真实 PTY 终端模拟与渲染（Rust 版未链接这些模块）

## 其他参考项目（设计与功能参考）

- AndroidHarness（MIT）、antiGem（GPL-3.0）、DSHA（MIT）、RikkaHub、Operit2、Taplet、AndroidLiquidGlass、Dhizuku、No-Root-Android-Flash-TooL、MeowCode、opencode、deepseek-harness、rea、dsh-Go

本项目整体遵循 GPL-3.0，详见根目录 `LICENSE` 与 `NOTICE`。

## PiKit（设计参考）

- 来源：https://github.com/nekooy/PiKit
- 许可证：GPL-3.0
- 说明：参考其 Pi 内核设计、供应商/模型发现、思考档位与简洁界面；未复制源码或运行时镜像
