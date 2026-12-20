//! Obsidian dark gaming console color palette (Logitech G HUB inspired).

use nsh_core::prelude::*;

use crate::engine::config::Rgb;

pub const BG_APP: u32 = 0x0B0D13;
pub const BG_SIDEBAR: u32 = 0x0F121A;
pub const BG_SURFACE: u32 = 0x141822;
pub const BG_ELEVATED: u32 = 0x1A202E;
pub const BG_HOVER: u32 = 0x22293B;
pub const BG_TRACK: u32 = 0x242B3D;

pub const BORDER_SUBTLE: u32 = 0x212737;
pub const BORDER_STRONG: u32 = 0x333D54;

pub const TEXT_PRIMARY: u32 = 0xF1F5F9;
pub const TEXT_SECONDARY: u32 = 0x94A3B8;
pub const TEXT_MUTED: u32 = 0x64748B;

pub const ACCENT_CYAN: u32 = 0x00D4FF;
pub const ACCENT_CYAN_DIM: u32 = 0x0A3142;
pub const ACCENT_VIOLET: u32 = 0x8B5CF6;

pub const STATUS_OK: u32 = 0x22C55E;
pub const STATUS_WARN: u32 = 0xF59E0B;
pub const STATUS_ERR: u32 = 0xEF4444;

/// Pack `(r, g, b)` into `nsh_core::Rgba` (`0xRRGGBBFF`).
pub fn rgb_u8(r: u8, g: u8, b: u8) -> Rgba {
    rgb(((r as u32) << 16) | ((g as u32) << 8) | (b as u32))
}

/// Pack `(r, g, b, a)` into `nsh_core::Rgba` (`0xRRGGBBAA`).
pub fn rgba_u8(r: u8, g: u8, b: u8, a: u8) -> Rgba {
    rgba(((r as u32) << 24) | ((g as u32) << 16) | ((b as u32) << 8) | (a as u32))
}

/// Curated G HUB-style quick color swatches.
pub const COLOR_SWATCHES: &[(&str, Rgb)] = &[
    ("极光青", Rgb::new(0, 229, 255)),
    ("电光蓝", Rgb::new(37, 99, 235)),
    ("幻影紫", Rgb::new(139, 92, 246)),
    ("霓虹粉", Rgb::new(236, 72, 153)),
    ("赤焰红", Rgb::new(255, 38, 68)),
    ("烈日橙", Rgb::new(255, 115, 0)),
    ("琥珀金", Rgb::new(250, 204, 21)),
    ("翡翠绿", Rgb::new(16, 185, 129)),
    ("荧光绿", Rgb::new(74, 222, 128)),
    ("冰川白", Rgb::new(240, 248, 255)),
    ("暖光白", Rgb::new(255, 220, 168)),
    ("深海靛", Rgb::new(56, 189, 248)),
];
