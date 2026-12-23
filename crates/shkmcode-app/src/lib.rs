//! ShkmCode（Rust 重写版 v3）—— Android 纯 Rust 应用入口与 egui UI。
//!
//! 界面按原 Kotlin/Jetpack Compose 版 ShkmCode（AiCode 底座）复刻：
//! - 液态玻璃星空/流星背景（[`backdrop`]）
//! - 聊天页：玻璃顶栏、欢迎空态、用户气泡、Markdown 助手消息、思考态（Codex shimmer + 流星 +
//!   跳动三点）、工具调用卡片、输入栏（模型选择 / 思考档位流速光带 / 发送 / 停止）
//! - 底部弹层：思考强度（开关 + 7 档 + 流速光带）、选择模型（按供应商分组）
//! - 侧栏抽屉：会话 / 文件分段、搜索、会话列表、工作区文件、底部浏览器/设置入口
//! - 宽屏双栏：左侧对话 + 右侧文件树
//! - 设置：通用 / 外观 / 供应商与模型（16 家预设 + 自定义 + 拉取模型）/ 工具授权 / MCP /
//!   备份与还原 / 关于
//! - 终端、文件与编辑器、Git、浏览器、扩展与插件页面
//!
//! 网络与流式协议在 [`net`]；纯逻辑在 `shkmcode-core`（供应商、设置、会话、三协议聊天、
//! SSE 解析、工具与权限策略，均带单测）。

mod backdrop;
mod browser_ui;
mod chat_ui;
mod drawer_ui;
mod files_ui;
mod git_ui;
mod gfx;
mod icons;
mod net;
mod plugins_ui;
mod settings_ui;
mod terminal_ui;
mod theme;
mod widgets;

use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;

use eframe::egui::{
    self, Align2, Color32, FontData, FontDefinitions, FontFamily, FontId, Frame, Pos2, Rect, Sense,
    Stroke, Ui, Vec2,
};
use shkmcode_core::identity;
use shkmcode_core::reasoning::ReasoningEffort;
use shkmcode_core::session::{unix_now, Message, Role, SessionStore};
use shkmcode_core::settings::{AppSettings, ThemeMode};
use shkmcode_core::tools::Workspace;

use net::NetEvent;
use theme::{with_alpha, Palette};
use widgets::{t, IconFn};

#[cfg(target_os = "android")]
static ANDROID_APP: std::sync::OnceLock<winit::platform::android::activity::AndroidApp> =
    std::sync::OnceLock::new();

/// 底部系统手势 / 导航栏预留高度；桌面端只留一点呼吸空间。
pub(crate) fn bottom_inset() -> f32 {
    if cfg!(target_os = "android") {
        26.0
    } else {
        8.0
    }
}

/// 应用内页面。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Screen {
    Chat,
    Terminal,
    Files,
    Git,
    Browser,
    Plugins,
    Settings,
}

impl Screen {
    pub(crate) fn title(self, zh: bool) -> &'static str {
        match (self, zh) {
            (Screen::Chat, true) => "对话",
            (Screen::Chat, false) => "Chat",
            (Screen::Terminal, true) => "终端",
            (Screen::Terminal, false) => "Terminal",
            (Screen::Files, true) => "文件与编辑器",
            (Screen::Files, false) => "Files & Editor",
            (Screen::Git, true) => "Git",
            (Screen::Git, false) => "Git",
            (Screen::Browser, true) => "浏览器",
            (Screen::Browser, false) => "Browser",
            (Screen::Plugins, true) => "扩展与插件",
            (Screen::Plugins, false) => "Plugins",
            (Screen::Settings, true) => "设置",
            (Screen::Settings, false) => "Settings",
        }
    }
}

pub(crate) struct AppPaths {
    pub data_dir: PathBuf,
    pub settings_file: PathBuf,
    pub sessions_file: PathBuf,
    pub mcp_file: PathBuf,
}

