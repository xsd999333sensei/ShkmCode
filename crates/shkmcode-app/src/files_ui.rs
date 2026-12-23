//! 文件与编辑器页：工作区目录浏览、打开 / 新建 / 保存 / 删除文本文件。

use std::time::Instant;

use eframe::egui::{
    self, Align, Align2, FontId, Frame, Layout, Pos2, Rect, RichText, Sense, Ui, Vec2,
};
use shkmcode_core::tools::{remove_path, Workspace};

use crate::icons;
use crate::theme::{with_alpha, Palette};
use crate::widgets::{self, t};
use crate::ShkmApp;

#[derive(Clone, Debug)]
pub(crate) struct FileEditor {
    pub path: String,
    pub saved: String,
    pub text: String,
}

impl FileEditor {
    pub fn dirty(&self) -> bool {
        self.text != self.saved
    }
}

#[derive(Default)]
pub(crate) struct FilesState {
    pub cwd: String,
    pub editor: Option<FileEditor>,
    pub error: Option<String>,
    pub new_file_mode: bool,
    pub new_file_name: String,
}

impl FilesState {
    pub fn open_file(&mut self, ws: &Workspace, rel: &str) {
        match ws.read_file(rel) {
            Ok(text) => {
                self.editor = Some(FileEditor {
                    path: rel.to_string(),
                    saved: text.clone(),
                    text,
                });
                self.error = None;
            }
            Err(err) => self.error = Some(err),
        }
    }

    pub fn refresh(&mut self, ws: &Workspace) {
        if let Some(editor) = &self.editor {
            if ws.resolve(&editor.path).is_err() {
                self.editor = None;
            }
        }
        if ws.resolve(&self.cwd).is_err() {
            self.cwd.clear();
        }
    }
}

impl ShkmApp {
    pub(crate) fn files_page(&mut self, ui: &mut Ui, p: &Palette, _t: f32) {
        let wide = ui.available_width() >= 720.0;
        if wide {
            ui.horizontal_top(|ui| {
                let tree_w = 250.0;
                ui.allocate_ui_with_layout(
                    Vec2::new(tree_w, ui.available_height()),
                    Layout::top_down(Align::LEFT),
                    |ui| {
                        ui.set_width(tree_w);
                        self.files_tree_column(ui, p);
                    },
                );
                ui.add_space(4.0);
                let _ = ui.allocate_space(Vec2::new(1.0, ui.available_height()));
                ui.separator();
                ui.allocate_ui_with_layout(
                    Vec2::new(ui.available_width(), ui.available_height()),
                    Layout::top_down(Align::LEFT),
                    |ui| {
                        self.files_editor_column(ui, p);
                    },
                );
            });
        } else if self.files.editor.is_some() {
            self.files_editor_column(ui, p);
        } else {
            self.files_tree_column(ui, p);
        }
    }

