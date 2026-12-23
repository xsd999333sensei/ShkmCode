//! Git 页：仓库状态、变更文件与最近提交时间线（本地 `git` 可用时实时读取）。

use std::path::Path;
use std::process::Command;

use eframe::egui::{self, FontId, Frame, RichText, Ui};
use shkmcode_core::tools::Workspace;

use crate::icons;
use crate::theme::{with_alpha, Palette};
use crate::widgets::{self, t};
use crate::ShkmApp;

#[derive(Clone, Debug)]
pub(crate) struct GitChange {
    pub code: String,
    pub path: String,
}

#[derive(Clone, Debug)]
pub(crate) struct GitCommit {
    pub hash: String,
    pub date: String,
    pub subject: String,
}

#[derive(Default)]
pub(crate) struct GitState {
    pub git_available: bool,
    pub is_repo: bool,
    pub branch: Option<String>,
    pub changes: Vec<GitChange>,
    pub commits: Vec<GitCommit>,
    pub error: Option<String>,
}

fn run_git(root: &Path, args: &[&str]) -> Result<String, std::io::Error> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()?;
    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(std::io::Error::new(
            std::io::ErrorKind::Other,
            if err.is_empty() {
                format!("git 退出码 {}", output.status.code().unwrap_or(-1))
            } else {
                err
            },
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

impl GitState {
    pub fn refresh(&mut self, workspace: &Workspace) {
        let root = workspace.root().to_path_buf();
        self.error = None;
        self.changes.clear();
        self.commits.clear();
        self.git_available = Command::new("git")
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false);
        self.is_repo = root.join(".git").exists();
        // 无 git 命令时仍从 .git/HEAD 只读解析当前分支
        if !self.git_available {
            self.branch = read_head_branch(&root);
            return;
        }
        match run_git(&root, &["rev-parse", "--is-inside-work-tree"]) {
            Ok(out) if out.trim() == "true" => {
                self.is_repo = true;
                self.branch = run_git(&root, &["rev-parse", "--abbrev-ref", "HEAD"])
                    .ok()
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty());
                if let Ok(status) = run_git(&root, &["status", "--porcelain"]) {
                    for line in status.lines().take(100) {
                        if line.len() < 4 {
                            continue;
                        }
                        let code = line[..2].trim().to_string();
                        let path = line[3..].to_string();
                        self.changes.push(GitChange { code, path });
                    }
                }
                if let Ok(log) = run_git(
                    &root,
                    &["log", "--pretty=%h|%ad|%s", "--date=short", "-20"],
                ) {
                    for line in log.lines() {
                        let mut parts = line.splitn(3, '|');
                        let hash = parts.next().unwrap_or("").to_string();
                        let date = parts.next().unwrap_or("").to_string();
                        let subject = parts.next().unwrap_or("").to_string();
                        if !hash.is_empty() {
                            self.commits.push(GitCommit { hash, date, subject });
                        }
                    }
                }
            }
            Ok(_) => {
                self.is_repo = false;
                self.branch = None;
            }
            Err(e) => {
                self.is_repo = false;
                self.branch = None;
                let msg = e.to_string();
                if !msg.contains("not a git repository") {
                    self.error = Some(msg);
                }
            }
        }
    }

    pub fn init_repo(&mut self, workspace: &Workspace) -> Result<String, String> {
        if !self.git_available {
            return Err("未检测到 git 命令（Android 设备通常没有 git；可在容器或旧 Kotlin 版中初始化仓库）".to_string());
        }
        let out = run_git(workspace.root(), &["init"]).map_err(|e| e.to_string())?;
        self.refresh(workspace);
        Ok(out.trim().to_string())
    }
}

fn read_head_branch(root: &Path) -> Option<String> {
    let head = std::fs::read_to_string(root.join(".git/HEAD")).ok()?;
    let trimmed = head.trim();
    trimmed
        .strip_prefix("ref: refs/heads/")
        .map(|s| s.to_string())
        .or_else(|| Some(trimmed.chars().take(12).collect()))
}

