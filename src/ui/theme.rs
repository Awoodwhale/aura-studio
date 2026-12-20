//! Adaptive Light & Dark SaaS design system for Aura Studio v3.
//!
//! Uses NSH's native `AdaptiveColor` (`light` + `dark` pairs) so every surface,
//! border, text token, hover state, and inline SVG switches instantaneously with
//! zero reactive overhead whenever `set_color_scheme(Appearance::...)` changes.

use nsh_core::prelude::*;

/// Complete surface, border, typography, and accent token table for one appearance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThemePalette {
    pub bg_app: u32,
    pub bg_titlebar: u32,
    pub bg_sidebar: u32,
    pub bg_card: u32,
    pub bg_surface: u32,
    pub bg_elevated: u32,
    pub bg_hover: u32,
    pub bg_active: u32,
    pub bg_track: u32,
    pub border_subtle: u32,
    pub border_default: u32,
    pub border_strong: u32,
    pub text_primary: u32,
    pub text_secondary: u32,
    pub text_muted: u32,
    pub accent_cyan: u32,
    pub accent_cyan_bright: u32,
    pub accent_cyan_dim: u32,
    pub accent_violet: u32,
    pub accent_violet_dim: u32,
    pub accent_pink: u32,
    pub accent_emerald: u32,
    pub accent_emerald_dim: u32,
    pub accent_amber: u32,
    pub accent_danger: u32,
    pub accent_danger_dim: u32,
    pub accent_warn_dim: u32,
}

/// Obsidian Dark palette (Linear / Raycast / SignalRGB aesthetic).
pub const DARK_PALETTE: ThemePalette = ThemePalette {
    bg_app: 0x0B0E14,
    bg_titlebar: 0x0D1119,
    bg_sidebar: 0x0E121B,
    bg_card: 0x131823,
    bg_surface: 0x181F2E,
    bg_elevated: 0x1E2738,
    bg_hover: 0x222D42,
    bg_active: 0x1A293D,
    bg_track: 0x242F44,
    border_subtle: 0x1E2636,
    border_default: 0x2A354A,
    border_strong: 0x3B4A66,
    text_primary: 0xF1F5F9,
    text_secondary: 0x94A3B8,
    text_muted: 0x64748B,
    accent_cyan: 0x38BDF8,
    accent_cyan_bright: 0x00E5FF,
    accent_cyan_dim: 0x10283B,
    accent_violet: 0x8B5CF6,
    accent_violet_dim: 0x1F1838,
    accent_pink: 0xEC4899,
    accent_emerald: 0x10B981,
    accent_emerald_dim: 0x0D2B22,
    accent_amber: 0xF59E0B,
    accent_danger: 0xF43F5E,
    accent_danger_dim: 0x2E141D,
    accent_warn_dim: 0x2A1F0D,
};

/// Crisp Daylight Porcelain Light palette (high contrast, frosted SaaS craft).
pub const LIGHT_PALETTE: ThemePalette = ThemePalette {
    bg_app: 0xF3F5F9,
    bg_titlebar: 0xF8FAFC,
    bg_sidebar: 0xEAEFF6,
    bg_card: 0xFFFFFF,
    bg_surface: 0xF1F5F9,
    bg_elevated: 0xE6ECF5,
    bg_hover: 0xE2E8F0,
    bg_active: 0xDCEEFB,
    bg_track: 0xCBD5E1,
    border_subtle: 0xE2E8F0,
    border_default: 0xCBD5E1,
    border_strong: 0x94A3B8,
    text_primary: 0x0F172A,
    text_secondary: 0x475569,
    text_muted: 0x64748B,
    accent_cyan: 0x0284C7,
    accent_cyan_bright: 0x0EA5E9,
    accent_cyan_dim: 0xE0F2FE,
    accent_violet: 0x7C3AED,
    accent_violet_dim: 0xEDE9FE,
    accent_pink: 0xDB2777,
    accent_emerald: 0x059669,
    accent_emerald_dim: 0xD1FAE5,
    accent_amber: 0xD97706,
    accent_danger: 0xE11D48,
    accent_danger_dim: 0xFFE4E6,
    accent_warn_dim: 0xFEF3C7,
};

/// Pure palette lookup by dark boolean (safe in unit tests and Canvas painters).
pub const fn palette_for(is_dark: bool) -> &'static ThemePalette {
    if is_dark {
        &DARK_PALETTE
    } else {
        &LIGHT_PALETTE
    }
}

