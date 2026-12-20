//! SaaS grouped Settings, Rendering Pipeline, Hardware Diagnostics & Service Guard page.

use nsh_base::button;
use nsh_core::prelude::*;

use crate::engine::config::CloseBehavior;
use crate::engine::{ControllerStatus, DeviceStatusSnapshot};
use crate::i18n::{Language, TextKey, tr};
use crate::store;
use crate::ui::controls::{action_button, card, section_title, status_badge, styled_switch};
use crate::ui::icons::{
    ICON_GLOBE, ICON_INFO, ICON_KEYBOARD, ICON_SHIELD_ALERT, ICON_SHIELD_CHECK, ICON_STUDIO,
    svg_icon,
};
use crate::ui::theme;

pub fn settings_page() -> impl IntoElement {
    view()
        .w_full()
        .max_w(px(940.0))
        .gap_5()
        .child(page_header())
        .child(general_card())
        .child(rendering_card())
        .child(diagnostics_and_guard_card())
        .child(about_card())
}

fn page_header() -> impl IntoElement {
    view()
        .gap_1()
        .child(
            text(move || tr(store::lang(), TextKey::SettingsTitle))
                .text_xl()
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(theme::TEXT_PRIMARY)),
        )
        .child(
            text(move || tr(store::lang(), TextKey::SettingsSubtitle))
                .text_xs()
                .text_color(rgb(theme::TEXT_SECONDARY)),
        )
}

fn divider() -> View {
    view().w_full().h(px(1.0)).bg(rgb(theme::BORDER_SUBTLE))
}

// ---------------------------------------------------------------------------
// Card 1 — General
// ---------------------------------------------------------------------------

fn general_card() -> impl IntoElement {
    card()
        .gap_3p5()
        .child(section_title(move || {
            tr(store::lang(), TextKey::SettingsGroupGeneral)
        }))
        .child(
            // Language selector row
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .gap_4()
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .child(svg_icon(ICON_GLOBE, 15.0, theme::ACCENT_CYAN))
                        .child(
                            text(move || tr(store::lang(), TextKey::LabelLanguage))
                                .text_sm()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(rgb(theme::TEXT_PRIMARY)),
                        ),
                )
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_1p5()
                        .children(Language::ALL.iter().copied().map(|lang_opt| {
                            let selected = move || store::selected_language() == lang_opt;
                            button()
                                .on_press(move || store::set_language(lang_opt))
                                .cursor_pointer()
                                .px_2p5()
                                .py_1()
                                .rounded(px(7.0))
                                .border_1()
                                .border_color(move || {
                                    if selected() {
                                        rgb(theme::ACCENT_CYAN)
                                    } else {
                                        rgb(theme::BORDER_SUBTLE)
                                    }
                                })
                                .bg(move || {
                                    if selected() {
                                        rgb(theme::ACCENT_CYAN_DIM)
                                    } else {
                                        rgb(theme::BG_SURFACE)
                                    }
                                })
                                .hover(|s| s.bg(rgb(theme::BG_HOVER)))
                                .items_center()
                                .justify_center()
                                .child(
                                    text(lang_opt.short_label())
                                        .text_xs()
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(move || {
                                            if selected() {
                                                rgb(theme::ACCENT_CYAN)
                                            } else {
                                                rgb(theme::TEXT_SECONDARY)
                                            }
                                        }),
                                )
                        })),
                ),
        )
        .child(divider())
        .child(
            // Close button behavior segmented toggle
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .gap_4()
                .child(
                    text(move || tr(store::lang(), TextKey::LabelCloseBehavior))
                        .text_sm()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(theme::TEXT_PRIMARY)),
                )
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_1p5()
                        .p(px(3.0))
                        .rounded(px(9.0))
                        .bg(rgb(theme::BG_SURFACE))
                        .border_1()
                        .border_color(rgb(theme::BORDER_SUBTLE))
                        .child(close_behavior_pill(
                            CloseBehavior::MinimizeToTray,
                            TextKey::CloseHideToTray,
                        ))
                        .child(close_behavior_pill(
                            CloseBehavior::QuitApp,
                            TextKey::CloseQuitApp,
                        )),
                ),
        )
        .child(divider())
        .child(
            // Autostart minimized to tray switch
            styled_switch(
                move || tr(store::lang(), TextKey::SwitchAutostart),
                || store::state().with(|s| s.autostart.get()),
                store::set_autostart,
            ),
        )
        .child(divider())
        .child(
            // Global hotkey display row
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .gap_4()
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_2p5()
                        .flex_1()
                        .min_w(px(0.0))
                        .child(
                            view()
                                .size(px(30.0))
                                .flex_shrink_0()
                                .rounded(px(7.0))
                                .bg(rgb(theme::BG_SURFACE))
                                .border_1()
                                .border_color(rgb(theme::BORDER_SUBTLE))
                                .items_center()
                                .justify_center()
                                .child(svg_icon(ICON_KEYBOARD, 15.0, theme::TEXT_SECONDARY)),
                        )
                        .child(
                            view()
                                .flex_1()
                                .min_w(px(0.0))
                                .gap_0p5()
                                .child(
                                    text(move || tr(store::lang(), TextKey::LabelGlobalHotkey))
                                        .text_sm()
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(rgb(theme::TEXT_PRIMARY)),
                                )
                                .child(
                                    text(move || tr(store::lang(), TextKey::HintGlobalHotkey))
                                        .text_xs()
                                        .text_color(rgb(theme::TEXT_MUTED)),
                                ),
                        ),
                )
                .child(
                    view()
                        .flex_shrink_0()
                        .px_2p5()
                        .py_1()
                        .rounded(px(6.0))
                        .bg(rgb(theme::BG_ELEVATED))
                        .border_1()
                        .border_color(rgb(theme::BORDER_DEFAULT))
                        .child(
                            text("Ctrl + Alt + L")
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .tabular_nums()
                                .text_color(rgb(theme::ACCENT_CYAN)),
                        ),
                ),
        )
}