fn resolve_data_dir() -> PathBuf {
    #[cfg(target_os = "android")]
    {
        if let Some(app) = ANDROID_APP.get() {
            if let Some(dir) = app.internal_data_path() {
                return dir;
            }
        }
    }
    if let Ok(dir) = std::env::var("SHKMCODE_DATA_DIR") {
        if !dir.trim().is_empty() {
            return PathBuf::from(dir);
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        if !home.trim().is_empty() {
            return PathBuf::from(home).join(".shkmcode-rust");
        }
    }
    std::env::current_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join("shkmcode-data")
}

pub struct ShkmApp {
    pub(crate) zh: bool,
    pub(crate) settings: AppSettings,
    pub(crate) store: SessionStore,
    pub(crate) paths: AppPaths,
    pub(crate) workspace: Workspace,
    pub(crate) screen: Screen,
    pub(crate) system_dark: bool,
    pub(crate) applied_dark: Option<bool>,
    pub(crate) backdrop: Option<backdrop::BackdropSpecs>,
    pub(crate) ui_time: f64,
    // 聊天页状态
    pub(crate) input: String,
    pub(crate) effort_sheet_open: bool,
    pub(crate) model_sheet_open: bool,
    pub(crate) more_menu_open: bool,
    pub(crate) drawer_open: bool,
    pub(crate) drawer_tab: drawer_ui::DrawerTab,
    pub(crate) drawer_search: String,
    pub(crate) chat_running: bool,
    pub(crate) chat_session_id: Option<u64>,
    pub(crate) active_assistant: Option<(u64, usize)>,
    pub(crate) thinking_started: Option<std::time::Instant>,
    pub(crate) cancel: Arc<AtomicBool>,
    pub(crate) tx: Sender<NetEvent>,
    pub(crate) rx: Receiver<NetEvent>,
    pub(crate) expanded: std::collections::HashSet<String>,
    // 各页面状态
    pub(crate) terminal: terminal_ui::TerminalState,
    pub(crate) files: files_ui::FilesState,
    pub(crate) git: git_ui::GitState,
    pub(crate) browser: browser_ui::BrowserState,
    pub(crate) plugins: plugins_ui::PluginsState,
    pub(crate) settings_ui: settings_ui::SettingsState,
    pub(crate) toast: Option<(String, f64)>,
    pub(crate) dev_shot: Option<DevShot>,
}

/// 桌面调试用：定时截屏保存 BMP 后退出（Android 构建不启用）。
pub(crate) struct DevShot {
    pub path: String,
    pub frames_left: u32,
    pub requested: bool,
}

impl ShkmApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        setup_fonts(&cc.egui_ctx);
        let data_dir = resolve_data_dir();
        let _ = std::fs::create_dir_all(&data_dir);
        let paths = AppPaths {
            settings_file: data_dir.join("settings.json"),
            sessions_file: data_dir.join("sessions.json"),
            mcp_file: data_dir.join("mcp.json"),
            data_dir,
        };
        let settings = AppSettings::load_or_default(&paths.settings_file);
        let mut store = SessionStore::load_or_default(&paths.sessions_file);
        store.normalize();
        let workspace_root = workspace_root(&paths, &settings);
        let workspace = Workspace::new(workspace_root);
        let (tx, rx) = channel();
        let zh = settings.language.zh();
        let settings_ui = settings_ui::SettingsState::new(&paths);
        log::info!(
            "ShkmCode v{} (code {}) start; data dir = {}",
            identity::VERSION_NAME,
            identity::VERSION_CODE,
            paths.data_dir.display()
        );
        let mut app = Self {
            zh,
            settings,
            store,
            paths,
            workspace,
            screen: Screen::Chat,
            system_dark: true,
            applied_dark: None,
            backdrop: None,
            ui_time: 0.0,
            input: String::new(),
            effort_sheet_open: false,
            model_sheet_open: false,
            more_menu_open: false,
            drawer_open: false,
            drawer_tab: drawer_ui::DrawerTab::Sessions,
            drawer_search: String::new(),
            chat_running: false,
            chat_session_id: None,
            active_assistant: None,
            thinking_started: None,
            cancel: Arc::new(AtomicBool::new(false)),
            tx,
            rx,
            expanded: std::collections::HashSet::new(),
            terminal: terminal_ui::TerminalState::new(),
            files: files_ui::FilesState::default(),
            git: git_ui::GitState::default(),
            browser: browser_ui::BrowserState::default(),
            plugins: plugins_ui::PluginsState::default(),
            settings_ui,
            toast: None,
            dev_shot: None,
        };
        app.terminal.reset_banner(&app.workspace);
        #[cfg(not(target_os = "android"))]
        app.apply_dev_env();
        app
    }

    /// 桌面调试钩子：SHKMCODE_DEMO / SHKMCODE_SCREEN / SHKMCODE_SHOT / SHKMCODE_WIDTH / SHKMCODE_HEIGHT。
    #[cfg(not(target_os = "android"))]
    fn apply_dev_env(&mut self) {
        use shkmcode_core::providers::ProviderKind;
        use shkmcode_core::session::{Message, Role, Session, ToolCall};
        use shkmcode_core::settings::ProviderConfig;
        use std::env;

        if env::var("SHKMCODE_DEMO").is_ok() {
            self.settings.theme = ThemeMode::Dark;
            self.settings.thinking_enabled = true;
            self.settings.set_effort(ReasoningEffort::High);
            self.settings.providers = vec![
                ProviderConfig {
                    id: "deepseek".into(),
                    preset_id: Some("deepseek".into()),
                    name: "DeepSeek".into(),
                    kind: ProviderKind::OpenAi,
                    base_url: "https://api.deepseek.com/".into(),
                    api_key: "sk-demo-1234567890abcdef".into(),
                    model: "deepseek-reasoner".into(),
                    models: vec!["deepseek-reasoner".into(), "deepseek-chat".into()],
                },
                ProviderConfig {
                    id: "anthropic".into(),
                    preset_id: Some("anthropic".into()),
                    name: "Anthropic".into(),
                    kind: ProviderKind::Anthropic,
                    base_url: "https://api.anthropic.com/".into(),
                    api_key: String::new(),
                    model: "claude-sonnet-4-5".into(),
                    models: vec!["claude-sonnet-4-5".into(), "claude-haiku-4-5".into()],
                },
                ProviderConfig {
                    id: "openai".into(),
                    preset_id: Some("openai".into()),
                    name: "OpenAI".into(),
                    kind: ProviderKind::OpenAi,
                    base_url: "https://api.openai.com/".into(),
                    api_key: "sk-demo-1234567890abcdef".into(),
                    model: "gpt-5.2".into(),
                    models: vec!["gpt-5.2".into(), "gpt-4.1".into(), "o4-mini".into()],
                },
            ];
            self.settings.active_provider_id = Some("deepseek".into());

            let now = unix_now();
            let mut s2 = Session::new(2, now - 7200);
            s2.title = "Rust 工作区结构".into();
            s2.updated_at = now - 3600;
            s2.messages = vec![
                Message::user("帮我看看工作区的文件，并总结项目结构。"),
                Message {
                    role: Role::Assistant,
                    content: String::new(),
                    reasoning: Some(
                        "用户想了解工作区结构。先调用 list_files 查看根目录，再读取 README 概述。".into(),
                    ),
                    tool_calls: vec![ToolCall {
                        id: "call_1".into(),
                        name: "list_files".into(),
                        arguments: r#"{"path":""}"#.into(),
                    }],
                    tool_call_id: None,
                    tool_name: None,
                    created_at: Some(now - 3500),
                    is_error: false,
                },
                Message::tool_result(
                    &ToolCall {
                        id: "call_1".into(),
                        name: "list_files".into(),
                        arguments: r#"{"path":""}"#.into(),
                    },
                    "f  Cargo.toml  (214 B)
f  README.md  (128 B)
d  src/
f  hello.rs  (86 B)",
                    false,
                ),
                Message {
                    role: Role::Assistant,
                    content: "工作区是一个小型 Rust 项目，结构如下：\n\n## 目录结构\n- `hello.rs`：入口示例，打印问候语\n- `README.md`：项目说明\n- `src/`：源码目录\n\n```rust\nfn main() {\n    println!(\"Hello, ShkmCode!\");\n}\n```\n\n需要我继续 **运行** 或 **修改** 其中某个文件吗？".into(),
                    reasoning: Some("查看完目录后整理成结构化的说明，并附上示例代码块。".into()),
                    tool_calls: Vec::new(),
                    tool_call_id: None,
                    tool_name: None,
                    created_at: Some(now - 3400),
                    is_error: false,
                },
            ];
            let mut s1 = Session::new(1, now - 600);
            s1.title = "新会话".into();
            s1.updated_at = now - 200;
            s1.messages = vec![
                Message::user("解释一下 Codex 钟形微光是怎么实现的？"),
                Message {
                    role: Role::Assistant,
                    content: String::new(),
                    reasoning: Some("正在整理 shimmer.rs 的余弦钟形曲线公式…".into()),
                    tool_calls: Vec::new(),
                    tool_call_id: None,
                    tool_name: None,
                    created_at: Some(now - 100),
                    is_error: false,
                },
            ];
            self.store.sessions = vec![s2, s1];
            self.store.current = 1;
            self.store.next_id = 3;
            self.chat_running = true;
            self.chat_session_id = Some(1);
            self.active_assistant = Some((1, 1));
            self.thinking_started = Some(std::time::Instant::now());
            self.input = "继续".into();
            let _ = self.workspace.write_file("hello.rs", "fn main() {\n    println!(\"Hello, ShkmCode!\");\n}\n");
            let _ = self.workspace.write_file("README.md", "# Demo project\n\nShkmCode Rust rewrite demo.\n");
            let _ = self.workspace.write_file("src/main.rs", "fn main() {}\n");
            self.terminal.reset_banner(&self.workspace);
            self.files.refresh(&self.workspace);
        }

        let screen = env::var("SHKMCODE_SCREEN").unwrap_or_default();
        match screen.as_str() {
            "chat2" => {
                self.store.current = 0;
                self.chat_running = false;
                self.chat_session_id = None;
                self.active_assistant = None;
                self.thinking_started = None;
                self.input.clear();
            }
            "welcome" => {
                self.store.current = 0;
                self.store.sessions[0].messages.clear();
                self.store.sessions[0].title = "新会话".into();
                self.chat_running = false;
                self.chat_session_id = None;
                self.active_assistant = None;
                self.thinking_started = None;
                self.input.clear();
            }
            "light" => {
                self.settings.theme = ThemeMode::Light;
                self.store.current = 0;
                self.chat_running = false;
                self.chat_session_id = None;
                self.active_assistant = None;
                self.thinking_started = None;
                self.input.clear();
            }
            "effort" => self.effort_sheet_open = true,
            "model" => self.model_sheet_open = true,
            "drawer" => self.drawer_open = true,
            "drawer_files" => {
                self.drawer_open = true;
                self.drawer_tab = drawer_ui::DrawerTab::Files;
            }
            "more" => self.more_menu_open = true,
            "terminal" => {
                self.screen = Screen::Terminal;
                self.terminal.input = "ls -la".into();
            }
            "files" => {
                self.screen = Screen::Files;
                self.files.open_file(&self.workspace, "hello.rs");
            }
            "git" => {
                self.screen = Screen::Git;
                self.git.refresh(&self.workspace);
            }
            "browser" => {
                self.screen = Screen::Browser;
                self.browser.url = "https://pi.dev/".into();
                self.browser.page = Some(net::PageInfo {
                    url: "https://pi.dev/".into(),
                    status: 200,
                    title: "Pi — a coding agent".into(),
                    text: "Pi is a minimal, extensible coding agent.

- Multi-provider support
- MCP + Codemode
- Terminal-first workflow

Press the address bar above to fetch a real page over HTTP.".into(),
                });
            }
            "plugins" => {
                self.screen = Screen::Plugins;
                self.plugins.refresh(&self.paths);
            }
            "settings" => {
                self.open_screen(Screen::Settings);
            }
            "general" => {
                self.open_screen(Screen::Settings);
                self.settings_ui.page = settings_ui::SettingsPage::General;
            }
            "appearance" | "appearance_light" => {
                if screen == "appearance_light" {
                    self.settings.theme = ThemeMode::Light;
                }
                self.open_screen(Screen::Settings);
                self.settings_ui.page = settings_ui::SettingsPage::Appearance;
            }
            "providers" => {
                self.open_screen(Screen::Settings);
                self.settings_ui.open_providers();
            }
            "editor" => {
                self.open_screen(Screen::Settings);
                self.settings_ui.open_providers();
                self.settings_ui.edit_provider("deepseek", &self.settings);
            }
            "permissions" => {
                self.open_screen(Screen::Settings);
                self.settings_ui.page = settings_ui::SettingsPage::Permissions;
            }
            "mcp" => {
                self.open_screen(Screen::Settings);
                self.settings_ui.page = settings_ui::SettingsPage::Mcp;
            }
            "backup" => {
                self.open_screen(Screen::Settings);
                self.settings_ui.page = settings_ui::SettingsPage::Backup;
            }
            "about" => {
                self.open_screen(Screen::Settings);
                self.settings_ui.page = settings_ui::SettingsPage::About;
            }
            _ => {}
        }
        if let Ok(path) = env::var("SHKMCODE_SHOT") {
            self.dev_shot = Some(DevShot {
                path,
                frames_left: 40,
                requested: false,
            });
        }
    }

    pub(crate) fn save_settings(&mut self) {
        if let Err(e) = self.settings.save(&self.paths.settings_file) {
            self.toast(format!("保存设置失败：{e}"));
        }
    }

    pub(crate) fn save_sessions(&mut self) {
        if let Err(e) = self.store.save(&self.paths.sessions_file) {
            self.toast(format!("保存会话失败：{e}"));
        }
    }

    pub(crate) fn toast(&mut self, text: impl Into<String>) {
        self.toast = Some((text.into(), self.ui_time + 2.4));
    }

    /// 工作区目录变更后重建沙箱对象。
    pub(crate) fn rebuild_workspace(&mut self) {
        let root = workspace_root(&self.paths, &self.settings);
        self.workspace = Workspace::new(root);
        self.files = files_ui::FilesState::default();
        self.terminal.reset_banner(&self.workspace);
    }

    pub(crate) fn effective_effort(&self) -> ReasoningEffort {
        if self.settings.thinking_enabled {
            self.settings.effort()
        } else {
            ReasoningEffort::None
        }
    }

    // ── 事件处理 ────────────────────────────────────────────────

    fn handle_events(&mut self) {
        while let Ok(event) = self.rx.try_recv() {
            match event {
                NetEvent::Chat { session_id, event } => self.on_chat_event(session_id, event),
                NetEvent::Models {
                    provider_id,
                    result,
                } => {
                    self.settings_ui
                        .on_models(&provider_id, result, &mut self.settings);
                    self.save_settings();
                    if let Some(msg) = self.settings_ui
                        .take_notice()
                    {
                        self.toast(msg);
                    }
                }
                NetEvent::Page { url, result } => {
                    self.browser.on_result(&url, result);
                    if let Some(msg) = self.browser.take_notice() {
                        self.toast(msg);
                    }
                }
            }
        }
    }

    fn on_chat_event(&mut self, session_id: u64, event: net::ChatEvent) {
        use net::ChatEvent as E;
        let Some(session_pos) = self.store.sessions.iter().position(|s| s.id == session_id)
        else {
            return;
        };
        match event {
            E::Delta { text, reasoning } => {
                if text.is_empty() && reasoning.is_empty() {
                    return;
                }
                self.ensure_stream_placeholder(session_id);
                if let Some((_, idx)) = self.active_assistant {
                    if let Some(msg) = self.store.sessions[session_pos].messages.get_mut(idx) {
                        if !reasoning.is_empty() {
                            msg.reasoning.get_or_insert_with(String::new).push_str(&reasoning);
                        }
                        if !text.is_empty() {
                            msg.content.push_str(&text);
                        }
                    }
                }
            }
            E::RoundFinished {
                text,
                reasoning,
                tool_calls,
            } => {
                if !text.is_empty() || !reasoning.is_empty() || !tool_calls.is_empty() {
                    self.ensure_stream_placeholder(session_id);
                    if let Some((_, idx)) = self.active_assistant {
                        if let Some(msg) = self.store.sessions[session_pos].messages.get_mut(idx) {
                            msg.content = text;
                            msg.reasoning = if reasoning.is_empty() {
                                None
                            } else {
                                Some(reasoning)
                            };
                            msg.tool_calls = tool_calls.clone();
                            msg.is_error = false;
                        }
                    }
                }
                if !tool_calls.is_empty() {
                    // 下一轮响应会有新的助手占位消息；工具结果依次插在当前助手消息之后。
                    self.active_assistant = None;
                    self.thinking_started = Some(std::time::Instant::now());
                }
                self.save_sessions();
            }
            E::ToolResult {
                call,
                output,
                is_error,
            } => {
                let session = &mut self.store.sessions[session_pos];
                session
                    .messages
                    .push(Message::tool_result(&call, output, is_error));
                session.touch(unix_now());
                self.save_sessions();
            }
            E::Done { error } => {
                let session = &mut self.store.sessions[session_pos];
                // 清理空的流式占位消息
                if let Some((_, idx)) = self.active_assistant {
                    if let Some(msg) = session.messages.get(idx) {
                        let empty = msg.role == Role::Assistant
                            && msg.content.is_empty()
                            && msg.reasoning.as_deref().unwrap_or("").is_empty()
                            && msg.tool_calls.is_empty();
                        if empty && idx == session.messages.len() - 1 {
                            session.messages.pop();
                        }
                    }
                }
                if let Some(err) = error {
                    let mut msg = Message::assistant(format!("请求失败：{err}"));
                    msg.is_error = true;
                    session.messages.push(msg);
                    session.touch(unix_now());
                    self.toast(format!("请求失败：{err}"));
                }
                if self.chat_session_id == Some(session_id) {
                    self.chat_running = false;
                    self.chat_session_id = None;
                    self.thinking_started = None;
                }
                self.active_assistant = None;
                self.save_sessions();
            }
        }
    }

    fn ensure_stream_placeholder(&mut self, session_id: u64) {
        let Some(session_pos) = self.store.sessions.iter().position(|s| s.id == session_id) else {
            return;
        };
        let valid = matches!(self.active_assistant, Some((sid, idx))
            if sid == session_id && idx < self.store.sessions[session_pos].messages.len());
        if valid {
            return;
        }
        // 仅当最后一条不是已完成的助手消息时才新建占位
        let session = &mut self.store.sessions[session_pos];
        let idx = session.messages.len();
        session.messages.push(Message::assistant(""));
        self.active_assistant = Some((session_id, idx));
        if self.thinking_started.is_none() {
            self.thinking_started = Some(std::time::Instant::now());
        }
    }

    // ── 主界面 ──────────────────────────────────────────────────

    fn sub_screen(&mut self, ui: &mut Ui, p: &Palette, time: f32, screen: Screen) {
        let zh = self.zh;
        let top_inset = if cfg!(target_os = "android") { 26.0 } else { 8.0 };
        let mut back = false;
        let mut right_action = false;
        let header_title = match screen {
            Screen::Settings => self.settings_ui.current_title(zh),
            other => other.title(zh),
        };
        let right_label: Option<&'static str> = match screen {
            Screen::Files => Some(t(zh, "刷新", "Refresh")),
            Screen::Git => Some(t(zh, "刷新", "Refresh")),
            Screen::Settings => match self.settings_ui.page {
                settings_ui::SettingsPage::Providers => Some(t(zh, "添加", "Add")),
                _ => None,
            },
            _ => None,
        };

        egui::Panel::top("page_header")
            .frame(Frame::NONE)
            .show(ui, |ui| {
                ui.add_space(top_inset);
                let w = ui.available_width();
                let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 52.0), Sense::hover());
                let painter = ui.painter();
                gfx::glass_bar(painter, rect, p, false);
                // 返回按钮
                let back_rect = Rect::from_min_size(rect.min, Vec2::splat(52.0));
                let back_resp = ui.interact(back_rect, ui.make_persistent_id("page_back"), Sense::click());
                if back_resp.hovered() {
                    painter.circle_filled(
                        back_rect.center(),
                        17.0,
                        with_alpha(p.on_surface, 0.08),
                    );
                }
                icons::arrow_left(painter, back_rect.center(), 22.0, p.on_surface);
                if back_resp.clicked() {
                    back = true;
                }
                painter.text(
                    Pos2::new(rect.left() + 58.0, rect.center().y),
                    Align2::LEFT_CENTER,
                    header_title,
                    FontId::monospace(16.0),
                    p.on_surface,
                );
                if let Some(label) = right_label {
                    let tw = ui
                        .painter()
                        .layout_no_wrap(label.to_owned(), FontId::monospace(13.0), p.primary)
                        .size()
                        .x;
                    let r = Rect::from_min_size(
                        Pos2::new(rect.right() - tw - 30.0, rect.top() + 12.0),
                        Vec2::new(tw + 20.0, 28.0),
                    );
                    let resp = ui.interact(r, ui.make_persistent_id("page_right"), Sense::click());
                    if resp.hovered() {
                        painter.rect_filled(r, 8.0, with_alpha(p.primary, 0.14));
                    }
                    painter.text(
                        r.center(),
                        Align2::CENTER_CENTER,
                        label,
                        FontId::monospace(13.0),
                        p.primary,
                    );
                    if resp.clicked() {
                        right_action = true;
                    }
                }
            });

        if back {
            match screen {
                Screen::Settings => self.settings_ui.go_back(&mut self.screen, &mut self.settings, &mut self.toast, self.ui_time),
                _ => self.screen = Screen::Chat,
            }
        }
        match (screen, right_action) {
            (Screen::Settings, true) => {
                self.settings_ui.start_new_provider(&self.settings);
            }
            (Screen::Files, true) => self.files.refresh(&self.workspace),
            (Screen::Git, true) => self.git.refresh(&self.workspace),
            _ => {}
        }

        egui::CentralPanel::default()
            .frame(Frame::NONE)
            .show(ui, |ui| match screen {
                Screen::Chat => {}
                Screen::Terminal => self.terminal_page(ui, p, time),
                Screen::Files => self.files_page(ui, p, time),
                Screen::Git => self.git_page(ui, p, time),
                Screen::Browser => self.browser_page(ui, p, time),
                Screen::Plugins => self.plugins_page(ui, p, time),
                Screen::Settings => self.settings_page(ui, p, time),
            });
    }

    fn more_menu(&mut self, ctx: &egui::Context, p: &Palette, screen: Rect) {
        let zh = self.zh;
        egui::Area::new(egui::Id::unique("more_menu_scrim"))
            .order(egui::Order::Foreground)
            .fixed_pos(screen.min)
            .show(ctx, |ui| {
                let (rect, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
                if resp.clicked() {
                    self.more_menu_open = false;
                }
                let _ = rect;
            });
        let entries: [(&str, &str, Screen, IconFn); 6] = [
            (t(zh, "终端", "Terminal"), "", Screen::Terminal, icons::terminal),
            (t(zh, "文件与编辑器", "Files & Editor"), "", Screen::Files, icons::code),
            (t(zh, "Git", "Git"), "", Screen::Git, icons::git_branch),
            (t(zh, "浏览器", "Browser"), "", Screen::Browser, icons::globe),
            (t(zh, "扩展与插件", "Plugins"), "", Screen::Plugins, icons::plugin),
            (t(zh, "设置", "Settings"), "", Screen::Settings, icons::sliders),
        ];
        let mut picked: Option<Screen> = None;
        egui::Area::new(egui::Id::unique("more_menu"))
            .order(egui::Order::Foreground)
            .fixed_pos(Pos2::new(screen.right() - 236.0, screen.top() + 66.0))
            .show(ctx, |ui| {
                widgets::card_frame(p, 16.0, if p.dark { 0.92 } else { 0.96 }).show(ui, |ui| {
                    ui.set_width(224.0);
                    ui.add_space(6.0);
                    for (title, _, target, icon) in entries {
                        if widgets::nav_row(ui, p, icon, title, "", "").clicked() {
                            picked = Some(target);
                        }
                    }
                    ui.add_space(4.0);
                });
            });
        if let Some(target) = picked {
            self.more_menu_open = false;
            self.open_screen(target);
        }
    }

    pub(crate) fn open_screen(&mut self, target: Screen) {
        self.screen = target;
        self.drawer_open = false;
        self.more_menu_open = false;
        match target {
            Screen::Settings => {
                self.settings_ui.enter_menu();
            }
            Screen::Files => {
                self.files.refresh(&self.workspace);
            }
            Screen::Git => {
                self.git.refresh(&self.workspace);
            }
            Screen::Browser => {}
            Screen::Terminal => {}
            Screen::Plugins => {
                self.plugins.refresh(&self.paths);
            }
            Screen::Chat => {}
        }
    }

    fn toast_overlay(&mut self, ctx: &egui::Context, p: &Palette, screen: Rect) {
        let Some((text, until)) = &self.toast else {
            return;
        };
        if self.ui_time > *until {
            self.toast = None;
            return;
        }
        let text = text.clone();
        let painter_layouter = ctx.fonts_mut(|f| {
            f.layout_no_wrap(
                text.clone(),
                FontId::monospace(12.5),
                Color32::WHITE,
            )
        });
        let w = painter_layouter.size().x + 32.0;
        let rect = Rect::from_center_size(
            Pos2::new(screen.center().x, screen.bottom() - 120.0),
            Vec2::new(w.min(screen.width() - 32.0), 36.0),
        );
        egui::Area::new(egui::Id::unique("toast"))
            .order(egui::Order::Tooltip)
            .fixed_pos(rect.min)
            .show(ctx, |ui| {
                let (r, _) = ui.allocate_exact_size(rect.size(), Sense::hover());
                ui.painter().rect_filled(
                    r,
                    18.0,
                    with_alpha(if p.dark { Color32::from_rgb(0x2A, 0x2A, 0x32) } else { Color32::from_rgb(0x33, 0x37, 0x43) }, 0.96),
                );
                ui.painter().text(
                    r.center(),
                    Align2::CENTER_CENTER,
                    widgets::truncate_chars(&text, 60),
                    FontId::monospace(12.5),
                    Color32::WHITE,
                );
            });
        ctx.request_repaint();
    }
}