/// Reactive helper returning the active NSH appearance palette (Canvas & dynamic code).
pub fn current_palette() -> &'static ThemePalette {
    palette_for(nsh_core::prelude::dark())
}

/// Construct an `AdaptiveColor` from `(light_hex, dark_hex)` 24-bit RGB literals.
#[inline]
pub fn adaptive(light_hex: u32, dark_hex: u32) -> AdaptiveColor {
    AdaptiveColor::new(rgb(light_hex), rgb(dark_hex))
}

/// Wrap any single `Rgba` color into an `AdaptiveColor` for reactive branches that mix
/// live LED colors with theme tokens.
#[inline]
pub fn solid(color: Rgba) -> AdaptiveColor {
    AdaptiveColor::new(color, color)
}

#[inline]
pub fn transparent() -> AdaptiveColor {
    AdaptiveColor::TRANSPARENT
}

// ---------------------------------------------------------------------------
// Native Adaptive Theme Accessors (Light + Dark Automatic!)
// ---------------------------------------------------------------------------

pub fn bg_app() -> AdaptiveColor {
    adaptive(LIGHT_PALETTE.bg_app, DARK_PALETTE.bg_app)
}
pub fn bg_titlebar() -> AdaptiveColor {
    adaptive(LIGHT_PALETTE.bg_titlebar, DARK_PALETTE.bg_titlebar)
}
pub fn bg_sidebar() -> AdaptiveColor {
    adaptive(LIGHT_PALETTE.bg_sidebar, DARK_PALETTE.bg_sidebar)
}
pub fn bg_card() -> AdaptiveColor {
    adaptive(LIGHT_PALETTE.bg_card, DARK_PALETTE.bg_card)
}
pub fn bg_surface() -> AdaptiveColor {
    adaptive(LIGHT_PALETTE.bg_surface, DARK_PALETTE.bg_surface)
}
pub fn bg_elevated() -> AdaptiveColor {
    adaptive(LIGHT_PALETTE.bg_elevated, DARK_PALETTE.bg_elevated)
}
pub fn bg_hover() -> AdaptiveColor {
    adaptive(LIGHT_PALETTE.bg_hover, DARK_PALETTE.bg_hover)
}
pub fn bg_active() -> AdaptiveColor {
    adaptive(LIGHT_PALETTE.bg_active, DARK_PALETTE.bg_active)
}
pub fn bg_track() -> AdaptiveColor {
    adaptive(LIGHT_PALETTE.bg_track, DARK_PALETTE.bg_track)
}

pub fn border_subtle() -> AdaptiveColor {
    adaptive(LIGHT_PALETTE.border_subtle, DARK_PALETTE.border_subtle)
}
pub fn border_default() -> AdaptiveColor {
    adaptive(LIGHT_PALETTE.border_default, DARK_PALETTE.border_default)
}
pub fn border_strong() -> AdaptiveColor {
    adaptive(LIGHT_PALETTE.border_strong, DARK_PALETTE.border_strong)
}

pub fn text_primary() -> AdaptiveColor {
    adaptive(LIGHT_PALETTE.text_primary, DARK_PALETTE.text_primary)
}
pub fn text_secondary() -> AdaptiveColor {
    adaptive(LIGHT_PALETTE.text_secondary, DARK_PALETTE.text_secondary)
}
pub fn text_muted() -> AdaptiveColor {
    adaptive(LIGHT_PALETTE.text_muted, DARK_PALETTE.text_muted)
}

