//! Clean 220px obsidian SaaS left navigation rail with quick brightness and human-friendly
//! controller status footer (zero raw VID:PID or firmware hex clutter).

use nsh_base::{SliderValue, button, slider};
use nsh_core::prelude::*;

use crate::i18n::{self, TextKey, tr};
use crate::store::{self, AppPage};
use crate::ui::icons::{self, ICON_DEVICES, ICON_PRESETS, ICON_SETTINGS, ICON_STUDIO, ICON_SUN};
use crate::ui::theme;

/// Primary 220px SaaS navigation sidebar.
pub fn nav_sidebar() -> impl IntoElement {
    view()
        .w(px(220.0))
        .h_full()
        .flex_shrink(0.0)
        .bg(rgb(theme::BG_SIDEBAR))
        .border_r_1()
        .border_color(rgb(theme::BORDER_SUBTLE))
        .flex_col()
        .justify_between()
        .child(
            view()
                .p_3()
                .gap_1()
                .child(nav_item(
                    AppPage::Studio,
                    ICON_STUDIO,
                    TextKey::NavLightingStudio,
                    false,
                ))
                .child(nav_item(
                    AppPage::Presets,
                    ICON_PRESETS,
                    TextKey::NavPresets,
                    false,
                ))
                .child(nav_item(
                    AppPage::Devices,
                    ICON_DEVICES,
                    TextKey::NavDevicesFans,
                    false,
                ))
                .child(nav_item(
                    AppPage::Settings,
                    ICON_SETTINGS,
                    TextKey::NavSettings,
                    true,
                )),
        )
        .child(sidebar_footer())
}

fn nav_item(
    page: AppPage,
    icon_svg: &'static str,
    label_key: TextKey,
    show_conflict_dot: bool,
) -> impl IntoElement {
    let active = move || store::page() == page;

    button()
        .on_press(move || store::set_page(page))
        .w_full()
        .h(px(36.0))
        .px_2p5()
        .rounded(px(9.0))
        .cursor_pointer()
        .border_1()
        .border_color(move || {
            if active() {
                rgb(theme::BORDER_DEFAULT)
            } else {
                rgba(0x00000000)
            }
        })
        .bg(move || {
            if active() {
                rgb(theme::BG_ACTIVE)
            } else {
                rgba(0x00000000)
            }
        })
        .hover(move |s| {
            if active() {
                s.bg(rgb(theme::BG_ACTIVE))
            } else {
                s.bg(rgb(theme::BG_SURFACE))
            }
        })
        .active(|s| s.opacity(0.85))
        .flex_row()
        .items_center()
        .justify_between()
        .child(
            view()
                .flex_row()
                .items_center()
                .gap_2p5()
                .child(
                    // Sleek 3px cyan active rail indicator
                    view()
                        .w(px(3.0))
                        .h(px(16.0))
                        .rounded_full()
                        .bg(move || {
                            if active() {
                                rgb(theme::ACCENT_CYAN)
                            } else {
                                rgba(0x00000000)
                            }
                        }),
                )
                .child(icons::svg_icon_reactive(icon_svg, 15.0, move || {
                    if active() {
                        rgb(theme::ACCENT_CYAN)
                    } else {
                        rgb(theme::TEXT_SECONDARY)
                    }
                }))
                .child(
                    text(move || tr(store::lang(), label_key))
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(move || {
                            if active() {
                                rgb(theme::TEXT_PRIMARY)
                            } else {
                                rgb(theme::TEXT_SECONDARY)
                            }
                        }),
                ),
        )
        .child(when(
            move || {
                show_conflict_dot
                    && store::state().with(|s| s.asus_conflict.get().has_lighting_conflict())
            },
            || {
                view()
                    .size(px(7.0))
                    .rounded_full()
                    .bg(rgb(theme::ACCENT_AMBER))
            },
        ))
}

fn sidebar_footer() -> impl IntoElement {
    view()
        .p_3()
        .gap_2p5()
        .border_t_1()
        .border_color(rgb(theme::BORDER_SUBTLE))
        .child(quick_brightness_control())
        .child(controller_status_chip())
}

