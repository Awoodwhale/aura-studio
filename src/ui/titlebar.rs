//! Unified 40pt frameless Windows 11 integrated titlebar (adaptive Light & Dark).

use std::sync::OnceLock;

use nsh_base::{button, title_bar};
use nsh_core::element::ImageSrc;
use nsh_core::prelude::*;

use crate::engine::config::{AppConfig, EffectMode};
use crate::i18n::{self, TextKey, tr};
use crate::store::{self, AppPage};
use crate::ui::icons::{
    ICON_ACTIVITY, ICON_ARROW_RIGHT, ICON_CIRCLE_DOT, ICON_FLAME, ICON_PALETTE, ICON_POWER,
    ICON_PRESETS, ICON_STAR, ICON_STUDIO, ICON_SUN, ICON_THERMOMETER, ICON_VOLUME, ICON_WAVES,
    ICON_ZAP,
};
use crate::ui::sidebar::{SIDEBAR_COLLAPSED_W, SIDEBAR_EXPANDED_W};
use crate::ui::theme;

/// Unified frameless top header bar spanning the full window width (`40pt` tall).
pub fn unified_titlebar() -> impl IntoElement {
    title_bar()
        .w_full()
        .h(px(40.0))
        .bg(theme::bg_titlebar())
        .border_b_1()
        .border_color(theme::border_subtle())
        .justify_between()
        .child(brand_section())
        .child(page_title_section())
        .child(right_actions_section())
}

/// Left brand lockup aligned seamlessly above the collapsible sidebar rail (`220px` ↔ `64px`).
fn brand_section() -> impl IntoElement {
    let collapsed = store::sidebar_collapsed;

    view()
        .w(move || {
            px(if collapsed() {
                SIDEBAR_COLLAPSED_W
            } else {
                SIDEBAR_EXPANDED_W
            })
        })
        .h_full()
        .flex_shrink(0.0)
        .overflow_hidden()
        .pl(px(9.0))
        .flex_row()
        .items_center()
        .border_r_1()
        .border_color(theme::border_subtle())
        .child(
            // Fixed 46px emblem slot matches sidebar nav icon column (centered at x = 32px)
            view()
                .w(px(46.0))
                .h_full()
                .flex_shrink(0.0)
                .items_center()
                .justify_center()
                .child(brand_logo_mark()),
        )
        .child(
            view()
                .flex_1()
                .min_w(px(0.0))
                .overflow_hidden()
                .pr_3()
                .opacity(move || if collapsed() { 0.0_f32 } else { 1.0_f32 })
                .transition_opacity()
                .duration(180.0)
                .ease_out()
                .child(
                    text(move || tr(store::lang(), TextKey::BrandName))
                        .truncate()
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::text_primary()),
                ),
        )
}

/// Exact Windows app icon PNG bytes (`assets/logo.png`, 256×256) embedded at compile time.
const APP_LOGO_PNG: &[u8] = include_bytes!("../../assets/logo.png");

const BASE64_TABLE: &[u8; 64] =
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Pure-Rust RFC 4648 standard Base64 encoder for inline image `data:` URIs.
fn encode_base64(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = u32::from(chunk[0]);
        let b1 = chunk.get(1).copied().map(u32::from).unwrap_or(0);
        let b2 = chunk.get(2).copied().map(u32::from).unwrap_or(0);
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(BASE64_TABLE[((n >> 18) & 0x3F) as usize] as char);
        out.push(BASE64_TABLE[((n >> 12) & 0x3F) as usize] as char);
        out.push(if chunk.len() > 1 {
            BASE64_TABLE[((n >> 6) & 0x3F) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            BASE64_TABLE[(n & 0x3F) as usize] as char
        } else {
            '='
        });
    }
    out
}

/// Cached `data:image/png;base64,...` URI for the embedded Windows app icon.
fn app_logo_data_uri() -> &'static str {
    static DATA_URI: OnceLock<String> = OnceLock::new();
    DATA_URI
        .get_or_init(|| format!("data:image/png;base64,{}", encode_base64(APP_LOGO_PNG)))
        .as_str()
}

