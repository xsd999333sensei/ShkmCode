//! Codex 官方 `shimmer.rs` 的钟形微光曲线与思考态参数。
//!
//! 来源：openai/codex `codex-rs/tui/src/shimmer.rs`
//! `let t = if dist <= band_half_width { 0.5 * (1.0 + (PI * dist / band_half_width).cos()) } else { 0.0 }`。
//! 参数取自此前对 ShkmCode Kotlin 版的修改（`StatusBubbles.kt` 重构后的常量与测试）。

use std::f32::consts::PI;

/// 微光扫过周期（ms）。对齐 Codex 的 2.0s 量级，移动端取 1600ms 保证一次响应内能扫完。
pub const SHIMMER_PERIOD_MS: u32 = 1600;

/// 实际周期下限（ms）：再快的档位也不会快到看不清。
pub const SHIMMER_MIN_PERIOD_MS: u32 = 180;

/// 微光带宽度占内容宽度的比例。
pub const SHIMMER_BAND_RATIO: f32 = 0.65;

/// 微光带渐变的采样点数。
pub const SHIMMER_SAMPLES: usize = 16;

/// 微光峰值不透明度（可见度与浅色主题可读性的折中）。
pub const SHIMMER_PEAK_ALPHA: f32 = 0.72;

/// Codex `shimmer.rs` 的钟形微光强度：`0.5 * (1 + cos(PI * d))`。
///
/// `d` 是到光带中心的归一化距离：`0`（光带中心）→ `1.0`（最亮）；
/// `|d| >= 1`（光带边缘及以外）→ `0.0`。
pub fn shimmer_intensity(d: f32) -> f32 {
    if d <= -1.0 || d >= 1.0 {
        return 0.0;
    }
    (0.5 * (1.0 + (PI * d).cos())).clamp(0.0, 1.0)
}

/// 按 [SHIMMER_SAMPLES] 个点均匀采样光带渐变的不透明度（中心最亮、两端为 0）。
pub fn shimmer_alpha_samples() -> [f32; SHIMMER_SAMPLES] {
    let mut out = [0.0f32; SHIMMER_SAMPLES];
    let denom = (SHIMMER_SAMPLES - 1) as f32;
    for (i, slot) in out.iter_mut().enumerate() {
        let d = i as f32 / denom * 2.0 - 1.0;
        *slot = SHIMMER_PEAK_ALPHA * shimmer_intensity(d);
    }
    out
}

/// 档位速度倍率下的有效微光周期（ms）：`period / speed`，下限 [SHIMMER_MIN_PERIOD_MS]。
pub fn effective_shimmer_period_ms(period_ms: u32, speed: f32) -> u32 {
    ((period_ms as f32 / speed.max(0.2)) as u32).max(SHIMMER_MIN_PERIOD_MS)
}

/// 文本行内某字符（归一化位置 `frac ∈ [0,1]`）在当前扫过进度 `progress ∈ [0,1)` 下的
/// 微光不透明度（与 Kotlin 版 `rippleHighlight` 相同几何：带全宽 `bandRatio`，
/// 中心从 `-bandRatio` 扫到 `1 + bandRatio`）。
pub fn shimmer_char_alpha(frac: f32, progress: f32) -> f32 {
    let band = SHIMMER_BAND_RATIO;
    let center = -band + progress * (1.0 + 2.0 * band);
    let half = band * 0.5;
    let d = (frac - center) / half;
    SHIMMER_PEAK_ALPHA * shimmer_intensity(d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn center_is_peak_brightness() {
        assert!((shimmer_intensity(0.0) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn edges_and_beyond_are_zero() {
        assert_eq!(shimmer_intensity(-1.0), 0.0);
        assert_eq!(shimmer_intensity(1.0), 0.0);
        assert_eq!(shimmer_intensity(-1.5), 0.0);
        assert_eq!(shimmer_intensity(2.0), 0.0);
    }

    #[test]
    fn symmetric_around_center() {
        for d in [0.1, 0.25, 0.5, 0.75, 0.9] {
            assert!((shimmer_intensity(d) - shimmer_intensity(-d)).abs() < 1e-6);
        }
    }

    #[test]
    fn monotonically_decreases_from_center() {
        let mut prev = shimmer_intensity(0.0);
        for i in 1..=20 {
            let cur = shimmer_intensity(i as f32 / 20.0);
            assert!(cur <= prev + 1e-6, "intensity must decrease at d={}", i as f32 / 20.0);
            prev = cur;
        }
    }

    #[test]
    fn quarter_distance_is_half_brightness() {
        assert!((shimmer_intensity(0.5) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn samples_peak_in_middle_and_zero_edges() {
        let samples = shimmer_alpha_samples();
        assert_eq!(SHIMMER_SAMPLES, 16);
        assert!((samples[0]).abs() < 1e-6);
        assert!((samples[SHIMMER_SAMPLES - 1]).abs() < 1e-6);
        let mid_lo = samples[SHIMMER_SAMPLES / 2 - 1];
        let mid_hi = samples[SHIMMER_SAMPLES / 2];
        let max = samples.iter().cloned().fold(0.0f32, f32::max);
        assert!((max - SHIMMER_PEAK_ALPHA).abs() < 0.03);
        assert!(mid_lo > 0.6 && mid_hi > 0.6);
    }

    #[test]
    fn effective_period_shrinks_with_speed_and_clamps() {
        assert_eq!(effective_shimmer_period_ms(1600, 1.0), 1600);
        assert_eq!(effective_shimmer_period_ms(1600, 3.4), 470);
        assert_eq!(effective_shimmer_period_ms(1600, 0.55), 2909);
        assert_eq!(effective_shimmer_period_ms(1600, 100.0), SHIMMER_MIN_PERIOD_MS);
    }

    #[test]
    fn char_alpha_zero_at_far_edges() {
        // 进度 0 → 光带中心在 -band；最右侧字符应已不受影响
        assert_eq!(shimmer_char_alpha(1.0, 0.0), 0.0);
        // 进度 1/2 时中心在 0.5，字符正中最亮
        assert!(shimmer_char_alpha(0.5, 0.5) > 0.7);
    }
}
