//! 终端页：多标签、本地 shell 输出回放、快捷按键与历史命令。

use std::path::PathBuf;
use std::process::Command;

use eframe::egui::{
    self, FontId, Frame, Pos2, RichText, Sense, Ui, Vec2,
};
use shkmcode_core::tools::Workspace;

use crate::icons;
use crate::theme::{with_alpha, Palette};
use crate::widgets::{self, t};
use crate::ShkmApp;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum LineKind {
    Banner,
    Command,
    Stdout,
    Stderr,
    Info,
    Error,
}

pub(crate) struct TermLine {
    pub text: String,
    pub kind: LineKind,
}

pub(crate) struct TerminalTab {
    pub title: String,
    pub cwd: PathBuf,
    pub lines: Vec<TermLine>,
    pub history: Vec<String>,
    pub hist_pos: Option<usize>,
}

pub(crate) struct TerminalState {
    pub tabs: Vec<TerminalTab>,
    pub active: usize,
    pub input: String,
}

impl Default for TerminalState {
    fn default() -> Self {
        Self {
            tabs: Vec::new(),
            active: 0,
            input: String::new(),
        }
    }
}

impl TerminalState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn reset_banner(&mut self, workspace: &Workspace) {
        let root = workspace.root().to_path_buf();
        let lines = vec![
            TermLine {
                text: "ShkmCode Terminal (Rust v3.0.0) · 本地 shell".to_string(),
                kind: LineKind::Banner,
            },
            TermLine {
                text: format!("工作区：{}", root.display()),
                kind: LineKind::Info,
            },
            TermLine {
                text: "提示：cd 可切换目录；输入 help 查看可用命令；AI 工具也在这个工作区执行命令。"
                    .to_string(),
                kind: LineKind::Info,
            },
        ];
        self.tabs = vec![TerminalTab {
            title: "终端 1".to_string(),
            cwd: root,
            lines,
            history: Vec::new(),
            hist_pos: None,
        }];
        self.active = 0;
        self.input.clear();
    }

    pub fn new_tab(&mut self, workspace: &Workspace) {
        let n = self.tabs.len() + 1;
        self.tabs.push(TerminalTab {
            title: format!("终端 {n}"),
            cwd: workspace.root().to_path_buf(),
            lines: Vec::new(),
            history: Vec::new(),
            hist_pos: None,
        });
        self.active = self.tabs.len() - 1;
    }
}

