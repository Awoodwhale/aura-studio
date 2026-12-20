//! Unified 40pt frameless Windows 11 integrated titlebar for Aura Studio v2.
//!
//! Built on `nsh_base::title_bar()` so empty header regions drag/maximize natively while
//! right-side padding automatically reserves space for authentic Win11 `TitleBarControls::System`
//! caption buttons (preserving native rounded corners, DWM shadow, and Snap Layouts).

use std::f32::consts::{FRAC_PI_2, TAU};

use nsh_base::{button, title_bar};
use nsh_core::canvas::CanvasGradient;
use nsh_core::prelude::*;

use crate::i18n::{self, TextKey, tr};
use crate::store::{self, AppPage};
use crate::ui::icons::{self, ICON_EYE, ICON_EYE_OFF, ICON_POWER};
use crate::ui::theme;

/// Unified frameless top header bar spanning the full window width (`40pt` tall).
pub fn unified_titlebar() -> impl IntoElement {
    title_bar()
        .w_full()
        .h(px(40.0))
        .bg(rgb(theme::BG_TITLEBAR))
        .border_b_1()
        .border_color(rgb(theme::BORDER_SUBTLE))
        .justify_between()
        .child(brand_section())
        .child(page_and_preset_section())
        .child(right_actions_section())
}

/// Left 220px brand lockup aligned seamlessly above the 220px sidebar rail.
fn brand_section() -> impl IntoElement {
    view()
        .w(px(220.0))
        .h_full()
        .flex_shrink(0.0)
        .px_4()
        .flex_row()
        .items_center()
        .gap_2p5()
        .border_r_1()
        .border_color(rgb(theme::BORDER_SUBTLE))
        .child(brand_logo_mark())
        .child(
            text(move || tr(store::lang(), TextKey::BrandName))
                .text_sm()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(theme::TEXT_PRIMARY)),
        )
}

/// Crisp 22x22 Direct2D vector Aura Studio brand emblem (luminous conic ring + aurora prism core).
fn brand_logo_mark() -> impl IntoElement {
    canvas(|| {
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
            // Dark obsidian rounded squircle tile
            .fill_color(rgb(0x111725))
            .stroke_color(theme::rgba_u8(148, 163, 184, 48))
            .line_width(1.0)
            .begin_path()
            .round_rect(
                bounds(point(px(0.5), px(0.5)), size(px(s - 1.0), px(s - 1.0))),
                px(6.0),
            )
            .fill()
            .stroke()
            // Inner ambient glow
            .fill_style(core_glow)
            .begin_path()
            .arc(c, c, 5.2, 0.0, TAU)
            .fill()
            // Luminous conic ARGB ring
            .stroke_style(conic)
            .line_width(2.0)
            .begin_path()
            .arc(c, c, ring_r, 0.0, TAU)
            .stroke()
            // Crisp prism diamond core
            .fill_color(rgb(theme::TEXT_PRIMARY))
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

/// Center-left active page heading and live preset/effect indicator pill.
fn page_and_preset_section() -> impl IntoElement {
    view()
        .flex_1()
        .min_w(px(0.0))
        .pl_4()
        .flex_row()
        .items_center()
        .gap_3()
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
            .text_xs()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(theme::TEXT_PRIMARY)),
        )
        .child(view().w(px(1.0)).h(px(14.0)).bg(rgb(theme::BORDER_DEFAULT)))
        .child(
            view().window_drag(false).child(
                button()
                    .cursor_pointer()
                    .on_press(|| store::set_page(AppPage::Presets))
                .px_2p5()
                .py_1()
                .rounded_full()
                .bg(rgb(theme::BG_SURFACE))
                .border_1()
                .border_color(rgb(theme::BORDER_SUBTLE))
                .hover(|s| {
                    s.bg(rgb(theme::BG_HOVER))
                        .border_color(rgb(theme::BORDER_DEFAULT))
                })
                .flex_row()
                .items_center()
                .gap_2()
                .child(view().size(px(7.0)).rounded_full().bg(move || {
                    let cfg = store::state().with(|s| s.config.get());
                    if !cfg.master_power {
                        return rgb(theme::TEXT_MUTED);
                    }
                    let c = store::current_effect().primary;
                    theme::rgb_u8(c.r, c.g, c.b)
                }))
                .child(
                    text(move || {
                        let lang = store::lang();
                        let cfg = store::state().with(|s| s.config.get());
                        if !cfg.master_power {
                            return tr(lang, TextKey::PreviewLightsOff).to_string();
                        }
                        if let Some(ref pid) = cfg.active_preset_id {
                            if let Some(preset) = cfg.presets.iter().find(|p| &p.id == pid) {
                                return i18n::preset_name(lang, &preset.id, &preset.name)
                                    .to_string();
                            }
                        }
                        i18n::effect_mode_label(lang, store::current_effect().mode).to_string()
                    })
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(theme::TEXT_SECONDARY)),
                ),
            ),
        )
}

