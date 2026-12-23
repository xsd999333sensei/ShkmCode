//! Pi 主题调色板：由 `shkmcode-core::palette` 的种子色派生 UI 所需色值
//! （与 Kotlin `AIEditorTheme.kt` / `AppThemePreset.kt` 对齐）。

use eframe::egui::Color32;
use shkmcode_core::palette::{Rgb, ThemeSeed, PI_DARK, PI_LIGHT};

fn to_color(v: Rgb) -> Color32 {
    Color32::from_rgb(v.r, v.g, v.b)
}

pub fn with_alpha(c: Color32, a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(
        c.r(),
        c.g(),
        c.b(),
        (a.clamp(0.0, 1.0) * 255.0).round() as u8,
    )
}

/// sRGB 相对亮度（用于选择深/浅前景色）。
pub fn luminance(c: Color32) -> f32 {
    fn lin(v: u8) -> f32 {
        let s = v as f32 / 255.0;
        if s <= 0.03928 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    }
    0.2126 * lin(c.r()) + 0.7152 * lin(c.g()) + 0.0722 * lin(c.b())
}

/// 在给定底色上的前景色：底色较亮时用近黑，否则白（Compose `luminance >= 0.18`）。
pub fn on_color(bg: Color32) -> Color32 {
    if luminance(bg) >= 0.18 {
        Color32::from_rgb(10, 10, 14)
    } else {
        Color32::WHITE
    }
}

#[derive(Clone, Copy)]
#[allow(dead_code)]
pub struct Palette {
    pub dark: bool,
    pub primary: Color32,
    pub on_primary: Color32,
    pub secondary: Color32,
    pub tertiary: Color32,
    pub background: Color32,
    pub surface: Color32,
    pub surface_variant: Color32,
    pub on_surface: Color32,
    pub on_surface_variant: Color32,
    pub outline: Color32,
    pub outline_variant: Color32,
    pub primary_container: Color32,
    pub on_primary_container: Color32,
    pub secondary_container: Color32,
    pub on_secondary_container: Color32,
    pub subtle_text: Color32,
    pub icon_gray: Color32,
    pub error: Color32,
    pub success: Color32,
    pub warning: Color32,
}

impl Palette {
    pub fn new(dark: bool) -> Self {
        let seed: ThemeSeed = if dark { PI_DARK } else { PI_LIGHT };
        let primary = to_color(seed.primary);
        let (
            primary_container,
            on_primary_container,
            secondary_container,
            on_secondary_container,
            subtle_text,
        ) = if dark {
            (
                Color32::from_rgb(0x3B, 0x30, 0x47), // ≈ lerp(primary, surface, .78)
                Color32::from_rgb(0xD3, 0xAE, 0xEF),
                Color32::from_rgb(0x31, 0x36, 0x48), // ≈ lerp(secondary, surface, .78)
                Color32::from_rgb(0xB1, 0xC3, 0xF2),
                Color32::from_rgb(0x7A, 0x7B, 0x85),
            )
        } else {
            (
                Color32::from_rgb(0xF3, 0xE4, 0xF0),
                Color32::from_rgb(0x5B, 0x20, 0x50),
                Color32::from_rgb(0xE1, 0xE9, 0xF7),
                Color32::from_rgb(0x17, 0x37, 0x6F),
                Color32::from_rgb(0x91, 0x95, 0xA0),
            )
        };
        Self {
            dark,
            primary,
            on_primary: on_color(primary),
            secondary: to_color(seed.secondary),
            tertiary: to_color(seed.tertiary),
            background: to_color(seed.background),
            surface: to_color(seed.surface),
            surface_variant: to_color(seed.surface_variant),
            on_surface: to_color(seed.on_surface),
            on_surface_variant: to_color(seed.on_surface_variant),
            outline: to_color(seed.outline),
            outline_variant: to_color(seed.outline_variant),
            primary_container,
            on_primary_container,
            secondary_container,
            on_secondary_container,
            subtle_text,
            icon_gray: Color32::from_rgb(0x64, 0x74, 0x8B),
            error: if dark {
                Color32::from_rgb(0xF8, 0x71, 0x71)
            } else {
                Color32::from_rgb(0xDC, 0x26, 0x26)
            },
            success: if dark {
                Color32::from_rgb(0x4A, 0xDE, 0x80)
            } else {
                Color32::from_rgb(0x22, 0xC5, 0x5E)
            },
            warning: if dark {
                Color32::from_rgb(0xFB, 0xBF, 0x24)
            } else {
                Color32::from_rgb(0xF5, 0x9E, 0x0B)
            },
        }
    }
}
