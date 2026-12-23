//! 设置页：通用 / 外观 / 供应商与模型 / 工具授权 / MCP / 备份与还原 / 关于。

use std::time::Instant;

use eframe::egui::{
    self, Align, Align2, Color32, FontId, Frame, Layout, Pos2, RichText, Sense, Stroke, Ui, Vec2,
};
use shkmcode_core::permission::{AgentMode, ToolPermissionPolicyEngine, PI_ROUTE_AUTO_APPROVE};
use shkmcode_core::providers::{preset_by_id, ProviderKind, ProviderPreset, PRESETS};
use shkmcode_core::reasoning::ReasoningEffort;
use shkmcode_core::settings::{AppSettings, Lang, ProviderConfig, ThemeMode};
use shkmcode_core::tools::tool_specs;
use shkmcode_core::identity;

use crate::icons;
use crate::net;
use crate::theme::{with_alpha, Palette};
use crate::widgets::{self, t};
use crate::{AppPaths, Screen, ShkmApp};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum SettingsPage {
    Menu,
    General,
    Appearance,
    Providers,
    ProviderEditor,
    Permissions,
    Mcp,
    Backup,
    About,
}

pub(crate) struct ProviderEditor {
    pub cfg: ProviderConfig,
    pub is_new: bool,
    pub key_visible: bool,
    pub fetching: bool,
    pub fetch_error: Option<String>,
}

pub(crate) struct SettingsState {
    pub page: SettingsPage,
    pub provider_editor: Option<ProviderEditor>,
    pub preset_picker: bool,
    pub search: String,
    pub confirm_reset: bool,
    pub confirm_clear_sessions: bool,
    pub mcp_text: String,
    pub export_result: Option<String>,
    notice: Option<String>,
}

const DEFAULT_MCP_JSON: &str = r#"{
  "mcpServers": {
    "rea": {
      "command": "rea",
      "args": ["mcp"]
    }
  }
}"#;

impl SettingsState {
    pub fn new(paths: &AppPaths) -> Self {
        let mcp_text = std::fs::read_to_string(&paths.mcp_file)
            .unwrap_or_else(|_| DEFAULT_MCP_JSON.to_string());
        Self {
            page: SettingsPage::Menu,
            provider_editor: None,
            preset_picker: false,
            search: String::new(),
            confirm_reset: false,
            confirm_clear_sessions: false,
            mcp_text,
            export_result: None,
            notice: None,
        }
    }

    pub fn take_notice(&mut self) -> Option<String> {
        self.notice.take()
    }

    pub fn enter_menu(&mut self) {
        self.page = SettingsPage::Menu;
        self.provider_editor = None;
        self.preset_picker = false;
    }

    pub fn open_providers(&mut self) {
        self.page = SettingsPage::Providers;
        self.provider_editor = None;
        self.preset_picker = false;
    }

    pub fn edit_provider(&mut self, id: &str, settings: &AppSettings) {
        if let Some(p) = settings.provider(id) {
            self.provider_editor = Some(ProviderEditor {
                cfg: p.clone(),
                is_new: false,
                key_visible: false,
                fetching: false,
                fetch_error: None,
            });
            self.page = SettingsPage::ProviderEditor;
            self.preset_picker = false;
        }
    }

    pub fn start_new_provider(&mut self, _settings: &AppSettings) {
        self.page = SettingsPage::Providers;
        self.preset_picker = !self.preset_picker;
    }

    pub fn start_from_preset(&mut self, preset: &ProviderPreset, settings: &AppSettings) {
        self.provider_editor = Some(ProviderEditor {
            cfg: ProviderConfig::from_preset(preset, &settings.providers),
            is_new: true,
            key_visible: false,
            fetching: false,
            fetch_error: None,
        });
        self.page = SettingsPage::ProviderEditor;
        self.preset_picker = false;
    }

    pub fn start_custom(&mut self, settings: &AppSettings) {
        self.provider_editor = Some(ProviderEditor {
            cfg: ProviderConfig::custom(&settings.providers),
            is_new: true,
            key_visible: false,
            fetching: false,
            fetch_error: None,
        });
        self.page = SettingsPage::ProviderEditor;
        self.preset_picker = false;
    }

    pub fn current_title(&self, zh: bool) -> &'static str {
        match self.page {
            SettingsPage::Menu => t(zh, "设置", "Settings"),
            SettingsPage::General => t(zh, "通用", "General"),
            SettingsPage::Appearance => t(zh, "外观", "Appearance"),
            SettingsPage::Providers | SettingsPage::ProviderEditor => {
                t(zh, "供应商与模型", "Providers & Models")
            }
            SettingsPage::Permissions => t(zh, "工具授权", "Tool permissions"),
            SettingsPage::Mcp => t(zh, "MCP 与 Codemode", "MCP & Codemode"),
            SettingsPage::Backup => t(zh, "备份与还原", "Backup & restore"),
            SettingsPage::About => t(zh, "关于", "About"),
        }
    }

    pub fn go_back(
        &mut self,
        screen: &mut Screen,
        _settings: &mut AppSettings,
        _toast: &mut Option<(String, f64)>,
        _now: f64,
    ) {
        match self.page {
            SettingsPage::Menu => *screen = Screen::Chat,
            SettingsPage::ProviderEditor => {
                self.page = SettingsPage::Providers;
                self.provider_editor = None;
            }
            _ => self.page = SettingsPage::Menu,
        }
    }

    pub fn on_models(
        &mut self,
        provider_id: &str,
        result: Result<Vec<String>, String>,
        settings: &mut AppSettings,
    ) {
        let in_editor = self
            .provider_editor
            .as_ref()
            .map(|e| e.cfg.id == provider_id)
            .unwrap_or(false);
        if in_editor {
            if let Some(editor) = self.provider_editor.as_mut() {
                editor.fetching = false;
                match &result {
                    Ok(models) => {
                        editor.fetch_error = None;
                        editor.cfg.models = models.clone();
                        if editor.cfg.model.trim().is_empty() {
                            if let Some(first) = models.first() {
                                editor.cfg.model = first.clone();
                            }
                        }
                    }
                    Err(e) => editor.fetch_error = Some(e.clone()),
                }
            }
        }
        match result {
            Ok(models) => {
                if !in_editor {
                    if let Some(p) = settings.provider_mut(provider_id) {
                        p.models = models.clone();
                    }
                }
                self.notice = Some(format!("已拉取 {} 个模型", models.len()));
            }
            Err(e) => self.notice = Some(format!("拉取模型失败：{e}")),
        }
    }
}

impl ShkmApp {
    pub(crate) fn settings_page(&mut self, ui: &mut Ui, p: &Palette, time: f32) {
        match self.settings_ui.page {
            SettingsPage::Menu => self.settings_menu(ui, p),
            SettingsPage::General => self.settings_general(ui, p),
            SettingsPage::Appearance => self.settings_appearance(ui, p, time),
            SettingsPage::Providers => self.settings_providers(ui, p),
            SettingsPage::ProviderEditor => self.settings_provider_editor(ui, p),
            SettingsPage::Permissions => self.settings_permissions(ui, p),
            SettingsPage::Mcp => self.settings_mcp(ui, p),
            SettingsPage::Backup => self.settings_backup(ui, p),
            SettingsPage::About => self.settings_about(ui, p),
        }
        if let Some(msg) = self.settings_ui.notice.take() {
            self.toast(msg);
        }
    }

    // ── 菜单 ────────────────────────────────────────────────────