fn close_behavior_pill(behavior: CloseBehavior, key: TextKey) -> impl IntoElement {
    let selected = move || store::close_behavior() == behavior;
    button()
        .on_press(move || store::set_close_behavior(behavior))
        .cursor_pointer()
        .px_3()
        .py_1()
        .rounded(px(6.0))
        .border_1()
        .border_color(move || {
            if selected() {
                rgb(theme::ACCENT_CYAN)
            } else {
                rgba(0x00000000)
            }
        })
        .bg(move || {
            if selected() {
                rgb(theme::ACCENT_CYAN_DIM)
            } else {
                rgba(0x00000000)
            }
        })
        .hover(|s| s.bg(rgb(theme::BG_HOVER)))
        .items_center()
        .justify_center()
        .child(
            text(move || tr(store::lang(), key))
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(move || {
                    if selected() {
                        rgb(theme::ACCENT_CYAN)
                    } else {
                        rgb(theme::TEXT_SECONDARY)
                    }
                }),
        )
}

// ---------------------------------------------------------------------------
// Card 2 — Rendering & Performance
// ---------------------------------------------------------------------------

fn rendering_card() -> impl IntoElement {
    card()
        .gap_3p5()
        .child(section_title(move || {
            tr(store::lang(), TextKey::SettingsGroupRendering)
        }))
        .child(
            view()
                .gap_1()
                .child(styled_switch(
                    move || tr(store::lang(), TextKey::SwitchGammaCorrection),
                    || store::state().with(|s| s.config.get().gamma_correction),
                    store::set_gamma_correction,
                ))
                .child(
                    text(move || tr(store::lang(), TextKey::DescGammaCorrection))
                        .text_xs()
                        .text_color(rgb(theme::TEXT_MUTED)),
                ),
        )
        .child(divider())
        .child(
            view()
                .gap_1()
                .child(styled_switch(
                    move || tr(store::lang(), TextKey::SwitchDemoMode),
                    || store::state().with(|s| s.config.get().demo_mode),
                    store::set_demo_mode,
                ))
                .child(
                    text(move || tr(store::lang(), TextKey::DescDemoMode))
                        .text_xs()
                        .text_color(rgb(theme::TEXT_MUTED)),
                ),
        )
        .child(divider())
        .child(
            // Smart Idle Preview info strip
            view()
                .rounded(px(9.0))
                .bg(rgb(theme::BG_SURFACE))
                .border_1()
                .border_color(rgb(theme::BORDER_SUBTLE))
                .px_3()
                .py_2p5()
                .flex_row()
                .items_start()
                .gap_2p5()
                .child(
                    view()
                        .size(px(26.0))
                        .flex_shrink_0()
                        .rounded(px(6.0))
                        .bg(rgb(theme::ACCENT_CYAN_DIM))
                        .items_center()
                        .justify_center()
                        .child(svg_icon(ICON_INFO, 14.0, theme::ACCENT_CYAN)),
                )
                .child(
                    view()
                        .flex_1()
                        .min_w(px(0.0))
                        .gap_0p5()
                        .child(
                            text(move || tr(store::lang(), TextKey::SmartIdleTitle))
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(theme::TEXT_PRIMARY)),
                        )
                        .child(
                            text(move || tr(store::lang(), TextKey::SmartIdleDesc))
                                .text_xs()
                                .text_color(rgb(theme::TEXT_SECONDARY)),
                        ),
                ),
        )
}

