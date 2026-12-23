//! 液态玻璃背景：主题光斑 + 银河斜带 + 闪烁星空 + 流星雨 + 底部蒙版。
//! 参数对齐原 Kotlin `LiquidBackdrop`（`core/ui/LiquidGlass.kt:128-302`）。

use eframe::egui::{self, Color32, Painter, Pos2, Rect, Shape, Stroke, Vec2};
use crate::gfx;
use crate::theme::{with_alpha, Palette};

pub struct StarSpec {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub phase: f32,
    pub twinkle_speed: f32,
    pub base_alpha: f32,
    pub bright: bool,
}

pub struct MeteorSpec {
    pub period: f32,
    pub offset: f32,
    pub start_x: f32,
    pub start_y: f32,
    pub angle_deg: f32,
    pub tail_ratio: f32,
    pub duration: f32,
}

pub struct BackdropSpecs {
    pub size: Vec2,
    pub stars: Vec<StarSpec>,
    pub meteors: Vec<MeteorSpec>,
}

/// 固定种子的确定性伪随机（保证星位不随帧跳动）。
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Self(seed | 1)
    }
    fn next_u32(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        (x.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 32) as u32
    }
    fn next_f32(&mut self) -> f32 {
        (self.next_u32() as f64 / 4_294_967_296.0) as f32
    }
}

/// 星/流星数量预算（按屏幕面积分档，与 Kotlin `starMeteorBudget` 一致）。
fn budget(w: f32, h: f32) -> (usize, usize) {
    let area = w * h;
    if area < 360.0 * 640.0 {
        (64, 2)
    } else if area < 400.0 * 800.0 {
        (84, 3)
    } else if area < 600.0 * 1000.0 {
        (120, 5)
    } else if area < 840.0 * 1200.0 {
        (150, 6)
    } else {
        (180, 8)
    }
}

pub fn generate(width: f32, height: f32) -> BackdropSpecs {
    let (star_count, meteor_count) = budget(width, height);

    let mut rng = Rng::new(0x5A41_C0DE);
    let stars = (0..star_count)
        .map(|_| {
            let bright = rng.next_f32() < 0.16;
            let radius = if bright {
                1.3 + rng.next_f32() * 0.9
            } else {
                0.5 + rng.next_f32() * 0.8
            };
            let phase = rng.next_f32() * 6.2831853;
            let twinkle_speed = 0.6 + rng.next_f32() * 2.2;
            let base_alpha = if bright {
                0.75 + rng.next_f32() * 0.25
            } else {
                0.28 + rng.next_f32() * 0.5
            };
            StarSpec {
                x: rng.next_f32(),
                y: rng.next_f32(),
                radius,
                phase,
                twinkle_speed,
                base_alpha,
                bright,
            }
        })
        .collect();

    let mut rng = Rng::new(0x7069_6B69);
    let meteors = (0..meteor_count)
        .map(|i| {
            let i = i as f32;
            let period = 5.5 + i * 1.9 + rng.next_f32() * 2.2;
            let offset = i * 1.7 + rng.next_f32() * 2.4;
            let start_x = -0.12 + rng.next_f32() * 0.95;
            let start_y = -0.18 + rng.next_f32() * 0.55;
            let angle_deg = 22.0 + rng.next_f32() * 34.0;
            let tail_ratio = 0.09 + rng.next_f32() * 0.06;
            let duration = 0.9 + rng.next_f32() * 0.6;
            MeteorSpec {
                period,
                offset,
                start_x,
                start_y,
                angle_deg,
                tail_ratio,
                duration,
            }
        })
        .collect();

    BackdropSpecs {
        size: Vec2::new(width, height),
        stars,
        meteors,
    }
}

/// 银河/星云斜带：沿 (0,0)→(w,h) 的线性渐变（mesh 网格采样）。
fn draw_galaxy_band(painter: &Painter, rect: Rect, p: &Palette) {
    let (c1, c2) = if p.dark {
        (with_alpha(p.secondary, 0.075), with_alpha(p.primary, 0.055))
    } else {
        (with_alpha(p.primary, 0.045), with_alpha(p.secondary, 0.035))
    };
    let stops = [
        (0.0f32, Color32::TRANSPARENT),
        (0.33, c1),
        (0.66, c2),
        (1.0, Color32::TRANSPARENT),
    ];
    const N: usize = 12;
    let w = rect.width();
    let h = rect.height();
    let denom = w * w + h * h;
    if denom <= 0.0 {
        return;
    }
    let mut mesh = egui::Mesh::default();
    for iy in 0..=N {
        for ix in 0..=N {
            let fx = ix as f32 / N as f32;
            let fy = iy as f32 / N as f32;
            let pos = Pos2::new(rect.left() + fx * w, rect.top() + fy * h);
            let t = (fx * w * w + fy * h * h) / denom;
            mesh.colored_vertex(pos, gfx::sample(&stops, t));
        }
    }
    let row = (N + 1) as u32;
    for iy in 0..N as u32 {
        for ix in 0..N as u32 {
            let a = iy * row + ix;
            let b = a + 1;
            let c = a + row;
            let d = c + 1;
            mesh.add_triangle(a, b, c);
            mesh.add_triangle(c, b, d);
        }
    }
    painter.add(Shape::mesh(mesh));
}

