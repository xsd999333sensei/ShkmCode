//! 扩展与插件页：内置能力矩阵 + 插件目录（`<data>/plugins/*/plugin.json`）扫描。

use eframe::egui::{self, FontId, Frame, RichText, Ui};
use shkmcode_core::tools::tool_specs;

use crate::icons;
use crate::theme::{with_alpha, Palette};
use crate::widgets::{self, t, IconFn};
use crate::{AppPaths, ShkmApp};

#[derive(Clone, Debug)]
pub(crate) struct PluginEntry {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
}

#[derive(Default)]
pub(crate) struct PluginsState {
    pub installed: Vec<PluginEntry>,
}

impl PluginsState {
    pub fn refresh(&mut self, paths: &AppPaths) {
        self.installed.clear();
        let dir = paths.data_dir.join("plugins");
        let Ok(entries) = std::fs::read_dir(&dir) else {
            return;
        };
        for entry in entries.flatten() {
            let manifest = entry.path().join("plugin.json");
            let Ok(text) = std::fs::read_to_string(&manifest) else {
                continue;
            };
            let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) else {
                continue;
            };
            let get = |key: &str| {
                value
                    .get(key)
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string()
            };
            let id = get("id");
            if id.is_empty() {
                continue;
            }
            let name = {
                let n = get("name");
                if n.is_empty() {
                    id.clone()
                } else {
                    n
                }
            };
            self.installed.push(PluginEntry {
                id,
                name,
                version: get("version"),
                description: get("description"),
            });
        }
        self.installed.sort_by(|a, b| a.name.cmp(&b.name));
    }
}

struct Capability {
    title: &'static str,
    title_en: &'static str,
    desc: &'static str,
    desc_en: &'static str,
    icon: IconFn,
}