pub fn accent_cyan() -> AdaptiveColor {
    adaptive(LIGHT_PALETTE.accent_cyan, DARK_PALETTE.accent_cyan)
}
pub fn accent_cyan_bright() -> AdaptiveColor {
    adaptive(
        LIGHT_PALETTE.accent_cyan_bright,
        DARK_PALETTE.accent_cyan_bright,
    )
}
pub fn accent_cyan_dim() -> AdaptiveColor {
    adaptive(LIGHT_PALETTE.accent_cyan_dim, DARK_PALETTE.accent_cyan_dim)
}
pub fn accent_cyan_hover() -> AdaptiveColor {
    adaptive(0xBAE6FD, 0x13334D)
}
pub fn accent_violet() -> AdaptiveColor {
    adaptive(LIGHT_PALETTE.accent_violet, DARK_PALETTE.accent_violet)
}
pub fn accent_violet_dim() -> AdaptiveColor {
    adaptive(
        LIGHT_PALETTE.accent_violet_dim,
        DARK_PALETTE.accent_violet_dim,
    )
}
pub fn accent_pink() -> AdaptiveColor {
    adaptive(LIGHT_PALETTE.accent_pink, DARK_PALETTE.accent_pink)
}
pub fn accent_emerald() -> AdaptiveColor {
    adaptive(LIGHT_PALETTE.accent_emerald, DARK_PALETTE.accent_emerald)
}
pub fn accent_emerald_dim() -> AdaptiveColor {
    adaptive(
        LIGHT_PALETTE.accent_emerald_dim,
        DARK_PALETTE.accent_emerald_dim,
    )
}
pub fn accent_amber() -> AdaptiveColor {
    adaptive(LIGHT_PALETTE.accent_amber, DARK_PALETTE.accent_amber)
}
pub fn accent_danger() -> AdaptiveColor {
    adaptive(LIGHT_PALETTE.accent_danger, DARK_PALETTE.accent_danger)
}
pub fn accent_danger_dim() -> AdaptiveColor {
    adaptive(
        LIGHT_PALETTE.accent_danger_dim,
        DARK_PALETTE.accent_danger_dim,
    )
}
pub fn accent_warn_dim() -> AdaptiveColor {
    adaptive(LIGHT_PALETTE.accent_warn_dim, DARK_PALETTE.accent_warn_dim)
}

pub fn status_ok() -> AdaptiveColor {
    accent_emerald()
}
pub fn status_warn() -> AdaptiveColor {
    accent_amber()
}
pub fn status_err() -> AdaptiveColor {
    accent_danger()
}

/// Primary button text color (deep ink on cyan in dark mode; crisp white on rich sky-600 in light mode).
pub fn text_on_primary() -> AdaptiveColor {
    adaptive(0xFFFFFF, 0x06121E)
}

// ---------------------------------------------------------------------------
// Legacy Dark Constants (retained for dark-canvas primitives & tests)
// ---------------------------------------------------------------------------

pub const BG_APP: u32 = DARK_PALETTE.bg_app;
pub const BG_TITLEBAR: u32 = DARK_PALETTE.bg_titlebar;
pub const BG_SIDEBAR: u32 = DARK_PALETTE.bg_sidebar;
pub const BG_CARD: u32 = DARK_PALETTE.bg_card;
pub const BG_SURFACE: u32 = DARK_PALETTE.bg_surface;
pub const BG_ELEVATED: u32 = DARK_PALETTE.bg_elevated;
pub const BG_HOVER: u32 = DARK_PALETTE.bg_hover;
pub const BG_ACTIVE: u32 = DARK_PALETTE.bg_active;
pub const BG_TRACK: u32 = DARK_PALETTE.bg_track;

pub const BORDER_SUBTLE: u32 = DARK_PALETTE.border_subtle;
pub const BORDER_DEFAULT: u32 = DARK_PALETTE.border_default;
pub const BORDER_STRONG: u32 = DARK_PALETTE.border_strong;

pub const TEXT_PRIMARY: u32 = DARK_PALETTE.text_primary;
pub const TEXT_SECONDARY: u32 = DARK_PALETTE.text_secondary;
pub const TEXT_MUTED: u32 = DARK_PALETTE.text_muted;

pub const ACCENT_CYAN: u32 = DARK_PALETTE.accent_cyan;
pub const ACCENT_CYAN_BRIGHT: u32 = DARK_PALETTE.accent_cyan_bright;
pub const ACCENT_CYAN_DIM: u32 = DARK_PALETTE.accent_cyan_dim;
pub const ACCENT_VIOLET: u32 = DARK_PALETTE.accent_violet;
pub const ACCENT_VIOLET_DIM: u32 = DARK_PALETTE.accent_violet_dim;
pub const ACCENT_PINK: u32 = DARK_PALETTE.accent_pink;
pub const ACCENT_EMERALD: u32 = DARK_PALETTE.accent_emerald;
pub const ACCENT_EMERALD_DIM: u32 = DARK_PALETTE.accent_emerald_dim;
pub const ACCENT_AMBER: u32 = DARK_PALETTE.accent_amber;
pub const ACCENT_DANGER: u32 = DARK_PALETTE.accent_danger;
pub const ACCENT_DANGER_DIM: u32 = DARK_PALETTE.accent_danger_dim;
pub const ACCENT_WARN_DIM: u32 = DARK_PALETTE.accent_warn_dim;

