//! 通用玻璃拟态组件、样式与 Markdown 渲染（对齐 Kotlin 版液态玻璃 UI 语言）。
#![allow(dead_code)]

use eframe::egui::text::{LayoutJob, TextFormat};
use eframe::egui::{
    self, Align2, Color32, Context, FontFamily, FontId, Frame, Margin, Painter, Pos2, Rect,
    Response, RichText, Sense, Stroke, StrokeKind, Ui, Vec2,
};

use crate::icons;
use crate::theme::{with_alpha, Palette};

pub type IconFn = fn(&Painter, Pos2, f32, Color32);

/// 行内双语文本选择。
pub fn t(zh: bool, zh_text: &'static str, en_text: &'static str) -> &'static str {
    if zh {
        zh_text
    } else {
        en_text
    }
}

pub fn card_frame(p: &Palette, radius: f32, fill_alpha: f32) -> Frame {
    Frame::NONE
        .fill(with_alpha(p.surface, fill_alpha))
        .stroke(Stroke::new(
            1.0,
            with_alpha(
                Color32::WHITE,
                if p.dark { 0.14 } else { 0.55 },
            ),
        ))
        .corner_radius(radius)
}

/// 在指定矩形画液态玻璃卡片底（半透明渐变填充 + 细玻璃描边）。
pub fn paint_glass(painter: &Painter, rect: Rect, p: &Palette, radius: f32, fill_alpha: f32) {
    painter.rect_filled(rect, radius, with_alpha(p.surface, fill_alpha));
    painter.rect_stroke(
        rect,
        radius,
        Stroke::new(
            1.0,
            with_alpha(
                Color32::WHITE,
                if p.dark { 0.14 } else { 0.55 },
            ),
        ),
        StrokeKind::Inside,
    );
}

pub fn icon_button(ui: &mut Ui, p: &Palette, icon: IconFn, size: f32, color: Color32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    let painter = ui.painter();
    if resp.hovered() {
        painter.circle_filled(
            rect.center(),
            size * 0.42,
            with_alpha(p.on_surface, if p.dark { 0.10 } else { 0.07 }),
        );
    }
    icon(painter, rect.center(), size * 0.50, color);
    resp
}

/// iOS / Material3 风格开关；返回是否被点击（由调用方翻转状态）。
pub fn switch(ui: &mut Ui, on: bool, p: &Palette) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(44.0, 24.0), Sense::click());
    let painter = ui.painter();
    let track = if on {
        p.primary
    } else if p.dark {
        Color32::from_rgb(0x33, 0x41, 0x55)
    } else {
        Color32::from_rgb(0xE2, 0xE8, 0xF0)
    };
    painter.rect_filled(rect, 12.0, track);
    let knob = if p.dark {
        Color32::from_rgb(0xF8, 0xFA, 0xFC)
    } else {
        Color32::WHITE
    };
    let kx = if on { rect.right() - 12.0 } else { rect.left() + 12.0 };
    painter.circle_filled(Pos2::new(kx, rect.center().y), 9.5, knob);
    resp.clicked()
}

/// 玻璃实心 / 描边按钮。返回 Response。
pub fn glass_button(ui: &mut Ui, p: &Palette, text: &str, primary: bool) -> Response {
    let font = FontId::monospace(13.0);
    let text_w = ui
        .painter()
        .layout_no_wrap(text.to_owned(), font.clone(), p.on_surface)
        .size()
        .x;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(text_w + 28.0, 36.0), Sense::click());
    let painter = ui.painter();
    let (fill, stroke, fg) = if primary {
        (
            p.primary,
            Color32::TRANSPARENT,
            p.on_primary,
        )
    } else {
        (
            with_alpha(p.surface, if p.dark { 0.66 } else { 0.86 }),
            with_alpha(Color32::WHITE, if p.dark { 0.16 } else { 0.6 }),
            p.on_surface,
        )
    };
    let fill = if resp.hovered() {
        if primary {
            with_alpha(p.primary, 0.86)
        } else {
            with_alpha(p.on_surface, if p.dark { 0.10 } else { 0.07 })
        }
    } else {
        fill
    };
    painter.rect_filled(rect, 12.0, fill);
    if stroke != Color32::TRANSPARENT {
        painter.rect_stroke(rect, 12.0, Stroke::new(1.0, stroke), StrokeKind::Inside);
    }
    painter.text(rect.center(), Align2::CENTER_CENTER, text, font, fg);
    resp
}