fn workspace_root(paths: &AppPaths, settings: &AppSettings) -> PathBuf {
    if let Some(custom) = settings.workspace_dir.as_ref() {
        let trimmed = custom.trim();
        if !trimmed.is_empty() {
            if trimmed.starts_with('/') {
                return PathBuf::from(trimmed);
            }
            return paths.data_dir.join(trimmed);
        }
    }
    paths.data_dir.join("workspace")
}

impl eframe::App for ShkmApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.ui_time = ctx.input(|i| i.time);
        self.zh = self.settings.language.zh();
        if let Some(theme) = ctx.system_theme() {
            self.system_dark = matches!(theme, egui::Theme::Dark);
        }
        self.handle_events();

        let dark = self.settings.theme.is_dark(self.system_dark);
        let p = Palette::new(dark);
        if self.applied_dark != Some(dark) {
            apply_visuals(&ctx, &p);
            self.applied_dark = Some(dark);
        }
        let t = self.ui_time as f32;
        let animating = self.settings.chat_animations
            || self.chat_running
            || self.toast.is_some()
            || self.drawer_open
            || self.effort_sheet_open
            || self.model_sheet_open
            || self.more_menu_open
            || matches!(self.screen, Screen::Terminal | Screen::Files | Screen::Git)
            || self.screen == Screen::Chat;
        if animating {
            ctx.request_repaint();
        }

        let screen = ctx.content_rect();
        let need_regen = match &self.backdrop {
            Some(b) => {
                (b.size.x - screen.width()).abs() > 0.5
                    || (b.size.y - screen.height()).abs() > 0.5
            }
            None => true,
        };
        if need_regen {
            self.backdrop = Some(backdrop::generate(screen.width(), screen.height()));
        }
        if let Some(specs) = self.backdrop.as_ref() {
            backdrop::paint(ui.painter(), screen, t, &p, specs);
        }

        match self.screen {
            Screen::Chat => self.chat_screen(ui, &ctx, &p, t),
            other => self.sub_screen(ui, &p, t, other),
        }

        // ── 浮层 ──
        if self.screen == Screen::Chat {
            if self.effort_sheet_open {
                self.effort_sheet(&ctx, &p, t, screen);
            }
            if self.model_sheet_open {
                self.model_sheet(&ctx, &p, screen);
            }
            if self.drawer_open {
                self.drawer_overlay(&ctx, &p, screen);
            }
            if self.more_menu_open {
                self.more_menu(&ctx, &p, screen);
            }
        }
        self.toast_overlay(&ctx, &p, screen);

        #[cfg(not(target_os = "android"))]
        if let Some(shot) = &mut self.dev_shot {
            if shot.frames_left > 0 {
                shot.frames_left -= 1;
                ctx.request_repaint();
            } else if !shot.requested {
                shot.requested = true;
                let path = shot.path.clone();
                ctx.request_screenshot(move |image| {
                    if let Err(err) = save_bmp(&path, &image) {
                        eprintln!("screenshot save failed: {err}");
                    }
                    std::process::exit(0);
                });
            }
        }
    }
}

