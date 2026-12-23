//! 聊天页：顶栏、欢迎空态、消息列表、输入栏、思考档位 / 模型弹层。

use std::sync::atomic::Ordering;
use std::time::Instant;

use eframe::egui::{
    self, Align, Align2, Color32, Context, FontId, Frame, Layout, Pos2, Rect, RichText, Sense,
    Stroke, StrokeKind, Ui, Vec2,
};
use shkmcode_core::permission::PI_ROUTE_AUTO_APPROVE;
use shkmcode_core::reasoning::ReasoningEffort;
use shkmcode_core::session::{clock_hhmm, unix_now, Message, Role};
use shkmcode_core::shimmer::{shimmer_intensity, SHIMMER_PEAK_ALPHA};
use shkmcode_core::thinking::{
    effort_flow_band_center_x, effort_flow_period_ms, typing_dot_offset_y,
    EFFORT_FLOW_BAND_RATIO, EFFORT_FLOW_BASE_ALPHA, EFFORT_FLOW_PEAK_ALPHA,
    EFFORT_FLOW_SAMPLES, EFFORT_FLOW_TRACK_HEIGHT_DP,
};

use crate::gfx;
use crate::icons;
use crate::net::{self, ChatJob};
use crate::theme::{with_alpha, Palette};
use crate::widgets::{self, t};
use crate::{Screen, ShkmApp};

