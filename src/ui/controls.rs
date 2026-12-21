//! Reusable Light & Dark adaptive SaaS UI controls shared across Studio, Presets, Devices, and Settings.

use nsh_base::{ButtonElement, SliderValue, TooltipElement, button, slider, switch, tooltip};
use nsh_core::prelude::*;

use crate::i18n::{TextKey, tr};
use crate::store;
use crate::ui::icons::{ICON_REFRESH, svg_icon_adaptive};
use crate::ui::theme;

/// Standard adaptive SaaS content card (`12px` radius, hairline border).
pub fn card() -> View {
    view()
        .rounded(px(12.0))
        .bg(theme::bg_card())
        .border_1()
        .border_color(theme::border_subtle())
        .p_4()
        .gap_3()
}

/// Clean SaaS card / group section heading.
pub fn section_title(label: impl Fn() -> &'static str + 'static) -> impl IntoElement {
    text(label)
        .text_xs()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme::text_secondary())
}

/// Primary (cyan accent) or secondary (surface) action button with adaptive Light/Dark hover states.
pub fn action_button(
    label: impl Fn() -> &'static str + 'static,
    primary: bool,
    on_click: impl Fn() + 'static,
) -> impl IntoElement {
    button()
        .on_press(on_click)
        .cursor_pointer()
        .px_3()
        .py_1p5()
        .rounded(px(8.0))
        .border_1()
        .border_color(if primary {
            theme::accent_cyan()
        } else {
            theme::border_default()
        })
        .bg(if primary {
            theme::accent_cyan_dim()
        } else {
            theme::bg_elevated()
        })
        .hover(move |s| {
            if primary {
                s.bg(theme::accent_cyan_hover())
                    .border_color(theme::accent_cyan_bright())
            } else {
                s.bg(theme::bg_hover())
                    .border_color(theme::border_strong())
            }
        })
        .active(|s| s.opacity(0.78))
        .items_center()
        .justify_center()
        .child(
            text(label)
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(if primary {
                    theme::accent_cyan()
                } else {
                    theme::text_primary()
                }),
        )
}

/// Full-width SaaS toggle switch (label on left, animated pill switch on right).
pub fn styled_switch(
    label: impl Fn() -> &'static str + 'static,
    value: impl Fn() -> bool + 'static,
    on_change: impl Fn(bool) + 'static,
) -> impl IntoElement {
    switch()
        .checked(value)
        .on_change(move |v: &bool| on_change(*v))
        .w_full()
        .cursor_pointer()
        .flex_row_reverse()
        .items_center()
        .justify_between()
        .gap_3()
        .track_style(|s| {
            s.w(px(38.0))
                .h(px(20.0))
                .p(px(2.0))
                .rounded_full()
                .bg(theme::bg_track())
                .border_1()
                .border_color(theme::border_default())
                .checked(|c| {
                    c.bg(theme::accent_cyan())
                        .border_color(theme::accent_cyan())
                })
        })
        .thumb_style(|s| {
            s.size(px(14.0))
                .rounded_full()
                .bg(theme::adaptive(0xFFFFFF, 0xF1F5F9))
                .checked(|c| c.translate_x(px(18.0)))
        })
        .child(
            text(label)
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(theme::text_primary()),
        )
}

/// Precision SaaS horizontal slider with reactive label, tabular readout, and accent track fill.
#[allow(clippy::too_many_arguments)]
pub fn labeled_slider(
    label: impl Fn() -> &'static str + 'static,
    value_text: impl Fn() -> String + 'static,
    min: f64,
    max: f64,
    step: f64,
    accent_hex: u32,
    value: impl Fn() -> f64 + 'static,
    on_change: impl Fn(f64) + 'static,
) -> impl IntoElement {
    let accent = rgb(accent_hex);

    view()
        .w_full()
        .gap_1p5()
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    text(label)
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme::text_secondary()),
                )
                .child(
                    text(value_text)
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .tabular_nums()
                        .text_color(theme::text_primary()),
                ),
        )
        .child(
            slider()
                .min(min)
                .max(max)
                .step(step)
                .value(move || Some(SliderValue::Single(value())))
                .on_change(move |next: &SliderValue| on_change(next.end()))
                .w_full()
                .h(px(18.0))
                .cursor_pointer()
                .flex_row()
                .items_center()
                .track_style(|s| {
                    s.h(px(5.0))
                        .flex_1()
                        .px(px(6.0))
                        .rounded_full()
                        .bg(theme::bg_track())
                })
                .indicator_style(|s| s.h_full())
                .range_style(move |s| s.ml(-px(6.0)).rounded_full().bg(accent))
                .thumb_style(move |s| {
                    s.size(px(14.0))
                        .rounded_full()
                        .bg(theme::adaptive(0xFFFFFF, 0xF1F5F9))
                        .border_2()
                        .border_color(accent)
                }),
        )
}