    fn settings_menu(&mut self, ui: &mut Ui, p: &Palette) {
        let zh = self.zh;
        let _ = &self.settings_ui.search;
        let active_provider = self
            .settings
            .active_provider()
            .map(|pr| format!("{} · {}", pr.name, pr.model))
            .unwrap_or_else(|| t(zh, "未配置", "not configured").to_string());
        let provider_count = self.settings.providers.len();
        let query = self.settings_ui.search.trim().to_lowercase();

        let entries: Vec<(SettingsPage, String, String, widgets::IconFn, &'static str)> = vec![
            (
                SettingsPage::General,
                t(zh, "通用", "General").to_string(),
                t(zh, "语言、工作区目录、系统提示词、流式输出", "Language, workspace, system prompt, streaming").to_string(),
                icons::sliders,
                "",
            ),
            (
                SettingsPage::Appearance,
                t(zh, "外观", "Appearance").to_string(),
                format!(
                    "{} · {}",
                    self.settings.theme.label(zh),
                    t(zh, "Pi 配色 / 思考动画 / 字体", "Pi palette / animations / fonts")
                ),
                icons::palette,
                "",
            ),
            (
                SettingsPage::Providers,
                t(zh, "供应商与模型", "Providers & models").to_string(),
                format!(
                    "{} · {} {}",
                    active_provider,
                    provider_count,
                    t(zh, "家已配置", "configured")
                ),
                icons::cpu,
                "",
            ),
            (
                SettingsPage::Permissions,
                t(zh, "工具授权", "Tool permissions").to_string(),
                if self.settings.safety_interception_disabled {
                    t(zh, "Pi 路线自动放行 · 安全拦截已关闭", "Pi route auto-approve · safety off").to_string()
                } else {
                    t(zh, "Pi 路线自动放行 · 灾难性 rm 防护开启", "Pi route auto-approve · rm guard on").to_string()
                },
                icons::shield,
                "",
            ),
            (
                SettingsPage::Mcp,
                t(zh, "MCP 与 Codemode", "MCP & Codemode").to_string(),
                t(zh, "维护 mcp.json（容器内 Pi CLI 读取同一份配置）", "Edit mcp.json read by the Pi CLI").to_string(),
                icons::link,
                "",
            ),
            (
                SettingsPage::Backup,
                t(zh, "备份与还原", "Backup & restore").to_string(),
                t(zh, "导出设置、重置设置与会话", "Export settings, reset settings and chats").to_string(),
                icons::download,
                "",
            ),
            (
                SettingsPage::About,
                t(zh, "关于", "About").to_string(),
                format!("ShkmCode v{} · Rust 重写版", identity::VERSION_NAME),
                icons::info,
                "",
            ),
        ];
        let mut picked: Option<SettingsPage> = None;
        let mut go_plugins = false;
        egui::ScrollArea::vertical()
            .id_salt("settings_menu_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                widgets::centered_column(ui, 720.0, |ui| {
                    ui.add_space(10.0);
                    widgets::text_edit(
                        ui,
                        p,
                        &mut self.settings_ui.search,
                        t(zh, "搜索设置项", "Search settings"),
                        13.0,
                        ui.available_width() - 22.0,
                    );
                    ui.add_space(8.0);
                    let mut first_group = true;
                    for (page, title, subtitle, icon, _) in entries {
                        if !query.is_empty()
                            && !title.to_lowercase().contains(&query)
                            && !subtitle.to_lowercase().contains(&query)
                        {
                            continue;
                        }
                        if first_group {
                            widgets::section_title(ui, p, t(zh, "常用", "General"));
                            first_group = false;
                        }
                        if widgets::nav_row(ui, p, icon, &title, &subtitle, "").clicked() {
                            picked = Some(page);
                        }
                    }
                    if query.is_empty() || "插件".contains(&query) || "plugins".contains(&query) {
                        widgets::section_title(ui, p, t(zh, "扩展", "Extensions"));
                        if widgets::nav_row(
                            ui,
                            p,
                            icons::plugin,
                            t(zh, "扩展与插件", "Plugins"),
                            t(zh, "能力概览与已安装插件", "Capabilities and installed plugins"),
                            "",
                        )
                        .clicked()
                        {
                            go_plugins = true;
                        }
                    }
                    ui.add_space(20.0);
                    widgets::hint_label(
                        ui,
                        p,
                        &format!(
                            "{} v{} ({}) · data: {}",
                            identity::APP_NAME,
                            identity::VERSION_NAME,
                            identity::VERSION_CODE,
                            self.paths.data_dir.display()
                        ),
                    );
                    ui.add_space(20.0 + crate::bottom_inset());
                });
            });
        if go_plugins {
            self.open_screen(Screen::Plugins);
        }
        if let Some(page) = picked {
            self.settings_ui.page = page;
            self.settings_ui.preset_picker = false;
        }
    }

    // ── 通用 ────────────────────────────────────────────────────

    fn settings_general(&mut self, ui: &mut Ui, p: &Palette) {
        let zh = self.zh;
        let mut changed = false;
        let mut apply_workspace = false;
        let mut reset_prompt = false;
        egui::ScrollArea::vertical()
            .id_salt("settings_general_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                widgets::centered_column(ui, 720.0, |ui| {
                    ui.add_space(10.0);
                    widgets::section_title(ui, p, t(zh, "语言", "Language"));
                    ui.horizontal(|ui| {
                        for lang in [Lang::Zh, Lang::En] {
                            if widgets::chip(ui, p, lang.label(), self.settings.language == lang).clicked() {
                                self.settings.language = lang;
                                changed = true;
                            }
                        }
                    });
                    ui.add_space(10.0);

                    widgets::section_title(ui, p, t(zh, "工作区目录", "Workspace directory"));
                    widgets::hint_label(
                        ui,
                        p,
                        t(
                            zh,
                            "AI 的文件工具与终端默认在此目录内运行；可填绝对路径或相对数据目录的子目录。",
                            "AI file tools and the terminal run inside this directory (absolute or relative to the data dir).",
                        ),
                    );
                    ui.add_space(4.0);
                    {
                        let mut dir = self
                            .settings
                            .workspace_dir
                            .clone()
                            .unwrap_or_else(|| "workspace".to_string());
                        ui.horizontal(|ui| {
                            let w = (ui.available_width() - 96.0).max(120.0);
                            if widgets::text_edit(ui, p, &mut dir, "workspace", 13.0, w - 22.0).changed() {
                                self.settings.workspace_dir = Some(dir.trim().to_string());
                                changed = true;
                            }
                            if widgets::glass_button(ui, p, t(zh, "应用", "Apply"), false).clicked() {
                                apply_workspace = true;
                            }
                        });
                    }
                    ui.label(
                        RichText::new(format!("{}: {}", t(zh, "当前", "Current"), self.workspace.root().display()))
                            .font(FontId::monospace(11.0))
                            .color(p.on_surface_variant),
                    );
                    ui.add_space(10.0);

                    widgets::section_title(ui, p, t(zh, "系统提示词", "System prompt"));
                    widgets::hint_label(
                        ui,
                        p,
                        t(
                            zh,
                            "留空使用内置 Pi 风格提示词；修改后对新请求生效。",
                            "Leave empty for the built-in Pi-style prompt; applies to new requests.",
                        ),
                    );
                    ui.add_space(4.0);
                    widgets::multiline_edit(
                        ui,
                        p,
                        &mut self.settings.system_prompt,
                        t(zh, "（留空 = 内置默认提示词）", "(empty = built-in prompt)"),
                        12.5,
                        5,
                        ui.available_width() - 22.0,
                    );
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        if widgets::glass_button(ui, p, t(zh, "填入默认模板", "Fill default"), false).clicked() {
                            self.settings.system_prompt =
                                shkmcode_core::settings::DEFAULT_SYSTEM_PROMPT.to_string();
                            changed = true;
                        }
                        if widgets::glass_button(ui, p, t(zh, "清空（用内置）", "Clear (built-in)"), false).clicked() {
                            reset_prompt = true;
                        }
                    });
                    ui.add_space(10.0);

                    widgets::section_title(ui, p, t(zh, "请求", "Requests"));
                    ui.horizontal(|ui| {
                        let mut on = self.settings.stream_response;
                        if widgets::switch(ui, on, p) {
                            on = !on;
                            self.settings.stream_response = on;
                            changed = true;
                        }
                        ui.add_space(6.0);
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new(t(zh, "流式输出（SSE）", "Streaming (SSE)"))
                                    .font(FontId::monospace(13.0))
                                    .color(p.on_surface),
                            );
                            widgets::hint_label(
                                ui,
                                p,
                                t(zh, "关闭后等待完整响应再显示", "Wait for the full response before rendering"),
                            );
                        });
                    });
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        let mut on = self.settings.show_reasoning;
                        if widgets::switch(ui, on, p) {
                            on = !on;
                            self.settings.show_reasoning = on;
                            changed = true;
                        }
                        ui.add_space(6.0);
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new(t(zh, "显示思考过程", "Show reasoning"))
                                    .font(FontId::monospace(13.0))
                                    .color(p.on_surface),
                            );
                            widgets::hint_label(ui, p, t(zh, "折叠卡片展示模型返回的 reasoning 内容", "Show model reasoning in a collapsible card"));
                        });
                    });
                    ui.add_space(24.0);
                });
            });
        if reset_prompt {
            self.settings.system_prompt.clear();
            changed = true;
        }
        if apply_workspace {
            self.rebuild_workspace();
            self.toast(t(zh, "已应用工作区目录", "Workspace directory applied"));
        }
        if changed {
            self.zh = self.settings.language.zh();
            self.save_settings();
        }
    }

    // ── 外观 ────────────────────────────────────────────────────

    fn settings_appearance(&mut self, ui: &mut Ui, p: &Palette, time: f32) {
        let zh = self.zh;
        let mut changed = false;
        egui::ScrollArea::vertical()
            .id_salt("settings_appearance_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                widgets::centered_column(ui, 720.0, |ui| {
                    ui.add_space(10.0);
                    widgets::section_title(ui, p, t(zh, "主题", "Theme"));
                    ui.horizontal(|ui| {
                        for mode in ThemeMode::ALL {
                            if widgets::chip(ui, p, mode.label(zh), self.settings.theme == mode).clicked() {
                                self.settings.theme = mode;
                                changed = true;
                            }
                        }
                    });
                    widgets::hint_label(
                        ui,
                        p,
                        t(zh, "Pi 配色：浅色紫罗兰 / 蓝 / 绿，深色近黑底 + 紫罗兰强调", "Pi palette: violet/blue/green on light, near-black with violet accents in dark"),
                    );
                    ui.add_space(12.0);

                    widgets::section_title(ui, p, t(zh, "动画", "Motion"));
                    ui.horizontal(|ui| {
                        let mut on = self.settings.chat_animations;
                        if widgets::switch(ui, on, p) {
                            on = !on;
                            self.settings.chat_animations = on;
                            changed = true;
                        }
                        ui.add_space(6.0);
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new(t(zh, "界面动画", "Animations"))
                                    .font(FontId::monospace(13.0))
                                    .color(p.on_surface),
                            );
                            widgets::hint_label(
                                ui,
                                p,
                                t(zh, "星空流星背景、思考微光、档位流速光带；关闭后退化为静态", "Starfield, shimmer, flow track; static when off"),
                            );
                        });
                    });
                    ui.add_space(12.0);

                    widgets::section_title(ui, p, t(zh, "字体大小", "Font sizes"));
                    if font_stepper(ui, p, t(zh, "编辑器", "Editor"), &mut self.settings.editor_font_size) {
                        changed = true;
                    }
                    if font_stepper(ui, p, t(zh, "终端", "Terminal"), &mut self.settings.terminal_font_size) {
                        changed = true;
                    }
                    ui.add_space(14.0);

                    // 实时预览卡片
                    widgets::section_title(ui, p, t(zh, "预览", "Preview"));
                    Frame::NONE
                        .fill(with_alpha(p.surface, if p.dark { 0.55 } else { 0.78 }))
                        .stroke(Stroke::new(1.0, with_alpha(egui::Color32::WHITE, if p.dark { 0.14 } else { 0.55 })))
                        .corner_radius(16.0)
                        .inner_margin(egui::Margin::symmetric(14, 12))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            let effort = if self.settings.thinking_enabled {
                                self.settings.effort()
                            } else {
                                ReasoningEffort::None
                            };
                            let animate = self.settings.chat_animations && self.settings.thinking_enabled;
                            ui.label(
                                RichText::new(t(zh, "思考态预览", "Thinking preview"))
                                    .font(FontId::monospace(12.0))
                                    .color(p.on_surface_variant),
                            );
                            ui.add_space(6.0);
                            // 流星 + 微光文字 + 跳动三点
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 8.0;
                                let (rect, _) = ui.allocate_exact_size(Vec2::new(34.0, 20.0), Sense::hover());
                                if animate {
                                    crate::gfx::meteor_orb(ui.painter(), rect, time, effort, p, true);
                                } else {
                                    ui.painter().circle_filled(rect.center(), 4.0, p.primary);
                                }
                                let label = format!(
                                    "{}（{}）",
                                    t(zh, "正在思考", "Thinking"),
                                    effort.api_value()
                                );
                                preview_shimmer(ui, p, &label, time, effort, animate);
                                let (dots, _) = ui.allocate_exact_size(Vec2::new(28.0, 16.0), Sense::hover());
                                if animate {
                                    for i in 0..3 {
                                        let dy = shkmcode_core::thinking::typing_dot_offset_y(time, i);
                                        ui.painter().circle_filled(
                                            Pos2::new(dots.left() + 5.0 + i as f32 * 8.0, dots.center().y + dy),
                                            2.4,
                                            with_alpha(p.primary, 0.9),
                                        );
                                    }
                                }
                            });
                            ui.add_space(10.0);
                            // 档位流速光带预览
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                for e in [ReasoningEffort::Low, ReasoningEffort::Medium, ReasoningEffort::High, ReasoningEffort::Max] {
                                    preview_level(ui, p, zh, time, e, animate && self.settings.thinking_enabled);
                                }
                            });
                        });
                    ui.add_space(24.0);
                });
            });
        if changed {
            self.save_settings();
        }
    }

    // ── 供应商列表 ──────────────────────────────────────────────

    fn settings_providers(&mut self, ui: &mut Ui, p: &Palette) {
        let zh = self.zh;
        let providers = self.settings.providers.clone();
        let active_id = self.settings.active_provider().map(|pr| pr.id.clone());
        let mut edit: Option<String> = None;
        let mut remove: Option<String> = None;
        let mut activate: Option<String> = None;
        let mut preset: Option<&'static str> = None;
        let mut custom = false;
        let mut toggle_picker = false;

        egui::ScrollArea::vertical()
            .id_salt("settings_providers_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                widgets::centered_column(ui, 760.0, |ui| {
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!(
                                "{}（{}）",
                                t(zh, "已配置供应商", "Configured providers"),
                                providers.len()
                            ))
                            .font(FontId::monospace(14.0))
                            .color(p.on_surface),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if widgets::glass_button(
                                ui,
                                p,
                                if self.settings_ui.preset_picker {
                                    t(zh, "收起预设", "Hide presets")
                                } else {
                                    t(zh, "从预设添加", "Add from presets")
                                },
                                false,
                            )
                            .clicked()
                            {
                                toggle_picker = true;
                            }
                        });
                    });
                    ui.add_space(6.0);

                    if providers.is_empty() {
                        widgets::empty_state(
                            ui,
                            p,
                            icons::cpu,
                            t(zh, "还没有配置供应商", "No providers yet"),
                            t(
                                zh,
                                "从 16 家内置预设中添加（OpenAI / Anthropic / DeepSeek / Google / Kimi / Qwen …），或自定义 OpenAI 兼容端点",
                                "Add one of 16 presets or a custom OpenAI-compatible endpoint",
                            ),
                        );
                    }
                    for pr in &providers {
                        let active = active_id.as_deref() == Some(pr.id.as_str());
                        let (rect, resp) = ui.allocate_exact_size(
                            Vec2::new(ui.available_width(), 74.0),
                            Sense::click(),
                        );
                        let painter = ui.painter();
                        if active {
                            painter.rect_filled(rect, 14.0, with_alpha(p.primary, if p.dark { 0.16 } else { 0.10 }));
                            painter.rect_stroke(rect, 14.0, Stroke::new(1.0, with_alpha(p.primary, 0.5)), egui::StrokeKind::Inside);
                        } else if resp.hovered() {
                            painter.rect_filled(rect, 14.0, with_alpha(p.on_surface, 0.05));
                        }
                        // 当前选中圆点
                        let radio_c = Pos2::new(rect.left() + 26.0, rect.center().y);
                        painter.circle_stroke(radio_c, 9.0, Stroke::new(1.5, if active { p.primary } else { p.outline_variant }));
                        if active {
                            painter.circle_filled(radio_c, 5.0, p.primary);
                        }
                        let tx = rect.left() + 48.0;
                        // 右侧 44px 留给删除按钮，文本按真实可用宽度截断，避免压到图标下面。
                        let text_w = (rect.width() - 92.0).max(60.0);
                        painter.text(
                            Pos2::new(tx, rect.top() + 22.0),
                            Align2::LEFT_CENTER,
                            widgets::truncate_chars(
                                &pr.name,
                                ((text_w / 8.4) as usize).clamp(8, 26),
                            ),
                            FontId::monospace(15.0),
                            if active { p.primary } else { p.on_surface },
                        );
                        painter.text(
                            Pos2::new(tx, rect.top() + 44.0),
                            Align2::LEFT_CENTER,
                            widgets::truncate_chars(
                                &format!("{} · {}", pr.model, pr.base_url),
                                ((text_w / 6.6) as usize).clamp(10, 52),
                            ),
                            FontId::monospace(11.5),
                            p.on_surface_variant,
                        );
                        let key_state = if pr.api_key.trim().is_empty() {
                            t(zh, "未填 API Key", "no API key")
                        } else if pr.is_configured() {
                            t(zh, "已就绪", "ready")
                        } else {
                            t(zh, "待完善", "incomplete")
                        };
                        painter.text(
                            Pos2::new(tx, rect.top() + 62.0),
                            Align2::LEFT_CENTER,
                            key_state,
                            FontId::monospace(10.5),
                            if pr.is_configured() && !pr.api_key.trim().is_empty() {
                                p.success
                            } else {
                                p.warning
                            },
                        );
                        // 删除按钮
                        let del_rect = egui::Rect::from_center_size(
                            Pos2::new(rect.right() - 28.0, rect.center().y),
                            Vec2::splat(30.0),
                        );
                        let del_resp = ui.interact(del_rect, ui.make_persistent_id(("del_provider", &pr.id)), Sense::click());
                        icons::trash(ui.painter(), del_rect.center(), 17.0, p.on_surface_variant);
                        let radio_rect = egui::Rect::from_center_size(radio_c, Vec2::splat(36.0));
                        let radio_resp = ui.interact(radio_rect, ui.make_persistent_id(("activate", &pr.id)), Sense::click());
                        if del_resp.clicked() {
                            remove = Some(pr.id.clone());
                        } else if radio_resp.clicked() {
                            activate = Some(pr.id.clone());
                        } else if resp.clicked() {
                            edit = Some(pr.id.clone());
                        }
                        ui.add_space(6.0);
                    }

                    if self.settings_ui.preset_picker {
                        ui.add_space(8.0);
                        widgets::section_title(ui, p, t(zh, "内置预设（16 家）", "Built-in presets (16)"));
                        if widgets::nav_row(
                            ui,
                            p,
                            icons::plus,
                            t(zh, "自定义供应商", "Custom provider"),
                            t(zh, "任意 OpenAI 兼容 / Anthropic / Gemini 端点", "Any OpenAI-compatible / Anthropic / Gemini endpoint"),
                            "",
                        )
                        .clicked()
                        {
                            custom = true;
                        }
                        for pst in PRESETS {
                            let (rect, resp) = ui.allocate_exact_size(
                                Vec2::new(ui.available_width(), 52.0),
                                Sense::click(),
                            );
                            if resp.hovered() {
                                ui.painter().rect_filled(rect, 12.0, with_alpha(p.primary, 0.10));
                            }
                            ui.painter().text(
                                Pos2::new(rect.left() + 14.0, rect.top() + 18.0),
                                Align2::LEFT_CENTER,
                                pst.name,
                                FontId::monospace(13.5),
                                p.on_surface,
                            );
                            if pst.recommended {
                                widgets::badge(
                                    ui,
                                    p,
                                    t(zh, "推荐", "recommended"),
                                    p.primary,
                                );
                            }
                            ui.painter().text(
                                Pos2::new(rect.left() + 14.0, rect.top() + 36.0),
                                Align2::LEFT_CENTER,
                                widgets::truncate_chars(&format!("{} · {}", pst.kind.label(zh), pst.base_url), 52),
                                FontId::monospace(11.0),
                                p.on_surface_variant,
                            );
                            if resp.clicked() {
                                preset = Some(pst.id);
                            }
                        }
                    }
                    ui.add_space(24.0);
                });
            });

        if toggle_picker {
            self.settings_ui.preset_picker = !self.settings_ui.preset_picker;
        }
        if custom {
            self.settings_ui.start_custom(&self.settings);
        }
        if let Some(id) = preset {
            if let Some(pst) = preset_by_id(id) {
                self.settings_ui.start_from_preset(pst, &self.settings);
            }
        }
        if let Some(id) = activate {
            self.settings.set_active_provider(&id);
            self.save_settings();
            self.toast(t(zh, "已设为当前供应商", "Active provider updated"));
        }
        if let Some(id) = remove {
            self.settings.remove_provider(&id);
            self.save_settings();
            self.toast(t(zh, "已删除供应商", "Provider removed"));
        }
        if let Some(id) = edit {
            self.settings_ui.edit_provider(&id, &self.settings);
        }
    }

    // ── 供应商编辑 ──────────────────────────────────────────────

    fn settings_provider_editor(&mut self, ui: &mut Ui, p: &Palette) {
        let zh = self.zh;
        let Some(editor) = self.settings_ui.provider_editor.as_mut() else {
            return;
        };
        let mut fetch = false;
        let mut save = false;
        let mut cancel = false;
        let mut delete = false;
        egui::ScrollArea::vertical()
            .id_salt("provider_editor_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                widgets::centered_column(ui, 720.0, |ui| {
                    ui.add_space(10.0);
                    let label = |ui: &mut Ui, text: &str| {
                        ui.label(
                            RichText::new(text)
                                .font(FontId::monospace(12.0))
                                .color(p.on_surface_variant),
                        );
                    };
                    label(ui, t(zh, "名称", "Name"));
                    widgets::text_edit(ui, p, &mut editor.cfg.name, "OpenAI", 13.0, ui.available_width() - 22.0);
                    ui.add_space(8.0);

                    label(ui, t(zh, "协议类型", "Protocol"));
                    ui.horizontal(|ui| {
                        for kind in ProviderKind::ALL {
                            if widgets::chip(ui, p, kind.label(zh), editor.cfg.kind == kind).clicked() {
                                editor.cfg.kind = kind;
                            }
                        }
                    });
                    ui.add_space(8.0);

                    label(ui, "Base URL");
                    widgets::text_edit(ui, p, &mut editor.cfg.base_url, "https://api.openai.com/", 13.0, ui.available_width() - 22.0);
                    if let Some(preset_id) = &editor.cfg.preset_id {
                        if let Some(pst) = preset_by_id(preset_id) {
                            if let Some(site) = pst.website {
                                widgets::hint_label(ui, p, &format!("{}: {site}", t(zh, "官网", "Website")));
                            }
                            if !pst.tags.is_empty() {
                                widgets::hint_label(ui, p, &format!("{}: {}", t(zh, "标签", "Tags"), pst.tags.join(" / ")));
                            }
                        }
                    }
                    ui.add_space(8.0);

                    label(ui, "API Key");
                    ui.horizontal(|ui| {
                        let w = (ui.available_width() - 44.0).max(120.0);
                        let frame = Frame::NONE
                            .fill(with_alpha(p.on_surface, if p.dark { 0.07 } else { 0.05 }))
                            .stroke(Stroke::new(1.0, with_alpha(p.outline_variant, 0.55)))
                            .corner_radius(10.0)
                            .inner_margin(egui::Margin::symmetric(10, 8));
                        frame.show(ui, |ui| {
                            ui.set_width(w - 24.0);
                            ui.add(
                                egui::TextEdit::singleline(&mut editor.cfg.api_key)
                                    .frame(Frame::NONE)
                                    .font(FontId::monospace(13.0))
                                    .text_color(p.on_surface)
                                    .hint_text("sk-…")
                                    .password(!editor.key_visible)
                                    .desired_width(f32::INFINITY)
                                    .margin(egui::Margin::ZERO),
                            );
                        });
                        let icon = if editor.key_visible {
                            icons::eye_off as widgets::IconFn
                        } else {
                            icons::eye as widgets::IconFn
                        };
                        if widgets::icon_button(ui, p, icon, 36.0, p.on_surface_variant).clicked() {
                            editor.key_visible = !editor.key_visible;
                        }
                    });
                    widgets::hint_label(
                        ui,
                        p,
                        t(zh, "API Key 仅保存在应用私有目录的 settings.json", "API key is stored only in the private settings.json"),
                    );
                    ui.add_space(8.0);

                    label(ui, t(zh, "模型", "Model"));
                    widgets::text_edit(ui, p, &mut editor.cfg.model, "gpt-5.2", 13.0, ui.available_width() - 22.0);
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if editor.fetching {
                            widgets::hint_label(ui, p, t(zh, "正在拉取模型…", "Fetching models…"));
                        } else if widgets::glass_button(ui, p, t(zh, "拉取模型", "Fetch models"), false).clicked() {
                            fetch = true;
                        }
                        if let Some(err) = &editor.fetch_error {
                            ui.label(
                                RichText::new(widgets::truncate_chars(err, 60))
                                    .font(FontId::monospace(11.0))
                                    .color(p.error),
                            );
                        }
                    });
                    if !editor.cfg.models.is_empty() {
                        ui.add_space(4.0);
                        widgets::hint_label(
                            ui,
                            p,
                            &format!(
                                "{}（{}）",
                                t(zh, "可选模型，点击选用", "Available models — tap to select"),
                                editor.cfg.models.len()
                            ),
                        );
                        Frame::NONE
                            .fill(with_alpha(p.on_surface, 0.04))
                            .corner_radius(10.0)
                            .inner_margin(egui::Margin::symmetric(6, 4))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                egui::ScrollArea::vertical()
                                    .id_salt("model_list_editor")
                                    .max_height(180.0)
                                    .show(ui, |ui| {
                                        for m in editor.cfg.models.clone() {
                                            let selected = editor.cfg.model == m;
                                            let (rect, resp) = ui.allocate_exact_size(
                                                Vec2::new(ui.available_width(), 32.0),
                                                Sense::click(),
                                            );
                                            if selected {
                                                ui.painter().rect_filled(rect, 8.0, with_alpha(p.primary, 0.16));
                                            } else if resp.hovered() {
                                                ui.painter().rect_filled(rect, 8.0, with_alpha(p.on_surface, 0.05));
                                            }
                                            ui.painter().text(
                                                Pos2::new(rect.left() + 10.0, rect.center().y),
                                                Align2::LEFT_CENTER,
                                                widgets::truncate_chars(&m, 48),
                                                FontId::monospace(12.0),
                                                if selected { p.primary } else { p.on_surface },
                                            );
                                            if selected {
                                                icons::check(ui.painter(), Pos2::new(rect.right() - 14.0, rect.center().y), 16.0, p.primary);
                                            }
                                            if resp.clicked() {
                                                editor.cfg.model = m.clone();
                                            }
                                        }
                                    });
                            });
                    }
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        if widgets::glass_button(ui, p, t(zh, "保存", "Save"), true).clicked() {
                            save = true;
                        }
                        if widgets::glass_button(ui, p, t(zh, "取消", "Cancel"), false).clicked() {
                            cancel = true;
                        }
                        if !editor.is_new {
                            if widgets::glass_button(ui, p, t(zh, "删除", "Delete"), false).clicked() {
                                delete = true;
                            }
                        }
                    });
                    ui.add_space(24.0);
                });
            });
        if cancel {
            self.settings_ui.page = SettingsPage::Providers;
            self.settings_ui.provider_editor = None;
        }
        if delete {
            if let Some(ed) = self.settings_ui.provider_editor.take() {
                self.settings.remove_provider(&ed.cfg.id);
                self.save_settings();
                self.settings_ui.page = SettingsPage::Providers;
                self.toast(t(zh, "已删除供应商", "Provider removed"));
            }
        }
        if save {
            let invalid = self
                .settings_ui
                .provider_editor
                .as_ref()
                .map(|e| {
                    e.cfg.base_url.trim().is_empty()
                        || e.cfg.model.trim().is_empty()
                        || e.cfg.name.trim().is_empty()
                })
                .unwrap_or(true);
            if invalid {
                self.toast(t(zh, "名称、Base URL 与模型不能为空", "Name, base URL and model are required"));
            } else if let Some(mut ed) = self.settings_ui.provider_editor.take() {
                ed.cfg.name = ed.cfg.name.trim().to_string();
                ed.cfg.base_url = ed.cfg.base_url.trim().to_string();
                ed.cfg.api_key = ed.cfg.api_key.trim().to_string();
                ed.cfg.model = ed.cfg.model.trim().to_string();
                if !ed.cfg.models.iter().any(|m| m == &ed.cfg.model) {
                    ed.cfg.models.insert(0, ed.cfg.model.clone());
                }
                let id = ed.cfg.id.clone();
                let was_empty = self.settings.active_provider_id.is_none();
                self.settings.upsert_provider(ed.cfg);
                if was_empty {
                    self.settings.set_active_provider(&id);
                }
                self.save_settings();
                self.settings_ui.page = SettingsPage::Providers;
                self.toast(t(zh, "已保存供应商", "Provider saved"));
            }
        }
        if fetch {
            let req = self.settings_ui.provider_editor.as_mut().map(|ed| {
                ed.fetching = true;
                ed.fetch_error = None;
                (
                    ed.cfg.id.clone(),
                    ed.cfg.kind,
                    ed.cfg.base_url.trim().to_string(),
                    ed.cfg.api_key.trim().to_string(),
                )
            });
            if let Some((id, kind, base, key)) = req {
                if base.is_empty() {
                    if let Some(ed) = self.settings_ui.provider_editor.as_mut() {
                        ed.fetching = false;
                        ed.fetch_error = Some("请先填写 Base URL".to_string());
                    }
                } else {
                    net::spawn_fetch_models(id, kind, base, key, self.tx.clone());
                }
            }
        }
    }

    // ── 工具授权 ────────────────────────────────────────────────

    fn settings_permissions(&mut self, ui: &mut Ui, p: &Palette) {
        let zh = self.zh;
        let mut changed = false;
        egui::ScrollArea::vertical()
            .id_salt("settings_permissions_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                widgets::centered_column(ui, 720.0, |ui| {
                    ui.add_space(10.0);
                    // Pi 路线说明卡
                    Frame::NONE
                        .fill(with_alpha(p.primary, if p.dark { 0.14 } else { 0.09 }))
                        .stroke(Stroke::new(1.0, with_alpha(p.primary, 0.4)))
                        .corner_radius(14.0)
                        .inner_margin(egui::Margin::symmetric(14, 10))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 8.0;
                                icons::shield(ui.painter(), ui.cursor().min + Vec2::new(10.0, 12.0), 20.0, p.primary);
                                ui.add_space(22.0);
                                ui.label(
                                    RichText::new(t(zh, "Pi 路线：工具调用自动放行", "Pi route: tools auto-approved"))
                                        .font(FontId::monospace(14.0))
                                        .color(p.primary),
                                );
                            });
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new(if zh {
                                    format!(
                                        "宿主注入 piRouteAutoApprove = {}：不弹权限窗，工作区沙箱与 Android 应用沙箱是隔离边界。\
                                         策略引擎（ToolPermissionPolicyEngine）保留 计划 / 工作区权限 / 完整权限 三档完整评估逻辑，可在非自动放行模式下测试与复用。",
                                        PI_ROUTE_AUTO_APPROVE
                                    )
                                } else {
                                    format!(
                                        "Host injects piRouteAutoApprove = {}: no permission dialogs; the workspace sandbox and the Android app sandbox are the boundary. \
                                         ToolPermissionPolicyEngine keeps the full Plan / Workspace / Full-access evaluation for non-auto modes.",
                                        PI_ROUTE_AUTO_APPROVE
                                    )
                                })
                                    .font(FontId::monospace(12.0))
                                    .color(p.on_surface_variant),
                            );
                        });
                    ui.add_space(12.0);

                    widgets::section_title(ui, p, t(zh, "安全拦截", "Safety interception"));
                    ui.horizontal(|ui| {
                        let mut disabled = self.settings.safety_interception_disabled;
                        if widgets::switch(ui, !disabled, p) {
                            disabled = !disabled;
                            self.settings.safety_interception_disabled = disabled;
                            changed = true;
                        }
                        ui.add_space(6.0);
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new(t(zh, "灾难性 rm 防护", "Catastrophic rm guard"))
                                    .font(FontId::monospace(13.0))
                                    .color(p.on_surface),
                            );
                            widgets::hint_label(
                                ui,
                                p,
                                t(
                                    zh,
                                    "开启时拦截 run_command 中的 rm -rf /、系统目录、~、全局通配与可疑命令替换",
                                    "Blocks rm -rf /, system dirs, ~, wildcard wipes and suspicious substitutions",
                                ),
                            );
                        });
                    });
                    ui.add_space(12.0);

                    widgets::section_title(ui, p, t(zh, "三档权限模式（策略引擎）", "Three permission modes (engine)"));
                    let engine = ToolPermissionPolicyEngine::with_auto_approve(false);
                    for mode in AgentMode::ALL {
                        let desc = match mode {
                            AgentMode::Plan => t(zh, "只读探索与方案设计：拦截写文件、执行命令与设备操作", "Read-only exploration: blocks writes, commands and device tools"),
                            AgentMode::Build => t(zh, "工作区权限：读写当前工作区；拦截 Shizuku、外部工具与容器/应用配置修改", "Workspace access: blocks Shizuku, external tools and env/config changes"),
                            AgentMode::Auto => t(zh, "完整权限：自动放行，仅保留（可关闭的）灾难性删除防护", "Full access: auto-approve, only the optional catastrophic rm guard remains"),
                        };
                        let sample = match mode {
                            AgentMode::Plan => engine.evaluate("write_file", AgentMode::Plan),
                            AgentMode::Build => engine.evaluate("Shizuku", AgentMode::Build),
                            AgentMode::Auto => engine.evaluate("Shizuku", AgentMode::Auto),
                        };
                        Frame::NONE
                            .fill(with_alpha(p.on_surface, if p.dark { 0.04 } else { 0.03 }))
                            .corner_radius(12.0)
                            .inner_margin(egui::Margin::symmetric(12, 8))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(mode.label(zh))
                                            .font(FontId::monospace(13.0))
                                            .color(p.on_surface),
                                    );
                                    let verdict_text = match sample.verdict {
                                        shkmcode_core::permission::Verdict::Allow => t(zh, "示例：放行", "sample: allow"),
                                        shkmcode_core::permission::Verdict::Deny => t(zh, "示例：拒绝", "sample: deny"),
                                        shkmcode_core::permission::Verdict::Ask => t(zh, "示例：询问", "sample: ask"),
                                    };
                                    widgets::badge(
                                        ui,
                                        p,
                                        verdict_text,
                                        match sample.verdict {
                                            shkmcode_core::permission::Verdict::Allow => p.success,
                                            shkmcode_core::permission::Verdict::Deny => p.error,
                                            shkmcode_core::permission::Verdict::Ask => p.warning,
                                        },
                                    );
                                });
                                widgets::hint_label(ui, p, desc);
                            });
                        ui.add_space(6.0);
                    }
                    ui.add_space(10.0);

                    widgets::section_title(ui, p, t(zh, "内置工具（工作区）", "Built-in workspace tools"));
                    for spec in tool_specs() {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            widgets::badge(ui, p, spec.name, p.secondary);
                            ui.label(
                                RichText::new(spec.description)
                                    .font(FontId::monospace(11.5))
                                    .color(p.on_surface_variant),
                            );
                        });
                        ui.add_space(4.0);
                    }
                    ui.add_space(24.0);
                });
            });
        if changed {
            self.save_settings();
        }
    }

    // ── MCP ─────────────────────────────────────────────────────

    fn settings_mcp(&mut self, ui: &mut Ui, p: &Palette) {
        let zh = self.zh;
        let mut save = false;
        let mut reset = false;
        egui::ScrollArea::vertical()
            .id_salt("settings_mcp_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                widgets::centered_column(ui, 720.0, |ui| {
                    ui.add_space(10.0);
                    widgets::hint_label(
                        ui,
                        p,
                        t(
                            zh,
                            "mcp.json 与旧版容器内 Pi CLI 读取的是同一份配置（~/.shkmcode 对应本机数据目录）。\
                             本 APK 内置 Agent 使用自带的本地工作区工具；MCP 服务器由容器内 Pi CLI 加载（MCP + Codemode）。",
                            "mcp.json is the same file the Pi CLI reads. The built-in agent uses local workspace tools; MCP servers are loaded by the Pi CLI in the container.",
                        ),
                    );
                    ui.add_space(8.0);
                    widgets::multiline_edit(
                        ui,
                        p,
                        &mut self.settings_ui.mcp_text,
                        "{}",
                        12.5,
                        12,
                        ui.available_width() - 22.0,
                    );
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if widgets::glass_button(ui, p, t(zh, "保存 mcp.json", "Save mcp.json"), true).clicked() {
                            save = true;
                        }
                        if widgets::glass_button(ui, p, t(zh, "恢复模板", "Restore template"), false).clicked() {
                            reset = true;
                        }
                    });
                    ui.add_space(10.0);
                    widgets::hint_label(
                        ui,
                        p,
                        &format!("{}: {}", t(zh, "配置文件", "Config file"), self.paths.mcp_file.display()),
                    );
                    ui.add_space(24.0);
                });
            });
        if reset {
            self.settings_ui.mcp_text = DEFAULT_MCP_JSON.to_string();
        }
        if save {
            match serde_json::from_str::<serde_json::Value>(&self.settings_ui.mcp_text) {
                Ok(_) => {
                    if let Some(parent) = self.paths.mcp_file.parent() {
                        let _ = std::fs::create_dir_all(parent);
                    }
                    match std::fs::write(&self.paths.mcp_file, &self.settings_ui.mcp_text) {
                        Ok(_) => self.toast(t(zh, "已保存 mcp.json", "mcp.json saved")),
                        Err(e) => self.toast(format!("保存失败：{e}")),
                    }
                }
                Err(e) => self.toast(format!("JSON 格式错误：{e}")),
            }
        }
    }

    // ── 备份与还原 ──────────────────────────────────────────────

    fn settings_backup(&mut self, ui: &mut Ui, p: &Palette) {
        let zh = self.zh;
        let mut export = false;
        let mut reset_all = false;
        let mut clear_sessions = false;
        egui::ScrollArea::vertical()
            .id_salt("settings_backup_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                widgets::centered_column(ui, 720.0, |ui| {
                    ui.add_space(10.0);
                    widgets::section_title(ui, p, t(zh, "数据目录", "Data directory"));
                    Frame::NONE
                        .fill(with_alpha(p.on_surface, 0.05))
                        .corner_radius(12.0)
                        .inner_margin(egui::Margin::symmetric(12, 8))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(
                                RichText::new(self.paths.data_dir.to_string_lossy())
                                    .font(FontId::monospace(12.0))
                                    .color(p.on_surface),
                            );
                            widgets::hint_label(
                                ui,
                                p,
                                &format!(
                                    "{}: settings.json / sessions.json / mcp.json / {}",
                                    t(zh, "包含", "contains"),
                                    t(zh, "workspace/（AI 工作区）", "workspace/ (AI workspace)")
                                ),
                            );
                        });
                    ui.add_space(12.0);

                    widgets::section_title(ui, p, t(zh, "设置备份", "Settings backup"));
                    ui.horizontal(|ui| {
                        if widgets::glass_button(ui, p, t(zh, "导出设置", "Export settings"), true).clicked() {
                            export = true;
                        }
                    });
                    if let Some(path) = &self.settings_ui.export_result {
                        ui.add_space(4.0);
                        widgets::hint_label(ui, p, &format!("{}: {path}", t(zh, "已导出到", "Exported to")));
                    }
                    ui.add_space(12.0);

                    widgets::section_title(ui, p, t(zh, "重置", "Reset"));
                    Frame::NONE
                        .fill(with_alpha(p.error, 0.08))
                        .stroke(Stroke::new(1.0, with_alpha(p.error, 0.35)))
                        .corner_radius(12.0)
                        .inner_margin(egui::Margin::symmetric(12, 10))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            widgets::hint_label(
                                ui,
                                p,
                                t(
                                    zh,
                                    "重置只影响设置或会话记录，不会删除工作区里的文件。",
                                    "Resetting settings or chats never deletes files in the workspace.",
                                ),
                            );
                            ui.add_space(6.0);
                            ui.horizontal(|ui| {
                                if self.settings_ui.confirm_clear_sessions {
                                    if widgets::glass_button(ui, p, t(zh, "确认清空会话", "Confirm clear chats"), true).clicked() {
                                        clear_sessions = true;
                                        self.settings_ui.confirm_clear_sessions = false;
                                    }
                                    if widgets::glass_button(ui, p, t(zh, "取消", "Cancel"), false).clicked() {
                                        self.settings_ui.confirm_clear_sessions = false;
                                    }
                                } else if widgets::glass_button(ui, p, t(zh, "清空全部会话", "Clear all chats"), false).clicked() {
                                    self.settings_ui.confirm_clear_sessions = true;
                                }
                                if self.settings_ui.confirm_reset {
                                    if widgets::glass_button(ui, p, t(zh, "确认重置设置", "Confirm reset settings"), true).clicked() {
                                        reset_all = true;
                                        self.settings_ui.confirm_reset = false;
                                    }
                                    if widgets::glass_button(ui, p, t(zh, "取消", "Cancel"), false).clicked() {
                                        self.settings_ui.confirm_reset = false;
                                    }
                                } else if widgets::glass_button(ui, p, t(zh, "重置全部设置", "Reset all settings"), false).clicked() {
                                    self.settings_ui.confirm_reset = true;
                                }
                            });
                        });
                    ui.add_space(24.0);
                });
            });

        if export {
            let ts = shkmcode_core::session::unix_now();
            let path = self.paths.data_dir.join(format!("backup-settings-{ts}.json"));
            let result = serde_json::to_string_pretty(&self.settings)
                .map_err(|e| e.to_string())
                .and_then(|json| std::fs::write(&path, json).map_err(|e| e.to_string()));
            match result {
                Ok(_) => {
                    self.settings_ui.export_result = Some(path.to_string_lossy().to_string());
                    self.toast(t(zh, "设置已导出", "Settings exported"));
                }
                Err(e) => self.toast(format!("导出失败：{e}")),
            }
        }
        if clear_sessions {
            self.store = shkmcode_core::session::SessionStore::default();
            self.store.normalize();
            self.active_assistant = None;
            self.save_sessions();
            self.toast(t(zh, "已清空全部会话", "All chats cleared"));
        }
        if reset_all {
            let workspace = self.settings.workspace_dir.clone();
            self.settings = AppSettings::default();
            self.settings.workspace_dir = workspace;
            self.zh = self.settings.language.zh();
            self.save_settings();
            self.rebuild_workspace();
            self.toast(t(zh, "已重置全部设置", "Settings reset"));
        }
    }

    // ── 关于 ────────────────────────────────────────────────────

    fn settings_about(&mut self, ui: &mut Ui, p: &Palette) {
        let zh = self.zh;
        egui::ScrollArea::vertical()
            .id_salt("settings_about_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                widgets::centered_column(ui, 720.0, |ui| {
                    ui.add_space(24.0);
                    ui.vertical_centered(|ui| {
                        let (rect, _) = ui.allocate_exact_size(Vec2::splat(84.0), Sense::hover());
                        ui.painter().circle_filled(rect.center(), 40.0, with_alpha(p.primary, 0.14));
                        ui.painter().circle_stroke(rect.center(), 40.0, Stroke::new(1.0, with_alpha(p.primary, 0.45)));
                        icons::terminal(ui.painter(), rect.center(), 36.0, p.primary);
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new(identity::APP_NAME)
                                .font(FontId::monospace(24.0))
                                .color(p.on_surface),
                        );
                        ui.add_space(2.0);
                        ui.horizontal(|ui| {
                            let w = 160.0;
                            ui.add_space((ui.available_width() - w) * 0.5);
                            widgets::badge(ui, p, &format!("Rust v{} ({})", identity::VERSION_NAME, identity::VERSION_CODE), p.primary);
                            widgets::badge(ui, p, "GPL-3.0", p.secondary);
                        });
                    });
                    ui.add_space(14.0);
                    Frame::NONE
                        .fill(with_alpha(p.surface, if p.dark { 0.5 } else { 0.75 }))
                        .stroke(Stroke::new(1.0, with_alpha(p.outline_variant, 0.55)))
                        .corner_radius(14.0)
                        .inner_margin(egui::Margin::symmetric(14, 12))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(
                                RichText::new(t(
                                    zh,
                                    "运行在 Android 上的 Pi 路线 AI 编程工作站（Rust 重写版）。\
                                     液态玻璃星空界面、Codex 钟形微光思考态、多协议流式聊天（OpenAI / Anthropic / Gemini）、\
                                     本地工作区工具、终端、编辑器、浏览器抓取与 16 家供应商预设。",
                                    "A Pi-route AI coding workstation on Android (Rust rewrite) with liquid glass starfield UI, \
                                     Codex shimmer thinking, multi-protocol streaming chat (OpenAI / Anthropic / Gemini), \
                                     local workspace tools, terminal, editor, web fetch and 16 provider presets.",
                                ))
                                .font(FontId::monospace(12.5))
                                .color(p.on_surface),
                            );
                            ui.add_space(8.0);
                            widgets::hint_label(
                                ui,
                                p,
                                &format!(
                                    "{}: Android {}–{} · minSdk {} · targetSdk {} · {}",
                                    t(zh, "支持范围", "Support"),
                                    13,
                                    17,
                                    identity::MIN_SDK,
                                    identity::TARGET_SDK,
                                    identity::PACKAGE_NAME
                                ),
                            );
                            widgets::hint_label(
                                ui,
                                p,
                                &format!(
                                    "{}: Rust (egui/eframe {} · winit 0.30 · ureq 3 + rustls) · serde",
                                    t(zh, "技术栈", "Stack"),
                                    "0.38"
                                ),
                            );
                        });
                    ui.add_space(12.0);
                    widgets::section_title(ui, p, t(zh, "链接", "Links"));
                    let links = [
                        ("GitHub · ShkmCode", "https://github.com/xsd999333sensei/ShkmCode"),
                        ("欢迎参考 · Pi (pi.dev)", "https://pi.dev/"),
                        ("开源底座 · AiCode (GPL-3.0)", "https://github.com/jieapi/aicode"),
                        ("Termux terminal 组件", "https://github.com/termux/termux-app"),
                        ("Pi 路线设计参考 · PiKit", "https://github.com/nekooy/PiKit"),
                    ];
                    for (title, url) in links {
                        let (rect, resp) = ui.allocate_exact_size(
                            Vec2::new(ui.available_width(), 42.0),
                            Sense::click(),
                        );
                        if resp.hovered() {
                            ui.painter().rect_filled(rect, 10.0, with_alpha(p.primary, 0.10));
                        }
                        icons::link(
                            ui.painter(),
                            Pos2::new(rect.left() + 18.0, rect.center().y),
                            16.0,
                            p.secondary,
                        );
                        ui.painter().text(
                            Pos2::new(rect.left() + 34.0, rect.top() + 14.0),
                            Align2::LEFT_CENTER,
                            title,
                            FontId::monospace(12.5),
                            p.on_surface,
                        );
                        ui.painter().text(
                            Pos2::new(rect.left() + 34.0, rect.top() + 30.0),
                            Align2::LEFT_CENTER,
                            url,
                            FontId::monospace(10.5),
                            p.secondary,
                        );
                        if resp.clicked() {
                            ui.ctx().copy_text(url.to_string());
                            self.toast(t(zh, "链接已复制到剪贴板", "Link copied"));
                        }
                    }
                    ui.add_space(12.0);
                    widgets::section_title(ui, p, t(zh, "致谢与许可", "Credits & license"));
                    widgets::hint_label(
                        ui,
                        p,
                        t(
                            zh,
                            "整体遵循 GPL-3.0（见 LICENSE / NOTICE / THIRD_PARTY_NOTICES.md）。\
                             基于 AiCode 底座的品牌与设计；参考 Roborazzi 无关的开源项目：egui/eframe（MIT/Apache-2.0）、winit（Apache-2.0）、\
                             ureq（MIT/Apache-2.0）、rustls（Apache-2.0/ISC/MIT）、ring、serde（MIT/Apache-2.0）、android-activity/android_logger（MIT/Apache-2.0）。",
                            "Licensed under GPL-3.0 (see LICENSE / NOTICE / THIRD_PARTY_NOTICES.md). Built on the AiCode design lineage; \
                             Rust crates: egui/eframe (MIT/Apache-2.0), winit (Apache-2.0), ureq (MIT/Apache-2.0), rustls (Apache-2.0/ISC/MIT), ring, serde (MIT/Apache-2.0), android-activity/android_logger (MIT/Apache-2.0).",
                        ),
                    );
                    ui.add_space(24.0);
                });
            });
    }
}