impl ShkmApp {
    /// 聊天页（含顶栏、中心消息区、底部输入栏、宽屏右侧文件树）。
    pub(crate) fn chat_screen(&mut self, ui: &mut Ui, ctx: &Context, p: &Palette, time: f32) {
        let zh = self.zh;
        let top_inset = if cfg!(target_os = "android") { 26.0 } else { 8.0 };

        // 顶栏
        egui::Panel::top("chat_header")
            .frame(Frame::NONE)
            .show_separator_line(false)
            .show(ui, |ui| {
                ui.add_space(top_inset);
                let w = ui.available_width();
                let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 56.0), Sense::hover());
                gfx::glass_bar(ui.painter(), rect, p, false);
                let mut menu_clicked = false;
                let mut plus_clicked = false;
                let mut more_clicked = false;
                let mut model_clicked = false;

                let icon_slot = 48.0;
                let menu_rect = Rect::from_min_size(rect.min, Vec2::new(icon_slot + 4.0, 56.0));
                let menu_resp = ui.interact(menu_rect, ui.make_persistent_id("chat_menu"), Sense::click());
                if menu_resp.hovered() {
                    ui.painter().circle_filled(
                        menu_rect.center(),
                        18.0,
                        with_alpha(p.on_surface, 0.08),
                    );
                }
                icons::menu(ui.painter(), menu_rect.center(), 22.0, p.on_surface);
                if menu_resp.clicked() {
                    menu_clicked = true;
                }

                let right_slot = 52.0;
                let more_rect = Rect::from_min_size(
                    Pos2::new(rect.right() - right_slot, rect.top()),
                    Vec2::new(right_slot, 56.0),
                );
                let more_resp = ui.interact(more_rect, ui.make_persistent_id("chat_more"), Sense::click());
                if more_resp.clicked() {
                    more_clicked = true;
                }
                icons::more_vertical(ui.painter(), more_rect.center(), 22.0, p.on_surface_variant);

                let plus_rect = Rect::from_min_size(
                    Pos2::new(rect.right() - right_slot * 2.0, rect.top()),
                    Vec2::new(right_slot, 56.0),
                );
                let plus_resp = ui.interact(plus_rect, ui.make_persistent_id("chat_plus"), Sense::click());
                if plus_resp.clicked() {
                    plus_clicked = true;
                }
                icons::plus(ui.painter(), plus_rect.center(), 22.0, p.on_surface_variant);

                // 标题 + 模型行
                let title_x = rect.left() + icon_slot + 10.0;
                let title_w = rect.width() - icon_slot - 10.0 - right_slot * 2.0 - 6.0;
                let session_title = self
                    .store
                    .sessions
                    .get(self.store.current)
                    .map(|s| s.title.clone())
                    .unwrap_or_else(|| t(zh, "新会话", "New Chat").to_string());
                ui.painter().text(
                    Pos2::new(title_x, rect.top() + 20.0),
                    Align2::LEFT_CENTER,
                    widgets::truncate_chars(&session_title, 18),
                    FontId::monospace(16.0),
                    p.on_surface,
                );
                let active_model = self
                    .settings
                    .active_provider()
                    .map(|pr| pr.model.clone())
                    .filter(|m| !m.is_empty())
                    .unwrap_or_else(|| t(zh, "未选择模型", "No model").to_string());
                let model_rect = Rect::from_min_size(
                    Pos2::new(title_x, rect.top() + 30.0),
                    Vec2::new(title_w.max(60.0), 22.0),
                );
                let model_resp = ui.interact(model_rect, ui.make_persistent_id("chat_model_row"), Sense::click());
                let model_color = if model_resp.hovered() {
                    p.primary
                } else {
                    p.on_surface_variant
                };
                icons::cpu(
                    ui.painter(),
                    Pos2::new(model_rect.left() + 8.0, model_rect.center().y),
                    14.0,
                    model_color,
                );
                ui.painter().text(
                    Pos2::new(model_rect.left() + 20.0, model_rect.center().y),
                    Align2::LEFT_CENTER,
                    widgets::truncate_chars(
                        &active_model,
                        (((title_w - 26.0) / 7.2) as usize).clamp(6, 28),
                    ),
                    FontId::monospace(12.0),
                    model_color,
                );
                if model_resp.clicked() {
                    model_clicked = true;
                }

                if menu_clicked {
                    self.drawer_open = !self.drawer_open;
                    self.effort_sheet_open = false;
                    self.model_sheet_open = false;
                }
                if plus_clicked {
                    self.new_chat_session();
                }
                if more_clicked {
                    self.more_menu_open = !self.more_menu_open;
                    self.drawer_open = false;
                }
                if model_clicked {
                    self.model_sheet_open = true;
                    self.drawer_open = false;
                    self.more_menu_open = false;
                }
            });

        // 宽屏右侧文件树（>= 840dp 默认展示）
        let wide = ctx.content_rect().width() >= 840.0;
        if wide {
            egui::Panel::right("wide_file_tree")
                .resizable(true)
                .default_size(300.0)
                .min_size(220.0)
                .max_size(420.0)
                .frame(Frame::NONE)
                .show_separator_line(false)
                .show(ui, |ui| {
                    self.wide_file_panel(ui, p, time);
                });
        }

        // 输入栏（必须在 CentralPanel 之前声明，egui 面板按声明顺序预留空间）
        egui::Panel::bottom("chat_composer")
            .frame(Frame::NONE)
            .show_separator_line(false)
            .show(ui, |ui| {
                self.chat_composer(ui, p, time);
            });

        // 消息区
        egui::CentralPanel::default()
            .frame(Frame::NONE)
            .show(ui, |ui| {
                self.chat_messages(ui, p, time);
            });
    }

    fn new_chat_session(&mut self) {
        if self.chat_running {
            self.cancel.store(true, Ordering::Relaxed);
        }
        self.store.new_session(unix_now());
        self.save_sessions();
        self.drawer_open = false;
        self.model_sheet_open = false;
        self.effort_sheet_open = false;
        self.input.clear();
        self.active_assistant = None;
    }

    // ── 消息区 ──────────────────────────────────────────────────

    fn chat_messages(&mut self, ui: &mut Ui, p: &Palette, time: f32) {
        let zh = self.zh;
        let session_pos = self.store.current;
        let session_id = self.store.sessions[session_pos].id;
        let messages: Vec<Message> = self.store.sessions[session_pos].messages.clone();
        let streaming_here = self.chat_running && self.chat_session_id == Some(session_id);
        let mut retry_text: Option<String> = None;

        egui::ScrollArea::vertical()
            .id_salt("chat_scroll")
            .auto_shrink([false, false])
            .stick_to_bottom(streaming_here || self.input.is_empty())
            .show(ui, |ui| {
                let avail = ui.available_width();
                let outer = 14.0;
                let usable = (avail - outer * 2.0).max(0.0);
                let col_w = usable.min(860.0);
                let pad = outer + ((usable - col_w) * 0.5).max(0.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    if pad > 0.0 {
                        ui.add_space(pad);
                    }
                    ui.vertical(|ui| {
                        ui.set_width(col_w);
                        ui.add_space(16.0);
                        if messages.is_empty() && !streaming_here {
                            self.welcome_state(ui, p);
                        } else {
                            for (idx, msg) in messages.iter().enumerate() {
                                match msg.role {
                                    Role::User => {
                                        if let Some(text) = render_user_message(
                                            ui,
                                            p,
                                            zh,
                                            msg,
                                            idx,
                                            col_w,
                                        ) {
                                            retry_text = Some(text);
                                        }
                                    }
                                    Role::Assistant => {
                                        self.render_assistant_message(ui, p, zh, msg, idx, time);
                                    }
                                    Role::Tool => {
                                        self.render_tool_message(ui, p, zh, msg, idx);
                                    }
                                    Role::System => {}
                                }
                                ui.add_space(10.0);
                            }
                            if streaming_here {
                                self.render_streaming_status(ui, p, zh, &messages, time);
                            }
                        }
                        ui.add_space(24.0);
                    });
                });
            });
        if let Some(text) = retry_text {
            self.input = text;
        }
    }

    fn welcome_state(&mut self, ui: &mut Ui, p: &Palette) {
        let zh = self.zh;
        ui.add_space(56.0);
        ui.vertical_centered(|ui| {
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(72.0), Sense::hover());
            ui.painter()
                .circle_filled(rect.center(), 34.0, with_alpha(p.primary, 0.12));
            ui.painter().circle_stroke(
                rect.center(),
                34.0,
                Stroke::new(1.0, with_alpha(p.primary, 0.35)),
            );
            icons::sparkles(ui.painter(), rect.center(), 34.0, p.primary);
            ui.add_space(10.0);
            ui.label(
                RichText::new(t(zh, "有什么可以帮你的？", "How can I help you?"))
                    .font(FontId::monospace(24.0))
                    .color(p.on_surface),
            );
            ui.add_space(6.0);
            ui.label(
                RichText::new(t(
                    zh,
                    "描述你的需求，我来帮你编写、修改或解释代码",
                    "Describe your task — I can write, edit or explain code",
                ))
                .font(FontId::monospace(13.0))
                .color(p.on_surface_variant),
            );
        });
        ui.add_space(26.0);
        let suggestions: [(&str, &str); 3] = [
            (
                t(zh, "列出工作区的文件", "List workspace files"),
                "使用 list_files 查看当前工作区里有哪些文件，并概括项目结构。",
            ),
            (
                t(zh, "写一个 Rust 示例", "Write a Rust example"),
                "在工作区创建一个 hello.rs，输出 Hello, ShkmCode!，并运行它确认结果。",
            ),
            (
                t(zh, "解释这段代码", "Explain some code"),
                "请解释工作区中主要源码文件的作用。",
            ),
        ];
        let mut picked: Option<&str> = None;
        ui.vertical_centered(|ui| {
            ui.set_max_width(520.0);
            for (title, prompt) in suggestions {
                let btn = ui.add_sized(
                    [ui.available_width().min(460.0), 40.0],
                    egui::Button::new(
                        RichText::new(title)
                            .font(FontId::monospace(13.0))
                            .color(p.on_surface),
                    )
                    .fill(with_alpha(p.surface, if p.dark { 0.55 } else { 0.8 }))
                    .stroke(Stroke::new(1.0, with_alpha(p.outline_variant, 0.7)))
                    .corner_radius(14.0),
                );
                if btn.clicked() {
                    picked = Some(prompt);
                }
                ui.add_space(8.0);
            }
        });
        if let Some(prompt) = picked {
            self.input = prompt.to_string();
        }
    }

    fn render_assistant_message(
        &mut self,
        ui: &mut Ui,
        p: &Palette,
        zh: bool,
        msg: &Message,
        idx: usize,
        _time: f32,
    ) {
        let key = format!("think-{idx}");
        if let Some(reasoning) = msg.reasoning.as_deref() {
            let trimmed = reasoning.trim();
            if !trimmed.is_empty() {
                let open = self.expanded.contains(&key);
                let frame = Frame::NONE
                    .fill(with_alpha(p.surface, if p.dark { 0.45 } else { 0.65 }))
                    .stroke(Stroke::new(1.0, with_alpha(p.outline_variant, 0.55)))
                    .corner_radius(12.0)
                    .inner_margin(egui::Margin::symmetric(12, 8));
                let resp = frame
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            let (r, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
                            let chevron = if open {
                                icons::chevron_down as widgets::IconFn
                            } else {
                                icons::chevron_right as widgets::IconFn
                            };
                            chevron(ui.painter(), r.center(), 14.0, p.on_surface_variant);
                            let label = format!(
                                "{} · {} 字符",
                                t(zh, "思考过程", "Reasoning"),
                                trimmed.chars().count()
                            );
                            ui.label(
                                RichText::new(label)
                                    .font(FontId::monospace(11.5))
                                    .color(p.on_surface_variant),
                            );
                        });
                        if open {
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new(trimmed)
                                    .font(FontId::monospace(12.0))
                                    .color(p.on_surface_variant),
                            );
                        }
                    })
                    .response;
                if resp.interact(Sense::click()).clicked() {
                    if open {
                        self.expanded.remove(&key);
                    } else {
                        self.expanded.insert(key);
                    }
                }
                ui.add_space(6.0);
            }
        }
        if !msg.content.trim().is_empty() {
            if msg.is_error {
                Frame::NONE
                    .fill(with_alpha(p.error, 0.12))
                    .stroke(Stroke::new(1.0, with_alpha(p.error, 0.5)))
                    .corner_radius(12.0)
                    .inner_margin(egui::Margin::symmetric(12, 10))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        widgets::markdown_view(ui, p, &msg.content, 14.0);
                    });
            } else {
                widgets::markdown_view(ui, p, &msg.content, 14.0);
            }
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                let copy = widgets::icon_button(ui, p, icons::copy, 26.0, p.on_surface_variant);
                if copy.on_hover_text(t(zh, "复制", "Copy")).clicked() {
                    ui.ctx().copy_text(msg.content.clone());
                }
                if let Some(stamp) = msg.created_at {
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(clock_hhmm(stamp))
                            .font(FontId::monospace(11.0))
                            .color(p.subtle_text),
                    );
                }

            });
        }
        if !msg.tool_calls.is_empty() {
            for call in &msg.tool_calls {
                let frame = Frame::NONE
                    .fill(with_alpha(p.secondary, 0.10))
                    .stroke(Stroke::new(1.0, with_alpha(p.secondary, 0.35)))
                    .corner_radius(10.0)
                    .inner_margin(egui::Margin::symmetric(10, 6));
                frame.show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        let (r, _) = ui.allocate_exact_size(Vec2::splat(15.0), Sense::hover());
                        icons::zap(ui.painter(), r.center(), 15.0, p.secondary);
                        ui.label(
                            RichText::new(format!("调用工具 {}", call.name))
                                .font(FontId::monospace(12.0))
                                .color(p.secondary),
                        );
                    });
                    if !call.arguments.trim().is_empty() {
                        ui.label(
                            RichText::new(widgets::truncate_chars(call.arguments.trim(), 160))
                                .font(FontId::monospace(11.0))
                                .color(p.on_surface_variant),
                        );
                    }
                });
                ui.add_space(4.0);
            }
        }
    }

    fn render_tool_message(&mut self, ui: &mut Ui, p: &Palette, zh: bool, msg: &Message, idx: usize) {
        let key = format!("tool-{idx}");
        let open = self.expanded.contains(&key);
        let name = msg.tool_name.clone().unwrap_or_else(|| "tool".to_string());
        let preview: String = msg.content.lines().take(2).collect::<Vec<_>>().join("\n");
        let frame = widgets::card_frame(p, 12.0, if p.dark { 0.42 } else { 0.62 });
        let resp = frame
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                    icons::terminal(ui.painter(), r.center(), 16.0, p.on_surface_variant);
                    ui.label(
                        RichText::new(name.clone())
                            .font(FontId::monospace(12.5))
                            .color(p.on_surface),
                    );
                    if msg.is_error {
                        widgets::badge(ui, p, t(zh, "失败", "failed"), p.error);
                    } else {
                        widgets::badge(ui, p, t(zh, "完成", "done"), p.success);
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let (r, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
                        let chevron = if open {
                            icons::chevron_down as widgets::IconFn
                        } else {
                            icons::chevron_right as widgets::IconFn
                        };
                        chevron(ui.painter(), r.center(), 14.0, p.on_surface_variant);
                    });
                });
                ui.add_space(2.0);
                let shown = if open { msg.content.as_str() } else { preview.as_str() };
                ui.label(
                    RichText::new(shown)
                        .font(FontId::monospace(11.5))
                        .color(if msg.is_error { p.error } else { p.on_surface_variant }),
                );
            })
            .response;
        if resp.interact(Sense::click()).clicked() {
            if open {
                self.expanded.remove(&key);
            } else {
                self.expanded.insert(key);
            }
        }
    }

    fn render_streaming_status(
        &mut self,
        ui: &mut Ui,
        p: &Palette,
        zh: bool,
        messages: &[Message],
        time: f32,
    ) {
        let effort = self.effective_effort();
        let animations = self.settings.chat_animations;
        let thinking = self.settings.thinking_enabled;
        let last = messages.last();
        let waiting_tools = matches!(last, Some(m) if m.role == Role::Assistant && !m.tool_calls.is_empty());
        let thinking_placeholder = matches!(last, Some(m) if m.role == Role::Assistant && m.content.is_empty() && m.tool_calls.is_empty());
        if !(waiting_tools || thinking_placeholder) {
            return;
        }
        let elapsed = self
            .thinking_started
            .map(|s| s.elapsed().as_secs_f32())
            .unwrap_or(0.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            let (rect, _) = ui.allocate_exact_size(Vec2::new(34.0, 20.0), Sense::hover());
            if animations {
                crate::gfx::meteor_orb(ui.painter(), rect, time, effort, p, thinking);
            } else {
                ui.painter()
                    .circle_filled(rect.center(), 4.0, p.primary);
            }
            let label = if waiting_tools {
                t(zh, "正在执行工具…", "Running tools…").to_string()
            } else {
                format!(
                    "{}（{:.1}s）",
                    t(zh, "正在思考", "Thinking"),
                    elapsed
                )
            };
            shimmer_text(ui, p, &label, time, effort, thinking, animations);
            // 跳动三点
            let (dots_rect, _) = ui.allocate_exact_size(Vec2::new(28.0, 16.0), Sense::hover());
            if animations {
                for i in 0..3 {
                    let dy = typing_dot_offset_y(time, i);
                    ui.painter().circle_filled(
                        Pos2::new(dots_rect.left() + 5.0 + i as f32 * 8.0, dots_rect.center().y + dy),
                        2.4,
                        with_alpha(p.primary, 0.9),
                    );
                }
            } else {
                for i in 0..3 {
                    ui.painter().circle_filled(
                        Pos2::new(dots_rect.left() + 5.0 + i as f32 * 8.0, dots_rect.center().y),
                        2.4,
                        with_alpha(p.primary, 0.5),
                    );
                }
            }
        });
    }

    // ── 输入栏 ──────────────────────────────────────────────────

    fn chat_composer(&mut self, ui: &mut Ui, p: &Palette, time: f32) {
        let zh = self.zh;
        let bottom_inset = crate::bottom_inset();
        ui.add_space(4.0);
        widgets::centered_column(ui, 860.0, |ui| {
            let frame = Frame::NONE
                .fill(with_alpha(p.surface, if p.dark { 0.68 } else { 0.82 }))
                .stroke(Stroke::new(
                    1.0,
                    with_alpha(Color32::WHITE, if p.dark { 0.14 } else { 0.55 }),
                ))
                .corner_radius(22.0)
                .inner_margin(egui::Margin::symmetric(10, 8));
            let mut send = false;
            frame.show(ui, |ui| {
                ui.set_width(ui.available_width());
                let hint = if self.chat_running {
                    t(zh, "AI 正在回复中…", "AI is responding…")
                } else {
                    t(zh, "输入消息，与 AI 对话…", "Message the AI…")
                };
                let resp = ui.add(
                    egui::TextEdit::multiline(&mut self.input)
                        .frame(Frame::NONE)
                        .font(FontId::monospace(15.0))
                        .text_color(p.on_surface)
                        .hint_text(
                            RichText::new(hint)
                                .font(FontId::monospace(15.0))
                                .color(p.on_surface_variant),
                        )
                        .desired_rows(1)
                        .desired_width(f32::INFINITY)
                        .margin(egui::Margin::symmetric(6, 6)),
                );
                if resp.has_focus()
                    && ui.input(|i| i.key_pressed(egui::Key::Enter) && !i.modifiers.shift)
                {
                    send = true;
                }
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    // 模型按钮
                    let model_label = self
                        .settings
                        .active_provider()
                        .map(|pr| pr.model.clone())
                        .filter(|m| !m.is_empty())
                        .unwrap_or_else(|| t(zh, "未选择", "None").to_string());
                    let model_btn_w = 36.0
                        + ui
                            .painter()
                            .layout_no_wrap(model_label.clone(), FontId::monospace(12.0), p.on_surface)
                            .size()
                            .x
                            .min(150.0);
                    let model_chars = (((model_btn_w - 34.0) / 7.4) as usize).clamp(6, 22);
                    let (mrect, mresp) =
                        ui.allocate_exact_size(Vec2::new(model_btn_w, 36.0), Sense::click());
                    if mresp.hovered() {
                        ui.painter()
                            .rect_filled(mrect, 10.0, with_alpha(p.on_surface, 0.07));
                    }
                    if mresp.clicked() {
                        self.model_sheet_open = true;
                    }
                    icons::cpu(
                        ui.painter(),
                        Pos2::new(mrect.left() + 16.0, mrect.center().y),
                        19.0,
                        p.on_surface_variant,
                    );
                    ui.painter().text(
                        Pos2::new(mrect.left() + 30.0, mrect.center().y),
                        Align2::LEFT_CENTER,
                        widgets::truncate_chars(&model_label, model_chars),
                        FontId::monospace(12.0),
                        p.on_surface_variant,
                    );
                    // 思考强度选择器（底边流速光带）
                    if effort_selector(ui, p, zh, time, self.effective_effort(), self.settings.thinking_enabled, self.settings.chat_animations) {
                        self.effort_sheet_open = true;
                        self.model_sheet_open = false;
                    }
                    // 右侧：附件 + 发送 / 停止
                    let right_w = (ui.available_width()).max(0.0);
                    ui.allocate_ui_with_layout(
                        Vec2::new(right_w, 44.0),
                        Layout::right_to_left(Align::Center),
                        |ui| {
                            let stop_mode = self.chat_running;
                            let can_send = !self.input.trim().is_empty();
                            let (r, resp) = ui.allocate_exact_size(
                                Vec2::splat(44.0),
                                if stop_mode || can_send {
                                    Sense::click()
                                } else {
                                    Sense::hover()
                                },
                            );
                            let (bg, fg) = if stop_mode {
                                (p.error, p.on_primary)
                            } else if can_send {
                                (p.primary, p.on_primary)
                            } else {
                                (
                                    with_alpha(p.on_surface, 0.08),
                                    with_alpha(p.on_surface, 0.38),
                                )
                            };
                            ui.painter().circle_filled(r.center(), 18.0, bg);
                            if stop_mode {
                                icons::stop(ui.painter(), r.center(), 18.0, fg);
                            } else {
                                icons::arrow_up(ui.painter(), r.center(), 18.0, fg);
                            }
                            if resp.clicked() {
                                if stop_mode {
                                    self.stop_chat();
                                } else if can_send {
                                    send = true;
                                }
                            }
                            // 附件按钮
                            let (r2, resp2) =
                                ui.allocate_exact_size(Vec2::splat(36.0), Sense::click());
                            if resp2.hovered() {
                                ui.painter().circle_filled(
                                    r2.center(),
                                    16.0,
                                    with_alpha(p.on_surface, 0.08),
                                );
                            }
                            icons::plus(ui.painter(), r2.center(), 20.0, p.on_surface_variant);
                            if resp2.clicked() {
                                self.open_screen(Screen::Files);
                            }
                        },
                    );
                });
            });
            if send {
                self.send_chat();
            }
        });
        ui.add_space(bottom_inset);
    }

    // ── 发送 / 停止 ─────────────────────────────────────────────

    pub(crate) fn send_chat(&mut self) {
        let text = self.input.trim().to_string();
        if text.is_empty() || self.chat_running {
            return;
        }
        let Some(provider) = self.settings.active_provider().cloned() else {
            self.toast(if self.zh {
                "请先在设置中添加供应商与模型"
            } else {
                "Add a provider and model in Settings first"
            });
            self.open_screen(Screen::Settings);
            self.settings_ui.open_providers();
            return;
        };
        if provider.api_key.trim().is_empty()
            || provider.base_url.trim().is_empty()
            || provider.model.trim().is_empty()
        {
            self.toast(if self.zh {
                "请先完善供应商配置（API Key / Base URL / 模型）"
            } else {
                "Complete provider settings (API key / Base URL / model) first"
            });
            self.open_screen(Screen::Settings);
            self.settings_ui.edit_provider(&provider.id, &self.settings);
            return;
        }
        let now = unix_now();
        let session_idx = self.store.current;
        let session = self.store.current_mut();
        session.auto_title(&text);
        session.messages.push(Message::user(text));
        session.messages.push(Message::assistant(""));
        session.provider_id = Some(provider.id.clone());
        session.model = Some(provider.model.clone());
        session.touch(now);
        let session_id = session.id;
        let placeholder_idx = session.messages.len() - 1;
        let mut history = vec![system_message(&self.settings.effective_system_prompt())];
        history.extend(
            self.store.sessions[session_idx].messages[..placeholder_idx]
                .iter()
                .cloned(),
        );

        self.active_assistant = Some((session_id, placeholder_idx));
        self.chat_running = true;
        self.chat_session_id = Some(session_id);
        self.thinking_started = Some(Instant::now());
        self.input.clear();
        self.save_sessions();

        let job = ChatJob {
            session_id,
            kind: provider.kind,
            base_url: provider.base_url,
            api_key: provider.api_key,
            model: provider.model,
            messages: history,
            effort: self.effective_effort(),
            thinking: self.settings.thinking_enabled,
            stream: self.settings.stream_response,
            safety_interception_disabled: self.settings.safety_interception_disabled,
            workspace: self.workspace.clone(),
        };
        self.cancel.store(false, Ordering::Relaxed);
        net::spawn_chat(job, self.tx.clone(), self.cancel.clone());
    }

    pub(crate) fn stop_chat(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
        self.chat_running = false;
        self.toast(if self.zh { "已停止生成" } else { "Generation stopped" });
    }

    // ── 思考强度底部弹层 ────────────────────────────────────────

    pub(crate) fn effort_sheet(&mut self, ctx: &Context, p: &Palette, time: f32, screen: Rect) {
        let zh = self.zh;
        if widgets::scrim(ctx, "effort", screen) {
            self.effort_sheet_open = false;
        }
        let sheet_h = (screen.height() * 0.78).clamp(480.0, 640.0).min(screen.height() - 30.0);
        let top = screen.bottom() - sheet_h;
        let mut picked: Option<ReasoningEffort> = None;
        let mut toggle_clicked = false;
        let thinking_on = self.settings.thinking_enabled;
        let current = self.settings.effort();
        let animations = self.settings.chat_animations;

        egui::Area::new(egui::Id::unique("effort_sheet"))
            .order(egui::Order::Foreground)
            .fixed_pos(Pos2::new(screen.left(), top))
            .show(ctx, |ui| {
                let (area_rect, _) = ui.allocate_exact_size(Vec2::new(screen.width(), sheet_h), Sense::click());
                let radius = egui::CornerRadius { nw: 28, ne: 28, sw: 0, se: 0 };
                ui.painter().rect_filled(area_rect, radius, with_alpha(p.surface, 0.975));
                ui.painter().rect_stroke(
                    area_rect,
                    radius,
                    Stroke::new(1.0, with_alpha(Color32::WHITE, if p.dark { 0.16 } else { 0.6 })),
                    StrokeKind::Inside,
                );
                ui.scope_builder(
                    egui::UiBuilder::new()
                        .max_rect(area_rect)
                        .layout(Layout::top_down(Align::LEFT)),
                    |ui| {
                        Frame::NONE
                            .inner_margin(egui::Margin::symmetric(16, 10))
                            .show(ui, |ui| {
                                ui.set_width(screen.width() - 32.0);
                                // 拖动条
                                ui.vertical_centered(|ui| {
                                    let (r, _) = ui.allocate_exact_size(Vec2::new(34.0, 4.0), Sense::hover());
                                    ui.painter().rect_filled(r, 2.0, with_alpha(p.on_surface_variant, 0.4));
                                });
                                ui.add_space(12.0);
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(t(zh, "思考强度", "Reasoning effort"))
                                            .font(FontId::monospace(16.0))
                                            .color(p.on_surface),
                                    );
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if widgets::switch(ui, thinking_on, p) {
                                            toggle_clicked = true;
                                        }
                                        ui.add_space(6.0);
                                        ui.label(
                                            RichText::new(t(zh, "思考", "Thinking"))
                                                .font(FontId::monospace(13.0))
                                                .color(p.on_surface_variant),
                                        );
                                    });
                                });
                                ui.add_space(4.0);
                                widgets::hint_label(
                                    ui,
                                    p,
                                    t(
                                        zh,
                                        "档位越高，思考时文字微光与档位流速光带越快；关闭则静止。",
                                        "Higher effort speeds up the shimmer and flow track; Off stops them.",
                                    ),
                                );
                                ui.add_space(8.0);
                                // 用剩余空间而不是固定扣减，保证最后一档始终可滚动到。
                                let list_h = (ui.available_height() - crate::bottom_inset()).max(96.0);
                                egui::ScrollArea::vertical()
                                    .id_salt("effort_scroll")
                                    .max_height(list_h)
                                    .show(ui, |ui| {
                                        for e in ReasoningEffort::ALL {
                                            let selected = thinking_on && current == e;
                                            if level_row(ui, p, zh, time, e, selected, animations, thinking_on) {
                                                picked = Some(e);
                                            }
                                            ui.add_space(2.0);
                                        }
                                    });
                            });
                    },
                );
            });

        if toggle_clicked {
            self.settings.thinking_enabled = !thinking_on;
            if self.settings.thinking_enabled && self.settings.effort() == ReasoningEffort::None {
                self.settings.set_effort(ReasoningEffort::Medium);
            }
            self.save_settings();
        }
        if let Some(e) = picked {
            if e == ReasoningEffort::None {
                self.settings.thinking_enabled = false;
            } else {
                self.settings.thinking_enabled = true;
                self.settings.set_effort(e);
            }
            self.effort_sheet_open = false;
            self.save_settings();
        }
    }

    // ── 模型选择底部弹层 ────────────────────────────────────────

    pub(crate) fn model_sheet(&mut self, ctx: &Context, p: &Palette, screen: Rect) {
        let zh = self.zh;
        if widgets::scrim(ctx, "model", screen) {
            self.model_sheet_open = false;
        }
        let sheet_h = (screen.height() * 0.84).clamp(480.0, 700.0).min(screen.height() - 30.0);
        let top = screen.bottom() - sheet_h;
        let providers = self.settings.providers.clone();
        let active_id = self.settings.active_provider().map(|pr| pr.id.clone());
        let mut picked: Option<(String, String)> = None;
        let mut manage = false;

        egui::Area::new(egui::Id::unique("model_sheet"))
            .order(egui::Order::Foreground)
            .fixed_pos(Pos2::new(screen.left(), top))
            .show(ctx, |ui| {
                let (area_rect, _) = ui.allocate_exact_size(Vec2::new(screen.width(), sheet_h), Sense::click());
                let radius = egui::CornerRadius { nw: 28, ne: 28, sw: 0, se: 0 };
                ui.painter().rect_filled(area_rect, radius, with_alpha(p.surface, 0.975));
                ui.painter().rect_stroke(
                    area_rect,
                    radius,
                    Stroke::new(1.0, with_alpha(Color32::WHITE, if p.dark { 0.16 } else { 0.6 })),
                    StrokeKind::Inside,
                );
                ui.scope_builder(
                    egui::UiBuilder::new()
                        .max_rect(area_rect)
                        .layout(Layout::top_down(Align::LEFT)),
                    |ui| {
                        Frame::NONE
                            .inner_margin(egui::Margin::symmetric(16, 10))
                            .show(ui, |ui| {
                                ui.set_width(screen.width() - 32.0);
                                ui.vertical_centered(|ui| {
                                    let (r, _) = ui.allocate_exact_size(Vec2::new(34.0, 4.0), Sense::hover());
                                    ui.painter().rect_filled(r, 2.0, with_alpha(p.on_surface_variant, 0.4));
                                });
                                ui.add_space(12.0);
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(t(zh, "选择模型", "Choose model"))
                                            .font(FontId::monospace(16.0))
                                            .color(p.on_surface),
                                    );
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if widgets::glass_button(ui, p, t(zh, "管理供应商", "Manage"), false).clicked() {
                                            manage = true;
                                        }
                                    });
                                });
                                ui.add_space(6.0);
                                if providers.is_empty() {
                                    widgets::empty_state(
                                        ui,
                                        p,
                                        icons::cpu,
                                        t(zh, "还没有配置供应商", "No provider configured"),
                                        t(
                                            zh,
                                            "点击「管理供应商」从 16 家内置预设添加或自定义",
                                            "Use Manage to add one of 16 presets or a custom provider",
                                        ),
                                    );
                                } else {
                                    egui::ScrollArea::vertical()
                                        .id_salt("model_scroll")
                                        .max_height((ui.available_height() - crate::bottom_inset()).max(96.0))
                                        .show(ui, |ui| {
                                            for provider in &providers {
                                                let active = active_id.as_deref() == Some(provider.id.as_str());
                                                ui.horizontal(|ui| {
                                                    ui.label(
                                                        RichText::new(widgets::truncate_chars(&provider.name, 18))
                                                            .font(FontId::monospace(14.0))
                                                            .color(if active { p.primary } else { p.on_surface }),
                                                    );
                                                    if active {
                                                        widgets::badge(ui, p, t(zh, "当前", "active"), p.primary);
                                                    }
                                                    let kind_label = provider.kind.label(zh);
                                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                                        ui.label(
                                                            RichText::new(kind_label)
                                                                .font(FontId::monospace(11.0))
                                                                .color(p.on_surface_variant),
                                                        );
                                                    });
                                                });
                                                ui.add_space(2.0);
                                                widgets::divider(ui, p);
                                                let models: Vec<String> = if provider.models.is_empty() {
                                                    if provider.model.is_empty() {
                                                        Vec::new()
                                                    } else {
                                                        vec![provider.model.clone()]
                                                    }
                                                } else {
                                                    provider.models.clone()
                                                };
                                                if models.is_empty() {
                                                    widgets::hint_label(
                                                        ui,
                                                        p,
                                                        t(
                                                            zh,
                                                            "  （未配置模型，可在设置中拉取模型）",
                                                            "  (no models — fetch in Settings)",
                                                        ),
                                                    );
                                                }
                                                for m in models {
                                                    let selected = active && provider.model == m;
                                                    let (rect, resp) = ui.allocate_exact_size(
                                                        Vec2::new(ui.available_width(), 42.0),
                                                        Sense::click(),
                                                    );
                                                    if resp.hovered() {
                                                        ui.painter().rect_filled(rect, 10.0, with_alpha(p.on_surface, 0.06));
                                                    }
                                                    if selected {
                                                        ui.painter().rect_filled(rect, 10.0, with_alpha(p.primary, 0.14));
                                                    }
                                                    ui.painter().text(
                                                        Pos2::new(rect.left() + 14.0, rect.center().y),
                                                        Align2::LEFT_CENTER,
                                                        widgets::truncate_chars(&m, 44),
                                                        FontId::monospace(13.0),
                                                        if selected { p.primary } else { p.on_surface },
                                                    );
                                                    if selected {
                                                        icons::check(
                                                            ui.painter(),
                                                            Pos2::new(rect.right() - 18.0, rect.center().y),
                                                            18.0,
                                                            p.primary,
                                                        );
                                                    }
                                                    if resp.clicked() {
                                                        picked = Some((provider.id.clone(), m.clone()));
                                                    }
                                                }
                                                ui.add_space(6.0);
                                            }
                                        });
                                }
                            });
                    },
                );
            });

        if manage {
            self.model_sheet_open = false;
            self.open_screen(Screen::Settings);
            self.settings_ui.open_providers();
        }
        if let Some((provider_id, model)) = picked {
            self.settings.set_active_provider(&provider_id);
            if let Some(pr) = self.settings.provider_mut(&provider_id) {
                pr.model = model.clone();
            }
            self.save_settings();
            self.model_sheet_open = false;
            self.toast(if self.zh {
                format!("已切换模型：{model}")
            } else {
                format!("Model: {model}")
            });
        }
    }
}