/// 圆角小标签 / 选择胶囊。返回 Response。
pub fn chip(ui: &mut Ui, p: &Palette, text: &str, active: bool) -> Response {
    let font = FontId::monospace(12.0);
    let text_w = ui
        .painter()
        .layout_no_wrap(text.to_owned(), font.clone(), p.on_surface)
        .size()
        .x;
    let (rect, resp) =
        ui.allocate_exact_size(Vec2::new(text_w + 20.0, 28.0), Sense::click());
    let painter = ui.painter();
    if active {
        painter.rect_filled(rect, 14.0, with_alpha(p.primary, 0.24));
        painter.rect_stroke(
            rect,
            14.0,
            Stroke::new(1.0, with_alpha(p.primary, 0.55)),
            StrokeKind::Inside,
        );
    } else {
        painter.rect_filled(
            rect,
            14.0,
            with_alpha(p.on_surface, if p.dark { 0.07 } else { 0.05 }),
        );
    }
    let fg = if active { p.primary } else { p.on_surface_variant };
    painter.text(rect.center(), Align2::CENTER_CENTER, text, font, fg);
    resp
}

/// 小徽标（默认 / 推荐 / 标签）。
pub fn badge(ui: &mut Ui, _p: &Palette, text: &str, color: Color32) {
    let font = FontId::monospace(10.5);
    let text_w = ui
        .painter()
        .layout_no_wrap(text.to_owned(), font.clone(), color)
        .size()
        .x;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(text_w + 12.0, 20.0), Sense::hover());
    ui.painter().rect_filled(rect, 6.0, with_alpha(color, 0.16));
    ui.painter()
        .text(rect.center(), Align2::CENTER_CENTER, text, font, color);
}

/// 单行输入框（玻璃底）。返回 Response。
pub fn text_edit(
    ui: &mut Ui,
    p: &Palette,
    value: &mut String,
    hint: &str,
    font_size: f32,
    width: f32,
) -> Response {
    let frame = Frame::NONE
        .fill(with_alpha(p.on_surface, if p.dark { 0.07 } else { 0.05 }))
        .stroke(Stroke::new(1.0, with_alpha(p.outline_variant, 0.55)))
        .corner_radius(10.0)
        .inner_margin(Margin::symmetric(10, 8));
    frame
        .show(ui, |ui| {
            ui.set_width(width.max(40.0));
            ui.add(
                egui::TextEdit::singleline(value)
                    .frame(Frame::NONE)
                    .font(FontId::monospace(font_size))
                    .text_color(p.on_surface)
                    .hint_text(
                        RichText::new(hint)
                            .font(FontId::monospace(font_size))
                            .color(p.on_surface_variant),
                    )
                    .desired_width(f32::INFINITY)
                    .margin(Margin::ZERO),
            )
        })
        .inner
}

/// 多行输入框（玻璃底）。返回 Response。
pub fn multiline_edit(
    ui: &mut Ui,
    p: &Palette,
    value: &mut String,
    hint: &str,
    font_size: f32,
    rows: usize,
    width: f32,
) -> Response {
    let frame = Frame::NONE
        .fill(with_alpha(p.on_surface, if p.dark { 0.07 } else { 0.05 }))
        .stroke(Stroke::new(1.0, with_alpha(p.outline_variant, 0.55)))
        .corner_radius(10.0)
        .inner_margin(Margin::symmetric(10, 8));
    frame
        .show(ui, |ui| {
            ui.set_width(width.max(60.0));
            ui.add(
                egui::TextEdit::multiline(value)
                    .frame(Frame::NONE)
                    .font(FontId::monospace(font_size))
                    .text_color(p.on_surface)
                    .hint_text(
                        RichText::new(hint)
                            .font(FontId::monospace(font_size))
                            .color(p.on_surface_variant),
                    )
                    .desired_rows(rows)
                    .desired_width(f32::INFINITY)
                    .margin(Margin::ZERO),
            )
        })
        .inner
}

