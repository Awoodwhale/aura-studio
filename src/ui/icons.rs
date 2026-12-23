//! Minimal Lucide-style inline SVG iconography for Aura Studio.
//!
//! Every icon uses pure vector geometry (`<path>`, `<circle>`, `<rect>`, `<line>`,
//! `<polyline>`, `<polygon>`) on a `24x24` viewBox with `stroke="currentColor"`,
//! rendering crisply via NSH's Direct2D SVG drawing cache on frame 1 with zero
//! external asset files.

use nsh_core::element::ImageSrc;
use nsh_core::prelude::*;

use crate::engine::config::EffectMode;

// ---------------------------------------------------------------------------
// Helper renderers
// ---------------------------------------------------------------------------

/// Render an inline SVG icon tinted with an `AdaptiveColor` (auto-updates with Light/Dark theme).
pub fn svg_icon_adaptive(
    markup: &'static str,
    size_pt: f32,
    color: AdaptiveColor,
) -> impl IntoElement {
    svg(ImageSrc::svg_markup(markup))
        .size(px(size_pt))
        .text_color(color)
}

/// Render an inline SVG icon whose tint color updates reactively from an `AdaptiveColor` closure.
pub fn svg_icon_adaptive_reactive(
    markup: &'static str,
    size_pt: f32,
    color: impl Fn() -> AdaptiveColor + 'static,
) -> impl IntoElement {
    svg(ImageSrc::svg_markup(markup))
        .size(px(size_pt))
        .text_color(color)
}

/// Map any of the 14 `EffectMode` variants to its matching vector icon constant.
pub fn effect_mode_icon(mode: EffectMode) -> &'static str {
    match mode {
        EffectMode::Static => ICON_CIRCLE_DOT,
        EffectMode::Breathing => ICON_SUN,
        EffectMode::ColorCycle => ICON_PALETTE,
        EffectMode::Off => ICON_POWER,
        EffectMode::AuroraSilk => ICON_WAVES,
        EffectMode::GradientFlow => ICON_STUDIO,
        EffectMode::PlasmaFlow => ICON_ZAP,
        EffectMode::Starlight => ICON_STAR,
        EffectMode::RainbowWave => ICON_WAVES,
        EffectMode::NeonPulse => ICON_ACTIVITY,
        EffectMode::Comet => ICON_ARROW_RIGHT,
        EffectMode::CyberFire => ICON_FLAME,
        EffectMode::TemperatureSync => ICON_THERMOMETER,
        EffectMode::AudioReactive => ICON_VOLUME,
    }
}

/// Map a zone kind identifier (`"case_fan"` / `"CaseFan"`, `"led_strip"`, `"aio_pump"`,
/// `"motherboard"`, `"ram"`, `"gpu"`, `"custom"`) to its matching vector icon constant.
pub fn icon_for_zone_kind(kind_id: &str) -> &'static str {
    match kind_id.to_ascii_lowercase().as_str() {
        "case_fan" | "case-fan" | "casefan" | "fan" => ICON_FAN,
        "led_strip" | "led-strip" | "ledstrip" | "strip" => ICON_LED_STRIP,
        "aio_pump" | "aio-pump" | "aiopump" | "aio" => ICON_AIO_PUMP,
        "motherboard" | "mainboard" | "mb" => ICON_MOTHERBOARD,
        "ram" | "memory" => ICON_RAM,
        "gpu" | "graphics" | "vga" => ICON_GPU,
        _ => ICON_CUSTOM_ZONE,
    }
}

macro_rules! svg_icons {
    (
        $( $name:ident => $body:literal, )*
        @aliases
        $( $alias:ident => $target:ident, )*
    ) => {
        $(
            pub const $name: &str = concat!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">"#,
                $body,
                "</svg>"
            );
        )*
        $( pub const $alias: &str = $target; )*

        /// Complete registry of exported SVG icons for validation tests.
        pub const ALL_ICONS: &[(&str, &str)] = &[
            $( (stringify!($name), $name), )*
            $( (stringify!($alias), $alias), )*
        ];
    };
}

