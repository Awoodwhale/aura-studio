//! Minimal Lucide-style inline SVG iconography for Aura Studio v2.
//!
//! Every icon uses pure vector geometry (`<path>`, `<circle>`, `<rect>`, `<line>`,
//! `<polyline>`, `<polygon>`) on a `24x24` viewBox with `stroke="currentColor"`,
//! rendering crisply via NSH's Direct2D SVG drawing cache on frame 1 with zero
//! external asset files.

use nsh_core::element::ImageSrc;
use nsh_core::prelude::*;

// ---------------------------------------------------------------------------
// Helper renderers
// ---------------------------------------------------------------------------

/// Render a static-colored inline SVG icon (`size_pt` × `size_pt`) tinted via
/// `currentColor` to `0xRRGGBB`.
pub fn svg_icon(markup: &'static str, size_pt: f32, color: u32) -> impl IntoElement {
    svg(ImageSrc::svg_markup(markup))
        .size(px(size_pt))
        .text_color(rgb(color))
}

/// Render an inline SVG icon tinted with an explicit `Rgba` color.
pub fn svg_icon_rgba(markup: &'static str, size_pt: f32, color: Rgba) -> impl IntoElement {
    svg(ImageSrc::svg_markup(markup))
        .size(px(size_pt))
        .text_color(color)
}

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

/// Render an inline SVG icon whose tint color updates reactively from a closure.
pub fn svg_icon_reactive(
    markup: &'static str,
    size_pt: f32,
    color: impl Fn() -> Rgba + 'static,
) -> impl IntoElement {
    svg(ImageSrc::svg_markup(markup))
        .size(px(size_pt))
        .text_color(color)
}

/// Map a zone kind identifier (`"case_fan"` / `"CaseFan"`, `"led_strip"`, `"aio_pump"`,
/// `"motherboard"`, `"ram"`, `"custom"`) to its matching vector icon constant.
pub fn icon_for_zone_kind(kind_id: &str) -> &'static str {
    if kind_id.eq_ignore_ascii_case("case_fan")
        || kind_id.eq_ignore_ascii_case("case-fan")
        || kind_id.eq_ignore_ascii_case("casefan")
        || kind_id.eq_ignore_ascii_case("fan")
    {
        ICON_FAN
    } else if kind_id.eq_ignore_ascii_case("led_strip")
        || kind_id.eq_ignore_ascii_case("led-strip")
        || kind_id.eq_ignore_ascii_case("ledstrip")
        || kind_id.eq_ignore_ascii_case("strip")
    {
        ICON_LED_STRIP
    } else if kind_id.eq_ignore_ascii_case("aio_pump")
        || kind_id.eq_ignore_ascii_case("aio-pump")
        || kind_id.eq_ignore_ascii_case("aiopump")
        || kind_id.eq_ignore_ascii_case("aio")
    {
        ICON_AIO_PUMP
    } else if kind_id.eq_ignore_ascii_case("motherboard")
        || kind_id.eq_ignore_ascii_case("mainboard")
        || kind_id.eq_ignore_ascii_case("mb")
    {
        ICON_MOTHERBOARD
    } else if kind_id.eq_ignore_ascii_case("ram") || kind_id.eq_ignore_ascii_case("memory") {
        ICON_RAM
    } else if kind_id.eq_ignore_ascii_case("gpu")
        || kind_id.eq_ignore_ascii_case("graphics")
        || kind_id.eq_ignore_ascii_case("vga")
    {
        ICON_GPU
    } else {
        ICON_CUSTOM_ZONE
    }
}

// ---------------------------------------------------------------------------
// Navigation icons
// ---------------------------------------------------------------------------