/// Right-hand quick controls placed directly left of the native Win11 caption buttons.
fn right_actions_section() -> impl IntoElement {
    view()
        .window_drag(false)
        .flex_row()
        .items_center()
        .gap_2()
        .pr_2()
        .child(when(
            || store::page() == AppPage::Studio,
            || {
                let collapsed = store::preview_collapsed;
                button()
                    .cursor_pointer()
                    .on_press(|| store::toggle_preview_collapsed())
                    .h(px(26.0))
                    .px_2p5()
                    .rounded(px(7.0))
                    .bg(rgb(theme::BG_SURFACE))
                    .border_1()
                    .border_color(rgb(theme::BORDER_SUBTLE))
                    .hover(|s| {
                        s.bg(rgb(theme::BG_HOVER))
                            .border_color(rgb(theme::BORDER_DEFAULT))
                    })
                    .active(|s| s.opacity(0.8))
                    .flex_row()
                    .items_center()
                    .gap_1p5()
                    .child(
                        when(collapsed, || icons::svg_icon(ICON_EYE, 13.0, theme::TEXT_SECONDARY))
                            .otherwise(|| {
                                icons::svg_icon(ICON_EYE_OFF, 13.0, theme::TEXT_SECONDARY)
                            }),
                    )
                    .child(
                        text(move || {
                            let lang = store::lang();
                            if collapsed() {
                                tr(lang, TextKey::PreviewExpand)
                            } else {
                                tr(lang, TextKey::PreviewCollapse)
                            }
                        })
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(theme::TEXT_SECONDARY)),
                    )
            },
        ))
        .child(master_power_pill())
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
                rgb(theme::ACCENT_CYAN)
            } else {
                rgb(theme::BORDER_DEFAULT)
            }
        })
        .bg(move || {
            if is_on() {
                rgb(theme::ACCENT_CYAN_DIM)
            } else {
                rgb(theme::BG_SURFACE)
            }
        })
        .hover(|s| s.bg(rgb(theme::BG_HOVER)))
        .active(|s| s.opacity(0.78))
        .flex_row()
        .items_center()
        .gap_1p5()
        .child(icons::svg_icon_reactive(ICON_POWER, 13.0, move || {
            if is_on() {
                rgb(theme::ACCENT_CYAN)
            } else {
                rgb(theme::TEXT_MUTED)
            }
        }))
        .child(
            text(move || tr(store::lang(), TextKey::BtnMasterPower))
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(move || {
                    if is_on() {
                        rgb(theme::ACCENT_CYAN)
                    } else {
                        rgb(theme::TEXT_SECONDARY)
                    }
                }),
        )
        .child(view().size(px(6.0)).rounded_full().bg(move || {
            if is_on() {
                rgb(theme::ACCENT_EMERALD)
            } else {
                rgb(theme::TEXT_MUTED)
            }
        }))
}
