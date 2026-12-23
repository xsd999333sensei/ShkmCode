//! ShkmCode（Rust 重写版 v3）核心领域层。
//!
//! 从 Kotlin 版迁移的模块（`feature/agent/domain/...`、`core/watch/...`、设置与聊天协议）：
//! - [`identity`]：应用标识（包名 / 版本号）
//! - [`reasoning`]：思考档位（`ReasoningEffort`）与档位 → 流速倍率
//! - [`shimmer`]：Codex 官方 `shimmer.rs` 的余弦钟形微光曲线与思考态参数
//! - [`thinking`]：思考态流星 / 档位流速光带 / 跳动三点的几何与时序
//! - [`permission`]：Pi 路线工具授权策略（自动放行开关可注入 + 完整规则评估）
//! - [`watch`]：文件变更相对路径解析（分隔符修复）
//! - [`palette`]：Pi 主题配色种子（`AppThemePreset.DEFAULT`）
//! - [`providers`]：16 家内置供应商预设与三协议端点拼接
//! - [`settings`]：设置与供应商配置的 JSON 持久化
//! - [`session`]：会话 / 消息 / 工具调用模型与 `sessions.json`
//! - [`chat`]：OpenAI / Anthropic / Gemini 请求构造、SSE 流解析与模型列表
//! - [`tools`]：本地工作区工具（文件读写 / 编辑 / 搜索 / 命令执行）

pub mod chat;
pub mod identity;
pub mod palette;
pub mod permission;
pub mod providers;
pub mod reasoning;
pub mod session;
pub mod settings;
pub mod shimmer;
pub mod thinking;
pub mod tools;
pub mod watch;
