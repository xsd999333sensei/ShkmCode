//! 矢量图标绘制（对齐原版使用的 Feather 图标：线条风格、round 概念近似）。
#![allow(dead_code)]

use eframe::egui::{Color32, Painter, Pos2, Rect, Stroke, Vec2};

fn p24(center: Pos2, size: f32, x: f32, y: f32) -> Pos2 {
    Pos2::new(center.x + (x / 24.0 - 0.5) * size, center.y + (y / 24.0 - 0.5) * size)
}

fn sw(size: f32) -> f32 {
    (size * 2.0 / 24.0).max(1.25)
}

fn segs(
    painter: &Painter,
    center: Pos2,
    size: f32,
    color: Color32,
    list: &[(f32, f32, f32, f32)],
) {
    let s = Stroke::new(sw(size), color);
    for &(x0, y0, x1, y1) in list {
        painter.line_segment([p24(center, size, x0, y0), p24(center, size, x1, y1)], s);
    }
}

pub fn menu(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    segs(painter, center, size, color, &[
        (3.0, 6.0, 21.0, 6.0),
        (3.0, 12.0, 21.0, 12.0),
        (3.0, 18.0, 21.0, 18.0),
    ]);
}

pub fn plus(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    segs(painter, center, size, color, &[
        (12.0, 5.0, 12.0, 19.0),
        (5.0, 12.0, 19.0, 12.0),
    ]);
}

pub fn more_vertical(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let r = size * 0.085;
    for y in [5.0, 12.0, 19.0] {
        painter.circle_filled(p24(center, size, 12.0, y), r, color);
    }
}

pub fn zap(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let pts = [
        (13.0, 2.0),
        (3.0, 14.0),
        (12.0, 14.0),
        (11.0, 22.0),
        (21.0, 10.0),
        (12.0, 10.0),
        (13.0, 2.0),
    ];
    let s = Stroke::new(sw(size), color);
    for w in pts.windows(2) {
        painter.line_segment([p24(center, size, w[0].0, w[0].1), p24(center, size, w[1].0, w[1].1)], s);
    }
}

pub fn chevron_down(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    segs(painter, center, size, color, &[(6.0, 9.0, 12.0, 15.0), (12.0, 15.0, 18.0, 9.0)]);
}

pub fn chevron_right(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    segs(painter, center, size, color, &[(9.0, 6.0, 15.0, 12.0), (15.0, 12.0, 9.0, 18.0)]);
}

pub fn check(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    segs(painter, center, size, color, &[(20.0, 6.0, 9.0, 17.0), (9.0, 17.0, 4.0, 12.0)]);
}

pub fn arrow_up(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    segs(painter, center, size, color, &[
        (12.0, 19.0, 12.0, 5.0),
        (5.0, 12.0, 12.0, 5.0),
        (12.0, 5.0, 19.0, 12.0),
    ]);
}

pub fn search(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let c = p24(center, size, 11.0, 11.0);
    let r = size * 8.0 / 24.0;
    painter.circle_stroke(c, r, Stroke::new(sw(size), color));
    segs(painter, center, size, color, &[(21.0, 21.0, 16.65, 16.65)]);
}

pub fn globe(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let c = p24(center, size, 12.0, 12.0);
    let r = size * 10.0 / 24.0;
    let s = Stroke::new(sw(size), color);
    painter.circle_stroke(c, r, s);
    painter.line_segment([p24(center, size, 2.0, 12.0), p24(center, size, 22.0, 12.0)], s);
    let mut prev: Option<Pos2> = None;
    for i in 0..=24 {
        let t = i as f32 / 24.0 * std::f32::consts::TAU;
        let pos = p24(center, size, 12.0 + 4.2 * t.sin(), 12.0 - 9.6 * t.cos());
        if let Some(pp) = prev {
            painter.line_segment([pp, pos], s);
        }
        prev = Some(pos);
    }
}

