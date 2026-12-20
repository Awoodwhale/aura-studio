//! Clean 220px adaptive Light/Dark SaaS left navigation rail with quick brightness and
//! human-friendly controller status footer.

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
        .bg(theme::bg_sidebar())
        .border_r_1()
        .border_color(theme::border_subtle())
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
                theme::border_default()
            } else {
                theme::transparent()
            }
        })
        .bg(move || {
            if active() {
                theme::bg_active()
            } else {
                theme::transparent()
            }
        })
        .hover(move |s| {
            if active() {
                s.bg(theme::bg_active())
            } else {
                s.bg(theme::bg_hover())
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
                                theme::accent_cyan()
                            } else {
                                theme::transparent()
                            }
                        }),
                )
                .child(icons::svg_icon_adaptive_reactive(icon_svg, 15.0, move || {
                    if active() {
                        theme::accent_cyan()
                    } else {
                        theme::text_secondary()
                    }
                }))
                .child(
                    text(move || tr(store::lang(), label_key))
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(move || {
                            if active() {
                                theme::text_primary()
                            } else {
                                theme::text_secondary()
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
                    .bg(theme::accent_amber())
            },
        ))
}

fn sidebar_footer() -> impl IntoElement {
    view()
        .p_3()
        .gap_2p5()
        .border_t_1()
        .border_color(theme::border_subtle())
        .child(quick_brightness_control())
        .child(controller_status_chip())
}

fn quick_brightness_control() -> impl IntoElement {
    view()
        .px_2p5()
        .py_2()
        .rounded(px(9.0))
        .bg(theme::bg_card())
        .border_1()
        .border_color(theme::border_subtle())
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
                        .child(icons::svg_icon_adaptive(ICON_SUN, 13.0, theme::accent_cyan()))
                        .child(
                            text(move || tr(store::lang(), TextKey::LabelBrightness))
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(theme::text_secondary()),
                        ),
                )
                .child(
                    text(move || format!("{}%", store::current_effect().brightness))
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .tabular_nums()
                        .text_color(theme::text_primary()),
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
                        .bg(theme::bg_track())
                })
                .indicator_style(|s| s.h_full())
                .range_style(|s| s.ml(-px(5.0)).rounded_full().bg(theme::accent_cyan()))
                .thumb_style(|s| {
                    s.size(px(12.0))
                        .rounded_full()
                        .bg(theme::adaptive(0xFFFFFF, 0xF1F5F9))
                        .border_2()
                        .border_color(theme::accent_cyan())
                }),
        )
}

/// Human-friendly controller status button (clicks navigate directly to `Devices & Fans`).
fn controller_status_chip() -> impl IntoElement {
    button()
        .on_press(|| store::set_page(AppPage::Devices))
        .w_full()
        .cursor_pointer()
        .px_2p5()
        .py_2()
        .rounded(px(9.0))
        .bg(theme::bg_card())
        .border_1()
        .border_color(theme::border_subtle())
        .hover(|s| {
            s.bg(theme::bg_hover())
                .border_color(theme::border_default())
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
                            theme::accent_violet()
                        } else if any_connected {
                            theme::accent_emerald()
                        } else {
                            theme::accent_amber()
                        }
                    } else if st.is_virtual {
                        theme::accent_violet()
                    } else if st.connected {
                        theme::accent_emerald()
                    } else {
                        theme::accent_amber()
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
                    .text_color(theme::text_primary()),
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
                    .text_color(theme::text_muted()),
                ),
        )
}