    fn files_tree_column(&mut self, ui: &mut Ui, p: &Palette) {
        let zh = self.zh;
        Frame::NONE
            .inner_margin(egui::Margin::symmetric(12, 8))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                // 路径面包屑 + 新建
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    let cwd_label = if self.files.cwd.is_empty() {
                        t(zh, "工作区", "workspace").to_string()
                    } else {
                        format!("workspace/{}", self.files.cwd)
                    };
                    ui.label(
                        RichText::new(widgets::truncate_chars(&cwd_label, 30))
                            .font(FontId::monospace(12.5))
                            .color(p.on_surface),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::glass_button(
                            ui,
                            p,
                            t(zh, "新建文件", "New file"),
                            false,
                        )
                        .clicked()
                        {
                            self.files.new_file_mode = !self.files.new_file_mode;
                            self.files.new_file_name.clear();
                            if self.files.new_file_mode {
                                self.files.editor = None;
                            }
                        }
                    });
                });
                ui.add_space(4.0);
                if let Some(err) = self.files.error.take() {
                    ui.label(
                        RichText::new(err)
                            .font(FontId::monospace(12.0))
                            .color(p.error),
                    );
                }
                if self.files.new_file_mode {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        let w = (ui.available_width() - 80.0).max(80.0);
                        widgets::text_edit(
                            ui,
                            p,
                            &mut self.files.new_file_name,
                            t(zh, "文件名（相对当前目录）", "file name"),
                            13.0,
                            w - 22.0,
                        );
                        if widgets::glass_button(ui, p, t(zh, "创建", "Create"), true).clicked() {
                            let name = self.files.new_file_name.trim().to_string();
                            if name.is_empty() {
                                self.toast(t(zh, "请输入文件名", "Enter a file name"));
                            } else {
                                let rel = if self.files.cwd.is_empty() {
                                    name
                                } else {
                                    format!("{}/{}", self.files.cwd, name)
                                };
                                match self.workspace.write_file(&rel, "") {
                                    Ok(_) => {
                                        self.files.open_file(&self.workspace, &rel);
                                        self.files.new_file_mode = false;
                                        self.files.new_file_name.clear();
                                        self.files.refresh(&self.workspace);
                                        self.toast(format!("已创建 {rel}"));
                                    }
                                    Err(e) => self.toast(e),
                                }
                            }
                        }
                    });
                    ui.add_space(4.0);
                }
                widgets::divider(ui, p);
                ui.add_space(4.0);
                // 目录内容
                let dir = match self.workspace.resolve(&self.files.cwd) {
                    Ok(d) => d,
                    Err(_) => self.workspace.root().to_path_buf(),
                };
                let mut entries: Vec<(String, bool, u64)> = Vec::new();
                if let Ok(rd) = std::fs::read_dir(&dir) {
                    for e in rd.flatten() {
                        let name = e.file_name().to_string_lossy().to_string();
                        if name == ".git" || name == "node_modules" || name == "target" {
                            continue;
                        }
                        let is_dir = e.file_type().map(|t| t.is_dir()).unwrap_or(false);
                        let size = e.metadata().map(|m| m.len()).unwrap_or(0);
                        entries.push((name, is_dir, size));
                    }
                }
                entries.sort_by(|a, b| match (a.1, b.1) {
                    (true, false) => std::cmp::Ordering::Less,
                    (false, true) => std::cmp::Ordering::Greater,
                    _ => a.0.to_lowercase().cmp(&b.0.to_lowercase()),
                });
                let mut enter_dir: Option<String> = None;
                let mut open: Option<String> = None;
                if !self.files.cwd.is_empty() {
                    let (rect, resp) = ui.allocate_exact_size(
                        Vec2::new(ui.available_width(), 34.0),
                        Sense::click(),
                    );
                    if resp.hovered() {
                        ui.painter().rect_filled(rect, 8.0, with_alpha(p.on_surface, 0.06));
                    }
                    icons::arrow_left(
                        ui.painter(),
                        Pos2::new(rect.left() + 16.0, rect.center().y),
                        15.0,
                        p.primary,
                    );
                    ui.painter().text(
                        Pos2::new(rect.left() + 30.0, rect.center().y),
                        Align2::LEFT_CENTER,
                        t(zh, "返回上一级", "Parent folder"),
                        FontId::monospace(12.5),
                        p.on_surface_variant,
                    );
                    if resp.clicked() {
                        enter_dir = Some(
                            self.files
                                .cwd
                                .rsplit_once('/')
                                .map(|(parent, _)| parent.to_string())
                                .unwrap_or_default(),
                        );
                    }
                }
                if entries.is_empty() {
                    widgets::empty_state(
                        ui,
                        p,
                        icons::folder,
                        t(zh, "空目录", "Empty folder"),
                        t(zh, "点击「新建文件」或让 AI 写入文件", "Create a file or ask the AI"),
                    );
                }
                for (name, is_dir, size) in entries {
                    let rel = if self.files.cwd.is_empty() {
                        name.clone()
                    } else {
                        format!("{}/{}", self.files.cwd, name)
                    };
                    let (rect, resp) = ui.allocate_exact_size(
                        Vec2::new(ui.available_width(), 36.0),
                        Sense::click(),
                    );
                    if resp.hovered() {
                        ui.painter().rect_filled(rect, 8.0, with_alpha(p.on_surface, 0.06));
                    }
                    let cy = rect.center().y;
                    if is_dir {
                        icons::folder(
                            ui.painter(),
                            Pos2::new(rect.left() + 16.0, cy),
                            16.0,
                            p.primary,
                        );
                    } else {
                        icons::file(
                            ui.painter(),
                            Pos2::new(rect.left() + 16.0, cy),
                            16.0,
                            p.on_surface_variant,
                        );
                    }
                    ui.painter().text(
                        Pos2::new(rect.left() + 32.0, cy),
                        Align2::LEFT_CENTER,
                        widgets::truncate_chars(&name, 26),
                        FontId::monospace(12.5),
                        p.on_surface,
                    );
                    if is_dir {
                        icons::chevron_right(
                            ui.painter(),
                            Pos2::new(rect.right() - 16.0, cy),
                            14.0,
                            p.subtle_text,
                        );
                    } else {
                        ui.painter().text(
                            Pos2::new(rect.right() - 12.0, cy),
                            Align2::RIGHT_CENTER,
                            format_size(size),
                            FontId::monospace(10.5),
                            p.subtle_text,
                        );
                    }
                    if resp.clicked() {
                        if is_dir {
                            enter_dir = Some(rel);
                        } else {
                            open = Some(rel);
                        }
                    }
                }
                if let Some(dir) = enter_dir {
                    self.files.cwd = dir;
                }
                if let Some(rel) = open {
                    self.files.open_file(&self.workspace, &rel);
                }
            });
        let _ = zh;
    }

    fn files_editor_column(&mut self, ui: &mut Ui, p: &Palette) {
        let zh = self.zh;
        let Some(editor) = self.files.editor.as_ref() else {
            widgets::empty_state(
                ui,
                p,
                icons::code,
                t(zh, "未打开文件", "No file open"),
                t(
                    zh,
                    "在左侧选择文件，或让 AI 在工作区创建文件",
                    "Pick a file or ask the AI to create one",
                ),
            );
            return;
        };
        let path = editor.path.clone();
        let dirty = editor.dirty();
        let font_size = self.settings.editor_font_size;

        // 工具栏
        Frame::NONE
            .inner_margin(egui::Margin::symmetric(12, 8))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    icons::file(ui.painter(), ui.cursor().min + Vec2::new(8.0, 12.0), 16.0, p.primary);
                    ui.add_space(16.0);
                    let path_w = (ui.available_width() - 172.0).max(50.0);
                    ui.add_sized(
                        [path_w, 20.0],
                        egui::Label::new(
                            RichText::new(format!("workspace/{path}"))
                                .font(FontId::monospace(12.5))
                                .color(p.on_surface),
                        )
                        .truncate(),
                    );
                    if dirty {
                        widgets::badge(ui, p, t(zh, "未保存", "modified"), p.warning);
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::glass_button(ui, p, t(zh, "保存", "Save"), dirty).clicked() {
                            self.save_editor();
                        }
                        if widgets::icon_button(ui, p, icons::close, 30.0, p.on_surface_variant)
                            .on_hover_text(t(zh, "关闭", "Close"))
                            .clicked()
                        {
                            self.files.editor = None;
                        }
                        if widgets::icon_button(ui, p, icons::trash, 30.0, p.error)
                            .on_hover_text(t(zh, "删除文件", "Delete file"))
                            .clicked()
                        {
                            self.delete_editor_file();
                        }
                    });
                });
                if !dirty && self.files.editor.as_ref().map(|e| e.text == e.saved).unwrap_or(false) {
                    // 无操作占位，避免分支空
                }
            });
        if let Some(err) = self.files.error.take() {
            ui.label(
                RichText::new(err)
                    .font(FontId::monospace(12.0))
                    .color(p.error),
            );
        }
        widgets::divider(ui, p);

        // 编辑区
        let Some(editor) = self.files.editor.as_mut() else {
            return;
        };
        // 用固定矩形承载编辑区：Frame + set_height 在 egui 里不会把外框撑开。
        let editor_h = (ui.available_height() - crate::bottom_inset()).max(120.0);
        let outer = ui.available_rect_before_wrap();
        let area = Rect::from_min_size(outer.min, Vec2::new(outer.width(), editor_h));
        ui.allocate_rect(area, Sense::hover());
        ui.painter().rect_filled(
            area,
            12.0,
            with_alpha(p.background, if p.dark { 0.55 } else { 0.6 }),
        );
        ui.painter().rect_stroke(
            area,
            12.0,
            egui::Stroke::new(1.0, with_alpha(p.outline, 0.45)),
            egui::StrokeKind::Inside,
        );
        ui.scope_builder(
            egui::UiBuilder::new()
                .max_rect(area.shrink2(Vec2::new(10.0, 8.0)))
                .layout(Layout::top_down(Align::LEFT)),
            |ui| {
                ui.set_width(ui.available_width());
                let rows = ((ui.available_height() / (font_size + 5.0)) as usize).max(8);
                egui::ScrollArea::vertical()
                    .id_salt("editor_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.add(
                            egui::TextEdit::multiline(&mut editor.text)
                                .frame(Frame::NONE)
                                .font(FontId::monospace(font_size))
                                .text_color(p.on_surface)
                                .lock_focus(true)
                                .desired_width(f32::INFINITY)
                                .desired_rows(rows)
                                .margin(egui::Margin::same(4)),
                        );
                    });
            },
        );
    }

    fn save_editor(&mut self) {
        let Some(editor) = self.files.editor.as_ref() else {
            return;
        };
        let path = editor.path.clone();
        let text = editor.text.clone();
        match self.workspace.write_file(&path, &text) {
            Ok(_) => {
                if let Some(editor) = self.files.editor.as_mut() {
                    editor.saved = text;
                }
                self.toast(if self.zh {
                    format!("已保存 {path}")
                } else {
                    format!("Saved {path}")
                });
                let _ = Instant::now();
            }
            Err(e) => self.toast(format!("保存失败：{e}")),
        }
    }

    fn delete_editor_file(&mut self) {
        let Some(editor) = self.files.editor.as_ref() else {
            return;
        };
        let path = editor.path.clone();
        match self.workspace.resolve(&path) {
            Ok(full) => match remove_path(&full) {
                Ok(_) => {
                    self.files.editor = None;
                    self.toast(if self.zh {
                        format!("已删除 {path}")
                    } else {
                        format!("Deleted {path}")
                    });
                }
                Err(e) => self.toast(format!("删除失败：{e}")),
            },
            Err(e) => self.toast(e),
        }
    }
}

fn format_size(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    } else {
        format!("{:.1} MB", bytes as f64 / 1024.0 / 1024.0)
    }
}
