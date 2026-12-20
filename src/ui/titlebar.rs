//! Unified 40pt frameless Windows 11 integrated titlebar (adaptive Light & Dark).

use std::f32::consts::{FRAC_PI_2, TAU};

use nsh_base::{button, title_bar};
use nsh_core::canvas::CanvasGradient;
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

/// Crisp 22x22 Direct2D vector Aura Studio brand emblem (luminous conic ring + aurora prism core).
fn brand_logo_mark() -> impl IntoElement {
    canvas(|| {
        let is_dark = nsh_core::prelude::dark();
        let s = 22.0_f32;
        let c = s * 0.5;
        let ring_r = 7.4_f32;

        let conic = CanvasGradient::conic(radians(-FRAC_PI_2), point(px(c), px(c)))
            .add_color_stop(percentage(0.0), rgb(theme::ACCENT_CYAN_BRIGHT))
            .add_color_stop(percentage(0.36), rgb(theme::ACCENT_VIOLET))
            .add_color_stop(percentage(0.68), rgb(theme::ACCENT_PINK))
            .add_color_stop(percentage(1.0), rgb(theme::ACCENT_CYAN_BRIGHT));

        let core_glow = CanvasGradient::radial(
            point(px(c), px(c)),
            px(0.5),
            point(px(c), px(c)),
            px(5.2),
        )
        .add_color_stop(percentage(0.0), theme::rgba_u8(56, 189, 248, 220))
        .add_color_stop(percentage(0.55), theme::rgba_u8(139, 92, 246, 100))
        .add_color_stop(percentage(1.0), theme::rgba_u8(139, 92, 246, 0));

        Painter::new()
            .fill_color(if is_dark { rgb(0x111725) } else { rgb(0x0F172A) })
            .stroke_color(if is_dark {
                theme::rgba_u8(148, 163, 184, 48)
            } else {
                theme::rgba_u8(15, 23, 42, 60)
            })
            .line_width(1.0)
            .begin_path()
            .round_rect(
                bounds(point(px(0.5), px(0.5)), size(px(s - 1.0), px(s - 1.0))),
                px(6.0),
            )
            .fill()
            .stroke()
            .fill_style(core_glow)
            .begin_path()
            .arc(c, c, 5.2, 0.0, TAU)
            .fill()
            .stroke_style(conic)
            .line_width(2.0)
            .begin_path()
            .arc(c, c, ring_r, 0.0, TAU)
            .stroke()
            .fill_color(rgb(0xF8FAFC))
            .begin_path()
            .move_to(c, c - 3.2)
            .line_to(c + 2.6, c)
            .line_to(c, c + 3.2)
            .line_to(c - 2.6, c)
            .close_path()
            .fill()
    })
    .size(px(22.0))
    .flex_shrink(0.0)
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
}
