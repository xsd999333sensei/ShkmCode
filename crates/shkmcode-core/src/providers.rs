//! AI 供应商预设与端点拼接（迁移自 Kotlin `data/providers.json` 与 `AIProvider.kt:joinUrl`）。
//!
//! 内置 16 家预设：OpenAI、Anthropic、Google、DeepSeek、xAI、Qwen、Z.AI、Kimi、MiniMax、
//! MiMo、AiCode、SiliconFlow、七牛云 AI、OpenRouter、OpenCode Go、NVIDIA NIM。
//! 端点拼接规则与 Kotlin `joinUrl` 完全一致：兼容 baseUrl 末尾已带版本段（`/v1`、`/v4`、`/v1beta`）。

use serde::{Deserialize, Serialize};

/// 供应商协议类型（对应 Kotlin `ProviderType`）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ProviderKind {
    /// OpenAI 兼容 `chat/completions`。
    #[serde(rename = "OPENAI")]
    OpenAi,
    /// Anthropic `v1/messages`。
    #[serde(rename = "ANTHROPIC")]
    Anthropic,
    /// Google Gemini `v1beta/models`。
    #[serde(rename = "GEMINI")]
    Gemini,
}

impl ProviderKind {
    pub const ALL: [ProviderKind; 3] = [Self::OpenAi, Self::Anthropic, Self::Gemini];

    pub const fn label(self, zh: bool) -> &'static str {
        match (self, zh) {
            (Self::OpenAi, true) => "OpenAI 兼容",
            (Self::OpenAi, false) => "OpenAI compatible",
            (Self::Anthropic, true) => "Anthropic",
            (Self::Anthropic, false) => "Anthropic",
            (Self::Gemini, true) => "Google Gemini",
            (Self::Gemini, false) => "Google Gemini",
        }
    }
}

/// 内置供应商预设。
#[derive(Clone, Copy, Debug)]
pub struct ProviderPreset {
    pub id: &'static str,
    pub name: &'static str,
    pub kind: ProviderKind,
    pub base_url: &'static str,
    pub recommended: bool,
    pub badge: Option<&'static str>,
    pub website: Option<&'static str>,
    pub tags: &'static [&'static str],
    /// 拉取模型列表前的内置建议模型（可编辑 / 可刷新）。
    pub default_models: &'static [&'static str],
}

const fn preset(
    id: &'static str,
    name: &'static str,
    kind: ProviderKind,
    base_url: &'static str,
    recommended: bool,
    tags: &'static [&'static str],
    default_models: &'static [&'static str],
) -> ProviderPreset {
    ProviderPreset {
        id,
        name,
        kind,
        base_url,
        recommended,
        badge: None,
        website: None,
        tags,
        default_models,
    }
}

/// 全部内置预设（合并 `data/providers.json` 与 `assets/providers.json` 的并集）。
pub const PRESETS: &[ProviderPreset] = &[
    preset(
        "openai",
        "OpenAI",
        ProviderKind::OpenAi,
        "https://api.openai.com/",
        false,
        &[],
        &["gpt-5.2", "gpt-5", "gpt-4.1", "gpt-4o", "o4-mini"],
    ),
    preset(
        "anthropic",
        "Anthropic",
        ProviderKind::Anthropic,
        "https://api.anthropic.com/",
        false,
        &[],
        &["claude-sonnet-4-5", "claude-opus-4-1", "claude-haiku-4-5"],
    ),
    preset(
        "google",
        "Google",
        ProviderKind::Gemini,
        "https://generativelanguage.googleapis.com/",
        false,
        &[],
        &["gemini-2.5-pro", "gemini-2.5-flash"],
    ),
    preset(
        "deepseek",
        "DeepSeek",
        ProviderKind::OpenAi,
        "https://api.deepseek.com/",
        false,
        &[],
        &["deepseek-chat", "deepseek-reasoner"],
    ),
    preset(
        "xai",
        "xAI (Grok)",
        ProviderKind::OpenAi,
        "https://api.x.ai/",
        false,
        &[],
        &["grok-4", "grok-3-mini"],
    ),
    preset(
        "alibaba",
        "Qwen",
        ProviderKind::OpenAi,
        "https://dashscope.aliyuncs.com/compatible-mode/v1",
        false,
        &[],
        &["qwen3-coder-plus", "qwen-max", "qwen-plus"],
    ),
    preset(
        "zai",
        "Z.AI (智谱)",
        ProviderKind::OpenAi,
        "https://open.bigmodel.cn/api/paas/v4",
        false,
        &[],
        &["glm-4.6", "glm-4.5"],
    ),
    preset(
        "moonshotai",
        "Kimi",
        ProviderKind::OpenAi,
        "https://api.moonshot.cn/v1",
        false,
        &[],
        &["kimi-k2-0905-preview", "kimi-k2-turbo-preview"],
    ),
    preset(
        "minimax",
        "MiniMax",
        ProviderKind::OpenAi,
        "https://api.minimax.io/",
        false,
        &[],
        &["MiniMax-M2", "MiniMax-Text-01"],
    ),
    preset(
        "openrouter",
        "OpenRouter",
        ProviderKind::OpenAi,
        "https://openrouter.ai/api/v1",
        false,
        &[],
        &[
            "anthropic/claude-sonnet-4.5",
            "openai/gpt-5.2",
            "deepseek/deepseek-chat",
        ],
    ),
    preset(
        "opencode_go",
        "OpenCode Go",
        ProviderKind::OpenAi,
        "https://opencode.ai/inference/go/openai/v1",
        false,
        &[],
        &["gpt-5.2", "claude-sonnet-4-5", "deepseek-chat"],
    ),
    preset(
        "nvidia",
        "NVIDIA NIM",
        ProviderKind::OpenAi,
        "https://integrate.api.nvidia.com/v1",
        false,
        &[],
        &["meta/llama-3.3-70b-instruct", "deepseek-ai/deepseek-r1"],
    ),
    preset(
        "xiaomi",
        "MiMo",
        ProviderKind::OpenAi,
        "https://api.xiaomimimo.com/v1",
        false,
        &["注册送10元", "需实名"],
        &["mimo-v2-flash"],
    ),
    preset(
        "aicode",
        "AiCode",
        ProviderKind::OpenAi,
        "https://ai.murk.top/v1",
        true,
        &["签到领额度"],
        &["claude-sonnet-4-5", "gpt-5.2", "deepseek-chat"],
    ),
    preset(
        "siliconflow",
        "SiliconFlow",
        ProviderKind::OpenAi,
        "https://api.siliconflow.cn/v1",
        false,
        &["注册送16元", "需实名"],
        &[
            "deepseek-ai/DeepSeek-V3.2",
            "Qwen/Qwen3-Coder-480B-A35B-Instruct",
        ],
    ),
    preset(
        "qiniu",
        "七牛云 AI",
        ProviderKind::OpenAi,
        "https://api.qnaigc.com/v1",
        true,
        &["注册送300万Token"],
        &["deepseek-v3", "claude-sonnet-4-5"],
    ),
];

