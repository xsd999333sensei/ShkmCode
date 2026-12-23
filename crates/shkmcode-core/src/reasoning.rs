//! 思考档位（`ReasoningEffort`）。
//!
//! 迁移自 Kotlin `feature/agent/domain/model/ReasoningEffort.kt` 与
//! `presentation/component/StatusBubbles.kt` 的 `meteorSpeedFactor()`：
//! 档位越高，思考动画（微光扫过 / 流星划过 / 档位流速光带）流速越快。

/// 思考强度档位。`api_value` 与服务商接口的参数值一致
/// （OpenAI `reasoning_effort` / Gemini `thinkingLevel` / models.dev `reasoning_options`）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ReasoningEffort {
    None,
    Minimal,
    Low,
    Medium,
    High,
    XHigh,
    Max,
}

impl ReasoningEffort {
    /// 全部 7 档，按强度升序。
    pub const ALL: [Self; 7] = [
        Self::None,
        Self::Minimal,
        Self::Low,
        Self::Medium,
        Self::High,
        Self::XHigh,
        Self::Max,
    ];

    /// 透传给服务商的 apiValue。
    pub const fn api_value(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Minimal => "minimal",
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::XHigh => "xhigh",
            Self::Max => "max",
        }
    }

    /// 中文短名（对应 `res/values/strings.xml` 的 `chat_reasoning_effort_*`）。
    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::None => "不思考",
            Self::Minimal => "极低",
            Self::Low => "低",
            Self::Medium => "中",
            Self::High => "高",
            Self::XHigh => "极高",
            Self::Max => "最高",
        }
    }

    /// 短名（对应 `res/values-en/strings.xml`）。
    pub const fn label_en(self) -> &'static str {
        match self {
            Self::None => "Off",
            Self::Minimal => "Minimal",
            Self::Low => "Low",
            Self::Medium => "Medium",
            Self::High => "High",
            Self::XHigh => "XHigh",
            Self::Max => "Max",
        }
    }

    /// 由 apiValue 反查档位；无法识别（含 `"default"` 与 null）返回 `None`。
    pub fn from_api_value(value: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|e| e.api_value() == value)
    }

    /// 把 `reasoning_options` 里的 effort values（保持顺序）解析为可识别档位。
    pub fn from_values(values: &[String]) -> Vec<Self> {
        values.iter().filter_map(|v| Self::from_api_value(v)).collect()
    }

    /// 是否处于「思考中」——`None`（不思考）时思考动画的流光/流星都静止。
    pub const fn thinking(self) -> bool {
        !matches!(self, Self::None)
    }

    /// 思考档位 → 动画流速倍率（NONE 最慢，MAX 最快）。
    ///
    /// 与 Kotlin 版 `ReasoningEffort.meteorSpeedFactor()` 逐项一致：
    /// NONE 0.55 / MINIMAL 0.75 / LOW 1.0 / MEDIUM 1.4 / HIGH 1.9 / XHIGH 2.6 / MAX 3.4。
    pub const fn speed_factor(self) -> f32 {
        match self {
            Self::None => 0.55,
            Self::Minimal => 0.75,
            Self::Low => 1.0,
            Self::Medium => 1.4,
            Self::High => 1.9,
            Self::XHigh => 2.6,
            Self::Max => 3.4,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn api_value_round_trip() {
        for e in ReasoningEffort::ALL {
            assert_eq!(ReasoningEffort::from_api_value(e.api_value()), Some(e));
        }
        assert_eq!(ReasoningEffort::from_api_value("default"), None);
        assert_eq!(ReasoningEffort::from_api_value(""), None);
    }

    #[test]
    fn from_values_keeps_order_and_skips_unknown() {
        let vals: Vec<String> = ["low", "bogus", "high", "max"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(
            ReasoningEffort::from_values(&vals),
            vec![ReasoningEffort::Low, ReasoningEffort::High, ReasoningEffort::Max]
        );
    }

    #[test]
    fn speed_factor_matches_kotlin_meteor_speed_factor() {
        let expected = [
            (ReasoningEffort::None, 0.55f32),
            (ReasoningEffort::Minimal, 0.75),
            (ReasoningEffort::Low, 1.0),
            (ReasoningEffort::Medium, 1.4),
            (ReasoningEffort::High, 1.9),
            (ReasoningEffort::XHigh, 2.6),
            (ReasoningEffort::Max, 3.4),
        ];
        for (e, want) in expected {
            assert!((e.speed_factor() - want).abs() < 1e-6, "{e:?} speed mismatch");
        }
    }

    #[test]
    fn speed_factor_strictly_increasing() {
        for w in ReasoningEffort::ALL.windows(2) {
            assert!(w[1].speed_factor() > w[0].speed_factor(), "{:?} should be faster than {:?}", w[1], w[0]);
        }
    }

    #[test]
    fn thinking_is_false_only_for_none() {
        assert!(!ReasoningEffort::None.thinking());
        for e in ReasoningEffort::ALL.iter().skip(1) {
            assert!(e.thinking());
        }
    }
}