pub fn paint(painter: &Painter, rect: Rect, t: f32, p: &Palette, specs: &BackdropSpecs) {
    let w = rect.width();
    let h = rect.height();
    let o = rect.min;

    painter.rect_filled(rect, 0.0, p.background);

    // ── 1. 液态主题光斑 ──
    let phase = (((t * 0.055).sin() + 1.0) * 0.5).clamp(0.0, 1.0);
    let drift = (phase * std::f32::consts::PI).sin();
    let alpha_boost = if p.dark { 0.85 } else { 1.0 };

    gfx::radial_blob(
        painter,
        Pos2::new(o.x + w * (0.12 + 0.10 * drift), o.y + h * (0.10 + 0.06 * phase)),
        w * 0.62,
        p.primary,
        0.14 * alpha_boost,
    );
    gfx::radial_blob(
        painter,
        Pos2::new(o.x + w * (0.92 - 0.10 * drift), o.y + h * (0.30 + 0.10 * phase)),
        w * 0.58,
        p.secondary,
        0.11 * alpha_boost,
    );
    gfx::radial_blob(
        painter,
        Pos2::new(o.x + w * (0.48 + 0.16 * drift), o.y + h * (0.94 - 0.08 * phase)),
        w * 0.72,
        p.tertiary,
        0.09 * alpha_boost,
    );
    gfx::radial_blob(
        painter,
        Pos2::new(o.x + w * 0.55, o.y + h * 0.02),
        w * 0.50,
        Color32::WHITE,
        if p.dark { 0.04 } else { 0.25 },
    );

    // ── 2. 银河/星云斜带 ──
    draw_galaxy_band(painter, rect, p);

    // ── 3. 闪烁星空 ──
    let star_base = if p.dark {
        Color32::WHITE
    } else {
        Color32::from_rgb(0x2B, 0x4C, 0x8C)
    };
    let star_accent = if p.dark { p.secondary } else { p.primary };
    for s in &specs.stars {
        let twinkle = 0.55 + 0.45 * (t * s.twinkle_speed + s.phase).sin();
        let alpha = (s.base_alpha * twinkle * if p.dark { 1.0 } else { 0.35 }).clamp(0.0, 1.0);
        if alpha <= 0.01 {
            continue;
        }
        let center = Pos2::new(o.x + s.x * w, o.y + s.y * h);
        let col = if s.bright { star_accent } else { star_base };
        painter.circle_filled(center, s.radius, with_alpha(col, alpha));
        if s.bright && p.dark {
            let arm = s.radius * 2.8;
            let stroke = s.radius * 0.5;
            let c = with_alpha(col, alpha * 0.55);
            painter.line_segment(
                [Pos2::new(center.x - arm, center.y), Pos2::new(center.x + arm, center.y)],
                Stroke::new(stroke, c),
            );
            painter.line_segment(
                [Pos2::new(center.x, center.y - arm), Pos2::new(center.x, center.y + arm)],
                Stroke::new(stroke, c),
            );
            painter.circle_filled(center, s.radius * 1.8, with_alpha(Color32::WHITE, alpha * 0.35));
        }
    }

    // ── 4. 流星雨 ──
    let tail_col = p.primary;
    let head_col = if p.dark { Color32::WHITE } else { p.primary };
    for m in &specs.meteors {
        let raw = (t + m.offset) / m.period;
        let cycle_pos = raw - raw.floor();
        let active = m.duration / m.period;
        if cycle_pos > active {
            continue;
        }
        let u = (cycle_pos / active).clamp(0.0, 1.0);
        let fade = (u * std::f32::consts::PI).sin().clamp(0.0, 1.0);
        if fade <= 0.02 {
            continue;
        }
        let ang = m.angle_deg.to_radians();
        let dir = Vec2::new(ang.cos(), ang.sin());
        let travel = (w + h) * 0.85;
        let start = Pos2::new(o.x + m.start_x * w, o.y + m.start_y * h);
        let head = start + dir * (travel * u);
        let tail_len = w * m.tail_ratio;
        let tail = head - dir * tail_len;
        let tail_alpha = (if p.dark { 0.80 } else { 0.52 }) * fade;

        // 拖尾渐变（4 色标 3 段）
        let stroke_w = if p.dark { 2.4 } else { 1.8 };
        let perp = Vec2::new(-dir.y, dir.x) * (stroke_w * 0.5);
        let stops = [
            (0.0f32, Color32::TRANSPARENT),
            (0.35, with_alpha(tail_col, tail_alpha * 0.35)),
            (0.85, with_alpha(tail_col, tail_alpha * 0.85)),
            (1.0, with_alpha(head_col, tail_alpha)),
        ];
        for i in 0..3 {
            let (t0, c0) = stops[i];
            let (t1, c1) = stops[i + 1];
            let p0 = tail + dir * (tail_len * t0);
            let p1 = tail + dir * (tail_len * t1);
            let mut mesh = egui::Mesh::default();
            mesh.colored_vertex(p0 + perp, c0);
            mesh.colored_vertex(p0 - perp, c0);
            mesh.colored_vertex(p1 + perp, c1);
            mesh.colored_vertex(p1 - perp, c1);
            mesh.add_triangle(0, 1, 2);
            mesh.add_triangle(2, 1, 3);
            painter.add(Shape::mesh(mesh));
        }

        // 头部光晕与亮核
        painter.circle_filled(head, 7.0, with_alpha(tail_col, tail_alpha * 0.30));
        painter.circle_filled(head, 2.4, with_alpha(head_col, tail_alpha * 0.85));
        painter.circle_filled(head, 1.2, with_alpha(Color32::WHITE, tail_alpha * 0.95));
    }

    // ── 5. 底部渐变蒙版（110dp，顶部透明 → 底部 surface α0.80） ──
    let scrim_h = 110.0f32.min(h);
    let scrim = Rect::from_min_max(
        Pos2::new(o.x, rect.bottom() - scrim_h),
        Pos2::new(rect.right(), rect.bottom()),
    );
    gfx::quad_v(painter, scrim, Color32::TRANSPARENT, with_alpha(p.surface, 0.80));
}
