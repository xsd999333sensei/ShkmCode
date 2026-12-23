//! 思考态动画几何与时序参数（`ThinkingOrb` 流星 / 档位流速光带 / 跳动三点）。
//!
//! 迁移自 Kotlin：
//! - `StatusBubbles.kt` 的 `ThinkingOrb`（1150ms / speed，拖尾 58%）
//! - `ChatModelSheet.kt` 的 `effortFlowTrack`（1600ms / speed，带宽 55%，峰值 alpha 0.85，16 采样点）
//! - `StatusBubbles.kt` 的 `TypingDots`（900ms 周期，180ms 上跳 5px，错峰 150ms）

use crate::reasoning::ReasoningEffort;

// ── 思考态「流星」ThinkingOrb ─────────────────────────────────────

/// 轨道宽度相对 `size` 的倍率。
pub const METEOR_TRACK_WIDTH_FACTOR: f32 = 2.6;
/// 轨道高度相对 `size` 的倍率。
pub const METEOR_TRACK_HEIGHT_FACTOR: f32 = 0.78;
/// 流星拖尾占轨道宽度的比例。
pub const METEOR_TAIL_FACTOR: f32 = 0.58;
/// 流星划过基准时长（ms）：实际 = 1150 / speed。
pub const METEOR_BASE_DURATION_MS: f32 = 1150.0;
/// 流星动画速度下限（ms）。
pub const METEOR_MIN_DURATION_MS: f32 = 140.0;

/// 流星划过一周期的时长（ms），随思考档位加速。
pub fn meteor_duration_ms(effort: ReasoningEffort) -> f32 {
    (METEOR_BASE_DURATION_MS / effort.speed_factor().max(0.2)).max(METEOR_MIN_DURATION_MS)
}

/// 流星头部相对轨道左缘的 x 坐标（像素，轨道宽 w / 高 h）。
///
/// 与 Kotlin 版一致：`-tailLen + progress * (w + tailLen + h)`，
/// 向左多冲出 tailLen、向右多跑出 h（头点半径），两端各留一段空白。
pub fn meteor_head_x(progress: f32, track_w: f32, track_h: f32) -> f32 {
    let tail_len = track_w * METEOR_TAIL_FACTOR;
    -tail_len + progress * (track_w + tail_len + track_h)
}

/// 流星拖尾的可见起点 x（被轨道左缘裁剪，`>= 0`）。
pub fn meteor_tail_start_x(head_x: f32, track_w: f32) -> f32 {
    let tail_len = track_w * METEOR_TAIL_FACTOR;
    let tail_start = (head_x - tail_len).max(-tail_len);
    tail_start.max(0.0)
}

/// 流星头部被轨道右缘裁剪后的 x（`<= track_w`）。
pub fn meteor_clamped_head_x(head_x: f32, track_w: f32) -> f32 {
    head_x.min(track_w)
}

// ── 档位流速光带 effortFlowTrack ─────────────────────────────────

/// 档位流速光带基准周期（ms）。
pub const EFFORT_FLOW_PERIOD_MS: u32 = 1600;
/// 档位流速光带周期下限（ms）。
pub const EFFORT_FLOW_MIN_PERIOD_MS: u32 = 120;
/// 光带宽度占内容宽度的比例。
pub const EFFORT_FLOW_BAND_RATIO: f32 = 0.55;
/// 光带峰值不透明度。
pub const EFFORT_FLOW_PEAK_ALPHA: f32 = 0.85;
/// 静态底轨不透明度。
pub const EFFORT_FLOW_BASE_ALPHA: f32 = 0.12;
/// 光带渐变采样点数。
pub const EFFORT_FLOW_SAMPLES: usize = 16;
/// 轨道高度（dp）。
pub const EFFORT_FLOW_TRACK_HEIGHT_DP: f32 = 2.5;

/// 档位流速光带的有效周期（ms）：`1600 / speed`，下限 120ms。
pub fn effort_flow_period_ms(effort: ReasoningEffort) -> u32 {
    ((EFFORT_FLOW_PERIOD_MS as f32 / effort.speed_factor().max(0.2)) as u32)
        .max(EFFORT_FLOW_MIN_PERIOD_MS)
}

/// 光带中心 x：`-band + progress * (width + 2 * band)`（从左侧外扫到右侧外）。
pub fn effort_flow_band_center_x(progress: f32, width: f32, band: f32) -> f32 {
    -band + progress * (width + 2.0 * band)
}