fn system_message(prompt: &str) -> Message {
    Message {
        role: Role::System,
        content: prompt.to_string(),
        reasoning: None,
        tool_calls: Vec::new(),
        tool_call_id: None,
        tool_name: None,
        created_at: None,
        is_error: false,
    }
}

/// 用户气泡 + 右对齐元信息行。返回 Some(text) 表示点击了「重试」。
fn render_user_message(
    ui: &mut Ui,
    p: &Palette,
    zh: bool,
    msg: &Message,
    idx: usize,
    content_w: f32,
) -> Option<String> {
    let mut retry: Option<String> = None;
    let bubble_max = (content_w * 0.84).min(560.0);
    let _ = idx;
    ui.with_layout(Layout::top_down(Align::RIGHT), |ui| {
        ui.set_width(content_w);
        Frame::NONE
            .fill(with_alpha(p.secondary_container, 0.92))
            .stroke(Stroke::new(
                1.0,
                with_alpha(Color32::WHITE, if p.dark { 0.10 } else { 0.50 }),
            ))
            .corner_radius(14.0)
            .inner_margin(egui::Margin::symmetric(12, 9))
            .show(ui, |ui| {
                ui.set_max_width(bubble_max - 24.0);
                ui.add(
                    egui::Label::new(
                        RichText::new(&msg.content)
                            .font(FontId::monospace(14.0))
                            .color(p.on_secondary_container),
                    )
                    .wrap(),
                );
            });
        ui.add_space(1.0);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            let _ = widgets::icon_button(ui, p, icons::more_vertical, 26.0, p.on_surface_variant);
            if widgets::icon_button(ui, p, icons::rotate_ccw, 26.0, p.on_surface_variant)
                .on_hover_text(t(zh, "填入输入框重试", "Retry"))
                .clicked()
            {
                retry = Some(msg.content.clone());
            }
            if widgets::icon_button(ui, p, icons::copy, 26.0, p.on_surface_variant)
                .on_hover_text(t(zh, "复制", "Copy"))
                .clicked()
            {
                ui.ctx().copy_text(msg.content.clone());
            }
            ui.add_space(2.0);
            ui.label(
                RichText::new(clock_hhmm(msg.created_at.unwrap_or(0)))
                    .font(FontId::monospace(10.5))
                    .color(p.subtle_text),
            );
        });
    });
    retry
}

