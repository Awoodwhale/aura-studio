//! Collapsible adaptive Light/Dark SaaS left navigation rail (`220px` expanded ↔ `64px` icon rail)
//! with quick brightness control and human-friendly controller status footer.

use nsh_base::{SliderValue, button, slider, tooltip};
use nsh_core::element::ImageSrc;
use nsh_core::prelude::*;
use nsh_core::{LayoutAnimation, LayoutCurve, LayoutProperty, LayoutTransition};

use crate::engine::DeviceStatusSnapshot;
use crate::i18n::{self, ResolvedLang, TextKey, tr};
use crate::store::{self, AppPage};
use crate::ui::icons::{
    self, ICON_DEVICES, ICON_PANEL_LEFT_CLOSE, ICON_PANEL_LEFT_OPEN, ICON_PRESETS, ICON_SETTINGS,
    ICON_STUDIO, ICON_SUN,
};
use crate::ui::theme;

pub const SIDEBAR_EXPANDED_W: f32 = 220.0;
pub const SIDEBAR_COLLAPSED_W: f32 = 64.0;

/// Smoothly animate sidebar width changes and footer cross-fades via NSH `animate_layout`.
pub fn toggle_sidebar_animated() {
    animate_layout(LayoutAnimation {
        create: Some(LayoutTransition {
            curve: LayoutCurve::EaseOut,
            property: LayoutProperty::Opacity,
            duration_ms: 210.0,
            delay_ms: 45.0,
        }),
        update: Some(LayoutTransition::new(LayoutCurve::EaseInEaseOut, 240.0)),
        delete: Some(LayoutTransition {
            curve: LayoutCurve::EaseIn,
            property: LayoutProperty::Opacity,
            duration_ms: 140.0,
            delay_ms: 0.0,
        }),
    });
    store::toggle_sidebar_collapsed();
}