// ── 跳动三点 TypingDots ─────────────────────────────────────────

/// 三点跳动一个周期的时长（秒）。
pub const DOTS_PERIOD_SECS: f32 = 0.9;
/// 相邻两点的启动错峰（秒）。
pub const DOTS_STAGGER_SECS: f32 = 0.15;
/// 上跳高度（逻辑像素/密度独立单位）。
pub const DOTS_LIFT: f32 = 5.0;

/// 第 `index` 个点在时刻 `t`（秒）相对静止位置的竖直偏移（负值向上）。
///
/// 关键帧：0 → 0，180ms → -5，360ms → 0，900ms → 0；每点再按 150ms 错峰启动。
pub fn typing_dot_offset_y(t: f32, index: usize) -> f32 {
    let elapsed = (t - index as f32 * DOTS_STAGGER_SECS).rem_euclid(DOTS_PERIOD_SECS);
    if elapsed < 0.18 {
        -DOTS_LIFT * (elapsed / 0.18)
    } else if elapsed < 0.36 {
        -DOTS_LIFT * (1.0 - (elapsed - 0.18) / 0.18)
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn meteor_duration_scales_with_effort() {
        // NONE 0.55× → 1150/0.55 ≈ 2090.9ms；MAX 3.4× → 1150/3.4 ≈ 338.2ms
        let slow = meteor_duration_ms(ReasoningEffort::None);
        let fast = meteor_duration_ms(ReasoningEffort::Max);
        assert!((slow - 1150.0 / 0.55).abs() < 0.01);
        assert!((fast - 1150.0 / 3.4).abs() < 0.01);
        assert!(fast < slow);
        // 下限保护
        assert_eq!(METEOR_MIN_DURATION_MS, 140.0);
    }

    #[test]
    fn meteor_head_sweeps_full_track() {
        let w = 39.0;
        let h = 11.7;
        let tail = w * METEOR_TAIL_FACTOR;
        // progress 0: head 在 -tail
        assert!((meteor_head_x(0.0, w, h) + tail).abs() < 1e-4);
        // progress 1: head 在 w + h
        assert!((meteor_head_x(1.0, w, h) - (w + h)).abs() < 1e-4);
        // 两端裁剪
        assert_eq!(meteor_tail_start_x(-tail + 0.5, w), 0.0);
        assert_eq!(meteor_clamped_head_x(w + 5.0, w), w);
    }

    #[test]
    fn effort_flow_period_speeds_up_and_clamps() {
        assert_eq!(effort_flow_period_ms(ReasoningEffort::Low), 1600);
        assert_eq!(effort_flow_period_ms(ReasoningEffort::High), 842);
        assert_eq!(effort_flow_period_ms(ReasoningEffort::Max), 470);
        assert_eq!(effort_flow_period_ms(ReasoningEffort::None), 2909);
        assert!(effort_flow_period_ms(ReasoningEffort::Max) < effort_flow_period_ms(ReasoningEffort::Low));
    }

    #[test]
    fn effort_flow_center_sweeps_from_outside_left_to_outside_right() {
        let width = 300.0;
        let band = width * EFFORT_FLOW_BAND_RATIO;
        assert!((effort_flow_band_center_x(0.0, width, band) + band).abs() < 1e-4);
        assert!((effort_flow_band_center_x(1.0, width, band) - (width + band)).abs() < 1e-4);
        assert!((effort_flow_band_center_x(0.5, width, band) - width * 0.5).abs() < 1e-4);
    }

    #[test]
    fn typing_dot_keyframes_and_stagger() {
        // 点 0 在 0 → 0，180ms 峰值 -5，360ms 回 0，之后静止
        assert!(typing_dot_offset_y(0.0, 0).abs() < 1e-6);
        assert!((typing_dot_offset_y(0.18, 0) + 5.0).abs() < 1e-6);
        assert!(typing_dot_offset_y(0.36, 0).abs() < 1e-6);
        assert!(typing_dot_offset_y(0.7, 0).abs() < 1e-6);
        // 错峰：点 1 在 t=0.15 时才到起始 0，点 2 在 t=0.30 时才到起始 0
        assert!(typing_dot_offset_y(0.15, 1).abs() < 1e-6);
        assert!(typing_dot_offset_y(0.30, 2).abs() < 1e-6);
    }
}