/// 小标题（分组）。
pub fn section_title(ui: &mut Ui, p: &Palette, text: &str) {
    ui.add_space(6.0);
    ui.label(
        RichText::new(text)
            .font(FontId::monospace(12.0))
            .color(p.primary),
    );
    ui.add_space(2.0);
}

pub fn hint_label(ui: &mut Ui, p: &Palette, text: &str) {
    ui.label(
        RichText::new(text)
            .font(FontId::monospace(11.5))
            .color(p.on_surface_variant),
    );
}

/// 全宽导航行（设置 / 列表）。返回 Response（可点击）。
pub fn nav_row(
    ui: &mut Ui,
    p: &Palette,
    icon: IconFn,
    title: &str,
    subtitle: &str,
    trailing: &str,
) -> Response {
    let width = ui.available_width();
    let height = if subtitle.is_empty() { 52.0 } else { 64.0 };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    let painter = ui.painter();
    if resp.hovered() {
        painter.rect_filled(
            rect.shrink2(Vec2::new(0.0, 1.0)),
            12.0,
            with_alpha(p.primary, if p.dark { 0.12 } else { 0.08 }),
        );
    }
    let cy = rect.center().y;
    let icon_c = Pos2::new(rect.left() + 26.0, cy);
    painter.circle_filled(icon_c, 17.0, with_alpha(p.primary, 0.14));
    icon(painter, icon_c, 17.0, p.primary);
    let text_x = rect.left() + 54.0;
    let trailing_w = if trailing.is_empty() { 24.0 } else { 112.0 };
    let max_w = (rect.width() - 54.0 - trailing_w - 8.0).max(40.0);
    if subtitle.is_empty() {
        painter.text(
            Pos2::new(text_x, cy),
            Align2::LEFT_CENTER,
            title,
            FontId::monospace(14.0),
            p.on_surface,
        );
    } else {
        painter.text(
            Pos2::new(text_x, cy - 10.0),
            Align2::LEFT_CENTER,
            title,
            FontId::monospace(14.0),
            p.on_surface,
        );
        let sub = truncate_chars(subtitle, ((max_w / 7.0) as usize).clamp(12, 60));
        painter.text(
            Pos2::new(text_x, cy + 10.0),
            Align2::LEFT_CENTER,
            sub,
            FontId::monospace(11.0),
            p.on_surface_variant,
        );
    }
    if !trailing.is_empty() {
        painter.text(
            Pos2::new(rect.right() - 30.0, cy),
            Align2::RIGHT_CENTER,
            trailing,
            FontId::monospace(11.0),
            p.on_surface_variant,
        );
    }
    icons::chevron_right(
        painter,
        Pos2::new(rect.right() - 14.0, cy),
        14.0,
        p.on_surface_variant,
    );
    resp
}

pub fn truncate_chars(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        text.to_string()
    } else {
        let mut out: String = text.chars().take(max.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}

/// 顶部大标题 + 副标题（页面内使用）。
pub fn screen_title(ui: &mut Ui, p: &Palette, zh: bool, title: &str, subtitle: &str) {
    let _ = zh;
    ui.add_space(4.0);
    ui.label(
        RichText::new(title)
            .font(FontId::monospace(22.0))
            .color(p.on_surface),
    );
    if !subtitle.is_empty() {
        ui.add_space(2.0);
        ui.label(
            RichText::new(subtitle)
                .font(FontId::monospace(12.0))
                .color(p.on_surface_variant),
        );
    }
    ui.add_space(10.0);
}

/// 居中遮罩（弹层底部用）：全屏半透明黑，点击返回 true。
pub fn scrim(ctx: &Context, id: &str, screen: Rect) -> bool {
    let mut clicked = false;
    egui::Area::new(egui::Id::unique(format!("scrim-{id}")))
        .order(egui::Order::Foreground)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let (rect, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
            ui.painter()
                .rect_filled(rect, 0.0, Color32::from_black_alpha(96));
            if resp.clicked() {
                clicked = true;
            }
        });
    clicked
}

