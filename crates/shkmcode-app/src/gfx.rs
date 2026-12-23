//! 通用绘制原语：竖直渐变 / 水平多色标渐变 / 径向光斑 / 颜色线性插值。

use eframe::egui::{self, Color32, Painter, Pos2, Rect, Shape, Vec2};
use crate::theme::with_alpha;

fn lerp_premul(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    let [ar, ag, ab, aa] = a.to_array();
    let [br, bg, bb, ba] = b.to_array();
    Color32::from_rgba_premultiplied(m(ar, br), m(ag, bg), m(ab, bb), m(aa, ba))
}

/// 按色标（位置, 颜色）线性插值采样颜色（预乘 alpha）。
pub fn sample(stops: &[(f32, Color32)], t: f32) -> Color32 {
    if stops.is_empty() {
        return Color32::TRANSPARENT;
    }
    if t <= stops[0].0 {
        return stops[0].1;
    }
    for w in stops.windows(2) {
        let (t0, c0) = w[0];
        let (t1, c1) = w[1];
        if t <= t1 {
            let f = if t1 > t0 { (t - t0) / (t1 - t0) } else { 0.0 };
            return lerp_premul(c0, c1, f);
        }
    }
    stops[stops.len() - 1].1
}

/// 竖直渐变矩形（上 → 下）。
pub fn quad_v(painter: &Painter, rect: Rect, top: Color32, bottom: Color32) {
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(rect.left_top(), top);
    mesh.colored_vertex(rect.right_top(), top);
    mesh.colored_vertex(rect.left_bottom(), bottom);
    mesh.colored_vertex(rect.right_bottom(), bottom);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(1, 3, 2);
    painter.add(Shape::mesh(mesh));
}

/// 水平多色标渐变矩形。
pub fn quad_h_stops(painter: &Painter, rect: Rect, stops: &[(f32, Color32)]) {
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    const COLS: usize = 24;
    let mut mesh = egui::Mesh::default();
    for i in 0..=COLS {
        let t = i as f32 / COLS as f32;
        let x = rect.left() + rect.width() * t;
        let c = sample(stops, t);
        mesh.colored_vertex(Pos2::new(x, rect.top()), c);
        mesh.colored_vertex(Pos2::new(x, rect.bottom()), c);
    }
    for i in 0..COLS {
        let a = (i * 2) as u32;
        let b = (i * 2 + 1) as u32;
        let c = ((i + 1) * 2) as u32;
        let d = ((i + 1) * 2 + 1) as u32;
        mesh.add_triangle(a, b, c);
        mesh.add_triangle(c, b, d);
    }
    painter.add(Shape::mesh(mesh));
}

/// 径向渐变光斑（中心色 → 55% 半径处 alpha×0.45 → 边缘透明），对应 Kotlin `drawLiquidBlob`。
pub fn radial_blob(painter: &Painter, center: Pos2, radius: f32, color: Color32, alpha: f32) {
    if radius <= 0.0 || alpha <= 0.0 {
        return;
    }
    const SEG: usize = 40;
    let inner_r = radius * 0.55;
    let c_center = with_alpha(color, alpha);
    let c_inner = with_alpha(color, alpha * 0.45);
    let c_edge = Color32::TRANSPARENT;
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(center, c_center);
    for i in 0..=SEG {
        let a = i as f32 / SEG as f32 * std::f32::consts::TAU;
        let dir = Vec2::new(a.cos(), a.sin());
        mesh.colored_vertex(center + dir * inner_r, c_inner);
        mesh.colored_vertex(center + dir * radius, c_edge);
    }
    for i in 0..SEG {
        let base = 1 + (i as u32) * 2;
        let in0 = base;
        let out0 = base + 1;
        let in1 = base + 2;
        let out1 = base + 3;
        mesh.add_triangle(0, in0, in1);
        mesh.add_triangle(in0, out0, in1);
        mesh.add_triangle(in1, out0, out1);
    }
    painter.add(Shape::mesh(mesh));
}