/// Lighting Studio navigation icon (sparkles).
pub const ICON_STUDIO: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M9.937 15.5A2 2 0 0 0 8.5 14.063l-6.135-1.582a.5.5 0 0 1 0-.962L8.5 9.936A2 2 0 0 0 9.937 8.5l1.582-6.135a.5.5 0 0 1 .963 0L14.063 8.5A2 2 0 0 0 15.5 9.937l6.135 1.581a.5.5 0 0 1 0 .964L15.5 14.063a2 2 0 0 0-1.437 1.437l-1.582 6.135a.5.5 0 0 1-.963 0z"/><path d="M20 3v4"/><path d="M22 5h-4"/><path d="M4 17v2"/><path d="M5 18H3"/></svg>"#;

/// Presets Gallery navigation icon (4-tile grid).
pub const ICON_PRESETS: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect width="7" height="7" x="3" y="3" rx="1.5"/><rect width="7" height="7" x="14" y="3" rx="1.5"/><rect width="7" height="7" x="14" y="14" rx="1.5"/><rect width="7" height="7" x="3" y="14" rx="1.5"/></svg>"#;

/// Devices & Fans navigation icon (hardware controller / chip).
pub const ICON_DEVICES: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect width="16" height="16" x="4" y="4" rx="2"/><rect width="6" height="6" x="9" y="9" rx="1"/><path d="M15 2v2"/><path d="M15 20v2"/><path d="M2 15h2"/><path d="M2 9h2"/><path d="M20 15h2"/><path d="M20 9h2"/><path d="M9 2v2"/><path d="M9 20v2"/></svg>"#;

/// Settings navigation icon (horizontal sliders).
pub const ICON_SETTINGS: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><line x1="21" x2="14" y1="4" y2="4"/><line x1="10" x2="3" y1="4" y2="4"/><line x1="21" x2="12" y1="12" y2="12"/><line x1="8" x2="3" y1="12" y2="12"/><line x1="21" x2="16" y1="20" y2="20"/><line x1="12" x2="3" y1="20" y2="20"/><line x1="14" x2="14" y1="2" y2="6"/><line x1="8" x2="8" y1="10" y2="14"/><line x1="16" x2="16" y1="18" y2="22"/></svg>"#;

// ---------------------------------------------------------------------------
// Header & Action icons
// ---------------------------------------------------------------------------

/// Master power icon.
pub const ICON_POWER: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M12 2v10"/><path d="M18.4 6.6a9 9 0 1 1-12.77.04"/></svg>"#;

/// Chevron pointing down (expand / dropdown).
pub const ICON_CHEVRON_DOWN: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="m6 9 6 6 6-6"/></svg>"#;

/// Chevron pointing up (collapse).
pub const ICON_CHEVRON_UP: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="m18 15-6-6-6 6"/></svg>"#;

/// Plus / add action icon.
pub const ICON_PLUS: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12h14"/><path d="M12 5v14"/></svg>"#;

/// Trash / delete action icon.
pub const ICON_TRASH: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M3 6h18"/><path d="M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6"/><path d="M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2"/><line x1="10" x2="10" y1="11" y2="17"/><line x1="14" x2="14" y1="11" y2="17"/></svg>"#;

/// Refresh / reconnect action icon.
pub const ICON_REFRESH: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8"/><path d="M21 3v5h-5"/><path d="M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16"/><path d="M8 16H3v5"/></svg>"#;

/// Checkmark / active state icon.
pub const ICON_CHECK: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M20 6 9 17l-5-5"/></svg>"#;

/// Sun / brightness icon.
pub const ICON_SUN: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="4"/><path d="M12 2v2"/><path d="M12 20v2"/><path d="m4.93 4.93 1.41 1.41"/><path d="m17.66 17.66 1.41 1.41"/><path d="M2 12h2"/><path d="M20 12h2"/><path d="m6.34 17.66-1.41 1.41"/><path d="m19.07 4.93-1.41 1.41"/></svg>"#;

/// Eye / show preview icon.
pub const ICON_EYE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M2.062 12.348a1 1 0 0 1 0-.696 10.75 10.75 0 0 1 19.876 0 1 1 0 0 1 0 .696 10.75 10.75 0 0 1-19.876 0"/><circle cx="12" cy="12" r="3"/></svg>"#;