/// Primary collapsible SaaS navigation sidebar (`220px` expanded, `64px` icon rail).
pub fn nav_sidebar() -> impl IntoElement {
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
        .bg(theme::bg_sidebar())
        .border_r_1()
        .border_color(theme::border_subtle())
        .flex_col()
        .justify_between()
        .child(
            view()
                .px(px(8.0))
                .py(px(10.0))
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

fn sidebar_tooltip(label: impl Fn() -> String + 'static) -> nsh_base::TooltipElement {
    tooltip()
        .placement(Placement::Right)
        .delay(220.0)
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

fn nav_item(
    page: AppPage,
    icon_svg: &'static str,
    label_key: TextKey,
    show_conflict_dot: bool,
) -> impl IntoElement {
    let active = move || store::page() == page;
    let collapsed = store::sidebar_collapsed;

    let btn = button()
        .on_press(move || store::set_page(page))
        .w_full()
        .h(px(42.0))
        .rounded(px(9.0))
        .overflow_hidden()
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
        .transition_colors()
        .duration(180.0)
        .ease_out()
        .flex_row()
        .items_center()
        .child(
            view()
                .relative()
                .w_full()
                .h_full()
                .overflow_hidden()
                .flex_row()
                .items_center()
                .child(
                    // Persistent active left indicator bar with smooth opacity fade
                    view()
                        .absolute()
                        .left(px(3.0))
                        .top(px(11.0))
                        .w(px(3.0))
                        .h(px(18.0))
                        .rounded_full()
                        .bg(theme::accent_cyan())
                        .opacity(move || if active() { 1.0_f32 } else { 0.0_f32 })
                        .transition_opacity()
                        .duration(200.0)
                        .ease_out(),
                )
                .child(
                    // Fixed 46px icon slot stays dead-centered in the 48px collapsed button (64 - 16)
                    view()
                        .w(px(46.0))
                        .h_full()
                        .flex_shrink(0.0)
                        .items_center()
                        .justify_center()
                        .child(
                            svg(ImageSrc::svg_markup(icon_svg))
                                .size(px(17.0))
                                .text_color(move || {
                                    if active() {
                                        theme::accent_cyan()
                                    } else {
                                        theme::text_secondary()
                                    }
                                })
                                .transition_colors()
                                .duration(180.0)
                                .ease_out(),
                        ),
                )
                .child(
                    // Persistent major-category label smoothly fades on collapse/expand
                    view()
                        .flex_1()
                        .min_w(px(0.0))
                        .overflow_hidden()
                        .pr(px(if show_conflict_dot { 22.0 } else { 8.0 }))
                        .flex_row()
                        .items_center()
                        .opacity(move || if collapsed() { 0.0_f32 } else { 1.0_f32 })
                        .transition_opacity()
                        .duration(180.0)
                        .ease_out()
                        .child(
                            text(move || tr(store::lang(), label_key))
                                .truncate()
                                .text_sm()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(move || {
                                    if active() {
                                        theme::text_primary()
                                    } else {
                                        theme::text_secondary()
                                    }
                                })
                                .transition_colors()
                                .duration(180.0)
                                .ease_out(),
                        ),
                )
                .child(when(
                    move || {
                        show_conflict_dot
                            && store::state()
                                .with(|s| s.asus_conflict.get().has_lighting_conflict())
                    },
                    move || {
                        view()
                            .absolute()
                            .top(move || px(if collapsed() { 7.0 } else { 16.5 }))
                            .right(move || px(if collapsed() { 7.0 } else { 10.0 }))
                            .size(px(7.0))
                            .rounded_full()
                            .bg(theme::accent_amber())
                    },
                )),
        );

    btn.tooltip(sidebar_tooltip(move || {
        tr(store::lang(), label_key).to_string()
    }))
}

fn sidebar_footer() -> impl IntoElement {
    let collapsed = store::sidebar_collapsed;

    view()
        .px(px(8.0))
        .py(px(10.0))
        .gap_2()
        .overflow_hidden()
        .border_t_1()
        .border_color(theme::border_subtle())
        .child(when(collapsed, compact_footer_controls).otherwise(expanded_footer_controls))
}

fn expanded_footer_controls() -> impl IntoElement {
    view()
        .w_full()
        .gap_2p5()
        .child(quick_brightness_control())
        .child(controller_status_chip())
        .child(sidebar_collapse_footer_row())
}

fn controller_counts(st: &DeviceStatusSnapshot) -> (usize, usize) {
    if !st.controllers.is_empty() {
        let total = st.controllers.len();
        let connected = st.controllers.iter().filter(|c| c.connected).count();
        (connected, total)
    } else {
        (usize::from(st.connected), 1)
    }
}

fn format_controller_ratio(st: &DeviceStatusSnapshot) -> String {
    let (connected, total) = controller_counts(st);
    format!("{connected}/{total}")
}

fn controller_status_tooltip(lang: ResolvedLang, st: &DeviceStatusSnapshot) -> String {
    let status_label = if st.controllers.len() >= 2 {
        let (connected, total) = controller_counts(st);
        if st.controllers.iter().all(|c| c.is_virtual) {
            tr(lang, TextKey::StatusDemoMode).to_string()
        } else {
            i18n::multi_device_ready_fmt(lang, connected, total)
        }
    } else if st.is_virtual {
        tr(lang, TextKey::StatusDemoMode).to_string()
    } else if st.connected {
        tr(lang, TextKey::StatusReady).to_string()
    } else {
        tr(lang, TextKey::StatusDisconnected).to_string()
    };

    let names: Vec<&str> = st
        .controllers
        .iter()
        .map(|c| c.display_name.trim())
        .filter(|name| !name.is_empty())
        .collect();

    let name_summary = if !names.is_empty() {
        names.join(" · ")
    } else if !st.display_name.trim().is_empty() {
        st.display_name.trim().to_string()
    } else {
        tr(lang, TextKey::NavDevicesFans).to_string()
    };

    format!("{name_summary} — {status_label}")
}

fn compact_footer_controls() -> impl IntoElement {
    view()
        .w_full()
        .items_center()
        .gap_2()
        .child(
            view()
                .w_full()
                .py_1p5()
                .rounded(px(8.0))
                .bg(theme::bg_card())
                .border_1()
                .border_color(theme::border_subtle())
                .items_center()
                .justify_center()
                .gap_0p5()
                .child(icons::svg_icon_adaptive(
                    ICON_SUN,
                    13.0,
                    theme::accent_cyan(),
                ))
                .child(
                    text(move || format!("{}%", store::current_effect().brightness))
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .tabular_nums()
                        .text_color(theme::text_primary()),
                )
                .tooltip(sidebar_tooltip(move || {
                    format!(
                        "{}: {}%",
                        tr(store::lang(), TextKey::LabelBrightness),
                        store::current_effect().brightness
                    )
                })),
        )
        .child(
            button()
                .on_press(|| store::set_page(AppPage::Devices))
                .w_full()
                .py_1p5()
                .cursor_pointer()
                .rounded(px(8.0))
                .bg(theme::bg_card())
                .border_1()
                .border_color(theme::border_subtle())
                .hover(|s| {
                    s.bg(theme::bg_hover())
                        .border_color(theme::border_default())
                })
                .active(|s| s.opacity(0.85))
                .transition_colors()
                .duration(180.0)
                .ease_out()
                .flex_row()
                .items_center()
                .justify_center()
                .gap_1()
                .child(controller_status_dot())
                .child(
                    text(move || {
                        let st = store::state().with(|s| s.status.get());
                        format_controller_ratio(&st)
                    })
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .tabular_nums()
                    .text_color(theme::text_primary()),
                )
                .tooltip(sidebar_tooltip(move || {
                    let lang = store::lang();
                    let st = store::state().with(|s| s.status.get());
                    controller_status_tooltip(lang, &st)
                })),
        )
        .child(
            button()
                .on_press(toggle_sidebar_animated)
                .w_full()
                .h(px(30.0))
                .cursor_pointer()
                .rounded(px(8.0))
                .bg(theme::transparent())
                .hover(|s| s.bg(theme::bg_hover()))
                .active(|s| s.opacity(0.85))
                .transition_colors()
                .duration(180.0)
                .ease_out()
                .items_center()
                .justify_center()
                .child(icons::svg_icon_adaptive(
                    ICON_PANEL_LEFT_OPEN,
                    15.0,
                    theme::text_secondary(),
                ))
                .tooltip(sidebar_tooltip(move || {
                    tr(store::lang(), TextKey::SidebarExpand).to_string()
                })),
        )
}

fn sidebar_collapse_footer_row() -> impl IntoElement {
    button()
        .on_press(toggle_sidebar_animated)
        .w_full()
        .h(px(30.0))
        .px_2p5()
        .rounded(px(8.0))
        .cursor_pointer()
        .bg(theme::transparent())
        .hover(|s| s.bg(theme::bg_hover()))
        .active(|s| s.opacity(0.85))
        .transition_colors()
        .duration(180.0)
        .ease_out()
        .flex_row()
        .items_center()
        .justify_between()
        .child(
            view()
                .flex_row()
                .items_center()
                .gap_2()
                .child(icons::svg_icon_adaptive(
                    ICON_PANEL_LEFT_CLOSE,
                    14.0,
                    theme::text_muted(),
                ))
                .child(
                    text(move || tr(store::lang(), TextKey::SidebarCollapse))
                        .truncate()
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme::text_muted()),
                ),
        )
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

fn controller_status_dot() -> impl IntoElement {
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
        })
        .transition_colors()
        .duration(180.0)
        .ease_out()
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
        .transition_colors()
        .duration(180.0)
        .ease_out()
        .flex_row()
        .items_center()
        .gap_2p5()
        .child(controller_status_dot())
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
                            let (connected, total) = controller_counts(&st);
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::ControllerStatus;

    #[test]
    fn compact_controller_ratio_handles_multi_single_and_empty_snapshots() {
        let mut snap = DeviceStatusSnapshot::default();
        snap.connected = false;
        assert_eq!(format_controller_ratio(&snap), "0/1");

        snap.connected = true;
        assert_eq!(format_controller_ratio(&snap), "1/1");

        snap.controllers = vec![
            ControllerStatus {
                display_name: "ASUS TUF B850M-PLUS".to_string(),
                connected: true,
                is_virtual: false,
                ..Default::default()
            },
            ControllerStatus {
                display_name: "NVIDIA RTX 4090".to_string(),
                connected: true,
                is_virtual: false,
                ..Default::default()
            },
        ];
        assert_eq!(format_controller_ratio(&snap), "2/2");

        snap.controllers[1].connected = false;
        assert_eq!(format_controller_ratio(&snap), "1/2");
    }

    #[test]
    fn compact_controller_tooltip_includes_names_and_status() {
        let mut snap = DeviceStatusSnapshot::default();
        snap.connected = true;
        snap.is_virtual = false;
        snap.controllers = vec![
            ControllerStatus {
                display_name: "ASUS TUF B850M-PLUS".to_string(),
                connected: true,
                is_virtual: false,
                ..Default::default()
            },
            ControllerStatus {
                display_name: "RTX 4090".to_string(),
                connected: true,
                is_virtual: false,
                ..Default::default()
            },
        ];

        let tip_en = controller_status_tooltip(ResolvedLang::EnUs, &snap);
        assert!(tip_en.contains("ASUS TUF B850M-PLUS"));
        assert!(tip_en.contains("RTX 4090"));
        assert!(tip_en.contains("2/2"));

        let tip_zh = controller_status_tooltip(ResolvedLang::ZhCn, &snap);
        assert!(tip_zh.contains("ASUS TUF B850M-PLUS"));
        assert!(tip_zh.contains("2/2"));
    }
}