/// Compact semantic pill status badge (`fg_hex` text on soft tint pill with subtle accent hairline).
pub fn status_badge(
    label: impl Fn() -> String + 'static,
    fg_hex: u32,
    bg_hex: u32,
) -> impl IntoElement {
    let fg_r = ((fg_hex >> 16) & 0xFF) as u8;
    let fg_g = ((fg_hex >> 8) & 0xFF) as u8;
    let fg_b = (fg_hex & 0xFF) as u8;

    let adaptive_fg = match fg_hex {
        theme::ACCENT_CYAN => theme::accent_cyan(),
        theme::ACCENT_VIOLET => theme::accent_violet(),
        theme::ACCENT_EMERALD => theme::accent_emerald(),
        theme::ACCENT_AMBER => theme::accent_amber(),
        theme::ACCENT_DANGER => theme::accent_danger(),
        theme::TEXT_SECONDARY => theme::text_secondary(),
        theme::TEXT_MUTED => theme::text_muted(),
        _ => theme::solid(rgb(fg_hex)),
    };

    let adaptive_bg = match bg_hex {
        theme::ACCENT_CYAN_DIM => theme::accent_cyan_dim(),
        theme::ACCENT_VIOLET_DIM => theme::accent_violet_dim(),
        theme::ACCENT_EMERALD_DIM => theme::accent_emerald_dim(),
        theme::ACCENT_WARN_DIM => theme::accent_warn_dim(),
        theme::ACCENT_DANGER_DIM => theme::accent_danger_dim(),
        theme::BG_SURFACE => theme::bg_surface(),
        theme::BG_ELEVATED => theme::bg_elevated(),
        _ => theme::solid(rgb(bg_hex)),
    };

    view()
        .px_2p5()
        .py_0p5()
        .rounded_full()
        .bg(adaptive_bg)
        .border_1()
        .border_color(theme::rgba_u8(fg_r, fg_g, fg_b, 85))
        .items_center()
        .justify_center()
        .child(
            text(label)
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(adaptive_fg),
        )
}

/// Shared asynchronous hardware & telemetry refresh button with animated spin feedback.
pub fn refresh_devices_button() -> impl IntoElement {
    button()
        .on_press(|| store::refresh_devices())
        .cursor_pointer()
        .px_3()
        .py_1p5()
        .rounded(px(8.0))
        .border_1()
        .border_color(move || {
            if store::is_refreshing() {
                theme::accent_cyan()
            } else {
                theme::border_default()
            }
        })
        .bg(theme::bg_elevated())
        .hover(|s| {
            s.bg(theme::bg_hover()).border_color(move || {
                if store::is_refreshing() {
                    theme::accent_cyan()
                } else {
                    theme::border_strong()
                }
            })
        })
        .active(|s| s.opacity(0.78))
        .transition_colors()
        .duration(180.0_f32)
        .ease_out()
        .flex_row()
        .items_center()
        .justify_center()
        .gap_1p5()
        .child(
            when(store::is_refreshing, || refresh_icon_box(true))
                .otherwise(|| refresh_icon_box(false)),
        )
        .child(
            text(move || tr(store::lang(), TextKey::BtnReconnect))
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme::text_primary()),
        )
}

fn refresh_icon_box(spinning: bool) -> View {
    let base = view()
        .size(px(14.0))
        .items_center()
        .justify_center()
        .child(svg_icon_adaptive(ICON_REFRESH, 13.0, theme::accent_cyan()));
    if spinning {
        base.animate_spin()
    } else {
        base.animate_none()
    }
}

// ---------------------------------------------------------------------------
// Internal UI helpers shared across Studio, Presets, Preview, Sidebar, Titlebar
// ---------------------------------------------------------------------------

/// Color scheme for stateful toggle / tab / pill buttons.
#[derive(Clone, Copy)]
pub(crate) struct TogglePalette {
    pub active_bg: AdaptiveColor,
    pub active_border: AdaptiveColor,
    pub active_hover: AdaptiveColor,
    pub inactive_bg: AdaptiveColor,
    pub inactive_border: AdaptiveColor,
}

impl TogglePalette {
    pub(crate) fn cyan_surface() -> Self {
        Self {
            active_bg: theme::accent_cyan_dim(),
            active_border: theme::accent_cyan(),
            active_hover: theme::accent_cyan_hover(),
            inactive_bg: theme::bg_surface(),
            inactive_border: theme::border_subtle(),
        }
    }