// ---------------------------------------------------------------------------
// Card 3 — Hardware Diagnostics & Service Guard
// ---------------------------------------------------------------------------

fn effective_controllers(st: &DeviceStatusSnapshot) -> Vec<ControllerStatus> {
    if !st.controllers.is_empty() {
        st.controllers.clone()
    } else {
        vec![ControllerStatus {
            controller_id: String::new(),
            display_name: st.display_name.clone(),
            vendor: st.vendor.clone(),
            connected: st.connected,
            is_virtual: st.is_virtual,
            diagnostics: st.diagnostics.clone(),
            last_error: st.last_error.clone(),
            zones_count: st.zones_count,
        }]
    }
}

fn diagnostics_and_guard_card() -> impl IntoElement {
    let status_sig = computed(|| store::state().with(|s| s.status.get()));
    let controllers_sig = computed(move || {
        effective_controllers(&status_sig.get())
            .into_iter()
            .enumerate()
            .collect::<Vec<(usize, ControllerStatus)>>()
    });
    let conflict_sig = computed(|| store::state().with(|s| s.asus_conflict.get()));

    card()
        .gap_4()
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .gap_3()
                .child(section_title(move || {
                    tr(store::lang(), TextKey::SettingsGroupDiagnostics)
                }))
                .child(action_button(
                    move || tr(store::lang(), TextKey::BtnReconnect),
                    false,
                    || store::reconnect_hardware(),
                )),
        )
        .child(
            // Clean per-controller Key-Value Technical Diagnostics Groups
            view().gap_3().child(each(
                move || controllers_sig.get(),
                |(idx, c)| format!("{idx}:{}", c.controller_id),
                |entry_sig, _| controller_diagnostics_table(entry_sig),
            )),
        )
        .child(
            // ASUS LightingService Conflict Guard
            when(
                move || conflict_sig.get().has_lighting_conflict(),
                || {
                    view()
                        .rounded(px(10.0))
                        .bg(rgb(theme::ACCENT_WARN_DIM))
                        .border_1()
                        .border_color(rgb(theme::ACCENT_AMBER))
                        .px_3p5()
                        .py_3()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .child(
                            view()
                                .flex_row()
                                .items_start()
                                .gap_2p5()
                                .flex_1()
                                .min_w(px(0.0))
                                .child(
                                    view()
                                        .size(px(28.0))
                                        .flex_shrink_0()
                                        .rounded(px(7.0))
                                        .bg(rgb(theme::ACCENT_DANGER_DIM))
                                        .items_center()
                                        .justify_center()
                                        .child(svg_icon(
                                            ICON_SHIELD_ALERT,
                                            15.0,
                                            theme::ACCENT_AMBER,
                                        )),
                                )
                                .child(
                                    view()
                                        .flex_1()
                                        .min_w(px(0.0))
                                        .gap_0p5()
                                        .child(
                                            text(move || {
                                                tr(store::lang(), TextKey::AsusGuardTitle)
                                            })
                                            .text_xs()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(rgb(theme::ACCENT_AMBER)),
                                        )
                                        .child(
                                            text(move || {
                                                tr(store::lang(), TextKey::AsusGuardConflict)
                                            })
                                            .text_xs()
                                            .text_color(rgb(theme::TEXT_SECONDARY)),
                                        ),
                                ),
                        )
                        .child(
                            view().flex_shrink_0().child(action_button(
                                move || tr(store::lang(), TextKey::BtnStopAsus),
                                true,
                                || store::stop_asus_lighting_service(),
                            )),
                        )
                },
            )
            .otherwise(|| {
                view()
                    .rounded(px(10.0))
                    .bg(rgb(theme::BG_SURFACE))
                    .border_1()
                    .border_color(rgb(theme::BORDER_SUBTLE))
                    .px_3p5()
                    .py_3()
                    .flex_row()
                    .items_center()
                    .gap_2p5()
                    .child(
                        view()
                            .size(px(28.0))
                            .flex_shrink_0()
                            .rounded(px(7.0))
                            .bg(rgb(theme::ACCENT_EMERALD_DIM))
                            .items_center()
                            .justify_center()
                            .child(svg_icon(ICON_SHIELD_CHECK, 15.0, theme::ACCENT_EMERALD)),
                    )
                    .child(
                        view()
                            .flex_1()
                            .min_w(px(0.0))
                            .gap_0p5()
                            .child(
                                text(move || tr(store::lang(), TextKey::AsusGuardTitle))
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(theme::TEXT_PRIMARY)),
                            )
                            .child(
                                text(move || tr(store::lang(), TextKey::AsusGuardClear))
                                    .text_xs()
                                    .text_color(rgb(theme::ACCENT_EMERALD)),
                            ),
                    )
            }),
        )
}