/// 把 egui 截屏写成 24 位 BMP（桌面调试用）。
#[cfg(not(target_os = "android"))]
fn save_bmp(path: &str, image: &std::sync::Arc<egui::ColorImage>) -> std::io::Result<()> {
    let [w, h] = image.resolution();
    let row_bytes = (w * 3 + 3) & !3;
    let data_size = row_bytes * h;
    let file_size = 54 + data_size;
    let mut out = Vec::with_capacity(file_size);
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&(file_size as u32).to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&54u32.to_le_bytes());
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(w as i32).to_le_bytes());
    out.extend_from_slice(&(h as i32).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&24u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&(data_size as u32).to_le_bytes());
    out.extend_from_slice(&2835i32.to_le_bytes());
    out.extend_from_slice(&2835i32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    let pixels = image.pixels();
    for y in (0..h).rev() {
        let mut written = 0usize;
        for x in 0..w {
            let c = pixels[y * w + x];
            out.push(c.b());
            out.push(c.g());
            out.push(c.r());
            written += 3;
        }
        while written < row_bytes {
            out.push(0);
            written += 1;
        }
    }
    std::fs::write(path, out)
}

// ── 字体与主题 ──────────────────────────────────────────────────

fn load_system_cjk_font() -> Option<(Vec<u8>, u32)> {
    const CANDIDATES: &[&str] = &[
        "/system/fonts/NotoSansCJK-Regular.ttc",
        "/system/fonts/NotoSansCJKsc-Regular.otf",
        "/system/fonts/NotoSansSC-Regular.otf",
        "/system/fonts/NotoSansSC-Regular.ttf",
        "/system/fonts/DroidSansFallbackFull.ttf",
        "/system/fonts/DroidSansFallback.ttf",
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/opentype/noto/NotoSansCJKsc-Regular.otf",
        "/usr/share/fonts/truetype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/truetype/wqy/wqy-zenhei.ttc",
        "/usr/share/fonts/truetype/wqy/wqy-microhei.ttc",
        // WSL / 桌面调试时借用 Windows 自带中文字体（Android 上这些路径不存在）
        "/mnt/c/Windows/Fonts/msyh.ttc",
        "/mnt/c/Windows/Fonts/simhei.ttf",
        "/mnt/c/Windows/Fonts/simsun.ttc",
    ];
    for path in CANDIDATES {
        if let Ok(bytes) = std::fs::read(path) {
            if bytes.len() > 1024 {
                return Some((bytes, 0));
            }
        }
    }
    if let Ok(entries) = std::fs::read_dir("/system/fonts") {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_lowercase();
            if (name.contains("cjk")
                || name.contains("notosanssc")
                || name.contains("sourcehan")
                || name.contains("droidsansfallback"))
                && (name.ends_with(".ttf") || name.ends_with(".otf") || name.ends_with(".ttc"))
            {
                if let Ok(bytes) = std::fs::read(entry.path()) {
                    if bytes.len() > 1024 {
                        return Some((bytes, 0));
                    }
                }
            }
        }
    }
    None
}

fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    if let Some((bytes, index)) = load_system_cjk_font() {
        let mut data = FontData::from_owned(bytes);
        data.index = index;
        fonts.font_data.insert("system_cjk".to_owned(), Arc::new(data));
        for family in [FontFamily::Proportional, FontFamily::Monospace] {
            fonts
                .families
                .entry(family)
                .or_default()
                .insert(0, "system_cjk".to_owned());
        }
        log::info!("loaded system CJK font (face index {index})");
    } else {
        log::warn!("no system CJK font found; Chinese glyphs may not render");
    }
    ctx.set_fonts(fonts);
}

fn apply_visuals(ctx: &egui::Context, p: &Palette) {
    let theme_pref = if p.dark {
        egui::ThemePreference::Dark
    } else {
        egui::ThemePreference::Light
    };
    ctx.set_theme(theme_pref);
    let mut v = if p.dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    v.panel_fill = Color32::TRANSPARENT;
    v.window_fill = with_alpha(p.surface, 0.96);
    v.extreme_bg_color = with_alpha(p.surface_variant, 0.55);
    v.faint_bg_color = with_alpha(p.surface_variant, 0.35);
    v.override_text_color = Some(p.on_surface);
    v.window_stroke = Stroke::new(1.0, with_alpha(Color32::WHITE, if p.dark { 0.16 } else { 0.6 }));
    v.window_corner_radius = egui::CornerRadius::same(14);
    v.selection.bg_fill = with_alpha(p.primary, 0.38);
    v.selection.stroke = Stroke::new(1.0, p.primary);
    v.hyperlink_color = p.secondary;
    v.widgets.noninteractive.bg_stroke =
        Stroke::new(1.0, with_alpha(p.outline_variant, 0.5));
    v.widgets.inactive.bg_fill = with_alpha(p.on_surface, 0.06);
    v.widgets.inactive.weak_bg_fill = with_alpha(p.on_surface, 0.05);
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, with_alpha(p.outline_variant, 0.5));
    v.widgets.inactive.fg_stroke = Stroke::new(1.0, p.on_surface);
    v.widgets.hovered.bg_fill = with_alpha(p.primary, 0.16);
    v.widgets.hovered.weak_bg_fill = with_alpha(p.primary, 0.12);
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, with_alpha(p.primary, 0.5));
    v.widgets.active.bg_fill = with_alpha(p.primary, 0.24);
    v.widgets.active.weak_bg_fill = with_alpha(p.primary, 0.2);
    v.widgets.active.bg_stroke = Stroke::new(1.0, p.primary);
    ctx.set_visuals(v);
    ctx.all_styles_mut(|style| {
        style.spacing.item_spacing = Vec2::new(8.0, 8.0);
        style.spacing.button_padding = Vec2::new(10.0, 6.0);
        style.spacing.interact_size = Vec2::new(44.0, 36.0);
        style.spacing.scroll = egui::style::ScrollStyle::thin();
        // Pi 主题：全界面等宽字体
        for (text_style, font_id) in style.text_styles.iter_mut() {
            let size = match text_style {
                egui::TextStyle::Heading => 20.0,
                egui::TextStyle::Body => 14.0,
                egui::TextStyle::Button => 14.0,
                egui::TextStyle::Small => 11.0,
                egui::TextStyle::Monospace => 13.0,
                _ => font_id.size,
            };
            *font_id = FontId::new(size, FontFamily::Monospace);
        }
    });
}