pub fn sliders(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    segs(painter, center, size, color, &[
        (4.0, 21.0, 4.0, 14.0),
        (4.0, 10.0, 4.0, 3.0),
        (12.0, 21.0, 12.0, 12.0),
        (12.0, 8.0, 12.0, 3.0),
        (20.0, 21.0, 20.0, 16.0),
        (20.0, 13.0, 20.0, 3.0),
        (1.0, 14.0, 7.0, 14.0),
        (9.0, 8.0, 15.0, 8.0),
        (17.0, 16.0, 23.0, 16.0),
    ]);
}

pub fn copy(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    segs(painter, center, size, color, &[
        (9.0, 9.0, 20.0, 9.0),
        (20.0, 9.0, 20.0, 20.0),
        (20.0, 20.0, 9.0, 20.0),
        (9.0, 20.0, 9.0, 9.0),
        (5.0, 15.0, 4.0, 15.0),
        (4.0, 15.0, 4.0, 4.0),
        (4.0, 4.0, 15.0, 4.0),
        (15.0, 4.0, 15.0, 5.0),
    ]);
}

pub fn rotate_ccw(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let s = Stroke::new(sw(size), color);
    let r = size * 8.0 / 24.0;
    let start = 0.75f32 * std::f32::consts::PI;
    let end = 2.05f32 * std::f32::consts::PI;
    let mut prev: Option<Pos2> = None;
    for i in 0..=24 {
        let a = start + (end - start) * i as f32 / 24.0;
        let pos = Pos2::new(center.x + r * a.cos(), center.y + r * a.sin());
        if let Some(pp) = prev {
            painter.line_segment([pp, pos], s);
        }
        prev = Some(pos);
    }
    let p0 = Pos2::new(center.x + r * start.cos(), center.y + r * start.sin());
    let p1 = Pos2::new(
        center.x + r * (start - 0.55).cos(),
        center.y + r * (start - 0.55).sin(),
    );
    painter.line_segment([p0, p1], s);
    let p2 = Pos2::new(
        center.x + r * (start + 0.55).cos(),
        center.y + r * (start + 0.55).sin(),
    );
    painter.line_segment([p0, p2], s);
}

/// ModelLogoIcon 的 `FeatherIcons.Cpu` 兜底（未配置模型时）。
pub fn cpu(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    segs(painter, center, size, color, &[
        (4.0, 4.0, 20.0, 4.0),
        (20.0, 4.0, 20.0, 20.0),
        (20.0, 20.0, 4.0, 20.0),
        (4.0, 20.0, 4.0, 4.0),
        (9.0, 9.0, 15.0, 9.0),
        (15.0, 9.0, 15.0, 15.0),
        (15.0, 15.0, 9.0, 15.0),
        (9.0, 15.0, 9.0, 9.0),
        (9.0, 1.0, 9.0, 4.0),
        (15.0, 1.0, 15.0, 4.0),
        (9.0, 20.0, 9.0, 23.0),
        (15.0, 20.0, 15.0, 23.0),
        (20.0, 9.0, 23.0, 9.0),
        (20.0, 14.0, 23.0, 14.0),
        (1.0, 9.0, 4.0, 9.0),
        (1.0, 14.0, 4.0, 14.0),
    ]);
}

// ── 扩展图标（设置 / 终端 / 文件 / 浏览器 / 插件等页面） ──────────

pub fn arrow_left(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    segs(painter, center, size, color, &[
        (19.0, 12.0, 5.0, 12.0),
        (5.0, 12.0, 12.0, 5.0),
        (5.0, 12.0, 12.0, 19.0),
    ]);
}

pub fn close(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    segs(painter, center, size, color, &[(6.0, 6.0, 18.0, 18.0), (18.0, 6.0, 6.0, 18.0)]);
}

pub fn chevron_left(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    segs(painter, center, size, color, &[(15.0, 6.0, 9.0, 12.0), (9.0, 12.0, 15.0, 18.0)]);
}