fn controller_diagnostics_table(
    entry_sig: ReadSignal<(usize, ControllerStatus)>,
) -> impl IntoElement {
    view()
        .rounded(px(10.0))
        .bg(rgb(theme::BG_SURFACE))
        .border_1()
        .border_color(rgb(theme::BORDER_SUBTLE))
        .overflow_hidden()
        .child(diag_row(
            TextKey::SectionController,
            move || {
                let (_, ctrl) = entry_sig.get();
                if ctrl.vendor.is_empty() {
                    ctrl.display_name
                } else {
                    format!("{} ({})", ctrl.display_name, ctrl.vendor)
                }
            },
            false,
        ))
        .child(diag_row(
            TextKey::DiagVendorProduct,
            move || {
                let d = entry_sig.get().1.diagnostics;
                if d.vid == 0 && d.pid == 0 {
                    "Virtual".to_string()
                } else {
                    d.vid_pid_hex()
                }
            },
            true,
        ))
        .child(diag_row(
            TextKey::DiagFirmware,
            move || non_empty_or_dash(&entry_sig.get().1.diagnostics.firmware),
            true,
        ))
        .child(diag_row(
            TextKey::DiagProtocol,
            move || non_empty_or_dash(&entry_sig.get().1.diagnostics.protocol),
            true,
        ))
        .child(diag_row(
            TextKey::DiagChannels,
            move || non_empty_or_dash(&entry_sig.get().1.diagnostics.channel_summary),
            true,
        ))
        .child(when(
            move || !entry_sig.get().1.diagnostics.device_path.is_empty(),
            move || {
                diag_row(
                    TextKey::DiagDevicePath,
                    move || entry_sig.get().1.diagnostics.device_path,
                    true,
                )
            },
        ))
}