/// Eye-off / hide preview icon.
pub const ICON_EYE_OFF: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M10.733 5.076a10.744 10.744 0 0 1 11.205 6.575 1 1 0 0 1 0 .696 10.747 10.747 0 0 1-1.444 2.49"/><path d="M14.084 14.158a3 3 0 0 1-4.242-4.242"/><path d="M17.479 17.499a10.75 10.75 0 0 1-15.417-5.151 1 1 0 0 1 0-.696 10.75 10.75 0 0 1 4.446-5.143"/><path d="m2 2 20 20"/></svg>"#;

/// Shield alert icon (LightingService conflict / overlay warning).
pub const ICON_SHIELD_ALERT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z"/><path d="M12 8v4"/><path d="M12 16h.01"/></svg>"#;

/// Shield check icon (conflict guard clear).
pub const ICON_SHIELD_CHECK: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z"/><path d="m9 12 2 2 4-4"/></svg>"#;

/// Info circle icon (inline tips & PWM splitter note).
pub const ICON_INFO: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><path d="M12 16v-4"/><path d="M12 8h.01"/></svg>"#;

/// Dismiss / close icon.
pub const ICON_X: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M18 6 6 18"/><path d="m6 6 12 12"/></svg>"#;

/// Save action icon.
pub const ICON_SAVE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M15.2 3a2 2 0 0 1 1.4.6l3.8 3.8a2 2 0 0 1 .6 1.4V19a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z"/><path d="M17 21v-7a1 1 0 0 0-1-1H8a1 1 0 0 0-1 1v7"/><path d="M7 3v4a1 1 0 0 0 1 1h7"/></svg>"#;

/// Link / sync all zones icon.
pub const ICON_LINK: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71"/><path d="M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71"/></svg>"#;

/// Globe / language selector icon.
pub const ICON_GLOBE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><path d="M12 2a14.5 14.5 0 0 0 0 20 14.5 14.5 0 0 0 0-20"/><path d="M2 12h20"/></svg>"#;

/// Palette / color studio icon.
pub const ICON_PALETTE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="13.5" cy="6.5" r=".6" fill="currentColor"/><circle cx="17.5" cy="10.5" r=".6" fill="currentColor"/><circle cx="8.5" cy="7.5" r=".6" fill="currentColor"/><circle cx="6.5" cy="12.5" r=".6" fill="currentColor"/><path d="M12 2C6.5 2 2 6.5 2 12s4.5 10 10 10c.926 0 1.648-.746 1.648-1.688 0-.437-.18-.835-.437-1.125-.29-.289-.438-.652-.438-1.125a1.64 1.64 0 0 1 1.668-1.668h1.996c3.051 0 5.555-2.503 5.555-5.554C21.965 6.012 17.461 2 12 2z"/></svg>"#;

/// Keyboard / global shortcut icon.
pub const ICON_KEYBOARD: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect width="20" height="16" x="2" y="4" rx="2"/><path d="M6 8h.01"/><path d="M10 8h.01"/><path d="M14 8h.01"/><path d="M18 8h.01"/><path d="M8 12h.01"/><path d="M12 12h.01"/><path d="M16 12h.01"/><path d="M7 16h10"/></svg>"#;

// ---------------------------------------------------------------------------
// Zone / Hardware icons
// ---------------------------------------------------------------------------

/// Case fan impeller icon.
pub const ICON_FAN: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M10.827 16.379a6.082 6.082 0 0 1-8.618-7.002l5.412 1.45a6.082 6.082 0 0 1 7.002-8.618l-1.45 5.412a6.082 6.082 0 0 1 8.618 7.002l-5.412-1.45a6.082 6.082 0 0 1-7.002 8.618l1.45-5.412Z"/><circle cx="12" cy="12" r="1.5"/></svg>"#;

/// Addressable LED strip bar icon.
pub const ICON_LED_STRIP: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="2" y="8" width="20" height="8" rx="3"/><circle cx="6.5" cy="12" r="1.1"/><circle cx="10.2" cy="12" r="1.1"/><circle cx="13.8" cy="12" r="1.1"/><circle cx="17.5" cy="12" r="1.1"/></svg>"#;

