//! 聊天会话与消息模型（对应 Kotlin `ChatSession` / `AgentMessage` / `SessionUseCase`）。
//!
//! 会话保存在应用私有目录的 `sessions.json`；消息结构直接映射三种协议（OpenAI / Anthropic /
//! Gemini）需要的历史字段（工具调用、思考内容、工具结果）。

use std::fs;
use std::io;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

/// 当前 Unix 时间（秒）。
pub fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// 本地时间 HH:MM（东八区，与 Kotlin 侧显示一致）。
pub fn clock_hhmm(ts: u64) -> String {
    let local = (ts + 8 * 3600) % 86400;
    format!("{:02}:{:02}", local / 3600, (local % 3600) / 60)
}

/// 会话标题默认值。
pub const DEFAULT_TITLE: &str = "新会话";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    System,
    User,
    Assistant,
    Tool,
}

/// 一次工具调用（OpenAI `tool_calls` 元素 / Anthropic `tool_use` / Gemini `functionCall`）。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct ToolCall {
    pub id: String,
    pub name: String,
    /// JSON 字符串形式的参数。
    pub arguments: String,
}

/// 一条聊天消息。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Message {
    pub role: Role,
    pub content: String,
    /// 思考过程（OpenAI `reasoning_content` / Anthropic `thinking` / Gemini `thought`）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reasoning: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tool_calls: Vec<ToolCall>,
    /// `role == Tool` 时对应发起调用的 id。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<u64>,
    /// 工具结果是否失败（UI 红色标记）。
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_error: bool,
}

impl Message {
    pub fn user(text: impl Into<String>) -> Self {
        Self {
            role: Role::User,
            content: text.into(),
            reasoning: None,
            tool_calls: Vec::new(),
            tool_call_id: None,
            tool_name: None,
            created_at: Some(unix_now()),
            is_error: false,
        }
    }

    pub fn assistant(text: impl Into<String>) -> Self {
        Self {
            role: Role::Assistant,
            content: text.into(),
            reasoning: None,
            tool_calls: Vec::new(),
            tool_call_id: None,
            tool_name: None,
            created_at: Some(unix_now()),
            is_error: false,
        }
    }