fn diag_row(
    label_key: TextKey,
    value_fn: impl Fn() -> String + 'static,
    top_border: bool,
) -> impl IntoElement {
    let mut row = view()
        .px_3p5()
        .py_2p5()
        .flex_row()
        .items_center()
        .justify_between()
        .gap_4();
    if top_border {
        row = row.border_t_1().border_color(rgb(theme::BORDER_SUBTLE));
    }
    row.child(
        text(move || tr(store::lang(), label_key))
            .text_xs()
            .font_weight(FontWeight::MEDIUM)
            .text_color(rgb(theme::TEXT_MUTED))
            .flex_shrink_0(),
    )
    .child(
        view()
            .flex_1()
            .min_w(px(0.0))
            .items_end()
            .pr_1()
            .child(
                text(value_fn)
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .tabular_nums()
                    .truncate()
                    .text_right()
                    .text_color(rgb(theme::TEXT_PRIMARY)),
            ),
    )
}

fn non_empty_or_dash(s: &str) -> String {
    let trimmed = s.trim();
    if trimmed.is_empty() {
        "--".to_string()
    } else {
        trimmed.to_string()
    }
}

// ---------------------------------------------------------------------------
// Card 4 — About Aura Studio
// ---------------------------------------------------------------------------

fn about_card() -> impl IntoElement {
    card()
        .gap_3()
        .child(section_title(move || {
            tr(store::lang(), TextKey::SettingsGroupAbout)
        }))
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .gap_3()
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_3()
                        .child(
                            view()
                                .size(px(36.0))
                                .flex_shrink_0()
                                .rounded(px(9.0))
                                .bg_linear_to_br()
                                .gradient_from(rgb(theme::ACCENT_CYAN_DIM))
                                .gradient_to(rgb(theme::ACCENT_VIOLET_DIM))
                                .border_1()
                                .border_color(rgb(theme::BORDER_DEFAULT))
                                .items_center()
                                .justify_center()
                                .child(svg_icon(ICON_STUDIO, 18.0, theme::ACCENT_CYAN)),
                        )
                        .child(
                            view()
                                .gap_0p5()
                                .child(
                                    view()
                                        .flex_row()
                                        .items_center()
                                        .gap_2()
                                        .child(
                                            text(move || tr(store::lang(), TextKey::BrandName))
                                                .text_base()
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(rgb(theme::TEXT_PRIMARY)),
                                        )
                                        .child(status_badge(
                                            || "v2.0".to_string(),
                                            theme::ACCENT_CYAN,
                                            theme::ACCENT_CYAN_DIM,
                                        )),
                                )
                                .child(
                                    text(move || {
                                        format!(
                                            "{} 2.0 · Open-Source Rust + Direct2D",
                                            tr(store::lang(), TextKey::AboutVersion)
                                        )
                                    })
                                    .text_xs()
                                    .text_color(rgb(theme::TEXT_MUTED)),
                                ),
                        ),
                ),
        )
        .child(
            text(move || tr(store::lang(), TextKey::AboutDescription))
                .text_xs()
                .text_color(rgb(theme::TEXT_SECONDARY)),
        )
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .gap_2()
                .pt_1()
                .child(status_badge(
                    || "Rust + Direct2D".to_string(),
                    theme::TEXT_SECONDARY,
                    theme::BG_SURFACE,
                ))
                .child(status_badge(
                    || "Zero Kernel Drivers".to_string(),
                    theme::ACCENT_EMERALD,
                    theme::ACCENT_EMERALD_DIM,
                ))
                .child(status_badge(
                    || "USB HID 0xEC · NVML · DXGI".to_string(),
                    theme::ACCENT_VIOLET,
                    theme::ACCENT_VIOLET_DIM,
                )),
        )
}