/// AIO liquid cooler pump block icon.
pub const ICON_AIO_PUMP: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="7"/><circle cx="12" cy="12" r="2.8"/><path d="M18.2 8.8c1.6-.6 2.8-.8 3.8-.8"/><path d="M18.2 15.2c1.6.6 2.8.8 3.8.8"/><path d="M12 5V2.5"/><path d="M12 21.5V19"/></svg>"#;

/// Motherboard PCB & slots icon.
pub const ICON_MOTHERBOARD: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect width="18" height="18" x="3" y="3" rx="2"/><rect width="5" height="5" x="6.5" y="6.5" rx="1"/><path d="M15 6.5v5.5"/><path d="M17.5 6.5v5.5"/><path d="M6.5 15.5h7"/><path d="M6.5 18h11"/></svg>"#;

/// RAM DIMM module icon.
pub const ICON_RAM: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="2" y="6" width="20" height="10" rx="2"/><path d="M6 16v3"/><path d="M10 16v3"/><path d="M14 16v3"/><path d="M18 16v3"/><path d="M7 10v2"/><path d="M12 10v2"/><path d="M17 10v2"/></svg>"#;

/// Graphics card / GPU shroud icon (dual-fan silhouette + PCIe edge connector).
pub const ICON_GPU: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M2 5v14"/><rect x="4" y="6" width="18" height="11" rx="2"/><circle cx="9.5" cy="11.5" r="2.6"/><circle cx="16.5" cy="11.5" r="2.6"/><path d="M7 17v2.5h7V17"/></svg>"#;

/// Lighting guide / recipe book icon.
pub const ICON_BOOK: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M12 7v14"/><path d="M3 18a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1h5a4 4 0 0 1 4 4 4 4 0 0 1 4-4h5a1 1 0 0 1 1 1v13a1 1 0 0 1-1 1h-6a3 3 0 0 0-3 3 3 3 0 0 0-3-3z"/></svg>"#;

/// Subtle right arrow icon.
pub const ICON_ARROW_RIGHT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12h14"/><path d="m12 5 7 7-7 7"/></svg>"#;

/// Custom lighting zone icon (stacked layers).
pub const ICON_CUSTOM_ZONE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M12 2 3 7l9 5 9-5-9-5z"/><path d="m3 12 9 5 9-5"/><path d="m3 17 9 5 9-5"/></svg>"#;

// ---------------------------------------------------------------------------
// Telemetry icons
// ---------------------------------------------------------------------------

/// Temperature sensor icon (thermometer).
pub const ICON_THERMOMETER: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M14 4v10.54a4 4 0 1 1-4 0V4a2 2 0 0 1 4 0Z"/></svg>"#;

/// Load / utilization dial icon (gauge).
pub const ICON_GAUGE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="m12 14 4-4"/><path d="M3.34 19a10 10 0 1 1 17.32 0"/></svg>"#;

/// CPU processor icon.
pub const ICON_CPU: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect width="16" height="16" x="4" y="4" rx="2"/><rect width="6" height="6" x="9" y="9" rx="1"/><path d="M15 2v2"/><path d="M15 20v2"/><path d="M2 15h2"/><path d="M2 9h2"/><path d="M20 15h2"/><path d="M20 9h2"/><path d="M9 2v2"/><path d="M9 20v2"/></svg>"#;

/// System memory / VRAM icon.
pub const ICON_MEMORY: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="2" y="6" width="20" height="10" rx="2"/><path d="M6 16v3"/><path d="M10 16v3"/><path d="M14 16v3"/><path d="M18 16v3"/><path d="M7 10v2"/><path d="M12 10v2"/><path d="M17 10v2"/></svg>"#;