/// Renders the pixel-exact Aura Studio Windows app icon (`assets/logo.png`) at `size_pt` × `size_pt`.
pub fn app_logo_image(size_pt: f32) -> impl IntoElement {
    image(ImageSrc::from(app_logo_data_uri()).size(size(px(size_pt), px(size_pt))))
        .size(px(size_pt))
        .object_fit(ResizeMode::Contain)
        .rounded(px((size_pt * 0.24).round()))
        .flex_shrink(0.0)
}

/// Pixel-exact 24×24 Aura Studio brand emblem matching the Windows app icon (`assets/logo.png`).
fn brand_logo_mark() -> impl IntoElement {
    app_logo_image(24.0)
}

/// Center-left active page heading.
fn page_title_section() -> impl IntoElement {
    view()
        .flex_1()
        .min_w(px(0.0))
        .pl_3p5()
        .flex_row()
        .items_center()
        .child(
            text(move || {
                let lang = store::lang();
                let key = match store::page() {
                    AppPage::Studio => TextKey::NavLightingStudio,
                    AppPage::Presets => TextKey::NavPresets,
                    AppPage::Devices => TextKey::NavDevicesFans,
                    AppPage::Settings => TextKey::NavSettings,
                };
                tr(lang, key)
            })
            .truncate()
            .text_sm()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(theme::text_primary()),
        )
}

fn effect_mode_icon(mode: EffectMode) -> &'static str {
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

fn active_mode_icon(cfg: &AppConfig, mode: EffectMode) -> &'static str {
    if !cfg.master_power {
        return ICON_POWER;
    }
    if let Some(ref pid) = cfg.active_preset_id {
        if cfg.presets.iter().any(|p| &p.id == pid) {
            return ICON_PRESETS;
        }
    }
    effect_mode_icon(mode)
}

/// Right-hand quick controls placed directly left of the native Win11 caption buttons.
fn right_actions_section() -> impl IntoElement {
    view()
        .window_drag(false)
        .flex_row()
        .items_center()
        .gap_2()
        .pr_2()
        .child(active_mode_pill())
        .child(master_power_pill())
}

/// Interactive active preset / effect mode indicator pill (clicks navigate to Presets).
fn active_mode_pill() -> impl IntoElement {
    let mode_icon = computed(|| {
        let cfg = store::effective_studio_config();
        let mode = store::current_effect().mode;
        active_mode_icon(&cfg, mode)
    });

    button()
        .cursor_pointer()
        .on_press(|| store::set_page(AppPage::Presets))
        .h(px(26.0))
        .max_w(px(220.0))
        .px_2p5()
        .rounded_full()
        .bg(theme::bg_surface())
        .border_1()
        .border_color(theme::border_subtle())
        .hover(|s| {
            s.bg(theme::bg_hover())
                .border_color(theme::border_default())
        })
        .active(|s| s.opacity(0.8))
        .transition_colors()
        .duration(180.0)
        .ease_out()
        .flex_row()
        .items_center()
        .gap_1p5()
        .child(
            svg(move || ImageSrc::svg_markup(mode_icon.get()))
                .size(px(13.0))
                .flex_shrink(0.0)
                .text_color(move || {
                    let cfg = store::effective_studio_config();
                    if !cfg.master_power || store::current_effect().mode == EffectMode::Off {
                        theme::text_muted()
                    } else {
                        theme::accent_cyan()
                    }
                })
                .transition_colors()
                .duration(180.0)
                .ease_out(),
        )
        .child(
            view()
                .size(px(7.0))
                .flex_shrink(0.0)
                .rounded_full()
                .bg(move || {
                    let cfg = store::effective_studio_config();
                    let eff = store::current_effect();
                    if !cfg.master_power || eff.mode == EffectMode::Off {
                        return theme::text_muted();
                    }
                    let c = eff.primary;
                    theme::solid(theme::rgb_u8(c.r, c.g, c.b))
                })
                .transition_colors()
                .duration(180.0)
                .ease_out(),
        )
        .child(
            text(move || {
                let lang = store::lang();
                let cfg = store::effective_studio_config();
                if !cfg.master_power {
                    return tr(lang, TextKey::PreviewLightsOff).to_string();
                }
                if let Some(ref pid) = cfg.active_preset_id {
                    if let Some(preset) = cfg.presets.iter().find(|p| &p.id == pid) {
                        return i18n::preset_name(lang, &preset.id, &preset.name).to_string();
                    }
                }
                i18n::effect_mode_label(lang, store::current_effect().mode).to_string()
            })
            .truncate()
            .text_xs()
            .font_weight(FontWeight::MEDIUM)
            .text_color(move || {
                let cfg = store::effective_studio_config();
                if !cfg.master_power {
                    theme::text_muted()
                } else {
                    theme::text_primary()
                }
            })
            .transition_colors()
            .duration(180.0)
            .ease_out(),
        )
}