    pub(crate) fn cyan_transparent() -> Self {
        Self {
            active_bg: theme::accent_cyan_dim(),
            active_border: theme::accent_cyan(),
            active_hover: theme::accent_cyan_hover(),
            inactive_bg: theme::transparent(),
            inactive_border: theme::transparent(),
        }
    }

    pub(crate) fn cyan_card() -> Self {
        Self {
            active_bg: theme::accent_cyan_dim(),
            active_border: theme::accent_cyan(),
            active_hover: theme::accent_cyan_hover(),
            inactive_bg: theme::bg_card(),
            inactive_border: theme::border_default(),
        }
    }
}

/// Reusable stateful toggle pill / tab button with reactive border, background, and hover.
pub(crate) fn toggle_button(
    h_pt: f32,
    radius_pt: f32,
    palette: TogglePalette,
    selected: impl Fn() -> bool + Copy + 'static,
    on_click: impl Fn() + 'static,
) -> ButtonElement {
    button()
        .on_press(on_click)
        .cursor_pointer()
        .h(px(h_pt))
        .rounded(px(radius_pt))
        .border_1()
        .border_color(move || {
            if selected() {
                palette.active_border
            } else {
                palette.inactive_border
            }
        })
        .bg(move || {
            if selected() {
                palette.active_bg
            } else {
                palette.inactive_bg
            }
        })
        .hover(move |s| {
            if selected() {
                s.bg(palette.active_hover)
            } else {
                s.bg(theme::bg_hover())
            }
        })
        .flex_row()
        .items_center()
}

/// Standard secondary surface pill button (`bg_surface`, `border_default`, hover highlight).
pub(crate) fn surface_button(
    h_pt: f32,
    radius_pt: f32,
    on_click: impl Fn() + 'static,
) -> ButtonElement {
    button()
        .on_press(on_click)
        .cursor_pointer()
        .h(px(h_pt))
        .rounded(px(radius_pt))
        .bg(theme::bg_surface())
        .border_1()
        .border_color(theme::border_default())
        .hover(|s| s.bg(theme::bg_hover()).border_color(theme::border_strong()))
        .active(|s| s.opacity(0.8))
        .flex_row()
        .items_center()
}

/// Soft cyan call-to-action pill button (`accent_cyan_dim` fill + `accent_cyan` border).
pub(crate) fn cyan_cta_button(
    h_pt: f32,
    radius_pt: f32,
    on_click: impl Fn() + 'static,
) -> ButtonElement {
    button()
        .on_press(on_click)
        .cursor_pointer()
        .h(px(h_pt))
        .rounded(px(radius_pt))
        .bg(theme::accent_cyan_dim())
        .border_1()
        .border_color(theme::accent_cyan())
        .hover(|s| {
            s.bg(theme::accent_cyan_hover())
                .border_color(theme::accent_cyan_bright())
        })
        .active(|s| s.opacity(0.82))
        .flex_row()
        .items_center()
}

/// Adaptive compact pill badge with explicit foreground, background, and border tokens.
pub(crate) fn pill_badge(
    label: impl Fn() -> String + 'static,
    fg: AdaptiveColor,
    bg: AdaptiveColor,
    border: AdaptiveColor,
) -> View {
    view()
        .px_2()
        .py_0p5()
        .rounded_full()
        .bg(bg)
        .border_1()
        .border_color(border)
        .items_center()
        .justify_center()
        .child(
            text(label)
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(fg),
        )
}

/// Adaptive elevated tooltip popup with configurable placement and show delay.
pub(crate) fn styled_tooltip(
    placement: Placement,
    delay_ms: f64,
    label: impl Fn() -> String + 'static,
) -> TooltipElement {
    tooltip()
        .placement(placement)
        .delay(delay_ms)
        .px_2p5()
        .py_1()
        .rounded(px(6.0))
        .bg(theme::bg_elevated())
        .border_1()
        .border_color(theme::border_default())
        .child(
            text(label)
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(theme::text_primary()),
        )
}

/// Layout callback that tracks an element's width into a `Signal<f32>` once above `min_w`.
pub(crate) fn track_width(sig: Signal<f32>, min_w: f32) -> impl Fn(&Bounds<Points>) + 'static {
    move |ev: &Bounds<Points>| {
        let w = ev.size.width.0;
        if w > min_w && (w - sig.get_untracked()).abs() > 1.0 {
            sig.set(w);
        }
    }
}