fn quick_brightness_control() -> impl IntoElement {
    view()
        .px_2p5()
        .py_2()
        .rounded(px(9.0))
        .bg(rgb(theme::BG_CARD))
        .border_1()
        .border_color(rgb(theme::BORDER_SUBTLE))
        .gap_1p5()
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_1p5()
                        .child(icons::svg_icon(ICON_SUN, 13.0, theme::ACCENT_CYAN))
                        .child(
                            text(move || tr(store::lang(), TextKey::LabelBrightness))
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(rgb(theme::TEXT_SECONDARY)),
                        ),
                )
                .child(
                    text(move || format!("{}%", store::current_effect().brightness))
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .tabular_nums()
                        .text_color(rgb(theme::TEXT_PRIMARY)),
                ),
        )
        .child(
            slider()
                .min(0.0)
                .max(100.0)
                .step(1.0)
                .value(move || Some(SliderValue::Single(store::current_effect().brightness as f64)))
                .on_change(|next: &SliderValue| {
                    store::set_master_brightness(next.end().round().clamp(0.0, 100.0) as u8);
                })
                .w_full()
                .h(px(16.0))
                .cursor_pointer()
                .flex_row()
                .items_center()
                .track_style(|s| {
                    s.h(px(4.0))
                        .flex_1()
                        .px(px(5.0))
                        .rounded_full()
                        .bg(rgb(theme::BG_TRACK))
                })
                .indicator_style(|s| s.h_full())
                .range_style(|s| s.ml(-px(5.0)).rounded_full().bg(rgb(theme::ACCENT_CYAN)))
                .thumb_style(|s| {
                    s.size(px(12.0))
                        .rounded_full()
                        .bg(rgb(theme::TEXT_PRIMARY))
                        .border_2()
                        .border_color(rgb(theme::ACCENT_CYAN))
                }),
        )
}

/// Human-friendly controller status button (clicks navigate directly to `Devices & Fans`).
/// Strictly free of raw VID:PID / Firmware hex clutter (those belong in Settings -> Diagnostics).
fn controller_status_chip() -> impl IntoElement {
    button()
        .on_press(|| store::set_page(AppPage::Devices))
        .w_full()
        .cursor_pointer()
        .px_2p5()
        .py_2()
        .rounded(px(9.0))
        .bg(rgb(theme::BG_CARD))
        .border_1()
        .border_color(rgb(theme::BORDER_SUBTLE))
        .hover(|s| {
            s.bg(rgb(theme::BG_SURFACE))
                .border_color(rgb(theme::BORDER_DEFAULT))
        })
        .active(|s| s.opacity(0.85))
        .flex_row()
        .items_center()
        .gap_2p5()
        .child(
            view()
                .size(px(8.0))
                .flex_shrink(0.0)
                .rounded_full()
                .bg(move || {
                    let st = store::state().with(|s| s.status.get());
                    if st.controllers.len() >= 2 {
                        let all_virtual = st.controllers.iter().all(|c| c.is_virtual);
                        let any_connected = st.controllers.iter().any(|c| c.connected);
                        if all_virtual {
                            rgb(theme::ACCENT_VIOLET)
                        } else if any_connected {
                            rgb(theme::ACCENT_EMERALD)
                        } else {
                            rgb(theme::ACCENT_AMBER)
                        }
                    } else if st.is_virtual {
                        rgb(theme::ACCENT_VIOLET)
                    } else if st.connected {
                        rgb(theme::ACCENT_EMERALD)
                    } else {
                        rgb(theme::ACCENT_AMBER)
                    }
                }),
        )
        .child(
            view()
                .flex_1()
                .min_w(px(0.0))
                .gap_0p5()
                .child(
                    text(move || {
                        let lang = store::lang();
                        let st = store::state().with(|s| s.status.get());
                        if st.controllers.len() >= 2 {
                            let primary = st
                                .controllers
                                .first()
                                .map(|c| c.display_name.trim())
                                .filter(|name| !name.is_empty())
                                .unwrap_or_else(|| st.display_name.trim());
                            let primary_label = if primary.is_empty() {
                                tr(lang, TextKey::StatusReady)
                            } else {
                                primary
                            };
                            let extra = st.controllers.len() - 1;
                            format!("{primary_label} +{extra}")
                        } else if st.is_virtual && st.display_name.trim().is_empty() {
                            tr(lang, TextKey::StatusDemoMode).to_string()
                        } else if !st.display_name.trim().is_empty() {
                            st.display_name
                        } else {
                            tr(lang, TextKey::StatusDisconnected).to_string()
                        }
                    })
                    .truncate()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(theme::TEXT_PRIMARY)),
                )
                .child(
                    text(move || {
                        let lang = store::lang();
                        let st = store::state().with(|s| s.status.get());
                        if st.controllers.len() >= 2 {
                            let total = st.controllers.len();
                            let connected = st.controllers.iter().filter(|c| c.connected).count();
                            i18n::multi_device_ready_fmt(lang, connected, total)
                        } else if st.is_virtual {
                            tr(lang, TextKey::StatusDemoMode).to_string()
                        } else if st.connected {
                            tr(lang, TextKey::StatusReady).to_string()
                        } else {
                            tr(lang, TextKey::StatusDisconnected).to_string()
                        }
                    })
                    .text_xs()
                    .text_color(rgb(theme::TEXT_MUTED)),
                ),
        )
}