pub const STATUS_OK: u32 = ACCENT_EMERALD;
pub const STATUS_WARN: u32 = ACCENT_AMBER;
pub const STATUS_ERR: u32 = ACCENT_DANGER;

// ---------------------------------------------------------------------------
// Curated 12 Designer Color Swatches
// ---------------------------------------------------------------------------

/// Curated 12-swatch designer palette `(r, g, b, label)` aligned with `i18n::swatch_name`.
pub const COLOR_SWATCHES: &[(u8, u8, u8, &str)] = &[
    (0, 229, 255, "Aurora Cyan"),
    (56, 189, 248, "Nordic Sky"),
    (59, 130, 246, "Electric Blue"),
    (139, 92, 246, "Phantom Violet"),
    (236, 72, 153, "Neon Pink"),
    (244, 63, 94, "Crimson Rose"),
    (255, 107, 26, "Solar Flame"),
    (250, 204, 21, "Amber Gold"),
    (16, 185, 129, "Emerald Glow"),
    (52, 211, 153, "Mint Aurora"),
    (240, 248, 255, "Glacier White"),
    (255, 210, 157, "Kyoto Warm"),
];

// ---------------------------------------------------------------------------
// Color Packing & NSH Color Picker Helpers
// ---------------------------------------------------------------------------

/// Pack `(r, g, b)` into an opaque `nsh_core::Rgba` (`0xRRGGBBFF`).
pub fn rgb_u8(r: u8, g: u8, b: u8) -> Rgba {
    rgb(((r as u32) << 16) | ((g as u32) << 8) | (b as u32))
}

/// Pack `(r, g, b, a)` into `nsh_core::Rgba` (`0xRRGGBBAA`).
pub fn rgba_u8(r: u8, g: u8, b: u8, a: u8) -> Rgba {
    rgba(((r as u32) << 24) | ((g as u32) << 16) | ((b as u32) << 8) | (a as u32))
}

/// Pack `(r, g, b)` into an opaque `nsh_core::Color` (`0xRRGGBBFF`).
pub fn color_u8(r: u8, g: u8, b: u8) -> nsh_core::Color {
    nsh_core::Color::rgba(r, g, b, 255)
}

/// Lossless conversion from 8-bit sRGB `(r, g, b)` to NSH `Hsla` (for `nsh_base::color_picker`).
pub fn rgb_to_hsla(r: u8, g: u8, b: u8) -> Hsla {
    Hsla::from(nsh_core::Color::rgba(r, g, b, 255))
}

/// Lossless conversion from NSH `Hsla` back to 8-bit sRGB `[r, g, b]`.
pub fn hsla_to_rgb(h: Hsla) -> [u8; 3] {
    let packed = nsh_core::Color::from(h).0;
    [
        (packed >> 24) as u8,
        (packed >> 16) as u8,
        (packed >> 8) as u8,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rgb_hsla_round_trip_preserves_designer_swatches() {
        assert_eq!(COLOR_SWATCHES.len(), 12);
        for &(r, g, b, name) in COLOR_SWATCHES {
            assert!(!name.is_empty());
            let hsla = rgb_to_hsla(r, g, b);
            let out = hsla_to_rgb(hsla);
            assert_eq!(
                out,
                [r, g, b],
                "HSLA round-trip mismatch for swatch {name} ({r}, {g}, {b})"
            );
            let packed = color_u8(r, g, b);
            assert_eq!(
                packed,
                nsh_core::Color::rgba(r, g, b, 255),
                "color_u8 mismatch"
            );
        }
        assert_eq!(hsla_to_rgb(rgb_to_hsla(0, 0, 0)), [0, 0, 0]);
        assert_eq!(hsla_to_rgb(rgb_to_hsla(255, 255, 255)), [255, 255, 255]);
    }

    #[test]
    fn light_and_dark_palettes_have_distinct_contrast_surfaces() {
        let dark = palette_for(true);
        let light = palette_for(false);
        assert_ne!(dark.bg_app, light.bg_app);
        assert_ne!(dark.bg_card, light.bg_card);
        assert_ne!(dark.text_primary, light.text_primary);
        assert_ne!(dark.accent_cyan, light.accent_cyan);
        // Light card is crisp white; light primary text is dark slate
        assert_eq!(light.bg_card, 0xFFFFFF);
        assert_eq!(light.text_primary, 0x0F172A);
        // Dark card is deep obsidian; dark primary text is bright slate
        assert_eq!(dark.bg_card, 0x131823);
        assert_eq!(dark.text_primary, 0xF1F5F9);
    }
}