/// 液态玻璃条背景（顶栏 / 抽屉）：半透明竖向渐变 + 底部高光发丝线。
pub fn glass_bar(painter: &Painter, rect: Rect, p: &crate::theme::Palette, dense: bool) {
    let (top_a, bot_a) = match (dense, p.dark) {
        (true, true) => (0.86, 0.74),
        (true, false) => (0.92, 0.80),
        (false, true) => (0.72, 0.42),
        (false, false) => (0.82, 0.52),
    };
    quad_v(
        painter,
        rect,
        with_alpha(p.surface, top_a),
        with_alpha(p.surface, bot_a),
    );
    let line = Rect::from_min_size(Pos2::new(rect.left(), rect.bottom() - 1.5), Vec2::new(rect.width(), 1.5));
    let white = if p.dark { 0.25 } else { 0.85 };
    quad_h_stops(
        painter,
        line,
        &[
            (0.0, Color32::TRANSPARENT),
            (0.33, with_alpha(Color32::WHITE, white)),
            (0.66, with_alpha(p.primary, 0.30)),
            (1.0, Color32::TRANSPARENT),
        ],
    );
}

// ── 思考态流星（ThinkingOrb：拖尾渐变 + 头部光点） ──────────────

/// 在矩形轨道内画一颗带拖尾的流星：拖尾从透明 → primary → secondary，头部三层光点。
/// 关闭思考或关闭动画时退化为静态色点。
pub fn meteor_orb(
    painter: &Painter,
    rect: Rect,
    t: f32,
    effort: shkmcode_core::reasoning::ReasoningEffort,
    p: &crate::theme::Palette,
    animate: bool,
) {
    use shkmcode_core::thinking::{
        meteor_clamped_head_x, meteor_duration_ms, meteor_head_x, meteor_tail_start_x,
    };
    let w = rect.width();
    let h = rect.height();
    let cy = rect.center().y;
    if !animate || !effort.thinking() {
        painter.circle_filled(Pos2::new(rect.left() + h * 0.5, cy), h * 0.30, p.primary);
        return;
    }
    let duration = (meteor_duration_ms(effort) / 1000.0).max(0.14);
    let progress = (t % duration) / duration;
    let head_x = meteor_head_x(progress, w, h);
    let start_x = meteor_tail_start_x(head_x, w);
    let clamped_head = meteor_clamped_head_x(head_x, w);
    let stroke = h * 0.52;
    if clamped_head > start_x {
        let x0 = rect.left() + start_x;
        let x1 = rect.left() + clamped_head;
        let span = x1 - x0;
        let xa = x0 + span / 3.0;
        let xb = x0 + span * 2.0 / 3.0;
        let y0 = cy - stroke * 0.5;
        let y1 = cy + stroke * 0.5;
        let transparent = with_alpha(p.primary, 0.0);
        let soft = with_alpha(p.primary, 0.35);
        // 拖尾三段渐变
        fn quad(painter: &Painter, rect: Rect, left: Color32, right: Color32) {
            if rect.width() <= 0.0 || rect.height() <= 0.0 {
                return;
            }
            let mut mesh = egui::Mesh::default();
            mesh.colored_vertex(rect.left_top(), left);
            mesh.colored_vertex(rect.left_bottom(), left);
            mesh.colored_vertex(rect.right_top(), right);
            mesh.colored_vertex(rect.right_bottom(), right);
            mesh.add_triangle(0, 1, 2);
            mesh.add_triangle(2, 1, 3);
            painter.add(Shape::mesh(mesh));
        }
        quad(painter, Rect::from_min_max(Pos2::new(x0, y0), Pos2::new(xa, y1)), transparent, soft);
        quad(painter, Rect::from_min_max(Pos2::new(xa, y0), Pos2::new(xb, y1)), soft, p.primary);
        quad(painter, Rect::from_min_max(Pos2::new(xb, y0), Pos2::new(x1, y1)), p.primary, p.secondary);
    }
    if (0.0..=w).contains(&head_x) {
        let c = Pos2::new(rect.left() + head_x, cy);
        painter.circle_filled(c, h * 0.30, with_alpha(Color32::WHITE, 0.85));
        painter.circle_filled(c, h * 0.55, with_alpha(p.secondary, 0.45));
        painter.circle_filled(c, h * 0.22, Color32::WHITE);
    }
}