pub fn preset_by_id(id: &str) -> Option<&'static ProviderPreset> {
    PRESETS.iter().find(|p| p.id == id)
}

/// 与 Kotlin `defaultProviderApiPath` 一致：OpenAI 系 `v1/chat/completions`，Anthropic `v1/messages`，
/// Gemini `v1beta`（具体模型路径由 [chat_url] 追加）。
pub fn default_api_path(kind: ProviderKind) -> &'static str {
    match kind {
        ProviderKind::Anthropic => "v1/messages",
        ProviderKind::Gemini => "v1beta",
        ProviderKind::OpenAi => "v1/chat/completions",
    }
}

pub fn models_path(kind: ProviderKind) -> &'static str {
    match kind {
        ProviderKind::Gemini => "v1beta/models",
        _ => "v1/models",
    }
}

fn version_segment(seg: &str) -> bool {
    // Kotlin 侧正则为 ^v\d+.*$（忽略大小写）：v 开头且紧跟数字即视为版本段。
    let mut chars = seg.chars();
    match chars.next() {
        Some('v') | Some('V') => {}
        _ => return false,
    }
    matches!(chars.next(), Some(c) if c.is_ascii_digit())
}

/// 与 Kotlin `joinUrl` 一致的 URL 拼接：
/// 1. base 末尾段与 path 首段相同（忽略大小写）→ 去重；
/// 2. base 末尾是版本段（`v1`、`v4`、`v1beta` 等）且 path 首段也是版本段 → 以 base 版本为准，
///    丢弃 path 的版本段（如 `https://open.bigmodel.cn/api/paas/v4` + `v1/chat/completions`
///    → `.../v4/chat/completions`）。
pub fn join_url(base_url: &str, path: &str) -> String {
    let base = base_url.trim().trim_end_matches('/');
    let clean_path = path.trim().trim_start_matches('/');
    if base.is_empty() {
        return clean_path.to_owned();
    }
    if clean_path.is_empty() {
        return base.to_owned();
    }
    let last_segment = base.rsplit('/').next().unwrap_or("");
    let lower_last = last_segment.to_ascii_lowercase();
    let lower_path = clean_path.to_ascii_lowercase();
    if !last_segment.is_empty() && lower_path.starts_with(&format!("{lower_last}/")) {
        return format!("{}/{}", base, &clean_path[last_segment.len() + 1..]);
    }
    if version_segment(last_segment) {
        let path_first = clean_path.split('/').next().unwrap_or("");
        if version_segment(path_first) {
            let rest = clean_path.split_once('/').map(|(_, r)| r).unwrap_or("");
            return if rest.is_empty() {
                base.to_owned()
            } else {
                format!("{base}/{rest}")
            };
        }
    }
    format!("{base}/{clean_path}")
}

/// 模型列表端点。
pub fn models_url(kind: ProviderKind, base_url: &str) -> String {
    join_url(base_url, models_path(kind))
}