pub fn folder(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    segs(painter, center, size, color, &[
        (3.0, 7.0, 3.0, 19.0),
        (3.0, 19.0, 21.0, 19.0),
        (21.0, 19.0, 21.0, 9.0),
        (21.0, 9.0, 12.0, 9.0),
        (12.0, 9.0, 10.0, 5.0),
        (10.0, 5.0, 3.0, 5.0),
        (3.0, 5.0, 3.0, 7.0),
    ]);
}

pub fn file(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    segs(painter, center, size, color, &[
        (13.0, 3.0, 6.0, 3.0),
        (6.0, 3.0, 6.0, 21.0),
        (6.0, 21.0, 18.0, 21.0),
        (18.0, 21.0, 18.0, 8.0),
        (18.0, 8.0, 13.0, 3.0),
        (13.0, 3.0, 13.0, 8.0),
        (13.0, 8.0, 18.0, 8.0),
    ]);
}

pub fn code(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    segs(painter, center, size, color, &[
        (16.0, 18.0, 22.0, 12.0),
        (22.0, 12.0, 16.0, 6.0),
        (8.0, 6.0, 2.0, 12.0),
        (2.0, 12.0, 8.0, 18.0),
    ]);
}

pub fn terminal(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    segs(painter, center, size, color, &[
        (4.0, 17.0, 9.0, 12.0),
        (9.0, 12.0, 4.0, 7.0),
        (12.0, 19.0, 20.0, 19.0),
    ]);
}

pub fn git_branch(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let s = Stroke::new(sw(size), color);
    let r = size * 2.4 / 24.0;
    painter.circle_stroke(p24(center, size, 6.0, 5.0), r, s);
    painter.circle_stroke(p24(center, size, 6.0, 19.0), r, s);
    painter.circle_stroke(p24(center, size, 18.0, 9.0), r, s);
    painter.line_segment([p24(center, size, 6.0, 7.4), p24(center, size, 6.0, 16.6)], s);
    painter.line_segment([p24(center, size, 18.0, 11.4), p24(center, size, 18.0, 13.0)], s);
    painter.line_segment([p24(center, size, 18.0, 13.0), p24(center, size, 8.0, 17.0)], s);
}

pub fn plugin(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    segs(painter, center, size, color, &[
        (9.0, 3.0, 15.0, 3.0),
        (15.0, 3.0, 15.0, 6.0),
        (15.0, 6.0, 21.0, 6.0),
        (21.0, 6.0, 21.0, 12.0),
        (21.0, 12.0, 18.0, 12.0),
        (18.0, 12.0, 18.0, 18.0),
        (18.0, 18.0, 12.0, 18.0),
        (12.0, 18.0, 12.0, 21.0),
        (12.0, 21.0, 6.0, 21.0),
        (6.0, 21.0, 6.0, 15.0),
        (6.0, 15.0, 3.0, 15.0),
        (3.0, 15.0, 3.0, 9.0),
        (3.0, 9.0, 9.0, 9.0),
        (9.0, 9.0, 9.0, 3.0),
        (9.0, 3.0, 13.0, 7.0),
    ]);
}

pub fn palette(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let s = Stroke::new(sw(size), color);
    let r = size * 9.5 / 24.0;
    let mut prev: Option<Pos2> = None;
    // 调色盘外圈（留缺口）
    for i in 0..=28 {
        let a = -0.5 + 1.2 * (i as f32 / 28.0);
        let pos = Pos2::new(center.x + r * a.cos(), center.y + r * a.sin());
        if let Some(pp) = prev {
            painter.line_segment([pp, pos], s);
        }
        prev = Some(pos);
    }
    painter.circle_filled(p24(center, size, 8.2, 9.0), size * 0.055, color);
    painter.circle_filled(p24(center, size, 12.5, 7.2), size * 0.055, color);
    painter.circle_filled(p24(center, size, 16.6, 10.0), size * 0.055, color);
    painter.circle_filled(p24(center, size, 8.6, 14.6), size * 0.065, color);
}