impl ShkmApp {
    pub(crate) fn terminal_page(&mut self, ui: &mut Ui, p: &Palette, _t: f32) {
        let zh = self.zh;
        if self.terminal.tabs.is_empty() {
            self.terminal.reset_banner(&self.workspace);
        }
        // 标签栏
        Frame::NONE
            .inner_margin(egui::Margin::symmetric(10, 6))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                egui::ScrollArea::horizontal()
                    .id_salt("term_tabs")
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            let mut select: Option<usize> = None;
                            let mut close: Option<usize> = None;
                            for (i, tab) in self.terminal.tabs.iter().enumerate() {
                                let selected = i == self.terminal.active;
                                let (rect, resp) = ui.allocate_exact_size(
                                    Vec2::new(112.0, 32.0),
                                    Sense::click(),
                                );
                                let painter = ui.painter();
                                painter.rect_filled(
                                    rect,
                                    10.0,
                                    if selected {
                                        with_alpha(p.primary, 0.22)
                                    } else {
                                        with_alpha(p.on_surface, 0.05)
                                    },
                                );
                                painter.text(
                                    Pos2::new(rect.left() + 10.0, rect.center().y),
                                    egui::Align2::LEFT_CENTER,
                                    &tab.title,
                                    FontId::monospace(12.0),
                                    if selected { p.primary } else { p.on_surface },
                                );
                                let x_rect = egui::Rect::from_center_size(
                                    Pos2::new(rect.right() - 14.0, rect.center().y),
                                    Vec2::splat(18.0),
                                );
                                let x_resp = ui.interact(
                                    x_rect,
                                    ui.make_persistent_id(("term_close", i)),
                                    Sense::click(),
                                );
                                icons::close(
                                    ui.painter(),
                                    x_rect.center(),
                                    12.0,
                                    p.on_surface_variant,
                                );
                                if x_resp.clicked() {
                                    close = Some(i);
                                } else if resp.clicked() {
                                    select = Some(i);
                                }
                            }
                            if let Some(i) = select {
                                self.terminal.active = i;
                            }
                            if let Some(i) = close {
                                if self.terminal.tabs.len() > 1 {
                                    self.terminal.tabs.remove(i);
                                    if self.terminal.active >= self.terminal.tabs.len() {
                                        self.terminal.active = self.terminal.tabs.len() - 1;
                                    }
                                }
                            }
                            let (r, resp) =
                                ui.allocate_exact_size(Vec2::new(36.0, 32.0), Sense::click());
                            if resp.hovered() {
                                ui.painter()
                                    .rect_filled(r, 10.0, with_alpha(p.primary, 0.14));
                            }
                            icons::plus(ui.painter(), r.center(), 18.0, p.primary);
                            if resp.clicked() {
                                self.terminal.new_tab(&self.workspace);
                            }
                        });
                    });
            });

        let terminal_font = self.settings.terminal_font_size.max(10.0);
        // 先用底部 Panel 占位（快捷按键 + 命令输入），输出区再填满剩余空间：
        // 不再手算各控件高度，窗口或字体变化时也不会重叠、裁切。
        let mut run = false;
        egui::Panel::bottom("terminal_inputs")
            .frame(Frame::NONE)
            .show(ui, |ui| {
                ui.add_space(2.0);
                // 快捷按键
                let quick_cmds: [(&str, &str, &str); 7] = [
                    ("ESC", "esc", "ESC"),
                    ("CTRL-C", "ctrl-c", "CTRL-C"),
                    ("TAB", "\t", "TAB"),
                    ("↑", "", "↑"),
                    ("↓", "", "↓"),
                    ("CLEAR", "__clear__", "CLEAR"),
                    ("HOME", "cd ~", "HOME"),
                ];
                egui::ScrollArea::horizontal()
                    .id_salt("term_quick_keys")
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            for (label, payload, _) in quick_cmds {
                                if widgets::chip(ui, p, label, false).clicked() {
                                    match payload {
                                        "__clear__" => {
                                            if let Some(tab) = self.terminal.tabs.get_mut(self.terminal.active) {
                                                tab.lines.clear();
                                            }
                                        }
                                        "↑" => {
                                            if let Some(tab) = self.terminal.tabs.get_mut(self.terminal.active) {
                                                if !tab.history.is_empty() {
                                                    let pos = match tab.hist_pos {
                                                        None => tab.history.len() - 1,
                                                        Some(p) => p.saturating_sub(1),
                                                    };
                                                    tab.hist_pos = Some(pos);
                                                    self.terminal.input = tab.history[pos].clone();
                                                }
                                            }
                                        }
                                        "↓" => {
                                            if let Some(tab) = self.terminal.tabs.get_mut(self.terminal.active) {
                                                if let Some(pos) = tab.hist_pos {
                                                    if pos + 1 < tab.history.len() {
                                                        tab.hist_pos = Some(pos + 1);
                                                        self.terminal.input = tab.history[pos + 1].clone();
                                                    } else {
                                                        tab.hist_pos = None;
                                                        self.terminal.input.clear();
                                                    }
                                                }
                                            }
                                        }
                                        "" => {}
                                        _ => {
                                            if payload == "\t" {
                                                self.terminal.input.push_str("  ");
                                            } else {
                                                self.terminal.input.push_str(payload);
                                            }
                                        }
                                    }
                                }
                            }
                        });
                    });
                ui.add_space(2.0);
                // 命令输入
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let cwd = self
                        .terminal
                        .tabs
                        .get(self.terminal.active)
                        .map(|tab| tab.cwd.clone())
                        .unwrap_or_else(|| self.workspace.root().to_path_buf());
                    let prompt = format!("{} $", short_path(&cwd));
                    let prompt_w = (ui.available_width() * 0.30).clamp(48.0, 120.0);
                    ui.add_sized(
                        [prompt_w, 20.0],
                        egui::Label::new(
                            RichText::new(prompt)
                                .font(FontId::monospace(12.0))
                                .color(p.primary),
                        )
                        .truncate(),
                    );
                    let run_w = 60.0;
                    let edit_total = (ui.available_width() - run_w - 8.0).max(100.0);
                    let resp = widgets::text_edit(
                        ui,
                        p,
                        &mut self.terminal.input,
                        t(zh, "输入命令…", "Type a command…"),
                        13.0,
                        (edit_total - 20.0).max(60.0),
                    );
                    if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        run = true;
                    }
                    if widgets::glass_button(ui, p, t(zh, "执行", "Run"), true).clicked() {
                        run = true;
                    }
                });
                ui.add_space(crate::bottom_inset());
            });
        let out_h = (ui.available_height() - 16.0).max(96.0);
        Frame::NONE
            .fill(with_alpha(p.background, if p.dark { 0.62 } else { 0.72 }))
            .stroke(egui::Stroke::new(1.0, with_alpha(p.outline_variant, 0.5)))
            .corner_radius(14.0)
            .inner_margin(egui::Margin::symmetric(12, 8))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.set_height(out_h);
                let active = self.terminal.active.min(self.terminal.tabs.len().saturating_sub(1));
                let tab = &self.terminal.tabs[active];
                let mut scroll = egui::ScrollArea::vertical()
                    .id_salt("term_output")
                    .auto_shrink([false, false])
                    .stick_to_bottom(true);
                scroll = scroll.max_height(out_h - 4.0);
                scroll.show(ui, |ui| {
                    for line in &tab.lines {
                        let color = match line.kind {
                            LineKind::Banner => p.primary,
                            LineKind::Command => p.on_surface,
                            LineKind::Stdout => p.on_surface,
                            LineKind::Stderr => p.error,
                            LineKind::Info => p.on_surface_variant,
                            LineKind::Error => p.error,
                        };
                        let prefix = match line.kind {
                            LineKind::Command => "$ ",
                            LineKind::Banner => "• ",
                            LineKind::Info => "· ",
                            _ => "",
                        };
                        ui.add(
                            egui::Label::new(
                                RichText::new(format!("{prefix}{}", line.text))
                                    .font(FontId::monospace(terminal_font))
                                    .color(color),
                            )
                            .wrap(),
                        );
                    }
                });
            });



        if run {
            self.run_terminal_command();
        }
    }

    pub(crate) fn run_terminal_command(&mut self) {
        let command = self.terminal.input.trim().to_string();
        if command.is_empty() {
            return;
        }
        self.terminal.input.clear();
        let workspace_root = self.workspace.root().to_path_buf();
        let Some(tab) = self.terminal.tabs.get_mut(self.terminal.active) else {
            return;
        };
        tab.history.push(command.clone());
        tab.hist_pos = None;
        tab.lines.push(TermLine {
            text: command.clone(),
            kind: LineKind::Command,
        });
        if command == "clear" {
            tab.lines.clear();
            return;
        }
        if command == "help" {
            for line in [
                "可用命令：",
                "  ls / cat / pwd 等任意本地 shell 命令（sh -c）",
                "  cd <路径>  切换当前目录（~ 表示工作区根）",
                "  clear      清屏",
                "  help       显示本帮助",
            ] {
                tab.lines.push(TermLine {
                    text: line.to_string(),
                    kind: LineKind::Info,
                });
            }
            return;
        }
        if command == "cd" || command == "cd ~" {
            tab.cwd = workspace_root;
            return;
        }
        if let Some(rest) = command.strip_prefix("cd ") {
            let target = rest.trim().trim_matches('"');
            let resolved = if let Some(stripped) = target.strip_prefix("~/") {
                workspace_root.join(stripped)
            } else if target.starts_with('/') {
                PathBuf::from(target)
            } else {
                tab.cwd.join(target)
            };
            if resolved.is_dir() {
                tab.cwd = resolved;
            } else {
                tab.lines.push(TermLine {
                    text: format!("cd: 没有这个目录：{target}"),
                    kind: LineKind::Stderr,
                });
            }
            return;
        }
        let shell = if cfg!(target_os = "android") {
            "/system/bin/sh"
        } else {
            "sh"
        };
        match Command::new(shell)
            .arg("-c")
            .arg(&command)
            .current_dir(&tab.cwd)
            .output()
        {
            Ok(output) => {
                let stdout = String::from_utf8_lossy(&output.stdout);
                for line in stdout.lines().take(400) {
                    tab.lines.push(TermLine {
                        text: line.to_string(),
                        kind: LineKind::Stdout,
                    });
                }
                let stderr = String::from_utf8_lossy(&output.stderr);
                for line in stderr.lines().take(200) {
                    tab.lines.push(TermLine {
                        text: line.to_string(),
                        kind: LineKind::Stderr,
                    });
                }
                let code = output.status.code().unwrap_or(-1);
                tab.lines.push(TermLine {
                    text: format!("exit code {code}"),
                    kind: if code == 0 {
                        LineKind::Info
                    } else {
                        LineKind::Error
                    },
                });
            }
            Err(e) => {
                tab.lines.push(TermLine {
                    text: format!("启动失败：{e}"),
                    kind: LineKind::Error,
                });
            }
        }
        // 防止单标签日志无限增长
        let len = tab.lines.len();
        if len > 2000 {
            tab.lines.drain(..len - 2000);
        }
    }
}

fn short_path(path: &std::path::Path) -> String {
    let s = path.to_string_lossy();
    if s.chars().count() <= 28 {
        return s.to_string();
    }
    let tail: String = s.chars().rev().take(24).collect::<Vec<_>>().into_iter().rev().collect();
    format!("…{tail}")
}