impl ShkmApp {
    pub(crate) fn git_page(&mut self, ui: &mut Ui, p: &Palette, _t: f32) {
        let zh = self.zh;
        let mut do_init = false;
        egui::ScrollArea::vertical()
            .id_salt("git_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                widgets::centered_column(ui, 760.0, |ui| {
                    ui.add_space(12.0);
                    // 仓库卡片
                    Frame::NONE
                        .fill(with_alpha(p.surface, if p.dark { 0.55 } else { 0.78 }))
                        .stroke(egui::Stroke::new(
                            1.0,
                            with_alpha(egui::Color32::WHITE, if p.dark { 0.14 } else { 0.55 }),
                        ))
                        .corner_radius(16.0)
                        .inner_margin(egui::Margin::symmetric(14, 12))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 8.0;
                                icons::git_branch(ui.painter(), ui.cursor().min + egui::vec2(10.0, 12.0), 20.0, p.primary);
                                ui.add_space(20.0);
                                ui.label(
                                    RichText::new(t(zh, "仓库", "Repository"))
                                        .font(FontId::monospace(15.0))
                                        .color(p.on_surface),
                                );
                                if self.git.is_repo {
                                    let branch = self
                                        .git
                                        .branch
                                        .clone()
                                        .unwrap_or_else(|| "HEAD".to_string());
                                    widgets::badge(ui, p, &branch, p.primary);
                                }
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if !self.git.is_repo && self.git.git_available {
                                        if widgets::glass_button(
                                            ui,
                                            p,
                                            t(zh, "初始化仓库", "git init"),
                                            true,
                                        )
                                        .clicked()
                                        {
                                            do_init = true;
                                        }
                                    }
                                });
                            });
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new(self.workspace.root().to_string_lossy())
                                    .font(FontId::monospace(11.5))
                                    .color(p.on_surface_variant),
                            );
                            if !self.git.git_available {
                                ui.add_space(4.0);
                                widgets::hint_label(
                                    ui,
                                    p,
                                    t(
                                        zh,
                                        "当前设备没有 git 命令：页面只读展示 .git/HEAD；完整 Git 面板保留在旧 Kotlin 版与容器环境。",
                                        "No git binary on this device: read-only branch info; full git panel remains in the Kotlin build/container.",
                                    ),
                                );
                            }
                            if let Some(err) = &self.git.error {
                                ui.label(
                                    RichText::new(err)
                                        .font(FontId::monospace(11.5))
                                        .color(p.error),
                                );
                            }
                        });
                    ui.add_space(12.0);

                    if !self.git.is_repo {
                        widgets::empty_state(
                            ui,
                            p,
                            icons::git_branch,
                            t(zh, "还不是 Git 仓库", "Not a git repository yet"),
                            t(
                                zh,
                                "工作区目录由 AI 工具与编辑器共用；在上方初始化后即可跟踪提交。",
                                "Initialise the workspace above to start tracking changes.",
                            ),
                        );
                    } else {
                        // 变更
                        widgets::section_title(
                            ui,
                            p,
                            &format!(
                                "{}（{}）",
                                t(zh, "变更", "Changes"),
                                self.git.changes.len()
                            ),
                        );
                        if self.git.changes.is_empty() {
                            widgets::hint_label(ui, p, t(zh, "工作区干净，没有未提交变更", "Working tree clean"));
                        } else {
                            for change in self.git.changes.clone() {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 8.0;
                                    widgets::badge(ui, p, &change.code, p.warning);
                                    ui.label(
                                        RichText::new(change.path)
                                            .font(FontId::monospace(12.0))
                                            .color(p.on_surface),
                                    );
                                });
                            }
                        }
                        ui.add_space(10.0);
                        widgets::section_title(
                            ui,
                            p,
                            &format!(
                                "{}（{}）",
                                t(zh, "最近提交", "Recent commits"),
                                self.git.commits.len()
                            ),
                        );
                        if self.git.commits.is_empty() {
                            widgets::hint_label(ui, p, t(zh, "暂无提交记录", "No commits yet"));
                        } else {
                            for commit in self.git.commits.clone() {
                                let (rect, _) = ui.allocate_exact_size(
                                    egui::Vec2::new(ui.available_width(), 40.0),
                                    egui::Sense::hover(),
                                );
                                let cy = rect.center().y;
                                ui.painter().circle_filled(
                                    egui::pos2(rect.left() + 8.0, cy),
                                    3.0,
                                    p.primary,
                                );
                                ui.painter().text(
                                    egui::pos2(rect.left() + 22.0, cy),
                                    egui::Align2::LEFT_CENTER,
                                    widgets::truncate_chars(&commit.subject, 40),
                                    FontId::monospace(12.5),
                                    p.on_surface,
                                );
                                ui.painter().text(
                                    egui::pos2(rect.right() - 4.0, cy),
                                    egui::Align2::RIGHT_CENTER,
                                    format!("{} · {}", commit.hash, commit.date),
                                    FontId::monospace(10.5),
                                    p.subtle_text,
                                );
                            }
                        }
                    }
                    ui.add_space(24.0);
                });
            });
        if do_init {
            match self.git.init_repo(&self.workspace) {
                Ok(_) => self.toast(t(zh, "已初始化 Git 仓库", "Git repository initialised")),
                Err(e) => self.toast(e),
            }
        }
    }
}