svg_icons! {
    // Navigation
    ICON_STUDIO => r#"<path d="M9.937 15.5A2 2 0 0 0 8.5 14.063l-6.135-1.582a.5.5 0 0 1 0-.962L8.5 9.936A2 2 0 0 0 9.937 8.5l1.582-6.135a.5.5 0 0 1 .963 0L14.063 8.5A2 2 0 0 0 15.5 9.937l6.135 1.581a.5.5 0 0 1 0 .964L15.5 14.063a2 2 0 0 0-1.437 1.437l-1.582 6.135a.5.5 0 0 1-.963 0z"/><path d="M20 3v4"/><path d="M22 5h-4"/><path d="M4 17v2"/><path d="M5 18H3"/>"#,
    ICON_PRESETS => r#"<rect width="7" height="7" x="3" y="3" rx="1.5"/><rect width="7" height="7" x="14" y="3" rx="1.5"/><rect width="7" height="7" x="14" y="14" rx="1.5"/><rect width="7" height="7" x="3" y="14" rx="1.5"/>"#,
    ICON_DEVICES => r#"<rect width="16" height="16" x="4" y="4" rx="2"/><rect width="6" height="6" x="9" y="9" rx="1"/><path d="M15 2v2"/><path d="M15 20v2"/><path d="M2 15h2"/><path d="M2 9h2"/><path d="M20 15h2"/><path d="M20 9h2"/><path d="M9 2v2"/><path d="M9 20v2"/>"#,
    ICON_SETTINGS => r#"<line x1="21" x2="14" y1="4" y2="4"/><line x1="10" x2="3" y1="4" y2="4"/><line x1="21" x2="12" y1="12" y2="12"/><line x1="8" x2="3" y1="12" y2="12"/><line x1="21" x2="16" y1="20" y2="20"/><line x1="12" x2="3" y1="20" y2="20"/><line x1="14" x2="14" y1="2" y2="6"/><line x1="8" x2="8" y1="10" y2="14"/><line x1="16" x2="16" y1="18" y2="22"/>"#,
    // Header & Actions
    ICON_POWER => r#"<path d="M12 2v10"/><path d="M18.4 6.6a9 9 0 1 1-12.77.04"/>"#,
    ICON_CHEVRON_DOWN => r#"<path d="m6 9 6 6 6-6"/>"#,
    ICON_CHEVRON_UP => r#"<path d="m18 15-6-6-6 6"/>"#,
    ICON_PLUS => r#"<path d="M5 12h14"/><path d="M12 5v14"/>"#,
    ICON_PENCIL => r#"<path d="M21.174 6.812a1 1 0 0 0-3.986-3.987L3.842 16.174a2 2 0 0 0-.5.83l-1.321 4.352a.5.5 0 0 0 .623.622l4.353-1.32a2 2 0 0 0 .83-.497z"/><path d="m15 5 4 4"/>"#,
    ICON_TRASH => r#"<path d="M3 6h18"/><path d="M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6"/><path d="M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2"/><line x1="10" x2="10" y1="11" y2="17"/><line x1="14" x2="14" y1="11" y2="17"/>"#,
    ICON_REFRESH => r#"<path d="M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8"/><path d="M21 3v5h-5"/><path d="M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16"/><path d="M8 16H3v5"/>"#,
    ICON_CHECK => r#"<path d="M20 6 9 17l-5-5"/>"#,
    ICON_SUN => r#"<circle cx="12" cy="12" r="4"/><path d="M12 2v2"/><path d="M12 20v2"/><path d="m4.93 4.93 1.41 1.41"/><path d="m17.66 17.66 1.41 1.41"/><path d="M2 12h2"/><path d="M20 12h2"/><path d="m6.34 17.66-1.41 1.41"/><path d="m19.07 4.93-1.41 1.41"/>"#,
    ICON_EYE => r#"<path d="M2.062 12.348a1 1 0 0 1 0-.696 10.75 10.75 0 0 1 19.876 0 1 1 0 0 1 0 .696 10.75 10.75 0 0 1-19.876 0"/><circle cx="12" cy="12" r="3"/>"#,
    ICON_SHIELD_ALERT => r#"<path d="M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z"/><path d="M12 8v4"/><path d="M12 16h.01"/>"#,
    ICON_SHIELD_CHECK => r#"<path d="M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z"/><path d="m9 12 2 2 4-4"/>"#,
    ICON_INFO => r#"<circle cx="12" cy="12" r="10"/><path d="M12 16v-4"/><path d="M12 8h.01"/>"#,
    ICON_X => r#"<path d="M18 6 6 18"/><path d="m6 6 12 12"/>"#,
    ICON_LINK => r#"<path d="M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71"/><path d="M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71"/>"#,
    ICON_GLOBE => r#"<circle cx="12" cy="12" r="10"/><path d="M12 2a14.5 14.5 0 0 0 0 20 14.5 14.5 0 0 0 0-20"/><path d="M2 12h20"/>"#,
    ICON_PALETTE => r#"<circle cx="13.5" cy="6.5" r=".6" fill="currentColor"/><circle cx="17.5" cy="10.5" r=".6" fill="currentColor"/><circle cx="8.5" cy="7.5" r=".6" fill="currentColor"/><circle cx="6.5" cy="12.5" r=".6" fill="currentColor"/><path d="M12 2C6.5 2 2 6.5 2 12s4.5 10 10 10c.926 0 1.648-.746 1.648-1.688 0-.437-.18-.835-.437-1.125-.29-.289-.438-.652-.438-1.125a1.64 1.64 0 0 1 1.668-1.668h1.996c3.051 0 5.555-2.503 5.555-5.554C21.965 6.012 17.461 2 12 2z"/>"#,
    ICON_KEYBOARD => r#"<rect width="20" height="16" x="2" y="4" rx="2"/><path d="M6 8h.01"/><path d="M10 8h.01"/><path d="M14 8h.01"/><path d="M18 8h.01"/><path d="M8 12h.01"/><path d="M12 12h.01"/><path d="M16 12h.01"/><path d="M7 16h10"/>"#,
    // Zones & Hardware
    ICON_FAN => r#"<path d="M10.827 16.379a6.082 6.082 0 0 1-8.618-7.002l5.412 1.45a6.082 6.082 0 0 1 7.002-8.618l-1.45 5.412a6.082 6.082 0 0 1 8.618 7.002l-5.412-1.45a6.082 6.082 0 0 1-7.002 8.618l1.45-5.412Z"/><circle cx="12" cy="12" r="1.5"/>"#,
    ICON_LED_STRIP => r#"<rect x="2" y="8" width="20" height="8" rx="3"/><circle cx="6.5" cy="12" r="1.1"/><circle cx="10.2" cy="12" r="1.1"/><circle cx="13.8" cy="12" r="1.1"/><circle cx="17.5" cy="12" r="1.1"/>"#,
    ICON_AIO_PUMP => r#"<circle cx="12" cy="12" r="7"/><circle cx="12" cy="12" r="2.8"/><path d="M18.2 8.8c1.6-.6 2.8-.8 3.8-.8"/><path d="M18.2 15.2c1.6.6 2.8.8 3.8.8"/><path d="M12 5V2.5"/><path d="M12 21.5V19"/>"#,
    ICON_MOTHERBOARD => r#"<rect width="18" height="18" x="3" y="3" rx="2"/><rect width="5" height="5" x="6.5" y="6.5" rx="1"/><path d="M15 6.5v5.5"/><path d="M17.5 6.5v5.5"/><path d="M6.5 15.5h7"/><path d="M6.5 18h11"/>"#,
    ICON_RAM => r#"<rect x="2" y="6" width="20" height="10" rx="2"/><path d="M6 16v3"/><path d="M10 16v3"/><path d="M14 16v3"/><path d="M18 16v3"/><path d="M7 10v2"/><path d="M12 10v2"/><path d="M17 10v2"/>"#,
    ICON_GPU => r#"<path d="M2 5v14"/><rect x="4" y="6" width="18" height="11" rx="2"/><circle cx="9.5" cy="11.5" r="2.6"/><circle cx="16.5" cy="11.5" r="2.6"/><path d="M7 17v2.5h7V17"/>"#,
    ICON_BOOK => r#"<path d="M12 7v14"/><path d="M3 18a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1h5a4 4 0 0 1 4 4 4 4 0 0 1 4-4h5a1 1 0 0 1 1 1v13a1 1 0 0 1-1 1h-6a3 3 0 0 0-3 3 3 3 0 0 0-3-3z"/>"#,
    ICON_ARROW_RIGHT => r#"<path d="M5 12h14"/><path d="m12 5 7 7-7 7"/>"#,
    ICON_CUSTOM_ZONE => r#"<path d="M12 2 3 7l9 5 9-5-9-5z"/><path d="m3 12 9 5 9-5"/><path d="m3 17 9 5 9-5"/>"#,
    // Telemetry & Effects
    ICON_THERMOMETER => r#"<path d="M14 4v10.54a4 4 0 1 1-4 0V4a2 2 0 0 1 4 0Z"/>"#,
    ICON_GAUGE => r#"<path d="m12 14 4-4"/><path d="M3.34 19a10 10 0 1 1 17.32 0"/>"#,
    ICON_VOLUME => r#"<path d="M11 4.702a.705.705 0 0 0-1.203-.498L6.413 7.587A1.4 1.4 0 0 1 5.416 8H3a1 1 0 0 0-1 1v6a1 1 0 0 0 1 1h2.416a1.4 1.4 0 0 1 .997.413l3.383 3.384A.705.705 0 0 0 11 19.298z"/><path d="M16 9a5 5 0 0 1 0 6"/><path d="M19.364 18.364a9 9 0 0 0 0-12.728"/>"#,
    ICON_ZAP => r#"<path d="M4 14a1 1 0 0 1-.78-1.63l9.9-10.2a.5.5 0 0 1 .86.46l-1.92 6.02A1 1 0 0 0 13 10h7a1 1 0 0 1 .78 1.63l-9.9 10.2a.5.5 0 0 1-.86-.46l1.92-6.02A1 1 0 0 0 11 14z"/>"#,
    ICON_MOON => r#"<path d="M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z"/>"#,
    ICON_MONITOR => r#"<rect width="20" height="14" x="2" y="3" rx="2"/><line x1="8" x2="16" y1="21" y2="21"/><line x1="12" x2="12" y1="17" y2="21"/>"#,
    ICON_CUBE => r#"<path d="M21 8a2 2 0 0 0-1-1.73l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.73l7 4a2 2 0 0 0 2 0l7-4A2 2 0 0 0 21 16Z"/><path d="m3.3 7 8.7 5 8.7-5"/><path d="M12 22V12"/>"#,
    ICON_MOVE => r#"<polyline points="5 9 2 12 5 15"/><polyline points="9 5 12 2 15 5"/><polyline points="15 19 12 22 9 19"/><polyline points="19 9 22 12 19 15"/><line x1="2" x2="22" y1="12" y2="12"/><line x1="12" x2="12" y1="2" y2="22"/>"#,
    ICON_UNDO => r#"<path d="M3 7v6h6"/><path d="M21 17a9 9 0 0 0-9-9 9 9 0 0 0-6 2.3L3 13"/>"#,
    ICON_WAVES => r#"<path d="M2 6c.6.5 1.2 1 2.5 1C7 7 7 5 9.5 5c2.6 0 2.4 2 5 2 2.5 0 2.5-2 5-2 1.3 0 1.9.5 2.5 1"/><path d="M2 12c.6.5 1.2 1 2.5 1 2.5 0 2.5-2 5-2 2.6 0 2.4 2 5 2 2.5 0 2.5-2 5-2 1.3 0 1.9.5 2.5 1"/><path d="M2 18c.6.5 1.2 1 2.5 1 2.5 0 2.5-2 5-2 2.6 0 2.4 2 5 2 2.5 0 2.5-2 5-2 1.3 0 1.9.5 2.5 1"/>"#,
    ICON_FLAME => r#"<path d="M8.5 14.5A2.5 2.5 0 0 0 11 12c0-1.38-.5-2-1-3-1.072-2.143-.224-4.054 2-6 .5 2.5 2 4.9 4 6.5 2 1.6 3 3.5 3 5.5a7 7 0 1 1-14 0c0-1.153.433-2.294 1-3a2.5 2.5 0 0 0 2.5 2.5z"/>"#,
    ICON_ACTIVITY => r#"<path d="M22 12h-2.48a2 2 0 0 0-1.93 1.46l-2.35 8.36a.25.25 0 0 1-.48 0L9.24 2.18a.25.25 0 0 0-.48 0l-2.35 8.36A2 2 0 0 1 4.49 12H2"/>"#,
    ICON_CIRCLE_DOT => r#"<circle cx="12" cy="12" r="9"/><circle cx="12" cy="12" r="3"/>"#,
    ICON_STAR => r#"<polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/>"#,
    ICON_PANEL_LEFT_CLOSE => r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M9 3v18"/><path d="m16 15-3-3 3-3"/>"#,
    ICON_PANEL_LEFT_OPEN => r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M9 3v18"/><path d="m14 9 3 3-3 3"/>"#,
    // About, GitHub & External Actions
    ICON_GITHUB => r#"<path d="M15 22v-4a4.8 4.8 0 0 0-1-3.5c3 0 6-2 6-5.5.08-1.25-.27-2.48-1-3.5.28-1.15.28-2.35 0-3.5 0 0-1 0-3 1.5-2.64-.5-5.36-.5-8 0C6 2 5 2 5 2c-.3 1.15-.3 2.35 0 3.5A5.403 5.403 0 0 0 4 9c0 3.5 3 5.5 6 5.5-.39.49-.68 1.05-.85 1.65-.17.6-.22 1.23-.15 1.85v4"/><path d="M9 18c-4.51 2-5-2-7-2"/>"#,
    ICON_EXTERNAL_LINK => r#"<path d="M15 3h6v6"/><path d="M10 14 21 3"/><path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6"/>"#,
    ICON_COPY => r#"<rect width="14" height="14" x="8" y="8" rx="2" ry="2"/><path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"/>"#,
    ICON_USER => r#"<path d="M19 21v-2a4 4 0 0 0-4-4H9a4 4 0 0 0-4 4v2"/><circle cx="12" cy="7" r="4"/>"#,
    ICON_TAG => r#"<path d="M12.586 2.586A2 2 0 0 0 11.172 2H4a2 2 0 0 0-2 2v7.172a2 2 0 0 0 .586 1.414l8.704 8.704a2.426 2.426 0 0 0 3.42 0l6.58-6.58a2.426 2.426 0 0 0 0-3.42z"/><circle cx="7.5" cy="7.5" r=".6" fill="currentColor"/>"#,
    ICON_BUG => r#"<path d="m8 2 1.88 1.88"/><path d="M14.12 3.88 16 2"/><path d="M9 7.13v-1a3.003 3.003 0 1 1 6 0v1"/><path d="M12 20c-3.3 0-6-2.7-6-6v-3a4 4 0 0 1 4-4h4a4 4 0 0 1 4 4v3c0 3.3-2.7 6-6 6"/><path d="M12 20v-9"/><path d="M6.53 9C4.6 8.8 3 7.1 3 5"/><path d="M6 13H2"/><path d="M3 21c0-2.1 1.7-3.9 3.8-4"/><path d="M20.97 5c0 2.1-1.6 3.8-3.5 4"/><path d="M22 13h-4"/><path d="M17.2 17c2.1.1 3.8 1.9 3.8 4"/>"#,
    ICON_MESSAGE => r#"<path d="M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z"/>"#,
    // Typography & Custom Fonts
    ICON_TYPE => r#"<polyline points="4 7 4 4 20 4 20 7"/><line x1="9" x2="15" y1="20" y2="20"/><line x1="12" x2="12" y1="4" y2="20"/>"#,
    ICON_UPLOAD => r#"<path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><polyline points="17 8 12 3 7 8"/><line x1="12" x2="12" y1="3" y2="15"/>"#,
    ICON_SEARCH => r#"<circle cx="11" cy="11" r="8"/><path d="m21 21-4.35-4.35"/>"#,
    // 3D Chassis Orbit Controls
    ICON_ORBIT => r#"<path d="M16.466 7.5C15.643 4.237 13.952 2 12 2 9.239 2 7 6.477 7 12s2.239 10 5 10c.342 0 .677-.069 1-.2"/><path d="m15.194 13.707 3.814 1.86-1.86 3.814"/><path d="M19 15.57c-1.804.885-4.274 1.43-7 1.43-5.523 0-10-2.239-10-5s4.477-5 10-5c4.838 0 8.873 1.718 9.8 4"/>"#,
    ICON_ROTATE_CCW => r#"<path d="M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8"/><path d="M3 3v5h5"/>"#,
    @aliases
    ICON_CPU => ICON_DEVICES,
    ICON_MEMORY => ICON_RAM,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_svg_icons_parse_as_clean_nsh_vector_drawings() {
        for &(name, markup) in ALL_ICONS {
            assert!(
                markup.contains(r#"viewBox="0 0 24 24""#),
                "{name} missing 24x24 viewBox"
            );
            assert!(
                markup.contains(r#"stroke="currentColor""#),
                "{name} missing currentColor stroke"
            );
            assert!(
                !markup.contains("<text")
                    && !markup.contains("<filter")
                    && !markup.contains("<mask")
                    && !markup.contains("<image"),
                "{name} contains unsupported SVG tag"
            );
            let drawing = nsh_core::svg::drawing(markup);
            assert!(
                drawing.is_ok(),
                "{name} failed nsh_core::svg::drawing parse: {:?}",
                drawing.err()
            );
        }
    }

    #[test]
    fn zone_kind_icon_mapping_covers_all_kinds() {
        assert_eq!(icon_for_zone_kind("CaseFan"), ICON_FAN);
        assert_eq!(icon_for_zone_kind("case_fan"), ICON_FAN);
        assert_eq!(icon_for_zone_kind("LedStrip"), ICON_LED_STRIP);
        assert_eq!(icon_for_zone_kind("aio_pump"), ICON_AIO_PUMP);
        assert_eq!(icon_for_zone_kind("motherboard"), ICON_MOTHERBOARD);
        assert_eq!(icon_for_zone_kind("ram"), ICON_RAM);
        assert_eq!(icon_for_zone_kind("gpu"), ICON_GPU);
        assert_eq!(icon_for_zone_kind("custom"), ICON_CUSTOM_ZONE);
    }

    #[test]
    fn typography_icons_are_registered_and_valid() {
        for &(name, markup) in &[
            ("ICON_TYPE", ICON_TYPE),
            ("ICON_UPLOAD", ICON_UPLOAD),
            ("ICON_SEARCH", ICON_SEARCH),
        ] {
            assert!(
                ALL_ICONS.iter().any(|&(n, m)| n == name && m == markup),
                "{name} missing from ALL_ICONS"
            );
            assert!(
                nsh_core::svg::drawing(markup).is_ok(),
                "{name} failed nsh_core::svg::drawing parse"
            );
        }
    }

    #[test]
    fn orbit_icons_are_registered_and_valid() {
        for &(name, markup) in &[
            ("ICON_ORBIT", ICON_ORBIT),
            ("ICON_ROTATE_CCW", ICON_ROTATE_CCW),
        ] {
            assert!(
                ALL_ICONS.iter().any(|&(n, m)| n == name && m == markup),
                "{name} missing from ALL_ICONS"
            );
            assert!(
                nsh_core::svg::drawing(markup).is_ok(),
                "{name} failed nsh_core::svg::drawing parse"
            );
        }
    }
}
