//! Reusable obsidian SaaS UI controls shared across Studio, Presets, Devices, and Settings.

use nsh_base::{SliderValue, button, slider, switch};
use nsh_core::prelude::*;

use crate::ui::theme;

/// Standard obsidian SaaS content card (`BG_CARD`, `12px` radius, subtle hairline border).
pub fn card() -> View {
    view()
        .rounded(px(12.0))
        .bg(rgb(theme::BG_CARD))
        .border_1()
        .border_color(rgb(theme::BORDER_SUBTLE))
        .p_4()
        .gap_3()
}

/// Clean SaaS card / group section heading.
pub fn section_title(label: impl Fn() -> &'static str + 'static) -> impl IntoElement {
    text(label)
        .text_xs()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(theme::TEXT_SECONDARY))
}

/// Primary (cyan accent) or secondary (dark slate) action button with smooth hover/press states.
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
            rgb(theme::ACCENT_CYAN)
        } else {
            rgb(theme::BORDER_DEFAULT)
        })
        .bg(if primary {
            rgb(theme::ACCENT_CYAN_DIM)
        } else {
            rgb(theme::BG_ELEVATED)
        })
        .hover(move |s| {
            if primary {
                s.bg(rgb(0x14354F)).border_color(rgb(theme::ACCENT_CYAN_BRIGHT))
            } else {
                s.bg(rgb(theme::BG_HOVER)).border_color(rgb(theme::BORDER_STRONG))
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
                    rgb(theme::ACCENT_CYAN)
                } else {
                    rgb(theme::TEXT_PRIMARY)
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
                .bg(rgb(theme::BG_TRACK))
                .border_1()
                .border_color(rgb(theme::BORDER_DEFAULT))
                .checked(|c| {
                    c.bg(rgb(theme::ACCENT_CYAN))
                        .border_color(rgb(theme::ACCENT_CYAN))
                })
        })
        .thumb_style(|s| {
            s.size(px(14.0))
                .rounded_full()
                .bg(rgb(theme::TEXT_PRIMARY))
                .checked(|c| c.translate_x(px(18.0)))
        })
        .child(
            text(label)
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(theme::TEXT_PRIMARY)),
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
                        .text_color(rgb(theme::TEXT_SECONDARY)),
                )
                .child(
                    text(value_text)
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .tabular_nums()
                        .text_color(rgb(theme::TEXT_PRIMARY)),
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
                        .bg(rgb(theme::BG_TRACK))
                })
                .indicator_style(|s| s.h_full())
                .range_style(move |s| s.ml(-px(6.0)).rounded_full().bg(accent))
                .thumb_style(move |s| {
                    s.size(px(14.0))
                        .rounded_full()
                        .bg(rgb(theme::TEXT_PRIMARY))
                        .border_2()
                        .border_color(accent)
                }),
        )
}

/// Compact semantic pill status badge (`fg_hex` text on `bg_hex` pill with subtle accent hairline).
pub fn status_badge(
    label: impl Fn() -> String + 'static,
    fg_hex: u32,
    bg_hex: u32,
) -> impl IntoElement {
    let fg_r = ((fg_hex >> 16) & 0xFF) as u8;
    let fg_g = ((fg_hex >> 8) & 0xFF) as u8;
    let fg_b = (fg_hex & 0xFF) as u8;

    view()
        .px_2p5()
        .py_0p5()
        .rounded_full()
        .bg(rgb(bg_hex))
        .border_1()
        .border_color(theme::rgba_u8(fg_r, fg_g, fg_b, 70))
        .items_center()
        .justify_center()
        .child(
            text(label)
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(fg_hex)),
        )
}