pub fn key(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let s = Stroke::new(sw(size), color);
    painter.circle_stroke(p24(center, size, 7.5, 15.5), size * 4.0 / 24.0, s);
    segs(painter, center, size, color, &[
        (10.8, 12.2, 20.5, 3.0),
        (15.0, 7.5, 18.0, 10.5),
        (17.8, 4.8, 20.8, 7.8),
    ]);
}

pub fn shield(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    segs(painter, center, size, color, &[
        (12.0, 3.0, 4.0, 6.0),
        (4.0, 6.0, 4.0, 13.0),
        (4.0, 13.0, 12.0, 21.0),
        (12.0, 21.0, 20.0, 13.0),
        (20.0, 13.0, 20.0, 6.0),
        (20.0, 6.0, 12.0, 3.0),
        (8.8, 12.0, 11.0, 14.2),
        (11.0, 14.2, 15.4, 9.8),
    ]);
}

pub fn info(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let s = Stroke::new(sw(size), color);
    painter.circle_stroke(p24(center, size, 12.0, 12.0), size * 10.0 / 24.0, s);
    segs(painter, center, size, color, &[(12.0, 11.0, 12.0, 17.0)]);
    painter.circle_filled(p24(center, size, 12.0, 7.8), size * 0.065, color);
}

pub fn sun(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let s = Stroke::new(sw(size), color);
    painter.circle_stroke(p24(center, size, 12.0, 12.0), size * 4.0 / 24.0, s);
    segs(painter, center, size, color, &[
        (12.0, 2.0, 12.0, 4.5),
        (12.0, 19.5, 12.0, 22.0),
        (2.0, 12.0, 4.5, 12.0),
        (19.5, 12.0, 22.0, 12.0),
        (4.9, 4.9, 6.7, 6.7),
        (17.3, 17.3, 19.1, 19.1),
        (4.9, 19.1, 6.7, 17.3),
        (17.3, 6.7, 19.1, 4.9),
    ]);
}

pub fn moon(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let s = Stroke::new(sw(size), color);
    let r = size * 8.5 / 24.0;
    let mut prev: Option<Pos2> = None;
    for i in 0..=26 {
        let a = 0.65 + 1.85 * (i as f32 / 26.0);
        let pos = Pos2::new(center.x - size * 0.06 + r * a.cos(), center.y + r * a.sin());
        if let Some(pp) = prev {
            painter.line_segment([pp, pos], s);
        }
        prev = Some(pos);
    }
    // 内侧弧
    prev = None;
    for i in 0..=20 {
        let a = 5.25 - 1.9 * (i as f32 / 20.0);
        let pos = Pos2::new(center.x + size * 0.14 + r * 0.82 * a.cos(), center.y + r * 0.82 * a.sin());
        if let Some(pp) = prev {
            painter.line_segment([pp, pos], s);
        }
        prev = Some(pos);
    }
}

pub fn refresh(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let s = Stroke::new(sw(size), color);
    let r = size * 8.0 / 24.0;
    let start = -0.35f32 * std::f32::consts::PI;
    let end = 1.35f32 * std::f32::consts::PI;
    let mut prev: Option<Pos2> = None;
    for i in 0..=26 {
        let a = start + (end - start) * i as f32 / 26.0;
        let pos = Pos2::new(center.x + r * a.cos(), center.y + r * a.sin());
        if let Some(pp) = prev {
            painter.line_segment([pp, pos], s);
        }
        prev = Some(pos);
    }
    let tip = Pos2::new(center.x + r * end.cos(), center.y + r * end.sin());
    let a1 = Pos2::new(center.x + r * (end - 0.5).cos(), center.y + r * (end - 0.5).sin());
    let a2 = Pos2::new(center.x + r * (end + 0.5).cos(), center.y + r * (end + 0.5).sin());
    painter.line_segment([tip, a1], s);
    painter.line_segment([tip, a2], s);
}

