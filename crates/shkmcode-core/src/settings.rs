//! 应用设置与供应商配置的持久化（JSON 文件，位于应用私有目录）。
//!
//! 对应 Kotlin 版 `AIProviderConfig` / DataStore 设置项；Rust 版用单个 `settings.json`
//! 承载主题、供应商、思考档位、语言与安全开关。API Key 只存在应用私有目录（等价
//! Kotlin 侧「凭据保存在应用私有存储」的约束）。

use std::fs;
use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::providers::{preset_by_id, ProviderKind, ProviderPreset};
use crate::reasoning::ReasoningEffort;

/// 主题模式（对应 Kotlin 外观设置的浅色 / 深色 / 跟随系统）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    Light,
    Dark,
    System,
}

impl ThemeMode {
    pub const ALL: [ThemeMode; 3] = [Self::Light, Self::Dark, Self::System];

    pub fn label(self, zh: bool) -> &'static str {
        match (self, zh) {
            (Self::Light, true) => "浅色",
            (Self::Light, false) => "Light",
            (Self::Dark, true) => "深色",
            (Self::Dark, false) => "Dark",
            (Self::System, true) => "跟随系统",
            (Self::System, false) => "System",
        }
    }

    pub fn is_dark(self, system_dark: bool) -> bool {
        match self {
            Self::Light => false,
            Self::Dark => true,
            Self::System => system_dark,
        }
    }
}

/// 界面语言（简体中文 / English）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    Zh,
    En,
}

impl Lang {
    pub fn zh(self) -> bool {
        matches!(self, Lang::Zh)
    }

    pub fn label(self) -> &'static str {
        match self {
            Lang::Zh => "简体中文",
            Lang::En => "English",
        }
    }

    /// 行内双语选择。
    pub fn t(self, zh: &'static str, en: &'static str) -> &'static str {
        if self.zh() {
            zh
        } else {
            en
        }
    }
}

impl Default for Lang {
    fn default() -> Self {
        Lang::Zh
    }
}

/// 单个已配置的供应商（可来自内置预设，也可完全自定义）。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProviderConfig {
    /// 配置实例唯一 id（同一预设可添加多份，如多 Key 轮换）。
    pub id: String,
    /// 来源预设 id（自定义供应商为 None）。
    pub preset_id: Option<String>,
    pub name: String,
    pub kind: ProviderKind,
    pub base_url: String,
    #[serde(default)]
    pub api_key: String,
    #[serde(default)]
    pub model: String,
    #[serde(default)]
    pub models: Vec<String>,
}

impl ProviderConfig {
    /// 从内置预设生成一份新配置。`taken` 用来避免 id 冲突。
    pub fn from_preset(preset: &ProviderPreset, taken: &[ProviderConfig]) -> Self {
        let id = unique_id(preset.id, taken);
        Self {
            id,
            preset_id: Some(preset.id.to_string()),
            name: preset.name.to_string(),
            kind: preset.kind,
            base_url: preset.base_url.to_string(),
            api_key: String::new(),
            model: preset
                .default_models
                .first()
                .copied()
                .unwrap_or_default()
                .to_string(),
            models: preset.default_models.iter().map(|s| s.to_string()).collect(),
        }
    }

    /// 完全自定义的空白供应商。
    pub fn custom(taken: &[ProviderConfig]) -> Self {
        Self {
            id: unique_id("custom", taken),
            preset_id: None,
            name: "自定义供应商".to_string(),
            kind: ProviderKind::OpenAi,
            base_url: String::new(),
            api_key: String::new(),
            model: String::new(),
            models: Vec::new(),
        }
    }

    pub fn is_configured(&self) -> bool {
        !self.base_url.trim().is_empty() && !self.model.trim().is_empty()
    }

    pub fn masked_key(&self) -> String {
        let k = self.api_key.trim();
        if k.is_empty() {
            return String::new();
        }
        let chars: Vec<char> = k.chars().collect();
        if chars.len() <= 8 {
            return "••••".to_string();
        }
        format!(
            "{}…{}",
            chars[..4].iter().collect::<String>(),
            chars[chars.len() - 4..].iter().collect::<String>()
        )
    }
}

fn unique_id(base: &str, taken: &[ProviderConfig]) -> String {
    let base = if base.is_empty() { "provider" } else { base };
    if !taken.iter().any(|p| p.id == base) {
        return base.to_string();
    }
    let mut n = 2;
    loop {
        let candidate = format!("{base}-{n}");
        if !taken.iter().any(|p| p.id == candidate) {
            return candidate;
        }
        n += 1;
    }
}

pub const SETTINGS_VERSION: u32 = 1;