fn preview_shimmer(
    ui: &mut Ui,
    p: &Palette,
    text: &str,
    t: f32,
    effort: ReasoningEffort,
    animate: bool,
) {
    use eframe::egui::text::{LayoutJob, TextFormat};
    let mut job = LayoutJob::default();
    job.wrap.max_width = f32::INFINITY;
    let chars: Vec<char> = text.chars().collect();
    let n = chars.len();
    let period = shkmcode_core::shimmer::effective_shimmer_period_ms(
        shkmcode_core::shimmer::SHIMMER_PERIOD_MS,
        effort.speed_factor(),
    );
    let progress = if animate {
        (t * 1000.0 / period as f32) % 1.0
    } else {
        0.0
    };
    for (i, ch) in chars.iter().enumerate() {
        let frac = if n > 1 { i as f32 / (n - 1) as f32 } else { 0.5 };
        let alpha = if animate {
            shkmcode_core::shimmer::shimmer_char_alpha(frac, progress)
        } else {
            0.0
        };
        let base = p.on_surface_variant;
        let hi = Color32::WHITE;
        let mix = |a: u8, b: u8| -> u8 {
            (a as f32 + (b as f32 - a as f32) * alpha.clamp(0.0, 1.0)).round() as u8
        };
        job.append(
            ch.to_string().as_str(),
            0.0,
            TextFormat {
                font_id: FontId::monospace(12.0),
                color: Color32::from_rgb(mix(base.r(), hi.r()), mix(base.g(), hi.g()), mix(base.b(), hi.b())),
                ..Default::default()
            },
        );
    }
    ui.add(egui::Label::new(job));
}

