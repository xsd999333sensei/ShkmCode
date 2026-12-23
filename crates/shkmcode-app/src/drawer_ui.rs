//! 侧栏抽屉（会话 / 文件）与宽屏右侧文件树面板。

use eframe::egui::{
    self, Align, Color32, Context, FontId, Frame, Layout, Pos2, Rect, RichText, Sense, Stroke,
    StrokeKind, Ui, Vec2,
};
use shkmcode_core::session::{clock_hhmm, unix_now, DEFAULT_TITLE};

use crate::icons;
use crate::theme::{with_alpha, Palette};
use crate::widgets::{self, t};
use crate::{Screen, ShkmApp};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum DrawerTab {
    Sessions,
    Files,
}

fn drawer_width(screen_w: f32) -> f32 {
    if screen_w >= 840.0 {
        340.0
    } else if screen_w >= 600.0 {
        (screen_w - 72.0).clamp(300.0, 340.0)
    } else {
        (screen_w - 48.0).clamp(240.0, 300.0)
    }
}

impl ShkmApp {
    pub(crate) fn drawer_overlay(&mut self, ctx: &Context, p: &Palette, screen: Rect) {
        // 遮罩
        let mut close = false;
        egui::Area::new(egui::Id::unique("drawer_scrim"))
            .order(egui::Order::Foreground)
            .fixed_pos(screen.min)
            .show(ctx, |ui| {
                let (rect, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
                ui.painter()
                    .rect_filled(rect, 0.0, Color32::from_black_alpha(96));
                if resp.clicked() {
                    close = true;
                }
            });

        let zh = self.zh;
        let dw = drawer_width(screen.width());
        let dh = screen.height();
        egui::Area::new(egui::Id::unique("drawer"))
            .order(egui::Order::Foreground)
            .fixed_pos(screen.min)
            .show(ctx, |ui| {
                let (bg_rect, _bg) = ui.allocate_exact_size(Vec2::new(dw, dh), Sense::click());
                crate::gfx::glass_bar(ui.painter(), bg_rect, p, true);
                ui.painter().rect_stroke(
                    bg_rect,
                    0.0,
                    Stroke::new(
                        1.0,
                        with_alpha(Color32::WHITE, if p.dark { 0.14 } else { 0.6 }),
                    ),
                    StrokeKind::Inside,
                );
                ui.scope_builder(
                    egui::UiBuilder::new()
                        .max_rect(bg_rect)
                        .layout(Layout::top_down(Align::LEFT)),
                    |ui| {
                        ui.set_width(dw);
                        Frame::NONE
                            .inner_margin(egui::Margin::symmetric(12, 10))
                            .show(ui, |ui| {
                                ui.set_width(dw - 24.0);
                                let top_inset = if cfg!(target_os = "android") { 26.0 } else { 10.0 };
                                ui.add_space(top_inset);

                                // 分段标签：会话 / 文件
                                let tab_w = (ui.available_width() - 4.0) / 2.0;
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 4.0;
                                    for (tab, label) in [
                                        (DrawerTab::Sessions, t(zh, "会话", "Chats")),
                                        (DrawerTab::Files, t(zh, "文件", "Files")),
                                    ] {
                                        let selected = self.drawer_tab == tab;
                                        let (r, resp) = ui.allocate_exact_size(
                                            Vec2::new(tab_w, 36.0),
                                            Sense::click(),
                                        );
                                        let painter = ui.painter();
                                        if selected {
                                            painter.rect_filled(
                                                r,
                                                10.0,
                                                with_alpha(p.primary, if p.dark { 0.30 } else { 0.16 }),
                                            );
                                        }
                                        painter.text(
                                            r.center(),
                                            egui::Align2::CENTER_CENTER,
                                            label,
                                            FontId::monospace(13.0),
                                            if selected {
                                                if p.dark { p.on_primary_container } else { p.primary }
                                            } else {
                                                p.on_surface_variant
                                            },
                                        );
                                        if resp.clicked() {
                                            self.drawer_tab = tab;
                                        }
                                    }
                                });
                                ui.add_space(10.0);

                                // 搜索框 + 新建 / 添加
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 8.0;
                                    let add_w = 40.0;
                                    let search_w = (ui.available_width() - add_w - 8.0).max(60.0);
                                    widgets::text_edit(
                                        ui,
                                        p,
                                        &mut self.drawer_search,
                                        t(zh, "搜索会话 / 文件", "Search chats / files"),
                                        13.0,
                                        search_w - 22.0,
                                    );
                                    let (r, resp) = ui.allocate_exact_size(
                                        Vec2::new(add_w, 40.0),
                                        Sense::click(),
                                    );
                                    let color = if resp.hovered() {
                                        with_alpha(p.primary, 0.85)
                                    } else {
                                        p.primary_container
                                    };
                                    ui.painter().rect_filled(r, 12.0, color);
                                    icons::plus(
                                        ui.painter(),
                                        r.center(),
                                        20.0,
                                        if resp.hovered() {
                                            p.on_primary
                                        } else {
                                            p.on_primary_container
                                        },
                                    );
                                    if resp.clicked() {
                                        if self.drawer_tab == DrawerTab::Sessions {
                                            self.new_chat_session_pub();
                                        } else {
                                            self.open_screen(Screen::Files);
                                        }
                                    }
                                });
                                ui.add_space(8.0);

                                // 列表区
                                let bottom_h = 212.0;
                                let list_h = (ui.available_height() - bottom_h).max(80.0);
                                Frame::NONE
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.set_max_height(list_h);
                                        egui::ScrollArea::vertical()
                                            .id_salt("drawer_list")
                                            .auto_shrink([false, false])
                                            .show(ui, |ui| {
                                                match self.drawer_tab {
                                                    DrawerTab::Sessions => self.drawer_sessions(ui, p),
                                                    DrawerTab::Files => self.drawer_files(ui, p),
                                                }
                                            });
                                    });

                                // 底部：快捷入口 + 玻璃设置组
                                ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
                                    Frame::NONE
                                        .fill(with_alpha(p.surface, 0.70))
                                        .stroke(Stroke::new(
                                            1.0,
                                            with_alpha(Color32::WHITE, if p.dark { 0.14 } else { 0.55 }),
                                        ))
                                        .corner_radius(14.0)
                                        .inner_margin(egui::Margin::symmetric(4, 4))
                                        .show(ui, |ui| {
                                            ui.set_width(ui.available_width());
                                            if widgets::nav_row(
                                                ui,
                                                p,
                                                icons::globe,
                                                t(zh, "浏览器", "Browser"),
                                                "",
                                                "",
                                            )
                                            .clicked()
                                            {
                                                self.open_screen(Screen::Browser);
                                            }
                                            if widgets::nav_row(
                                                ui,
                                                p,
                                                icons::sliders,
                                                t(zh, "设置", "Settings"),
                                                "",
                                                "",
                                            )
                                            .clicked()
                                            {
                                                self.open_screen(Screen::Settings);
                                            }
                                        });
                                    ui.add_space(6.0);
                                    // 快捷入口 2×2
                                    let cell_w = (ui.available_width() - 6.0) / 2.0;
                                    for row in [
                                        [
                                            (Screen::Terminal, t(zh, "终端", "Terminal"), icons::terminal as widgets::IconFn),
                                            (Screen::Files, t(zh, "编辑器", "Editor"), icons::code as widgets::IconFn),
                                        ],
                                        [
                                            (Screen::Git, "Git", icons::git_branch as widgets::IconFn),
                                            (Screen::Plugins, t(zh, "插件", "Plugins"), icons::plugin as widgets::IconFn),
                                        ],
                                    ] {
                                        ui.horizontal(|ui| {
                                            ui.spacing_mut().item_spacing.x = 6.0;
                                            for (target, label, icon) in row {
                                                let (r, resp) = ui.allocate_exact_size(
                                                    Vec2::new(cell_w, 36.0),
                                                    Sense::click(),
                                                );
                                                if resp.hovered() {
                                                    ui.painter().rect_filled(
                                                        r,
                                                        10.0,
                                                        with_alpha(p.primary, 0.14),
                                                    );
                                                } else {
                                                    ui.painter().rect_filled(
                                                        r,
                                                        10.0,
                                                        with_alpha(p.on_surface, 0.05),
                                                    );
                                                }
                                                icon(
                                                    ui.painter(),
                                                    Pos2::new(r.left() + 20.0, r.center().y),
                                                    16.0,
                                                    p.on_surface_variant,
                                                );
                                                ui.painter().text(
                                                    Pos2::new(r.left() + 34.0, r.center().y),
                                                    egui::Align2::LEFT_CENTER,
                                                    label,
                                                    FontId::monospace(12.0),
                                                    p.on_surface,
                                                );
                                                if resp.clicked() {
                                                    self.open_screen(target);
                                                }
                                            }
                                        });
                                    }
                                });
                            });
                    },
                );
            });

        if close {
            self.drawer_open = false;
        }
    }

    pub(crate) fn new_chat_session_pub(&mut self) {
        self.store.new_session(unix_now());
        self.save_sessions();
        self.drawer_open = false;
        self.input.clear();
        self.active_assistant = None;
    }

    fn drawer_sessions(&mut self, ui: &mut Ui, p: &Palette) {
        let zh = self.zh;
        let now = unix_now();
        let query = self.drawer_search.trim().to_lowercase();
        let order = self.store.sorted_indices();
        let sessions: Vec<(usize, u64, String, u64, String)> = order
            .into_iter()
            .filter_map(|idx| {
                let s = self.store.sessions.get(idx)?;
                let preview = s
                    .messages
                    .iter()
                    .rev()
                    .find(|m| !m.content.trim().is_empty())
                    .map(|m| m.content.replace('\n', " "))
                    .unwrap_or_default();
                if !query.is_empty() {
                    let hay = format!("{} {}", s.title, preview).to_lowercase();
                    if !hay.contains(&query) {
                        return None;
                    }
                }
                Some((idx, s.id, s.title.clone(), s.updated_at, preview))
            })
            .collect();

        if sessions.is_empty() {
            widgets::empty_state(
                ui,
                p,
                icons::message,
                t(zh, "没有匹配的会话", "No matching chats"),
                t(zh, "清除搜索或点击右上角 + 新建会话", "Clear search or tap + to start a chat"),
            );
            return;
        }

        let mut select: Option<usize> = None;
        let mut delete: Option<usize> = None;
        for (idx, _id, title, updated, preview) in sessions {
            let current = idx == self.store.current;
            let (rect, resp) = ui.allocate_exact_size(
                Vec2::new(ui.available_width(), 62.0),
                Sense::click(),
            );
            let painter = ui.painter();
            if current {
                painter.rect_filled(rect, 12.0, with_alpha(p.primary, if p.dark { 0.18 } else { 0.10 }));
            } else if resp.hovered() {
                painter.rect_filled(rect, 12.0, with_alpha(p.on_surface, 0.05));
            }
            let title_text = if title == DEFAULT_TITLE {
                t(zh, "新会话", "New Chat").to_string()
            } else {
                title
            };
            painter.text(
                Pos2::new(rect.left() + 12.0, rect.top() + 18.0),
                egui::Align2::LEFT_CENTER,
                widgets::truncate_chars(&title_text, 22),
                FontId::monospace(13.5),
                if current { p.primary } else { p.on_surface },
            );
            let days = now.saturating_sub(updated) / 86400;
            let time_text = if days == 0 {
                clock_hhmm(updated)
            } else {
                format!("{days}d")
            };
            painter.text(
                Pos2::new(rect.right() - 34.0, rect.top() + 18.0),
                egui::Align2::RIGHT_CENTER,
                time_text,
                FontId::monospace(10.5),
                p.subtle_text,
            );
            painter.text(
                Pos2::new(rect.left() + 12.0, rect.top() + 42.0),
                egui::Align2::LEFT_CENTER,
                widgets::truncate_chars(preview.trim(), 34),
                FontId::monospace(11.0),
                p.on_surface_variant,
            );
            // 删除按钮
            let del_rect = Rect::from_min_size(
                Pos2::new(rect.right() - 28.0, rect.center().y - 12.0),
                Vec2::splat(24.0),
            );
            let del_resp = ui.interact(del_rect, ui.make_persistent_id(("del_session", idx)), Sense::click());
            icons::close(ui.painter(), del_rect.center(), 14.0, p.on_surface_variant);
            if del_resp.clicked() {
                delete = Some(idx);
            } else if resp.clicked() {
                select = Some(idx);
            }
            ui.add_space(4.0);
        }
        if let Some(idx) = delete {
            if self.store.sessions.len() > 1 || !self.store.sessions[idx].is_empty() {
                self.store.delete(idx);
                if self.active_assistant.map(|(_, m)| m).unwrap_or(0) >= self.store.current().messages.len() {
                    self.active_assistant = None;
                }
                self.save_sessions();
            }
        } else if let Some(idx) = select {
            self.store.select(idx);
            self.drawer_open = false;
            self.active_assistant = None;
        }
    }

    fn drawer_files(&mut self, ui: &mut Ui, p: &Palette) {
        let zh = self.zh;
        let root = self.workspace.root().to_path_buf();
        Frame::NONE
            .fill(with_alpha(p.on_surface, 0.05))
            .corner_radius(12.0)
            .inner_margin(egui::Margin::symmetric(10, 8))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new(t(zh, "工作区", "Workspace"))
                        .font(FontId::monospace(11.0))
                        .color(p.on_surface_variant),
                );
                ui.label(
                    RichText::new(widgets::truncate_chars(&root.to_string_lossy(), 34))
                        .font(FontId::monospace(12.0))
                        .color(p.on_surface),
                );
            });
        ui.add_space(6.0);
        if widgets::nav_row(
            ui,
            p,
            icons::code,
            t(zh, "打开文件与编辑器", "Open Files & Editor"),
            "",
            "",
        )
        .clicked()
        {
            self.open_screen(Screen::Files);
        }
        ui.add_space(2.0);
        self.file_tree_list(ui, p, "", 0);
    }

    /// 递归文件树（`rel` 为相对工作区的目录路径）。
    pub(crate) fn file_tree_list(&mut self, ui: &mut Ui, p: &Palette, rel: &str, depth: usize) {
        let zh = self.zh;
        let dir = match self.workspace.resolve(rel) {
            Ok(d) => d,
            Err(_) => return,
        };
        let mut entries: Vec<(String, bool)> = Vec::new();
        if let Ok(rd) = std::fs::read_dir(&dir) {
            for entry in rd.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                if name == ".git" || name == "node_modules" || name == "target" {
                    continue;
                }
                let is_dir = entry.file_type().map(|t| t.is_dir()).unwrap_or(false);
                entries.push((name, is_dir));
            }
        }
        entries.sort_by(|a, b| match (a.1, b.1) {
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            _ => a.0.to_lowercase().cmp(&b.0.to_lowercase()),
        });
        let query = self.drawer_search.trim().to_lowercase();
        let mut open_file: Option<String> = None;
        let mut toggle: Option<String> = None;
        let mut goto_dir: Option<String> = None;
        for (name, is_dir) in entries {
            let child_rel = if rel.is_empty() {
                name.clone()
            } else {
                format!("{rel}/{name}")
            };
            if !query.is_empty()
                && !is_dir
                && !name.to_lowercase().contains(&query)
                && !child_rel.to_lowercase().contains(&query)
            {
                continue;
            }
            let key = format!("dir:{}", child_rel);
            let expanded = self.expanded.contains(&key);
            let indent = 8.0 + depth as f32 * 14.0;
            let (rect, resp) = ui.allocate_exact_size(
                Vec2::new(ui.available_width(), 30.0),
                Sense::click(),
            );
            if resp.hovered() {
                ui.painter().rect_filled(rect, 8.0, with_alpha(p.on_surface, 0.06));
            }
            let cy = rect.center().y;
            if is_dir {
                let chevron = if expanded {
                    icons::chevron_down as widgets::IconFn
                } else {
                    icons::chevron_right as widgets::IconFn
                };
                chevron(
                    ui.painter(),
                    Pos2::new(rect.left() + indent + 6.0, cy),
                    12.0,
                    p.on_surface_variant,
                );
                icons::folder(
                    ui.painter(),
                    Pos2::new(rect.left() + indent + 22.0, cy),
                    15.0,
                    p.primary,
                );
            } else {
                icons::file(
                    ui.painter(),
                    Pos2::new(rect.left() + indent + 22.0, cy),
                    15.0,
                    p.on_surface_variant,
                );
            }
            ui.painter().text(
                Pos2::new(rect.left() + indent + 34.0, cy),
                egui::Align2::LEFT_CENTER,
                widgets::truncate_chars(&name, 22),
                FontId::monospace(12.0),
                p.on_surface,
            );
            if resp.clicked() {
                if is_dir {
                    toggle = Some(child_rel.clone());
                } else {
                    open_file = Some(child_rel.clone());
                }
            }
            if is_dir && expanded {
                if query.is_empty() || true {
                    self.file_tree_list(ui, p, &child_rel, depth + 1);
                }
            }
            let _ = &mut goto_dir;
        }
        if let Some(key) = toggle {
            let expanded_key = format!("dir:{key}");
            if self.expanded.contains(&expanded_key) {
                self.expanded.remove(&expanded_key);
            } else {
                self.expanded.insert(expanded_key);
            }
        }
        if let Some(path) = open_file {
            self.files.open_file(&self.workspace, &path);
            self.open_screen(Screen::Files);
        }
        let _ = zh;
    }

    /// 宽屏右侧文件树面板（左侧对话 + 右侧文件）。
    pub(crate) fn wide_file_panel(&mut self, ui: &mut Ui, p: &Palette, _t: f32) {
        let zh = self.zh;
        let top_inset = if cfg!(target_os = "android") { 26.0 } else { 8.0 };
        ui.add_space(top_inset);
        let (rect, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 52.0), Sense::hover());
        crate::gfx::glass_bar(ui.painter(), rect, p, false);
        icons::folder(
            ui.painter(),
            Pos2::new(rect.left() + 22.0, rect.center().y),
            18.0,
            p.primary,
        );
        ui.painter().text(
            Pos2::new(rect.left() + 38.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            t(zh, "文件", "Files"),
            FontId::monospace(15.0),
            p.on_surface,
        );
        let btn_rect = Rect::from_min_size(
            Pos2::new(rect.right() - 96.0, rect.top() + 12.0),
            Vec2::new(84.0, 28.0),
        );
        let btn_resp = ui.interact(btn_rect, ui.make_persistent_id("wide_open_editor"), Sense::click());
        if btn_resp.hovered() {
            ui.painter().rect_filled(btn_rect, 8.0, with_alpha(p.primary, 0.14));
        }
        ui.painter().text(
            btn_rect.center(),
            egui::Align2::CENTER_CENTER,
            t(zh, "打开编辑器", "Editor"),
            FontId::monospace(11.5),
            p.primary,
        );
        if btn_resp.clicked() {
            self.open_screen(Screen::Files);
        }
        ui.add_space(6.0);
        Frame::NONE
            .inner_margin(egui::Margin::symmetric(10, 6))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new(widgets::truncate_chars(&self.workspace.root().to_string_lossy(), 38))
                        .font(FontId::monospace(11.0))
                        .color(p.subtle_text),
                );
                ui.add_space(4.0);
                egui::ScrollArea::vertical()
                    .id_salt("wide_tree_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        self.file_tree_list(ui, p, "", 0);
                    });
            });
    }
}