pub fn trash(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    segs(painter, center, size, color, &[
        (4.0, 7.0, 20.0, 7.0),
        (9.0, 7.0, 10.0, 4.0),
        (10.0, 4.0, 14.0, 4.0),
        (14.0, 4.0, 15.0, 7.0),
        (6.0, 7.0, 7.0, 20.0),
        (7.0, 20.0, 17.0, 20.0),
        (17.0, 20.0, 18.0, 7.0),
        (10.0, 11.0, 10.0, 16.0),
        (14.0, 11.0, 14.0, 16.0),
    ]);
}

pub fn edit(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    segs(painter, center, size, color, &[
        (16.0, 3.0, 21.0, 8.0),
        (21.0, 8.0, 8.0, 21.0),
        (8.0, 21.0, 3.0, 21.0),
        (3.0, 21.0, 3.0, 16.0),
        (3.0, 16.0, 16.0, 3.0),
        (13.0, 6.0, 18.0, 11.0),
    ]);
}

pub fn save(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    segs(painter, center, size, color, &[
        (5.0, 3.0, 17.0, 3.0),
        (17.0, 3.0, 21.0, 7.0),
        (21.0, 7.0, 21.0, 21.0),
        (21.0, 21.0, 3.0, 21.0),
        (3.0, 21.0, 3.0, 3.0),
        (3.0, 3.0, 5.0, 3.0),
        (7.0, 3.0, 7.0, 8.0),
        (7.0, 8.0, 15.0, 8.0),
        (15.0, 8.0, 15.0, 3.0),
        (7.0, 13.0, 17.0, 13.0),
        (17.0, 13.0, 17.0, 21.0),
    ]);
}

pub fn download(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    segs(painter, center, size, color, &[
        (12.0, 3.0, 12.0, 15.0),
        (7.0, 10.0, 12.0, 15.0),
        (12.0, 15.0, 17.0, 10.0),
        (4.0, 17.0, 4.0, 21.0),
        (4.0, 21.0, 20.0, 21.0),
        (20.0, 21.0, 20.0, 17.0),
    ]);
}

pub fn upload(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    segs(painter, center, size, color, &[
        (12.0, 15.0, 12.0, 3.0),
        (7.0, 8.0, 12.0, 3.0),
        (12.0, 3.0, 17.0, 8.0),
        (4.0, 17.0, 4.0, 21.0),
        (4.0, 21.0, 20.0, 21.0),
        (20.0, 21.0, 20.0, 17.0),
    ]);
}

pub fn link(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let s = Stroke::new(sw(size), color);
    painter.circle_stroke(p24(center, size, 8.0, 16.0), size * 3.2 / 24.0, s);
    painter.circle_stroke(p24(center, size, 16.0, 8.0), size * 3.2 / 24.0, s);
    segs(painter, center, size, color, &[(10.5, 13.5, 13.5, 10.5)]);
}

pub fn clock(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let s = Stroke::new(sw(size), color);
    painter.circle_stroke(p24(center, size, 12.0, 12.0), size * 9.5 / 24.0, s);
    segs(painter, center, size, color, &[(12.0, 7.0, 12.0, 12.0), (12.0, 12.0, 16.0, 14.0)]);
}

pub fn message(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    segs(painter, center, size, color, &[
        (4.0, 4.0, 20.0, 4.0),
        (20.0, 4.0, 20.0, 16.0),
        (20.0, 16.0, 9.0, 16.0),
        (9.0, 16.0, 4.0, 21.0),
        (4.0, 21.0, 4.0, 4.0),
    ]);
}

pub fn stop(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let r = Rect::from_center_size(center, Vec2::splat(size * 0.36));
    painter.rect_filled(r, size * 0.06, color);
}

