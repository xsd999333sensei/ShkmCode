//! Pi 主题配色种子（迁移自 Kotlin `AppThemePreset.DEFAULT`）。
//!
//! 26 个 Material 槽位与语义色都由这 10 个种子色推导；Rust 版 UI 直接使用这些种子色。

/// 一个 8 位 RGB 颜色（不依赖 egui 的核心色值）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const fn from_hex(hex: u32) -> Self {
        Self {
            r: ((hex >> 16) & 0xFF) as u8,
            g: ((hex >> 8) & 0xFF) as u8,
            b: (hex & 0xFF) as u8,
        }
    }
}

/// 一套主题的 10 个种子色（对应 Kotlin `AppThemeSeed`）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ThemeSeed {
    pub primary: Rgb,
    pub secondary: Rgb,
    pub tertiary: Rgb,
    pub background: Rgb,
    pub surface: Rgb,
    pub surface_variant: Rgb,
    pub on_surface: Rgb,
    pub on_surface_variant: Rgb,
    pub outline: Rgb,
    pub outline_variant: Rgb,
}

/// Pi 浅色主题种子。
pub const PI_LIGHT: ThemeSeed = ThemeSeed {
    primary: Rgb::from_hex(0xA63B92),
    secondary: Rgb::from_hex(0x2A63C9),
    tertiary: Rgb::from_hex(0x16A26F),
    background: Rgb::from_hex(0xFCFCFB),
    surface: Rgb::from_hex(0xFFFFFF),
    surface_variant: Rgb::from_hex(0xE8ECF5),
    on_surface: Rgb::from_hex(0x3F434E),
    on_surface_variant: Rgb::from_hex(0x6C7180),
    outline: Rgb::from_hex(0x5C79D8),
    outline_variant: Rgb::from_hex(0xD8DDE9),
};

/// Pi 深色主题种子（默认主题深色侧）。
pub const PI_DARK: ThemeSeed = ThemeSeed {
    primary: Rgb::from_hex(0xC08BE8),
    secondary: Rgb::from_hex(0x8FA9EC),
    tertiary: Rgb::from_hex(0x7CD8AC),
    background: Rgb::from_hex(0x0E0E10),
    surface: Rgb::from_hex(0x16161A),
    surface_variant: Rgb::from_hex(0x20242F),
    on_surface: Rgb::from_hex(0xE2E2E8),
    on_surface_variant: Rgb::from_hex(0x9B9DA9),
    outline: Rgb::from_hex(0x8C99DD),
    outline_variant: Rgb::from_hex(0x333743),
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rgb_from_hex_extracts_channels() {
        assert_eq!(Rgb::from_hex(0x0E0E10), Rgb { r: 0x0E, g: 0x0E, b: 0x10 });
        assert_eq!(Rgb::from_hex(0xC08BE8), Rgb { r: 0xC0, g: 0x8B, b: 0xE8 });
    }

    #[test]
    fn pi_dark_matches_kotlin_seed_colors() {
        // AppThemePreset.DEFAULT darkSeed: primary C08BE8 / background 0E0E10 / surface 16161A
        assert_eq!(PI_DARK.primary, Rgb::from_hex(0xC08BE8));
        assert_eq!(PI_DARK.secondary, Rgb::from_hex(0x8FA9EC));
        assert_eq!(PI_DARK.tertiary, Rgb::from_hex(0x7CD8AC));
        assert_eq!(PI_DARK.background, Rgb::from_hex(0x0E0E10));
        assert_eq!(PI_DARK.surface, Rgb::from_hex(0x16161A));
        assert_eq!(PI_DARK.on_surface, Rgb::from_hex(0xE2E2E8));
    }

    #[test]
    fn pi_light_matches_kotlin_seed_colors() {
        assert_eq!(PI_LIGHT.primary, Rgb::from_hex(0xA63B92));
        assert_eq!(PI_LIGHT.background, Rgb::from_hex(0xFCFCFB));
        assert_eq!(PI_LIGHT.surface, Rgb::from_hex(0xFFFFFF));
    }
}