// ── Markdown 渲染 ───────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub enum MdBlock {
    Heading { level: usize, text: String },
    Paragraph(String),
    Code { lang: String, code: String },
    Bullet { ordered: bool, marker: String, text: String },
    Quote(String),
    Rule,
}

/// 把 Markdown 解析为块级结构（围栏代码块 / 标题 / 列表 / 引用 / 分隔线 / 段落）。
pub fn parse_markdown(input: &str) -> Vec<MdBlock> {
    let mut blocks = Vec::new();
    let lines: Vec<&str> = input.lines().collect();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        let trimmed = line.trim_start();
        if let Some(rest) = trimmed.strip_prefix("```") {
            let lang = rest.trim().to_string();
            let mut code = String::new();
            i += 1;
            while i < lines.len() && !lines[i].trim_start().starts_with("```") {
                code.push_str(lines[i]);
                code.push('\n');
                i += 1;
            }
            if i < lines.len() {
                i += 1;
            }
            blocks.push(MdBlock::Code { lang, code });
            continue;
        }
        if trimmed.is_empty() {
            i += 1;
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("### ") {
            blocks.push(MdBlock::Heading { level: 3, text: rest.trim().to_string() });
            i += 1;
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("## ") {
            blocks.push(MdBlock::Heading { level: 2, text: rest.trim().to_string() });
            i += 1;
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("# ") {
            blocks.push(MdBlock::Heading { level: 1, text: rest.trim().to_string() });
            i += 1;
            continue;
        }
        if trimmed == "---" || trimmed == "***" || trimmed == "___" {
            blocks.push(MdBlock::Rule);
            i += 1;
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("> ") {
            blocks.push(MdBlock::Quote(rest.trim().to_string()));
            i += 1;
            continue;
        }
        if let Some(rest) = trimmed
            .strip_prefix("- ")
            .or_else(|| trimmed.strip_prefix("* "))
            .or_else(|| trimmed.strip_prefix("+ "))
        {
            blocks.push(MdBlock::Bullet {
                ordered: false,
                marker: "•".to_string(),
                text: rest.trim().to_string(),
            });
            i += 1;
            continue;
        }
        // 有序列表：1. / 2) 等
        let mut chars = trimmed.chars();
        let digits: String = chars.by_ref().take_while(|c| c.is_ascii_digit()).collect();
        if !digits.is_empty() {
            let rest: String = chars.collect();
            if let Some(text) = rest
                .strip_prefix(". ")
                .or_else(|| rest.strip_prefix(") "))
            {
                blocks.push(MdBlock::Bullet {
                    ordered: true,
                    marker: format!("{digits}."),
                    text: text.trim().to_string(),
                });
                i += 1;
                continue;
            }
        }
        // 段落：合并连续普通行
        let mut para = String::new();
        while i < lines.len() {
            let l = lines[i];
            let tr = l.trim_start();
            if l.trim().is_empty()
                || tr.starts_with("```")
                || tr.starts_with('#')
                || tr.starts_with("- ")
                || tr.starts_with("* ")
                || tr.starts_with("> ")
                || tr == "---"
            {
                break;
            }
            if !para.is_empty() {
                para.push('\n');
            }
            para.push_str(l.trim_end());
            i += 1;
        }
        if !para.is_empty() {
            blocks.push(MdBlock::Paragraph(para));
        }
    }
    blocks
}

/// 行内 Markdown：**粗体**、`代码`、[链接](url) → LayoutJob。
pub fn inline_job(text: &str, p: &Palette, size: f32, base: Color32) -> LayoutJob {
    let mut job = LayoutJob::default();
    job.wrap.max_width = f32::INFINITY;
    let font = FontId::new(size, FontFamily::Monospace);
    let normal = TextFormat {
        font_id: font.clone(),
        color: base,
        ..Default::default()
    };
    let bold = TextFormat {
        font_id: font.clone(),
        color: p.on_surface,
        background: with_alpha(p.primary, 0.12),
        ..Default::default()
    };
    let code = TextFormat {
        font_id: font.clone(),
        color: p.primary,
        background: with_alpha(p.primary, 0.14),
        ..Default::default()
    };
    let link = TextFormat {
        font_id: font.clone(),
        color: p.secondary,
        underline: Stroke::new(1.0, p.secondary),
        ..Default::default()
    };
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    let mut buf = String::new();
    let flush = |buf: &mut String, job: &mut LayoutJob| {
        if !buf.is_empty() {
            job.append(buf, 0.0, normal.clone());
            buf.clear();
        }
    };
    while i < chars.len() {
        // 转义字符
        if chars[i] == '\\' && i + 1 < chars.len() {
            buf.push(chars[i + 1]);
            i += 2;
            continue;
        }
        if chars[i] == '`' {
            if let Some(end) = chars[i + 1..].iter().position(|c| *c == '`') {
                flush(&mut buf, &mut job);
                let content: String = chars[i + 1..i + 1 + end].iter().collect();
                job.append(&content, 0.0, code.clone());
                i += end + 2;
                continue;
            }
        }
        if chars[i] == '*' && i + 1 < chars.len() && chars[i + 1] == '*' {
            if let Some(end) = find_seq(&chars, i + 2, &['*', '*']) {
                flush(&mut buf, &mut job);
                let content: String = chars[i + 2..end].iter().collect();
                job.append(&content, 0.0, bold.clone());
                i = end + 2;
                continue;
            }
        }
        if chars[i] == '[' {
            if let Some(close) = find_char(&chars, i + 1, ']') {
                if chars.get(close + 1) == Some(&'(') {
                    if let Some(paren) = find_char(&chars, close + 2, ')') {
                        flush(&mut buf, &mut job);
                        let label: String = chars[i + 1..close].iter().collect();
                        let href: String = chars[close + 2..paren].iter().collect();
                        let text = if href.starts_with("http") && label == href {
                            format!("{label} ")
                        } else {
                            format!("{label} ({href}) ")
                        };
                        job.append(&text, 0.0, link.clone());
                        i = paren + 1;
                        continue;
                    }
                }
            }
        }
        buf.push(chars[i]);
        i += 1;
    }
    flush(&mut buf, &mut job);
    job
}

fn find_seq(chars: &[char], from: usize, seq: &[char]) -> Option<usize> {
    let mut i = from;
    while i + seq.len() <= chars.len() {
        if chars[i..i + seq.len()] == *seq {
            return Some(i);
        }
        i += 1;
    }
    None
}

fn find_char(chars: &[char], from: usize, target: char) -> Option<usize> {
    (from..chars.len()).find(|i| chars[*i] == target)
}

/// 渲染 Markdown 为 egui 内容（玻璃卡片风格）。
pub fn markdown_view(ui: &mut Ui, p: &Palette, text: &str, font_size: f32) {
    let blocks = parse_markdown(text);
    if blocks.is_empty() && !text.trim().is_empty() {
        ui.add(egui::Label::new(inline_job(text, p, font_size, p.on_surface)));
        return;
    }
    for (idx, block) in blocks.iter().enumerate() {
        match block {
            MdBlock::Heading { level, text } => {
                if idx > 0 {
                    ui.add_space(6.0);
                }
                let size = match level {
                    1 => font_size + 5.0,
                    2 => font_size + 3.0,
                    _ => font_size + 1.5,
                };
                ui.add(egui::Label::new(inline_job(text, p, size, p.on_surface)));
            }
            MdBlock::Paragraph(text) => {
                ui.add(egui::Label::new(inline_job(text, p, font_size, p.on_surface)).wrap());
            }
            MdBlock::Code { code, .. } => {
                let frame = Frame::NONE
                    .fill(with_alpha(p.background, if p.dark { 0.72 } else { 0.65 }))
                    .stroke(Stroke::new(1.0, with_alpha(p.outline_variant, 0.5)))
                    .corner_radius(10.0)
                    .inner_margin(Margin::symmetric(10, 8));
                frame.show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    egui::ScrollArea::horizontal()
                        .id_salt(("code_block", idx))
                        .show(ui, |ui| {
                            ui.add(
                                egui::Label::new(
                                    RichText::new(code.trim_end())
                                        .font(FontId::monospace(font_size - 1.0))
                                        .color(p.on_surface),
                                )
                                .selectable(true),
                            );
                        });
                });
            }
            MdBlock::Bullet { marker, text, .. } => {
                ui.horizontal(|ui| {
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(marker)
                            .font(FontId::monospace(font_size))
                            .color(p.primary),
                    );
                    ui.add(egui::Label::new(inline_job(text, p, font_size, p.on_surface)).wrap());
                });
            }
            MdBlock::Quote(text) => {
                let frame = Frame::NONE
                    .fill(with_alpha(p.primary, 0.08))
                    .stroke(Stroke::new(2.0, with_alpha(p.primary, 0.65)))
                    .corner_radius(6.0)
                    .inner_margin(Margin::symmetric(10, 6));
                frame.show(ui, |ui| {
                    ui.add(
                        egui::Label::new(inline_job(
                            text,
                            p,
                            font_size,
                            p.on_surface_variant,
                        ))
                        .wrap(),
                    );
                });
            }
            MdBlock::Rule => {
                ui.add_space(4.0);
                let (rect, _) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
                ui.painter()
                    .rect_filled(rect, 0.0, with_alpha(p.outline_variant, 0.7));
                ui.add_space(4.0);
            }
        }
        if idx + 1 < blocks.len() {
            ui.add_space(5.0);
        }
    }
}

