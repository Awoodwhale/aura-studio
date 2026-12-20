//! Refined Linear / Raycast / SignalRGB obsidian SaaS design system for Aura Studio v2.

use nsh_core::prelude::*;

// ---------------------------------------------------------------------------
// Neutral Charcoal Surfaces
// ---------------------------------------------------------------------------

pub const BG_APP: u32 = 0x0B0E14;
pub const BG_TITLEBAR: u32 = 0x0D1119;
pub const BG_SIDEBAR: u32 = 0x0E121B;
pub const BG_CARD: u32 = 0x131823;
pub const BG_SURFACE: u32 = 0x181F2E;
pub const BG_ELEVATED: u32 = 0x1E2738;
pub const BG_HOVER: u32 = 0x222D42;
pub const BG_ACTIVE: u32 = 0x1A293D;
pub const BG_TRACK: u32 = 0x242F44;

// ---------------------------------------------------------------------------
// Subtle Hairline & Interactive Borders
// ---------------------------------------------------------------------------

pub const BORDER_SUBTLE: u32 = 0x1E2636;
pub const BORDER_DEFAULT: u32 = 0x2A354A;
pub const BORDER_STRONG: u32 = 0x3B4A66;

// ---------------------------------------------------------------------------
// Typography Hierarchy
// ---------------------------------------------------------------------------

pub const TEXT_PRIMARY: u32 = 0xF1F5F9;
pub const TEXT_SECONDARY: u32 = 0x94A3B8;
pub const TEXT_MUTED: u32 = 0x64748B;

// ---------------------------------------------------------------------------
// Accents & Semantic Status Tokens
// ---------------------------------------------------------------------------

pub const ACCENT_CYAN: u32 = 0x38BDF8;
pub const ACCENT_CYAN_BRIGHT: u32 = 0x00E5FF;
pub const ACCENT_CYAN_DIM: u32 = 0x10283B;
pub const ACCENT_VIOLET: u32 = 0x8B5CF6;
pub const ACCENT_VIOLET_DIM: u32 = 0x1F1838;
pub const ACCENT_PINK: u32 = 0xEC4899;
pub const ACCENT_EMERALD: u32 = 0x10B981;
pub const ACCENT_EMERALD_DIM: u32 = 0x0D2B22;
pub const ACCENT_AMBER: u32 = 0xF59E0B;
pub const ACCENT_DANGER: u32 = 0xF43F5E;
pub const ACCENT_DANGER_DIM: u32 = 0x2E141D;
pub const ACCENT_WARN_DIM: u32 = 0x2A1F0D;

// Semantic status aliases (convenience for badges & telemetry indicators)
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
}