/// Audio peak / reactive sound icon.
pub const ICON_VOLUME: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M11 4.702a.705.705 0 0 0-1.203-.498L6.413 7.587A1.4 1.4 0 0 1 5.416 8H3a1 1 0 0 0-1 1v6a1 1 0 0 0 1 1h2.416a1.4 1.4 0 0 1 .997.413l3.383 3.384A.705.705 0 0 0 11 19.298z"/><path d="M16 9a5 5 0 0 1 0 6"/><path d="M19.364 18.364a9 9 0 0 0 0-12.728"/></svg>"#;

/// Electrical power / watts icon.
pub const ICON_ZAP: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M4 14a1 1 0 0 1-.78-1.63l9.9-10.2a.5.5 0 0 1 .86.46l-1.92 6.02A1 1 0 0 0 13 10h7a1 1 0 0 1 .78 1.63l-9.9 10.2a.5.5 0 0 1-.86-.46l1.92-6.02A1 1 0 0 0 11 14z"/></svg>"#;

/// Moon icon (Dark theme).
pub const ICON_MOON: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z"/></svg>"#;

/// Monitor / display icon (System theme).
pub const ICON_MONITOR: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect width="20" height="14" x="2" y="3" rx="2"/><line x1="8" x2="16" y1="21" y2="21"/><line x1="12" x2="12" y1="17" y2="21"/></svg>"#;

/// 3D isometric cube / chassis icon.
pub const ICON_CUBE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M21 8a2 2 0 0 0-1-1.73l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.73l7 4a2 2 0 0 0 2 0l7-4A2 2 0 0 0 21 16Z"/><path d="m3.3 7 8.7 5 8.7-5"/><path d="M12 22V12"/></svg>"#;

/// Move / drag layout icon.
pub const ICON_MOVE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><polyline points="5 9 2 12 5 15"/><polyline points="9 5 12 2 15 5"/><polyline points="15 19 12 22 9 19"/><polyline points="19 9 22 12 19 15"/><line x1="2" x2="22" y1="12" y2="12"/><line x1="12" x2="12" y1="2" y2="22"/></svg>"#;

/// Undo / revert draft icon.
pub const ICON_UNDO: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M3 7v6h6"/><path d="M21 17a9 9 0 0 0-9-9 9 9 0 0 0-6 2.3L3 13"/></svg>"#;

/// Waves / fluid effect icon.
pub const ICON_WAVES: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M2 6c.6.5 1.2 1 2.5 1C7 7 7 5 9.5 5c2.6 0 2.4 2 5 2 2.5 0 2.5-2 5-2 1.3 0 1.9.5 2.5 1"/><path d="M2 12c.6.5 1.2 1 2.5 1 2.5 0 2.5-2 5-2 2.6 0 2.4 2 5 2 2.5 0 2.5-2 5-2 1.3 0 1.9.5 2.5 1"/><path d="M2 18c.6.5 1.2 1 2.5 1 2.5 0 2.5-2 5-2 2.6 0 2.4 2 5 2 2.5 0 2.5-2 5-2 1.3 0 1.9.5 2.5 1"/></svg>"#;

/// Flame / cyber fire icon.
pub const ICON_FLAME: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M8.5 14.5A2.5 2.5 0 0 0 11 12c0-1.38-.5-2-1-3-1.072-2.143-.224-4.054 2-6 .5 2.5 2 4.9 4 6.5 2 1.6 3 3.5 3 5.5a7 7 0 1 1-14 0c0-1.153.433-2.294 1-3a2.5 2.5 0 0 0 2.5 2.5z"/></svg>"#;

/// Activity / pulse effect icon.
pub const ICON_ACTIVITY: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M22 12h-2.48a2 2 0 0 0-1.93 1.46l-2.35 8.36a.25.25 0 0 1-.48 0L9.24 2.18a.25.25 0 0 0-.48 0l-2.35 8.36A2 2 0 0 1 4.49 12H2"/></svg>"#;

/// Circle dot / solid static color icon.
pub const ICON_CIRCLE_DOT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="9"/><circle cx="12" cy="12" r="3"/></svg>"#;