/// Codex 钟形微光文本（逐字符着色）。
fn shimmer_text(
    ui: &mut Ui,
    p: &Palette,
    text: &str,
    t: f32,
    effort: ReasoningEffort,
    thinking: bool,
    animations: bool,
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
    let progress = if thinking && animations {
        (t * 1000.0 / period as f32) % 1.0
    } else {
        0.0
    };
    for (i, ch) in chars.iter().enumerate() {
        let frac = if n > 1 { i as f32 / (n - 1) as f32 } else { 0.5 };
        let alpha = if thinking && animations {
            shkmcode_core::shimmer::shimmer_char_alpha(frac, progress)
        } else {
            0.0
        };
        let base = p.on_surface_variant;
        let hi = Color32::WHITE;
        let mix = |a: u8, b: u8| -> u8 {
            (a as f32 + (b as f32 - a as f32) * alpha.clamp(0.0, 1.0)).round() as u8
        };
        let color = Color32::from_rgb(mix(base.r(), hi.r()), mix(base.g(), hi.g()), mix(base.b(), hi.b()));
        job.append(
            ch.to_string().as_str(),
            0.0,
            TextFormat {
                font_id: FontId::monospace(12.0),
                color,
                ..Default::default()
            },
        );
    }
    ui.add(egui::Label::new(job));
    let _ = (p, SHIMMER_PEAK_ALPHA);
}