fn preview_level(
    ui: &mut Ui,
    p: &Palette,
    zh: bool,
    time: f32,
    e: ReasoningEffort,
    animate: bool,
) {
    use shkmcode_core::shimmer::shimmer_intensity;
    use shkmcode_core::thinking::{
        effort_flow_band_center_x, effort_flow_period_ms, EFFORT_FLOW_BAND_RATIO,
        EFFORT_FLOW_BASE_ALPHA, EFFORT_FLOW_PEAK_ALPHA,
    };
    let label = if zh { e.label_zh() } else { e.label_en() };
    let width = 96.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 48.0), Sense::hover());
    let painter = ui.painter();
    let cy = rect.center().y - 6.0;
    painter.text(
        Pos2::new(rect.center().x, cy),
        Align2::CENTER_CENTER,
        label,
        FontId::monospace(12.0),
        p.on_surface,
    );
    let track = egui::Rect::from_min_max(
        Pos2::new(rect.left() + 4.0, rect.bottom() - 4.0),
        Pos2::new(rect.right() - 4.0, rect.bottom() - 1.0),
    );
    painter.rect_filled(track, 1.5, with_alpha(p.on_surface_variant, EFFORT_FLOW_BASE_ALPHA));
    if !animate {
        return;
    }
    let period = effort_flow_period_ms(e);
    let progress = ((time * 1000.0) / period as f32) % 1.0;
    let band = track.width() * EFFORT_FLOW_BAND_RATIO;
    let center = track.left() + effort_flow_band_center_x(progress, track.width(), band);
    let half = band * 0.5;
    let x0 = (center - half).max(track.left());
    let x1 = (center + half).min(track.right());
    if x1 <= x0 {
        return;
    }
    const COLS: usize = 24;
    for i in 0..COLS {
        let xa = x0 + (x1 - x0) * i as f32 / COLS as f32;
        let xb = x0 + (x1 - x0) * (i + 1) as f32 / COLS as f32;
        let d = ((((xa + xb) * 0.5) - center).abs() / half).min(1.0);
        let alpha = EFFORT_FLOW_PEAK_ALPHA * shimmer_intensity(d);
        if alpha > 0.01 {
            painter.rect_filled(
                egui::Rect::from_min_max(
                    Pos2::new(xa, track.top()),
                    Pos2::new(xb + 0.5, track.bottom()),
                ),
                0.0,
                with_alpha(p.primary, alpha),
            );
        }
    }
    let _ = Instant::now();
}

/// 「− 值 +」步进器（替换 egui 默认滑块，保持玻璃风格统一）。
fn font_stepper(ui: &mut Ui, p: &Palette, label: &str, value: &mut f32) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        ui.label(
            RichText::new(label)
                .font(FontId::monospace(12.5))
                .color(p.on_surface_variant),
        );
        if widgets::chip(ui, p, "−", false).clicked() {
            *value = (*value - 1.0).max(10.0);
            changed = true;
        }
        ui.label(
            RichText::new(format!("{:.0}", *value))
                .font(FontId::monospace(13.0))
                .color(p.on_surface),
        );
        if widgets::chip(ui, p, "+", false).clicked() {
            *value = (*value + 1.0).min(24.0);
            changed = true;
        }
    });
    changed
}