/// Star / starlight icon.
pub const ICON_STAR: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/></svg>"#;

/// Sidebar collapse icon (panel-left-close).
pub const ICON_PANEL_LEFT_CLOSE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect width="18" height="18" x="3" y="3" rx="2"/><path d="M9 3v18"/><path d="m16 15-3-3 3-3"/></svg>"#;

/// Sidebar expand icon (panel-left-open).
pub const ICON_PANEL_LEFT_OPEN: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect width="18" height="18" x="3" y="3" rx="2"/><path d="M9 3v18"/><path d="m14 9 3 3-3 3"/></svg>"#;

/// Complete registry of exported SVG icons for validation tests.
pub const ALL_ICONS: &[(&str, &str)] = &[
    ("ICON_STUDIO", ICON_STUDIO),
    ("ICON_PRESETS", ICON_PRESETS),
    ("ICON_DEVICES", ICON_DEVICES),
    ("ICON_SETTINGS", ICON_SETTINGS),
    ("ICON_POWER", ICON_POWER),
    ("ICON_CHEVRON_DOWN", ICON_CHEVRON_DOWN),
    ("ICON_CHEVRON_UP", ICON_CHEVRON_UP),
    ("ICON_PLUS", ICON_PLUS),
    ("ICON_TRASH", ICON_TRASH),
    ("ICON_REFRESH", ICON_REFRESH),
    ("ICON_CHECK", ICON_CHECK),
    ("ICON_SUN", ICON_SUN),
    ("ICON_EYE", ICON_EYE),
    ("ICON_EYE_OFF", ICON_EYE_OFF),
    ("ICON_SHIELD_ALERT", ICON_SHIELD_ALERT),
    ("ICON_SHIELD_CHECK", ICON_SHIELD_CHECK),
    ("ICON_INFO", ICON_INFO),
    ("ICON_X", ICON_X),
    ("ICON_SAVE", ICON_SAVE),
    ("ICON_LINK", ICON_LINK),
    ("ICON_GLOBE", ICON_GLOBE),
    ("ICON_PALETTE", ICON_PALETTE),
    ("ICON_KEYBOARD", ICON_KEYBOARD),
    ("ICON_FAN", ICON_FAN),
    ("ICON_LED_STRIP", ICON_LED_STRIP),
    ("ICON_AIO_PUMP", ICON_AIO_PUMP),
    ("ICON_MOTHERBOARD", ICON_MOTHERBOARD),
    ("ICON_RAM", ICON_RAM),
    ("ICON_GPU", ICON_GPU),
    ("ICON_BOOK", ICON_BOOK),
    ("ICON_ARROW_RIGHT", ICON_ARROW_RIGHT),
    ("ICON_CUSTOM_ZONE", ICON_CUSTOM_ZONE),
    ("ICON_THERMOMETER", ICON_THERMOMETER),
    ("ICON_GAUGE", ICON_GAUGE),
    ("ICON_CPU", ICON_CPU),
    ("ICON_MEMORY", ICON_MEMORY),
    ("ICON_VOLUME", ICON_VOLUME),
    ("ICON_ZAP", ICON_ZAP),
    ("ICON_MOON", ICON_MOON),
    ("ICON_MONITOR", ICON_MONITOR),
    ("ICON_CUBE", ICON_CUBE),
    ("ICON_MOVE", ICON_MOVE),
    ("ICON_UNDO", ICON_UNDO),
    ("ICON_WAVES", ICON_WAVES),
    ("ICON_FLAME", ICON_FLAME),
    ("ICON_ACTIVITY", ICON_ACTIVITY),
    ("ICON_CIRCLE_DOT", ICON_CIRCLE_DOT),
    ("ICON_STAR", ICON_STAR),
    ("ICON_PANEL_LEFT_CLOSE", ICON_PANEL_LEFT_CLOSE),
    ("ICON_PANEL_LEFT_OPEN", ICON_PANEL_LEFT_OPEN),
];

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
}