/// 输入栏内的思考强度选择器（⚡ + 档位短名 + 底边流速光带）。返回是否被点击。
fn effort_selector(
    ui: &mut Ui,
    p: &Palette,
    zh: bool,
    t: f32,
    effort: ReasoningEffort,
    thinking: bool,
    animations: bool,
) -> bool {
    let label = if zh {
        effort.label_zh()
    } else {
        effort.label_en()
    };
    let font = FontId::monospace(12.0);
    let text_w = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font.clone(), p.on_surface_variant)
        .size()
        .x;
    let w = 4.0 + 20.0 + 2.0 + text_w + 10.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 36.0), Sense::click());
    if resp.hovered() {
        ui.painter()
            .rect_filled(rect, 10.0, with_alpha(p.on_surface, 0.06));
    }
    let tint = if thinking {
        p.on_surface_variant
    } else {
        with_alpha(p.on_surface_variant, 0.55)
    };
    icons::zap(ui.painter(), Pos2::new(rect.left() + 14.0, rect.center().y), 19.0, tint);
    ui.painter().text(
        Pos2::new(rect.left() + 26.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        font,
        tint,
    );
    draw_flow_track(ui.painter(), rect, t, effort, p.primary, thinking && animations);
    resp.clicked()
}

/// 档位行（弹层内）：图标 + 名称（api）+ 默认标记 + 选中勾 + 底边流速光带。
fn level_row(
    ui: &mut Ui,
    p: &Palette,
    zh: bool,
    time: f32,
    e: ReasoningEffort,
    selected: bool,
    animations: bool,
    thinking_on: bool,
) -> bool {
    let width = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 48.0), Sense::click());
    if resp.hovered() {
        ui.painter()
            .rect_filled(rect, 10.0, with_alpha(p.on_surface, 0.05));
    }
    let cy = rect.center().y;
    let icon_color = if selected { p.primary } else { p.on_surface_variant };
    icons::zap(ui.painter(), Pos2::new(rect.left() + 16.0, cy), 20.0, icon_color);
    let label = if zh {
        e.label_zh()
    } else {
        e.label_en()
    };
    let text_color = if selected { p.primary } else { p.on_surface };
    ui.painter().text(
        Pos2::new(rect.left() + 34.0, cy),
        Align2::LEFT_CENTER,
        format!("{label}（{}）", e.api_value()),
        FontId::monospace(15.0),
        text_color,
    );
    if e == ReasoningEffort::Medium {
        let right = rect.right() - 12.0 - if selected { 30.0 } else { 0.0 };
        ui.painter().text(
            Pos2::new(right, cy),
            Align2::RIGHT_CENTER,
            t(zh, "默认", "default"),
            FontId::monospace(11.0),
            p.on_surface_variant,
        );
    }
    if selected {
        icons::check(
            ui.painter(),
            Pos2::new(rect.right() - 20.0, cy),
            20.0,
            p.primary,
        );
    }
    let track_color = if selected { p.primary } else { p.on_surface_variant };
    draw_flow_track(ui.painter(), rect, time, e, track_color, thinking_on && animations);
    resp.clicked()
}