/// 居中显示内容（限制最大宽度）。
pub fn centered_column(ui: &mut Ui, max_width: f32, add: impl FnOnce(&mut Ui)) {
    let w = ui.available_width();
    let outer = 14.0;
    let usable = (w - outer * 2.0).max(0.0);
    let extra = ((usable - max_width) * 0.5).max(0.0);
    let pad = outer + extra;
    let inner = usable.min(max_width);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.add_space(pad);
        ui.vertical(|ui| {
            ui.set_width(inner);
            add(ui);
        });
    });
}

pub fn vspace(ui: &mut Ui, h: f32) {
    ui.add_space(h);
}

pub fn divider(ui: &mut Ui, p: &Palette) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
    ui.painter()
        .rect_filled(rect, 0.0, with_alpha(p.outline_variant, 0.55));
}

pub fn empty_state(ui: &mut Ui, p: &Palette, icon: IconFn, title: &str, description: &str) {
    ui.add_space(40.0);
    ui.vertical_centered(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(64.0), Sense::hover());
        ui.painter()
            .circle_filled(rect.center(), 30.0, with_alpha(p.primary, 0.10));
        icon(ui.painter(), rect.center(), 30.0, p.primary);
        ui.add_space(8.0);
        ui.label(
            RichText::new(title)
                .font(FontId::monospace(16.0))
                .color(p.on_surface),
        );
        ui.add_space(4.0);
        ui.label(
            RichText::new(description)
                .font(FontId::monospace(12.0))
                .color(p.on_surface_variant),
        );
    });
}

pub fn align_center_text(ui: &mut Ui, _p: &Palette, text: &str, size: f32, color: Color32) {
    ui.vertical_centered(|ui| {
        ui.label(
            RichText::new(text)
                .font(FontId::monospace(size))
                .color(color),
        );
    });
}