/// 全局设置（对应 Kotlin 多个 DataStore 仓库的聚合）。
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AppSettings {
    #[serde(default = "default_settings_version")]
    pub version: u32,
    #[serde(default = "default_theme")]
    pub theme: ThemeMode,
    #[serde(default = "default_true")]
    pub chat_animations: bool,
    #[serde(default)]
    pub safety_interception_disabled: bool,
    #[serde(default = "default_true")]
    pub thinking_enabled: bool,
    /// 上次选择的思考档位（ReasoningEffort::api_value）。
    #[serde(default = "default_effort")]
    pub reasoning_effort: String,
    #[serde(default)]
    pub active_provider_id: Option<String>,
    #[serde(default)]
    pub providers: Vec<ProviderConfig>,
    #[serde(default)]
    pub language: Lang,
    /// 系统提示词；为空时使用内置 Pi 风格提示词。
    #[serde(default)]
    pub system_prompt: String,
    /// 工作区根目录；为空时使用应用私有目录下的 `workspace`。
    #[serde(default)]
    pub workspace_dir: Option<String>,
    #[serde(default)]
    pub show_reasoning: bool,
    #[serde(default = "default_font_size")]
    pub editor_font_size: f32,
    #[serde(default = "default_font_size")]
    pub terminal_font_size: f32,
    #[serde(default = "default_true")]
    pub stream_response: bool,
}

fn default_settings_version() -> u32 {
    SETTINGS_VERSION
}
fn default_theme() -> ThemeMode {
    ThemeMode::Dark
}
fn default_true() -> bool {
    true
}
fn default_effort() -> String {
    "medium".to_string()
}
fn default_font_size() -> f32 {
    14.0
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            version: SETTINGS_VERSION,
            theme: default_theme(),
            chat_animations: true,
            safety_interception_disabled: false,
            thinking_enabled: true,
            reasoning_effort: default_effort(),
            active_provider_id: None,
            providers: Vec::new(),
            language: Lang::default(),
            system_prompt: String::new(),
            workspace_dir: None,
            show_reasoning: true,
            editor_font_size: default_font_size(),
            terminal_font_size: default_font_size(),
            stream_response: true,
        }
    }
}

impl AppSettings {
    /// 从 JSON 文件加载；文件不存在或解析失败时回退默认设置（与 Kotlin 首启一致）。
    pub fn load_or_default(path: &Path) -> Self {
        match fs::read_to_string(path) {
            Ok(text) => serde_json::from_str::<AppSettings>(&text).unwrap_or_default(),
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        fs::write(path, json)
    }

    pub fn effort(&self) -> ReasoningEffort {
        ReasoningEffort::from_api_value(self.reasoning_effort.trim())
            .unwrap_or(ReasoningEffort::Medium)
    }

    pub fn set_effort(&mut self, effort: ReasoningEffort) {
        self.reasoning_effort = effort.api_value().to_string();
    }

    /// 当前生效的供应商：优先 `active_provider_id`，否则第一个已配置的供应商。
    pub fn active_provider(&self) -> Option<&ProviderConfig> {
        if let Some(id) = &self.active_provider_id {
            if let Some(p) = self.providers.iter().find(|p| &p.id == id) {
                return Some(p);
            }
        }
        self.providers
            .iter()
            .find(|p| p.is_configured())
            .or_else(|| self.providers.first())
    }

    pub fn provider(&self, id: &str) -> Option<&ProviderConfig> {
        self.providers.iter().find(|p| p.id == id)
    }

    pub fn provider_mut(&mut self, id: &str) -> Option<&mut ProviderConfig> {
        self.providers.iter_mut().find(|p| p.id == id)
    }

    /// 新增 / 覆盖供应商配置；若尚无 active 则自动设为当前。
    pub fn upsert_provider(&mut self, cfg: ProviderConfig) {
        if let Some(slot) = self.providers.iter_mut().find(|p| p.id == cfg.id) {
            *slot = cfg;
        } else {
            self.providers.push(cfg);
        }
        if self.active_provider_id.is_none() {
            self.active_provider_id = self.providers.last().map(|p| p.id.clone());
        }
    }

    pub fn remove_provider(&mut self, id: &str) {
        self.providers.retain(|p| p.id != id);
        if self.active_provider_id.as_deref() == Some(id) {
            self.active_provider_id = self
                .providers
                .iter()
                .find(|p| p.is_configured())
                .or_else(|| self.providers.first())
                .map(|p| p.id.clone());
        }
    }

    pub fn add_preset_provider(&mut self, preset_id: &str) -> Option<ProviderConfig> {
        let preset = preset_by_id(preset_id)?;
        let cfg = ProviderConfig::from_preset(preset, &self.providers);
        let id = cfg.id.clone();
        self.upsert_provider(cfg.clone());
        if self.active_provider_id.is_none() {
            self.active_provider_id = Some(id);
        }
        Some(cfg)
    }

    pub fn set_active_provider(&mut self, id: &str) {
        if self.providers.iter().any(|p| p.id == id) {
            self.active_provider_id = Some(id.to_string());
        }
    }

    /// 默认系统提示词（Pi 路线：简洁、直接动手、容器是隔离边界）。
    pub fn effective_system_prompt(&self) -> String {
        let custom = self.system_prompt.trim();
        if !custom.is_empty() {
            return custom.to_string();
        }
        DEFAULT_SYSTEM_PROMPT.to_string()
    }
}

pub const DEFAULT_SYSTEM_PROMPT: &str = "你是 ShkmCode 中的编程助手，运行在用户的 Android 设备上。\n\
遵循 Pi 的极简路线：直接用工具动手解决问题，回答简洁、准确，先给结论再给必要的解释。\n\
你可以使用本地工作区工具（list_files、read_file、write_file、edit_file、search_code、run_command）查看和修改文件、执行命令。\n\
所有工具调用已按 Pi 路线自动放行，工作区目录是当前项目的边界；不要访问工作区之外的路径。\n\
默认使用中文回复；代码、命令、路径与报错原文保持原样。";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_settings_are_sensible() {
        let s = AppSettings::default();
        assert_eq!(s.effort(), ReasoningEffort::Medium);
        assert!(s.chat_animations);
        assert!(!s.safety_interception_disabled);
        assert!(s.active_provider().is_none());
        assert!(!s.effective_system_prompt().is_empty());
    }

