//! Reusable dark-console styled NSH controls (reactive multi-language labels).

use nsh_base::{SliderValue, button, slider, switch};
use nsh_core::prelude::*;

use crate::ui::theme;

pub fn section_title(label: impl IntoReactive<SharedString>) -> impl IntoElement {
    text(label)
        .text_xs()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(theme::TEXT_MUTED))
}

pub fn card() -> View {
    view()
        .rounded(px(12.0))
        .bg(rgb(theme::BG_SURFACE))
        .border_1()
        .border_color(rgb(theme::BORDER_SUBTLE))
        .p_4()
        .gap_3()
}

pub fn styled_switch(
    label: impl IntoReactive<SharedString>,
    checked: impl Fn() -> bool + 'static,
    on_change: impl Fn(bool) + 'static,
) -> impl IntoElement {
    switch()
        .checked(checked)
        .on_change(move |v: &bool| on_change(*v))
        .flex_row()
        .items_center()
        .justify_between()
        .gap_3()
        .track_style(|s| {
            s.w(px(40.0))
                .h(px(22.0))
                .p(px(2.0))
                .rounded_full()
                .bg(rgb(theme::BG_TRACK))
                .checked(|c| c.bg(rgb(theme::ACCENT_CYAN)))
        })
        .thumb_style(|s| {
            s.size(px(18.0))
                .rounded_full()
                .bg(rgb(theme::TEXT_PRIMARY))
                .checked(|c| c.translate_x(px(18.0)))
        })
        .child(text(label).text_sm().text_color(rgb(theme::TEXT_PRIMARY)))
}

#[allow(clippy::too_many_arguments)]
pub fn labeled_slider(
    label: impl Fn() -> &'static str + Clone + 'static,
    min: f64,
    max: f64,
    step: f64,
    accent: Rgba,
    value_fn: impl Fn() -> f64 + 'static + Clone,
    value_label: impl Fn(f64) -> String + 'static,
    on_change: impl Fn(f64) + 'static,
) -> impl IntoElement {
    let v_for_text = value_fn.clone();
    let label_for_a11y = label.clone();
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
                    text(move || value_label(v_for_text()))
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
                .value(move || Some(SliderValue::Single(value_fn())))
                .accessibility_label(move || Some(SharedString::from(label_for_a11y())))
                .on_change(move |next: &SliderValue| on_change(next.end()))
                .w_full()
                .flex_row()
                .items_center()
                .track_style(|s| {
                    s.h(px(6.0))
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

pub fn action_button(
    label: impl IntoReactive<SharedString>,
    accent: bool,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    button()
        .on_press(on_press)
        .px_3()
        .py_1p5()
        .rounded(px(8.0))
        .border_1()
        .border_color(if accent {
            rgb(theme::ACCENT_CYAN)
        } else {
            rgb(theme::BORDER_STRONG)
        })
        .bg(if accent {
            rgb(theme::ACCENT_CYAN_DIM)
        } else {
            rgb(theme::BG_ELEVATED)
        })
        .hover(|s| s.bg(rgb(theme::BG_HOVER)))
        .active(|s| s.opacity(0.75))
        .child(
            text(label)
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(if accent {
                    rgb(theme::ACCENT_CYAN)
                } else {
                    rgb(theme::TEXT_PRIMARY)
                }),
        )
}