impl ShkmApp {
    pub(crate) fn plugins_page(&mut self, ui: &mut Ui, p: &Palette, _t: f32) {
        let zh = self.zh;
        let tool_count = tool_specs().len();
        let provider_count = shkmcode_core::providers::PRESETS.len();
        let caps: Vec<Capability> = vec![
            Capability {
                title: "Pi Agent 路线",
                title_en: "Pi agent route",
                desc: "无权限弹窗 / 无子代理 / 无计划模式；工作区即隔离边界，工具自动放行",
                desc_en: "No permission dialogs, subagents or plan mode; the workspace is the boundary",
                icon: icons::sparkles,
            },
            Capability {
                title: "本地工作区工具",
                title_en: "Local workspace tools",
                desc: "list_files / read_file / write_file / edit_file / search_code / run_command",
                desc_en: "list_files / read_file / write_file / edit_file / search_code / run_command",
                icon: icons::zap,
            },
            Capability {
                title: "多协议聊天",
                title_en: "Multi-protocol chat",
                desc: "OpenAI 兼容 / Anthropic / Gemini，SSE 流式、思考内容与工具调用",
                desc_en: "OpenAI-compatible / Anthropic / Gemini with SSE streaming, reasoning and tools",
                icon: icons::cpu,
            },
            Capability {
                title: "终端与编辑器",
                title_en: "Terminal & editor",
                desc: "本地 sh 多标签终端、工作区文件树与文本编辑保存",
                desc_en: "Multi-tab local sh terminal, workspace tree and text editor",
                icon: icons::terminal,
            },
            Capability {
                title: "浏览器抓取",
                title_en: "Web fetch",
                desc: "纯 HTTP 抓取网页正文并提取标题，支持历史记录",
                desc_en: "HTTP fetch with title extraction and history",
                icon: icons::globe,
            },
            Capability {
                title: "思考态动画",
                title_en: "Thinking motion",
                desc: "Codex 钟形微光、拖尾流星、跳动三点、7 档思考流速光带",
                desc_en: "Codex shimmer, meteor orbit, bouncing dots and 7-level flow track",
                icon: icons::palette,
            },
            Capability {
                title: "MCP 与 Codemode",
                title_en: "MCP & Codemode",
                desc: "设置 → MCP 维护 mcp.json（容器内 Pi CLI 读取同一份配置）",
                desc_en: "Maintain mcp.json from Settings → MCP (read by Pi CLI in the container)",
                icon: icons::link,
            },
            Capability {
                title: "插件目录",
                title_en: "Plugin directory",
                desc: "扫描 <数据目录>/plugins/*/plugin.json，列出已安装扩展",
                desc_en: "Scans <data>/plugins/*/plugin.json for installed extensions",
                icon: icons::plugin,
            },
        ];
        egui::ScrollArea::vertical()
            .id_salt("plugins_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                widgets::centered_column(ui, 780.0, |ui| {
                    ui.add_space(12.0);
                    // 概览卡片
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
                            ui.label(
                                RichText::new(t(zh, "ShkmCode 能力概览", "ShkmCode capabilities"))
                                    .font(FontId::monospace(15.0))
                                    .color(p.on_surface),
                            );
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new(if zh {
                                    format!(
                                        "Rust 重写版 v{} · {} 个内置工具 · {} 家供应商预设 · {} 个已安装插件",
                                        shkmcode_core::identity::VERSION_NAME,
                                        tool_count,
                                        provider_count,
                                        self.plugins.installed.len()
                                    )
                                } else {
                                    format!(
                                        "Rust rewrite v{} · {} built-in tools · {} provider presets · {} plugins",
                                        shkmcode_core::identity::VERSION_NAME,
                                        tool_count,
                                        provider_count,
                                        self.plugins.installed.len()
                                    )
                                })
                                .font(FontId::monospace(12.0))
                                .color(p.on_surface_variant),
                            );
                        });
                    ui.add_space(12.0);
                    widgets::section_title(ui, p, t(zh, "内置能力", "Built-in capabilities"));
                    // 两列卡片（窄屏一列）
                    let cols = if ui.available_width() >= 560.0 { 2 } else { 1 };
                    let card_w = (ui.available_width() - 10.0 * (cols as f32 - 1.0)) / cols as f32;
                    let mut idx = 0;
                    while idx < caps.len() {
                        ui.horizontal_top(|ui| {
                            ui.spacing_mut().item_spacing.x = 10.0;
                            for _ in 0..cols {
                                if idx >= caps.len() {
                                    break;
                                }
                                let cap = &caps[idx];
                                Frame::NONE
                                    .fill(with_alpha(p.surface, if p.dark { 0.45 } else { 0.7 }))
                                    .stroke(egui::Stroke::new(1.0, with_alpha(p.outline_variant, 0.55)))
                                    .corner_radius(14.0)
                                    .inner_margin(egui::Margin::symmetric(12, 10))
                                    .show(ui, |ui| {
                                        ui.vertical(|ui| {
                                            ui.set_width(card_w - 24.0);
                                            ui.set_min_height(104.0);
                                            let (r, _) = ui.allocate_exact_size(egui::Vec2::splat(30.0), egui::Sense::hover());
                                            ui.painter().circle_filled(r.center(), 15.0, with_alpha(p.primary, 0.14));
                                            (cap.icon)(ui.painter(), r.center(), 16.0, p.primary);
                                            ui.add_space(4.0);
                                            ui.label(
                                                RichText::new(if zh { cap.title } else { cap.title_en })
                                                    .font(FontId::monospace(13.5))
                                                    .color(p.on_surface),
                                            );
                                            ui.add_space(2.0);
                                            ui.add(
                                                egui::Label::new(
                                                    RichText::new(if zh { cap.desc } else { cap.desc_en })
                                                        .font(FontId::monospace(11.0))
                                                        .color(p.on_surface_variant),
                                                )
                                                .wrap(),
                                            );
                                        });
                                    });
                                idx += 1;
                            }
                        });
                        ui.add_space(10.0);
                    }
                    ui.add_space(6.0);
                    widgets::section_title(
                        ui,
                        p,
                        &format!(
                            "{}（{}）",
                            t(zh, "已安装插件", "Installed plugins"),
                            self.plugins.installed.len()
                        ),
                    );
                    let plugin_dir = self.paths.data_dir.join("plugins");
                    if self.plugins.installed.is_empty() {
                        widgets::empty_state(
                            ui,
                            p,
                            icons::plugin,
                            t(zh, "还没有安装插件", "No plugins installed"),
                            t(
                                zh,
                                "把插件包解压到数据目录 plugins/<id>/（含 plugin.json），或让 AI 在终端里创建",
                                "Unpack a plugin into <data>/plugins/<id>/ with plugin.json",
                            ),
                        );
                    } else {
                        for plugin in &self.plugins.installed {
                            Frame::NONE
                                .fill(with_alpha(p.surface, 0.5))
                                .stroke(egui::Stroke::new(1.0, with_alpha(p.outline_variant, 0.55)))
                                .corner_radius(12.0)
                                .inner_margin(egui::Margin::symmetric(12, 8))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            RichText::new(&plugin.name)
                                                .font(FontId::monospace(13.5))
                                                .color(p.on_surface),
                                        );
                                        widgets::badge(ui, p, &plugin.version, p.primary);
                                    });
                                    if !plugin.description.is_empty() {
                                        ui.label(
                                            RichText::new(&plugin.description)
                                                .font(FontId::monospace(11.5))
                                                .color(p.on_surface_variant),
                                        );
                                    }
                                    ui.label(
                                        RichText::new(format!("id: {}", plugin.id))
                                            .font(FontId::monospace(10.5))
                                            .color(p.subtle_text),
                                    );
                                });
                            ui.add_space(6.0);
                        }
                    }
                    ui.add_space(8.0);
                    widgets::hint_label(
                        ui,
                        p,
                        &format!("{}{}", t(zh, "插件目录：", "Plugin directory: "), plugin_dir.display()),
                    );
                    ui.add_space(24.0);
                });
            });
    }
}