    #[test]
    fn add_preset_provider_and_unique_ids() {
        let mut s = AppSettings::default();
        let a = s.add_preset_provider("openai").unwrap();
        assert_eq!(a.id, "openai");
        assert_eq!(a.model, "gpt-5.2");
        assert_eq!(s.active_provider_id.as_deref(), Some("openai"));
        let b = s.add_preset_provider("openai").unwrap();
        assert_eq!(b.id, "openai-2");
        assert_eq!(s.providers.len(), 2);
        assert_eq!(s.add_preset_provider("nope"), None);
    }

    #[test]
    fn remove_provider_switches_active() {
        let mut s = AppSettings::default();
        s.add_preset_provider("deepseek");
        s.add_preset_provider("moonshotai");
        s.set_active_provider("moonshotai");
        s.remove_provider("moonshotai");
        assert_eq!(s.active_provider_id.as_deref(), Some("deepseek"));
        s.remove_provider("deepseek");
        assert!(s.active_provider().is_none());
    }

    #[test]
    fn custom_provider_and_masking() {
        let mut s = AppSettings::default();
        let mut c = ProviderConfig::custom(&s.providers);
        assert_eq!(c.id, "custom");
        assert!(!c.is_configured());
        c.base_url = "https://example.com/v1".into();
        c.model = "m".into();
        c.api_key = "sk-1234567890abcdef".into();
        assert!(c.is_configured());
        assert_eq!(c.masked_key(), "sk-1…cdef");
        c.api_key = "short".into();
        assert_eq!(c.masked_key(), "••••");
        s.upsert_provider(c);
        assert_eq!(s.active_provider().unwrap().id, "custom");
    }

    #[test]
    fn settings_roundtrip_file() {
        let dir = std::env::temp_dir().join(format!("shkm-settings-{}", std::process::id()));
        let path = dir.join("settings.json");
        let mut s = AppSettings::default();
        s.add_preset_provider("openai");
        s.provider_mut("openai").unwrap().api_key = "sk-test".into();
        s.set_effort(ReasoningEffort::High);
        s.language = Lang::En;
        s.theme = ThemeMode::Light;
        s.save(&path).unwrap();
        let loaded = AppSettings::load_or_default(&path);
        assert_eq!(loaded.language, Lang::En);
        assert_eq!(loaded.theme, ThemeMode::Light);
        assert_eq!(loaded.effort(), ReasoningEffort::High);
        assert_eq!(loaded.providers[0].api_key, "sk-test");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn corrupt_file_falls_back_to_default() {
        let dir = std::env::temp_dir().join(format!("shkm-settings-bad-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.json");
        fs::write(&path, "{not json").unwrap();
        let loaded = AppSettings::load_or_default(&path);
        assert_eq!(loaded.version, SETTINGS_VERSION);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn theme_mode_system_follows_dark_flag() {
        assert!(!ThemeMode::Light.is_dark(true));
        assert!(ThemeMode::Dark.is_dark(false));
        assert!(ThemeMode::System.is_dark(true));
        assert!(!ThemeMode::System.is_dark(false));
    }
}
