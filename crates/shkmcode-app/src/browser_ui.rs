//! 浏览器页：HTTP 抓取网页并提取正文（不执行 JS），带历史记录。

use std::sync::mpsc::Sender;

use eframe::egui::{self, FontId, Frame, RichText, Ui};

use crate::icons;
use crate::net::{self, NetEvent, PageInfo};
use crate::theme::{with_alpha, Palette};
use crate::widgets::{self, t};
use crate::ShkmApp;

#[derive(Default)]
pub(crate) struct BrowserState {
    pub url: String,
    pub loading: bool,
    pub page: Option<PageInfo>,
    pub error: Option<String>,
    pub history: Vec<String>,
    notice: Option<String>,
}

impl BrowserState {
    pub fn start(&mut self, raw: &str, tx: Sender<NetEvent>) {
        let url = raw.trim().to_string();
        if url.is_empty() {
            self.notice = Some("请输入网址".to_string());
            return;
        }
        self.url = url.clone();
        self.loading = true;
        self.error = None;
        self.notice = None;
        net::spawn_fetch_page(url, tx);
    }

    pub fn on_result(&mut self, url: &str, result: Result<PageInfo, String>) {
        self.loading = false;
        match result {
            Ok(page) => {
                if !self.history.iter().any(|h| h == &page.url) {
                    self.history.insert(0, page.url.clone());
                    self.history.truncate(12);
                }
                self.url = page.url.clone();
                self.page = Some(page);
                self.error = None;
            }
            Err(e) => {
                self.error = Some(e);
                let _ = url;
            }
        }
    }

    pub fn take_notice(&mut self) -> Option<String> {
        self.notice.take()
    }
}

impl ShkmApp {
    pub(crate) fn browser_page(&mut self, ui: &mut Ui, p: &Palette, _t: f32) {
        let zh = self.zh;
        let mut go = false;
        Frame::NONE
            .inner_margin(egui::Margin::symmetric(12, 8))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    icons::globe(ui.painter(), ui.cursor().min + egui::vec2(10.0, 14.0), 18.0, p.primary);
                    ui.add_space(16.0);
                    let w = (ui.available_width() - 76.0).max(120.0);
                    let resp = widgets::text_edit(
                        ui,
                        p,
                        &mut self.browser.url,
                        "https://",
                        13.0,
                        w - 22.0,
                    );
                    if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        go = true;
                    }
                    if widgets::glass_button(ui, p, t(zh, "访问", "Go"), true).clicked() {
                        go = true;
                    }
                });
                ui.add_space(4.0);
                // 快捷入口 + 历史
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                    for (label, url) in [
                        ("GitHub · ShkmCode", "https://github.com/xsd999333sensei/ShkmCode"),
                        ("pi.dev", "https://pi.dev/"),
                        ("Termux", "https://github.com/termux/termux-app"),
                    ] {
                        if widgets::chip(ui, p, label, false).clicked() {
                            self.browser.url = url.to_string();
                            go = true;
                        }
                    }
                    for h in self.browser.history.clone().into_iter().take(4) {
                        let label = widgets::truncate_chars(&h, 24);
                        if widgets::chip(ui, p, &label, self.browser.url == h).clicked() {
                            self.browser.url = h;
                            go = true;
                        }
                    }
                });
            });
        if go {
            let url = self.browser.url.clone();
            self.browser.start(&url, self.tx.clone());
        }
        widgets::divider(ui, p);

        egui::ScrollArea::vertical()
            .id_salt("browser_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                widgets::centered_column(ui, 820.0, |ui| {
                    ui.add_space(10.0);
                    if self.browser.loading {
                        widgets::hint_label(ui, p, t(zh, "正在抓取网页…", "Fetching page…"));
                    }
                    if let Some(err) = &self.browser.error {
                        Frame::NONE
                            .fill(with_alpha(p.error, 0.12))
                            .corner_radius(12.0)
                            .inner_margin(egui::Margin::symmetric(12, 8))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(
                                    RichText::new(format!("抓取失败：{err}"))
                                        .font(FontId::monospace(12.5))
                                        .color(p.error),
                                );
                            });
                    }
                    if let Some(page) = &self.browser.page {
                        Frame::NONE
                            .fill(with_alpha(p.surface, if p.dark { 0.55 } else { 0.78 }))
                            .stroke(egui::Stroke::new(1.0, with_alpha(p.outline_variant, 0.55)))
                            .corner_radius(14.0)
                            .inner_margin(egui::Margin::symmetric(14, 12))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(if page.title.is_empty() {
                                            t(zh, "（无标题）", "(no title)")
                                        } else {
                                            &page.title
                                        })
                                        .font(FontId::monospace(15.0))
                                        .color(p.on_surface),
                                    );
                                    widgets::badge(ui, p, &format!("HTTP {}", page.status), p.success);
                                });
                                ui.label(
                                    RichText::new(&page.url)
                                        .font(FontId::monospace(11.0))
                                        .color(p.secondary),
                                );
                                ui.add_space(6.0);
                                widgets::divider(ui, p);
                                ui.add_space(4.0);
                                egui::ScrollArea::vertical()
                                    .id_salt("browser_body")
                                    .auto_shrink([false, false])
                                    .show(ui, |ui| {
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(&page.text)
                                                    .font(FontId::monospace(12.5))
                                                    .color(p.on_surface),
                                            )
                                            .selectable(true)
                                            .wrap(),
                                        );
                                    });
                            });
                    } else if !self.browser.loading && self.browser.error.is_none() {
                        widgets::empty_state(
                            ui,
                            p,
                            icons::globe,
                            t(zh, "输入网址开始浏览", "Enter a URL to browse"),
                            t(
                                zh,
                                "纯 HTTP 抓取正文（不执行 JavaScript）；AI 也可用 browser 工具抓取",
                                "Fetches page text over HTTP (no JS); the AI browser tool uses the same path",
                            ),
                        );
                    }
                    ui.add_space(24.0);
                });
            });
    }
}