pub fn sparkles(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    segs(painter, center, size, color, &[
        (12.0, 3.0, 12.0, 9.0),
        (9.0, 6.0, 15.0, 6.0),
        (18.0, 13.0, 18.0, 18.0),
        (15.5, 15.5, 20.5, 15.5),
        (6.0, 14.0, 6.0, 18.0),
        (4.0, 16.0, 8.0, 16.0),
    ]);
}

pub fn eye(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let s = Stroke::new(sw(size), color);
    let r = size * 9.5 / 24.0;
    // 眼轮廓（两段弧）
    for (a0, a1) in [(0.0f32, 1.0f32), (1.0, 2.0)] {
        let mut prev: Option<Pos2> = None;
        for i in 0..=12 {
            let t = (a0 + (a1 - a0) * i as f32 / 12.0 - 0.5) * 2.0;
            let x = t.sin() * r;
            let y = if a0 == 0.0 { -t.cos() * r * 0.55 } else { t.cos() * r * 0.55 };
            let pos = Pos2::new(center.x + x, center.y + y);
            if let Some(pp) = prev {
                painter.line_segment([pp, pos], s);
            }
            prev = Some(pos);
        }
    }
    painter.circle_stroke(center, size * 3.2 / 24.0, s);
}

pub fn eye_off(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    eye(painter, center, size, color);
    segs(painter, center, size, color, &[(4.0, 4.0, 20.0, 20.0)]);
}

pub fn list(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    segs(painter, center, size, color, &[
        (8.0, 6.0, 21.0, 6.0),
        (8.0, 12.0, 21.0, 12.0),
        (8.0, 18.0, 21.0, 18.0),
        (3.5, 6.0, 4.0, 6.0),
        (3.5, 12.0, 4.0, 12.0),
        (3.5, 18.0, 4.0, 18.0),
    ]);
}

pub fn play(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let pts = vec![
        p24(center, size, 7.0, 4.0),
        p24(center, size, 20.0, 12.0),
        p24(center, size, 7.0, 20.0),
    ];
    painter.add(eframe::egui::Shape::convex_polygon(pts, color, Stroke::NONE));
}

pub fn external(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    segs(painter, center, size, color, &[
        (13.0, 4.0, 20.0, 4.0),
        (20.0, 4.0, 20.0, 11.0),
        (20.0, 4.0, 10.0, 14.0),
        (19.0, 13.0, 19.0, 20.0),
        (19.0, 20.0, 4.0, 20.0),
        (4.0, 20.0, 4.0, 5.0),
        (4.0, 5.0, 11.0, 5.0),
    ]);
}

pub fn book(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    segs(painter, center, size, color, &[
        (4.0, 4.0, 11.0, 6.0),
        (11.0, 6.0, 11.0, 20.0),
        (11.0, 20.0, 4.0, 19.0),
        (4.0, 19.0, 4.0, 4.0),
        (20.0, 4.0, 13.0, 6.0),
        (13.0, 6.0, 13.0, 20.0),
        (13.0, 20.0, 20.0, 19.0),
        (20.0, 19.0, 20.0, 4.0),
    ]);
}

pub fn backspace(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    segs(painter, center, size, color, &[
        (8.0, 6.0, 21.0, 6.0),
        (21.0, 6.0, 21.0, 18.0),
        (21.0, 18.0, 8.0, 18.0),
        (8.0, 18.0, 3.0, 12.0),
        (3.0, 12.0, 8.0, 6.0),
        (11.0, 9.5, 17.0, 14.5),
        (17.0, 9.5, 11.0, 14.5),
    ]);
}

pub fn arrow_right(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    segs(painter, center, size, color, &[
        (5.0, 12.0, 19.0, 12.0),
        (19.0, 12.0, 12.0, 5.0),
        (19.0, 12.0, 12.0, 19.0),
    ]);
}