    pub fn tool_result(call: &ToolCall, content: impl Into<String>, is_error: bool) -> Self {
        Self {
            role: Role::Tool,
            content: content.into(),
            reasoning: None,
            tool_calls: Vec::new(),
            tool_call_id: Some(call.id.clone()),
            tool_name: Some(call.name.clone()),
            created_at: Some(unix_now()),
            is_error,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Session {
    pub id: u64,
    pub title: String,
    pub created_at: u64,
    pub updated_at: u64,
    #[serde(default)]
    pub provider_id: Option<String>,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub messages: Vec<Message>,
}

impl Session {
    pub fn new(id: u64, now: u64) -> Self {
        Self {
            id,
            title: DEFAULT_TITLE.to_string(),
            created_at: now,
            updated_at: now,
            provider_id: None,
            model: None,
            messages: Vec::new(),
        }
    }

    /// 首条用户消息决定会话标题（截断 24 个字符）。
    pub fn auto_title(&mut self, text: &str) {
        if self.title != DEFAULT_TITLE {
            return;
        }
        let cleaned: String = text
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .chars()
            .take(24)
            .collect();
        if !cleaned.is_empty() {
            self.title = cleaned;
        }
    }

    pub fn touch(&mut self, now: u64) {
        self.updated_at = now;
    }

    pub fn is_empty(&self) -> bool {
        self.messages.is_empty()
    }

    pub fn last_message(&self) -> Option<&Message> {
        self.messages.last()
    }
}

/// 会话仓库（`sessions.json`）。
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SessionStore {
    #[serde(default)]
    pub sessions: Vec<Session>,
    #[serde(default)]
    pub current: usize,
    #[serde(default = "default_next_id")]
    pub next_id: u64,
}

fn default_next_id() -> u64 {
    1
}

impl Default for SessionStore {
    fn default() -> Self {
        Self {
            sessions: vec![Session::new(1, unix_now())],
            current: 0,
            next_id: 2,
        }
    }
}

impl SessionStore {
    pub fn load_or_default(path: &Path) -> Self {
        match fs::read_to_string(path) {
            Ok(text) => {
                let mut store = serde_json::from_str::<SessionStore>(&text).unwrap_or_default();
                store.normalize();
                store
            }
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

    pub fn normalize(&mut self) {
        if self.sessions.is_empty() {
            self.sessions.push(Session::new(1, unix_now()));
            self.current = 0;
            self.next_id = self.next_id.max(2);
        }
        if self.current >= self.sessions.len() {
            self.current = 0;
        }
        let max_id = self.sessions.iter().map(|s| s.id).max().unwrap_or(0);
        self.next_id = self.next_id.max(max_id + 1);
    }

    pub fn current(&self) -> &Session {
        &self.sessions[self.current.min(self.sessions.len().saturating_sub(1))]
    }

    pub fn current_mut(&mut self) -> &mut Session {
        let idx = self.current.min(self.sessions.len().saturating_sub(1));
        &mut self.sessions[idx]
    }

    /// 新建空会话并切换为当前，返回索引。
    pub fn new_session(&mut self, now: u64) -> usize {
        let id = self.next_id;
        self.next_id += 1;
        self.sessions.push(Session::new(id, now));
        self.current = self.sessions.len() - 1;
        self.current
    }

    pub fn select(&mut self, idx: usize) {
        if idx < self.sessions.len() {
            self.current = idx;
        }
    }

    pub fn delete(&mut self, idx: usize) {
        if idx >= self.sessions.len() {
            return;
        }
        self.sessions.remove(idx);
        if self.sessions.is_empty() {
            self.sessions.push(Session::new(1, unix_now()));
            self.next_id = self.next_id.max(2);
        }
        if self.current >= self.sessions.len() {
            self.current = self.sessions.len() - 1;
        } else if idx < self.current {
            self.current -= 1;
        }
    }

    /// 按最近更新时间倒序返回索引列表（抽屉会话列表用）。
    pub fn sorted_indices(&self) -> Vec<usize> {
        let mut idx: Vec<usize> = (0..self.sessions.len()).collect();
        idx.sort_by(|a, b| {
            let (sa, sb) = (&self.sessions[*a], &self.sessions[*b]);
            sb.updated_at
                .cmp(&sa.updated_at)
                .then_with(|| sb.id.cmp(&sa.id))
        });
        idx
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_store_has_one_empty_session() {
        let store = SessionStore::default();
        assert_eq!(store.sessions.len(), 1);
        assert!(store.current().is_empty());
        assert_eq!(store.current().title, DEFAULT_TITLE);
    }

    #[test]
    fn new_session_select_and_delete() {
        let mut store = SessionStore::default();
        let i = store.new_session(100);
        assert_eq!(i, 1);
        assert_eq!(store.current().id, 2);
        store.select(0);
        assert_eq!(store.current().id, 1);
        store.delete(0);
        assert_eq!(store.sessions.len(), 1);
        assert_eq!(store.current().id, 2);
        store.delete(0);
        assert_eq!(store.sessions.len(), 1);
        assert_eq!(store.current().id, 1);
    }

    #[test]
    fn auto_title_uses_first_message_and_truncates() {
        let mut s = Session::new(1, 0);
        s.auto_title("  帮我实现一个 Rust 的对话应用，支持流式输出和工具调用  ");
        assert!(s.title.starts_with("帮我实现一个 Rust 的对话应用"));
        assert!(s.title.chars().count() <= 24);
        s.auto_title("第二条不会覆盖");
        assert!(!s.title.contains("第二条"));
    }

    #[test]
    fn sorted_indices_newest_first() {
        let mut store = SessionStore::default();
        store.sessions[0].updated_at = 10;
        store.new_session(20);
        let order = store.sorted_indices();
        assert_eq!(order, vec![1, 0]);
    }

    #[test]
    fn session_store_roundtrip() {
        let dir = std::env::temp_dir().join(format!("shkm-sessions-{}", std::process::id()));
        let path = dir.join("sessions.json");
        let mut store = SessionStore::default();
        store.new_session(now_secs_test());
        store.current_mut().title = "测试会话".into();
        store
            .current_mut()
            .messages
            .push(Message::user("你好"));
        store
            .current_mut()
            .messages
            .push(Message::assistant("你好，有什么可以帮你？"));
        store.save(&path).unwrap();
        let loaded = SessionStore::load_or_default(&path);
        assert_eq!(loaded.sessions.len(), 2);
        assert_eq!(loaded.current().title, "测试会话");
        assert_eq!(loaded.current().messages.len(), 2);
        let _ = fs::remove_dir_all(&dir);
    }

    fn now_secs_test() -> u64 {
        unix_now()
    }

    #[test]
    fn tool_result_message_keeps_call_reference() {
        let call = ToolCall {
            id: "c1".into(),
            name: "read_file".into(),
            arguments: "{\"path\":\"a.txt\"}".into(),
        };
        let msg = Message::tool_result(&call, "文件内容", false);
        assert_eq!(msg.role, Role::Tool);
        assert_eq!(msg.tool_call_id.as_deref(), Some("c1"));
        assert_eq!(msg.tool_name.as_deref(), Some("read_file"));
        assert!(!msg.is_error);
    }

    #[test]
    fn clock_format_shanghai() {
        // 1970-01-01 00:00:00 UTC → 08:00
        assert_eq!(clock_hhmm(0), "08:00");
        // 16:05 UTC → 次日 00:05
        assert_eq!(clock_hhmm(16 * 3600 + 300), "00:05");
    }
}