fn master_power_pill() -> impl IntoElement {
    let is_on = move || store::state().with(|s| s.config.get().master_power);

    button()
        .cursor_pointer()
        .on_press(|| store::toggle_power())
        .h(px(26.0))
        .px_2p5()
        .rounded_full()
        .border_1()
        .border_color(move || {
            if is_on() {
                theme::accent_cyan()
            } else {
                theme::border_default()
            }
        })
        .bg(move || {
            if is_on() {
                theme::accent_cyan_dim()
            } else {
                theme::bg_surface()
            }
        })
        .hover(|s| s.bg(theme::bg_hover()))
        .active(|s| s.opacity(0.78))
        .transition_colors()
        .duration(180.0)
        .ease_out()
        .flex_row()
        .items_center()
        .gap_1p5()
        .child(
            svg(ImageSrc::svg_markup(ICON_POWER))
                .size(px(13.0))
                .flex_shrink(0.0)
                .text_color(move || {
                    if is_on() {
                        theme::accent_cyan()
                    } else {
                        theme::text_muted()
                    }
                })
                .transition_colors()
                .duration(180.0)
                .ease_out(),
        )
        .child(
            text(move || tr(store::lang(), TextKey::BtnMasterPower))
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(move || {
                    if is_on() {
                        theme::accent_cyan()
                    } else {
                        theme::text_secondary()
                    }
                })
                .transition_colors()
                .duration(180.0)
                .ease_out(),
        )
        .child(
            view()
                .size(px(6.0))
                .rounded_full()
                .bg(move || {
                    if is_on() {
                        theme::accent_emerald()
                    } else {
                        theme::text_muted()
                    }
                })
                .transition_colors()
                .duration(180.0)
                .ease_out(),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn effect_mode_icons_cover_all_modes_with_valid_svgs() {
        for &mode in EffectMode::ALL {
            let markup = effect_mode_icon(mode);
            let parsed = nsh_core::svg::drawing(markup);
            assert!(
                parsed.is_ok(),
                "EffectMode::{mode:?} icon failed SVG parse: {:?}",
                parsed.err()
            );
        }
    }

    #[test]
    fn active_mode_icon_prioritizes_power_off_then_named_preset_then_effect() {
        let mut cfg = AppConfig::default();
        cfg.master_power = false;
        assert_eq!(active_mode_icon(&cfg, EffectMode::CyberFire), ICON_POWER);

        cfg.master_power = true;
        let preset_id = cfg.presets.first().expect("builtin presets").id.clone();
        cfg.active_preset_id = Some(preset_id);
        assert_eq!(active_mode_icon(&cfg, EffectMode::CyberFire), ICON_PRESETS);

        cfg.active_preset_id = None;
        assert_eq!(active_mode_icon(&cfg, EffectMode::CyberFire), ICON_FLAME);
        assert_eq!(active_mode_icon(&cfg, EffectMode::Starlight), ICON_STAR);
    }

    #[test]
    fn app_logo_data_uri_round_trips_exact_embedded_png() {
        let uri = app_logo_data_uri();
        assert!(
            uri.starts_with("data:image/png;base64,"),
            "expected PNG base64 data URI prefix"
        );
        let (mime, decoded) =
            nsh_core::image::decode_data_uri(uri).expect("nsh_core should decode logo data URI");
        assert_eq!(mime, "image/png");
        assert_eq!(decoded, APP_LOGO_PNG);
        assert!(
            decoded.starts_with(b"\x89PNG\r\n\x1a\n"),
            "decoded bytes must start with PNG magic signature"
        );
    }
}