/// Codex 风格档位流速光带（2.5dp 高，55% 带宽，16 点钟形采样）。
fn draw_flow_track(
    painter: &egui::Painter,
    rect: Rect,
    t: f32,
    effort: ReasoningEffort,
    color: Color32,
    animate: bool,
) {
    let track_h = EFFORT_FLOW_TRACK_HEIGHT_DP;
    let track = Rect::from_min_max(
        Pos2::new(rect.left() + 2.0, rect.bottom() - track_h),
        Pos2::new(rect.right() - 2.0, rect.bottom()),
    );
    if track.width() <= 0.0 {
        return;
    }
    painter.rect_filled(track, 1.25, with_alpha(color, EFFORT_FLOW_BASE_ALPHA));
    if !animate {
        return;
    }
    let period = effort_flow_period_ms(effort);
    let progress = ((t * 1000.0) / period as f32) % 1.0;
    let band = track.width() * EFFORT_FLOW_BAND_RATIO;
    let center = track.left() + effort_flow_band_center_x(progress, track.width(), band);
    let half = band * 0.5;
    let x0 = (center - half).max(track.left());
    let x1 = (center + half).min(track.right());
    if x1 <= x0 {
        return;
    }
    const COLS: usize = EFFORT_FLOW_SAMPLES * 2;
    for i in 0..COLS {
        let xa = x0 + (x1 - x0) * i as f32 / COLS as f32;
        let xb = x0 + (x1 - x0) * (i + 1) as f32 / COLS as f32;
        let mid = (xa + xb) * 0.5;
        let d = ((mid - center).abs() / half).min(1.0);
        let alpha = EFFORT_FLOW_PEAK_ALPHA * shimmer_intensity(d);
        if alpha <= 0.01 {
            continue;
        }
        painter.rect_filled(
            Rect::from_min_max(Pos2::new(xa, track.top()), Pos2::new(xb + 0.5, track.bottom())),
            0.0,
            with_alpha(color, alpha),
        );
    }
    let _ = PI_ROUTE_AUTO_APPROVE;
}