/// 聊天端点。Gemini 直接定位到 `models/{model}:streamGenerateContent?alt=sse`（或 `:generateContent`）。
pub fn chat_url(kind: ProviderKind, base_url: &str, model: &str, stream: bool) -> String {
    let model = model.trim();
    match kind {
        ProviderKind::Gemini => {
            let operation = if stream {
                ":streamGenerateContent?alt=sse"
            } else {
                ":generateContent"
            };
            // baseUrl 已经写到模型名（.../models/xxx）时只追加操作名。
            let base = base_url.trim_end_matches('/');
            if base.contains("/models/") {
                return format!("{base}{operation}");
            }
            join_url(base_url, &format!("v1beta/models/{model}{operation}"))
        }
        _ => join_url(base_url, default_api_path(kind)),
    }
}

/// 按协议生成鉴权请求头。
pub fn auth_headers(kind: ProviderKind, api_key: &str) -> Vec<(String, String)> {
    let key = api_key.trim();
    match kind {
        ProviderKind::OpenAi => vec![("Authorization".into(), format!("Bearer {key}"))],
        ProviderKind::Anthropic => vec![
            ("x-api-key".into(), key.to_owned()),
            ("anthropic-version".into(), "2023-06-01".into()),
        ],
        ProviderKind::Gemini => vec![("x-goog-api-key".into(), key.to_owned())],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preset_count_and_recommended() {
        assert_eq!(PRESETS.len(), 16);
        assert!(preset_by_id("openai").is_some());
        assert!(preset_by_id("opencode_go").is_some());
        assert!(preset_by_id("nvidia").is_some());
        assert!(PRESETS.iter().any(|p| p.recommended));
    }

    #[test]
    fn join_url_matches_kotlin_rules() {
        // 末尾带斜杠 / 不带版本段：直接拼接
        assert_eq!(
            join_url("https://api.openai.com/", "v1/chat/completions"),
            "https://api.openai.com/v1/chat/completions"
        );
        // base 已带 /v1 且 path 又是 v1/... → 去重
        assert_eq!(
            join_url("https://api.moonshot.cn/v1", "v1/chat/completions"),
            "https://api.moonshot.cn/v1/chat/completions"
        );
        // base 版本段优先（智谱 v4）
        assert_eq!(
            join_url("https://open.bigmodel.cn/api/paas/v4", "v1/chat/completions"),
            "https://open.bigmodel.cn/api/paas/v4/chat/completions"
        );
        // Gemini 的 v1beta 与 base 去重
        assert_eq!(
            join_url("https://generativelanguage.googleapis.com/v1beta", "v1beta/models/gemini-2.5-pro:generateContent"),
            "https://generativelanguage.googleapis.com/v1beta/models/gemini-2.5-pro:generateContent"
        );
        // 结尾斜杠与空 path
        assert_eq!(join_url("https://x.test/api/", "/v1/models"), "https://x.test/api/v1/models");
        assert_eq!(join_url("https://x.test/v1/", ""), "https://x.test/v1");
    }

    #[test]
    fn version_segment_detection() {
        assert!(version_segment("v1"));
        assert!(version_segment("v4"));
        assert!(version_segment("v1beta"));
        assert!(version_segment("V2"));
        assert!(!version_segment("v"));
        assert!(!version_segment("vx"));
        assert!(!version_segment("api"));
    }

    #[test]
    fn endpoints_for_three_kinds() {
        assert_eq!(
            chat_url(ProviderKind::OpenAi, "https://api.deepseek.com/", "deepseek-chat", true),
            "https://api.deepseek.com/v1/chat/completions"
        );
        assert_eq!(
            chat_url(ProviderKind::Anthropic, "https://api.anthropic.com/", "claude-sonnet-4-5", true),
            "https://api.anthropic.com/v1/messages"
        );
        assert_eq!(
            chat_url(ProviderKind::Gemini, "https://generativelanguage.googleapis.com/", "gemini-2.5-pro", true),
            "https://generativelanguage.googleapis.com/v1beta/models/gemini-2.5-pro:streamGenerateContent?alt=sse"
        );
        assert_eq!(
            chat_url(ProviderKind::Gemini, "https://generativelanguage.googleapis.com/", "gemini-2.5-pro", false),
            "https://generativelanguage.googleapis.com/v1beta/models/gemini-2.5-pro:generateContent"
        );
        assert_eq!(
            models_url(ProviderKind::Gemini, "https://generativelanguage.googleapis.com/"),
            "https://generativelanguage.googleapis.com/v1beta/models"
        );
        assert_eq!(
            models_url(ProviderKind::Anthropic, "https://api.anthropic.com/"),
            "https://api.anthropic.com/v1/models"
        );
    }

    #[test]
    fn auth_headers_per_kind() {
        assert_eq!(
            auth_headers(ProviderKind::OpenAi, "sk-1"),
            vec![("Authorization".to_string(), "Bearer sk-1".to_string())]
        );
        let anth = auth_headers(ProviderKind::Anthropic, "k");
        assert!(anth.iter().any(|(k, v)| k == "x-api-key" && v == "k"));
        assert!(anth.iter().any(|(k, v)| k == "anthropic-version" && v == "2023-06-01"));
        assert_eq!(
            auth_headers(ProviderKind::Gemini, "g"),
            vec![("x-goog-api-key".to_string(), "g".to_string())]
        );
    }
}
