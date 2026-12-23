//! Adaptive Light/Dark SaaS UI shell, 4-page navigation router, smart gated timers,
//! dismissible conflict banner, and floating toast overlay.

pub mod about_page;
pub mod controls;
pub mod devices_page;
pub mod fonts;
pub mod icons;
pub mod presets_page;
pub mod preview;
pub mod preview_3d;
pub mod settings_page;
pub mod sidebar;
pub mod studio_page;
pub mod theme;
pub mod titlebar;

use std::time::Duration;

use nsh_base::button;
use nsh_core::prelude::*;

use crate::i18n::{TextKey, tr};
use crate::store::{self, AppPage};
use crate::ui::controls::action_button;
use crate::ui::icons::{ICON_INFO, ICON_SHIELD_ALERT, ICON_X, svg_icon_adaptive};

/// Root view mounted inside the frameless main desktop window.
///
/// All UI polling intervals live inside this window's reactive scope, so closing the
/// window to the system tray automatically cancels every timer (0% UI CPU in background).
pub fn app_shell() -> impl IntoElement {
    // Hydrate the first live preview frame immediately on window open (including Static modes).
    store::force_refresh_frame();

    // 1. Smart gated 30 FPS preview refresh (no-ops when collapsed, off-Studio, or Static/Off).
    set_interval(Duration::from_millis(33), || {
        store::refresh_frame_if_needed();
    });
    // 2. 1 Hz controller status & system/GPU/motherboard-fan telemetry snapshot sync.
    set_interval(Duration::from_secs(1), || {
        store::refresh_status_and_telemetry();
    });
    // 3. 5 s ASUS LightingService conflict check.
    set_interval(Duration::from_secs(5), || {
        store::refresh_asus_conflict();
    });

    // Auto-dismiss floating toast 4 seconds after the most recent message appears.
    effect(|| {
        let msg = store::state().with(|s| s.toast_msg.get());
        if msg.is_some() {
            let handle = set_timeout(Duration::from_secs(4), || {
                store::clear_toast();
            });
            cleanup(move || handle.cancel());
        }
    });

    let banner_dismissed = signal(false);
    effect(move || {
        let has_conflict = store::state()
            .with(|s| s.asus_conflict.get().has_lighting_conflict());
        if !has_conflict && banner_dismissed.get_untracked() {
            banner_dismissed.set(false);
        }
    });

    view()
        .relative()
        .flex_1()
        .w_full()
        .h_full()
        .flex_col()
        .bg(theme::bg_app())
        .text_color(theme::text_primary())
        .overflow_hidden()
        .child(titlebar::unified_titlebar())
        .child(
            view()
                .flex_1()
                .flex_row()
                .min_h(px(0.0))
                .min_w(px(0.0))
                .child(sidebar::nav_sidebar())
                .child(
                    view()
                        .flex_1()
                        .min_w(px(0.0))
                        .min_h(px(0.0))
                        .flex_col()
                        .child(asus_conflict_banner(banner_dismissed))
                        .child(
                            scroll()
                                .flex_1()
                                .min_h(px(0.0))
                                .min_w(px(0.0))
                                .on_layout(|ev: &Bounds<Points>| {
                                    store::set_content_w(ev.size.width.0);
                                })
                                .child(
                                    view()
                                        .w_full()
                                        .p(move || {
                                            px(if store::content_w() < 680.0 { 14.0 } else { 24.0 })
                                        })
                                        .child(dynamic(move || {
                                        let active_page = store::page();
                                        untracked(move || match active_page {
                                            AppPage::Studio => {
                                                studio_page::studio_page().into_element()
                                            }
                                            AppPage::Presets => {
                                                presets_page::presets_page().into_element()
                                            }
                                            AppPage::Devices => {
                                                devices_page::devices_page().into_element()
                                            }
                                            AppPage::Settings => {
                                                settings_page::settings_page().into_element()
                                            }
                                            AppPage::About => {
                                                about_page::about_page().into_element()
                                            }
                                        })
                                    })),
                                ),
                        ),
                ),
        )
        .child(floating_toast_overlay())
}

fn asus_conflict_banner(dismissed: Signal<bool>) -> impl IntoElement {
    when(
        move || {
            !dismissed.get()
                && store::state().with(|s| s.asus_conflict.get().has_lighting_conflict())
        },
        move || {
            view()
                .mx_6()
                .mt_4()
                .px_4()
                .py_2p5()
                .rounded(px(10.0))
                .bg(theme::accent_warn_dim())
                .border_1()
                .border_color(theme::accent_amber())
                .flex_row()
                .items_center()
                .justify_between()
                .gap_3()
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_2p5()
                        .flex_1()
                        .min_w(px(0.0))
                        .child(svg_icon_adaptive(
                            ICON_SHIELD_ALERT,
                            16.0,
                            theme::accent_amber(),
                        ))
                        .child(
                            view()
                                .flex_1()
                                .min_w(px(0.0))
                                .gap_0p5()
                                .child(
                                    text(move || tr(store::lang(), TextKey::AsusGuardTitle))
                                        .text_xs()
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(theme::accent_amber()),
                                )
                                .child(
                                    text(move || tr(store::lang(), TextKey::AsusGuardConflict))
                                        .text_xs()
                                        .text_color(theme::text_secondary()),
                                ),
                        ),
                )
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .flex_shrink_0()
                        .child(action_button(
                            move || tr(store::lang(), TextKey::BtnStopAsus),
                            true,
                            || store::stop_asus_lighting_service(),
                        ))
                        .child(
                            button()
                                .on_press(move || dismissed.set(true))
                                .cursor_pointer()
                                .size(px(26.0))
                                .rounded(px(6.0))
                                .items_center()
                                .justify_center()
                                .hover(|s| s.bg(theme::bg_hover()))
                                .child(svg_icon_adaptive(ICON_X, 14.0, theme::text_secondary())),
                        ),
                )
        },
    )
}

fn floating_toast_overlay() -> impl IntoElement {
    when(
        || store::state().with(|s| s.toast_msg.get().is_some()),
        || {
            view()
                .absolute()
                .bottom(px(20.0))
                .right(px(20.0))
                .z_index(50)
                .max_w(px(420.0))
                .px_3p5()
                .py_2p5()
                .rounded(px(10.0))
                .bg(theme::bg_card())
                .border_1()
                .border_color(theme::accent_cyan())
                .shadow_xl()
                .flex_row()
                .items_center()
                .justify_between()
                .gap_3()
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .flex_1()
                        .min_w(px(0.0))
                        .child(svg_icon_adaptive(ICON_INFO, 15.0, theme::accent_cyan()))
                        .child(
                            text(move || {
                                store::state().with(|s| s.toast_msg.get().unwrap_or_default())
                            })
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(theme::text_primary()),
                        ),
                )
                .child(
                    button()
                        .on_press(|| store::clear_toast())
                        .cursor_pointer()
                        .px_1p5()
                        .py_1()
                        .rounded(px(6.0))
                        .flex_row()
                        .items_center()
                        .gap_1()
                        .hover(|s| s.bg(theme::bg_hover()))
                        .child(svg_icon_adaptive(ICON_X, 13.0, theme::text_secondary())),
                )
        },
    )
}