// ── Android 入口（NativeActivity 加载 libshkmcode.so 后调用） ─────

#[cfg(target_os = "android")]
#[no_mangle]
pub fn android_main(app: winit::platform::android::activity::AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default().with_max_level(log::LevelFilter::Info),
    );
    log::info!(
        "ShkmCode Rust android_main start (v{} code {})",
        identity::VERSION_NAME,
        identity::VERSION_CODE
    );
    let _ = ANDROID_APP.set(app.clone());
    let options = eframe::NativeOptions {
        android_app: Some(app),
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    if let Err(err) = eframe::run_native(
        identity::APP_NAME,
        options,
        Box::new(|cc| Ok(Box::new(ShkmApp::new(cc)))),
    ) {
        log::error!("eframe run_native failed: {err}");
    }
}

/// 桌面（WSL/Linux）调试入口：`cargo run -p shkmcode-app --target x86_64-unknown-linux-gnu`。
#[cfg(not(target_os = "android"))]
pub fn run_desktop() -> eframe::Result<()> {
    let _ = env_logger_init();
    let width: f32 = std::env::var("SHKMCODE_WIDTH").ok().and_then(|v| v.parse().ok()).unwrap_or(420.0);
    let height: f32 = std::env::var("SHKMCODE_HEIGHT").ok().and_then(|v| v.parse().ok()).unwrap_or(900.0);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([width, height])
            .with_min_inner_size([360.0, 640.0])
            .with_title(format!("{} v{}", identity::APP_NAME, identity::VERSION_NAME)),
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    eframe::run_native(
        identity::APP_NAME,
        options,
        Box::new(|cc| Ok(Box::new(ShkmApp::new(cc)))),
    )
}

#[cfg(not(target_os = "android"))]
fn env_logger_init() -> bool {
    // 无额外依赖：用 eframe 的 log 门面，默认只保留警告以上输出。
    true
}

