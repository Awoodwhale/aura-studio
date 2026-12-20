//! Adaptive Light & Dark SaaS Settings, Rendering Pipeline, Hardware Diagnostics & Service Guard page.

use nsh_base::button;
use nsh_core::prelude::*;

use crate::engine::config::{AppTheme, CloseBehavior};
use crate::engine::{ControllerStatus, DeviceStatusSnapshot};
use crate::i18n::{Language, TextKey, tr};
use crate::store;
use crate::ui::controls::{action_button, card, section_title, status_badge, styled_switch};
use crate::ui::icons::{
    ICON_GLOBE, ICON_KEYBOARD, ICON_MONITOR, ICON_MOON, ICON_REFRESH, ICON_SHIELD_ALERT,
    ICON_SHIELD_CHECK, ICON_STUDIO, ICON_SUN, svg_icon_adaptive, svg_icon_adaptive_reactive,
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
                .text_color(theme::text_primary()),
        )
        .child(
            text(move || tr(store::lang(), TextKey::SettingsSubtitle))
                .text_xs()
                .text_color(theme::text_secondary()),
        )
}

fn divider() -> View {
    view().w_full().h(px(1.0)).bg(theme::border_subtle())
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
        .child(appearance_theme_row())
        .child(divider())
        .child(
            // Language selector row
            view()
                .flex_row()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap_3()
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .child(svg_icon_adaptive(ICON_GLOBE, 15.0, theme::accent_cyan()))
                        .child(
                            text(move || tr(store::lang(), TextKey::LabelLanguage))
                                .text_sm()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(theme::text_primary()),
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
                                        theme::accent_cyan()
                                    } else {
                                        theme::border_subtle()
                                    }
                                })
                                .bg(move || {
                                    if selected() {
                                        theme::accent_cyan_dim()
                                    } else {
                                        theme::bg_surface()
                                    }
                                })
                                .hover(|s| s.bg(theme::bg_hover()))
                                .active(|s| s.opacity(0.82))
                                .items_center()
                                .justify_center()
                                .child(
                                    text(lang_opt.short_label())
                                        .text_xs()
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(move || {
                                            if selected() {
                                                theme::accent_cyan()
                                            } else {
                                                theme::text_secondary()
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
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap_3()
                .child(
                    text(move || tr(store::lang(), TextKey::LabelCloseBehavior))
                        .text_sm()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme::text_primary()),
                )
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_1p5()
                        .p(px(3.0))
                        .rounded(px(9.0))
                        .bg(theme::bg_surface())
                        .border_1()
                        .border_color(theme::border_subtle())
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
                                .bg(theme::bg_surface())
                                .border_1()
                                .border_color(theme::border_subtle())
                                .items_center()
                                .justify_center()
                                .child(svg_icon_adaptive(
                                    ICON_KEYBOARD,
                                    15.0,
                                    theme::text_secondary(),
                                )),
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
                                        .text_color(theme::text_primary()),
                                )
                                .child(
                                    text(move || tr(store::lang(), TextKey::HintGlobalHotkey))
                                        .text_xs()
                                        .text_color(theme::text_muted()),
                                ),
                        ),
                )
                .child(
                    view()
                        .flex_shrink_0()
                        .px_2p5()
                        .py_1()
                        .rounded(px(6.0))
                        .bg(theme::bg_elevated())
                        .border_1()
                        .border_color(theme::border_default())
                        .child(
                            text("Ctrl + Alt + L")
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .tabular_nums()
                                .text_color(theme::accent_cyan()),
                        ),
                ),
        )
}

fn appearance_theme_row() -> impl IntoElement {
    view()
        .flex_row()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap_3()
        .child(
            view()
                .flex_row()
                .items_center()
                .gap_2()
                .child(
                    when(nsh_core::prelude::dark, || {
                        svg_icon_adaptive(ICON_MOON, 15.0, theme::accent_cyan())
                    })
                    .otherwise(|| svg_icon_adaptive(ICON_SUN, 15.0, theme::accent_cyan())),
                )
                .child(
                    text(move || tr(store::lang(), TextKey::LabelAppTheme))
                        .text_sm()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme::text_primary()),
                ),
        )
        .child(
            view()
                .flex_shrink_0()
                .flex_row()
                .items_center()
                .gap_1p5()
                .p(px(3.0))
                .rounded(px(9.0))
                .bg(theme::bg_surface())
                .border_1()
                .border_color(theme::border_subtle())
                .children(AppTheme::ALL.iter().copied().map(appearance_theme_pill)),
        )
}

fn appearance_theme_pill(mode: AppTheme) -> impl IntoElement {
    let selected = move || store::app_theme() == mode;
    let (icon, label_key) = match mode {
        AppTheme::System => (ICON_MONITOR, TextKey::ThemeSystem),
        AppTheme::Dark => (ICON_MOON, TextKey::ThemeDark),
        AppTheme::Light => (ICON_SUN, TextKey::ThemeLight),
    };

    button()
        .on_press(move || store::set_app_theme(mode))
        .cursor_pointer()
        .px_3()
        .py_1()
        .rounded(px(6.0))
        .border_1()
        .border_color(move || {
            if selected() {
                theme::accent_cyan()
            } else {
                theme::transparent()
            }
        })
        .bg(move || {
            if selected() {
                theme::accent_cyan_dim()
            } else {
                theme::transparent()
            }
        })
        .hover(|s| s.bg(theme::bg_hover()))
        .active(|s| s.opacity(0.82))
        .flex_row()
        .items_center()
        .justify_center()
        .gap_1p5()
        .child(svg_icon_adaptive_reactive(icon, 13.0, move || {
            if selected() {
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
                    if selected() {
                        theme::accent_cyan()
                    } else {
                        theme::text_secondary()
                    }
                }),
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
                theme::accent_cyan()
            } else {
                theme::transparent()
            }
        })
        .bg(move || {
            if selected() {
                theme::accent_cyan_dim()
            } else {
                theme::transparent()
            }
        })
        .hover(|s| s.bg(theme::bg_hover()))
        .active(|s| s.opacity(0.82))
        .items_center()
        .justify_center()
        .child(
            text(move || tr(store::lang(), key))
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(move || {
                    if selected() {
                        theme::accent_cyan()
                    } else {
                        theme::text_secondary()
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
        .child(rendering_switch_row(
            TextKey::SwitchGammaCorrection,
            TextKey::DescGammaCorrection,
            || store::state().with(|s| s.config.get().gamma_correction),
            store::set_gamma_correction,
        ))
        .child(rendering_switch_row(
            TextKey::SwitchDemoMode,
            TextKey::DescDemoMode,
            || store::state().with(|s| s.config.get().demo_mode),
            store::set_demo_mode,
        ))
}

fn rendering_switch_row(
    title_key: TextKey,
    desc_key: TextKey,
    value: impl Fn() -> bool + 'static,
    on_change: impl Fn(bool) + 'static,
) -> impl IntoElement {
    view()
        .w_full()
        .rounded(px(10.0))
        .bg(theme::bg_surface())
        .border_1()
        .border_color(theme::border_subtle())
        .px_3p5()
        .py_3()
        .gap_2()
        .child(styled_switch(
            move || tr(store::lang(), title_key),
            value,
            on_change,
        ))
        .child(
            view().w_full().min_w(px(0.0)).pr_2().child(
                text(move || tr(store::lang(), desc_key))
                    .text_xs()
                    .text_color(theme::text_secondary()),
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

fn refresh_devices_button() -> impl IntoElement {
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
            when(store::is_refreshing, || {
                view()
                    .size(px(14.0))
                    .items_center()
                    .justify_center()
                    .animate_spin()
                    .child(svg_icon_adaptive(ICON_REFRESH, 13.0, theme::accent_cyan()))
            })
            .otherwise(|| {
                view()
                    .size(px(14.0))
                    .items_center()
                    .justify_center()
                    .animate_none()
                    .child(svg_icon_adaptive(ICON_REFRESH, 13.0, theme::accent_cyan()))
            }),
        )
        .child(
            text(move || tr(store::lang(), TextKey::BtnReconnect))
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme::text_primary()),
        )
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
                .child(refresh_devices_button()),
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
                        .bg(theme::accent_warn_dim())
                        .border_1()
                        .border_color(theme::accent_amber())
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
                                        .bg(theme::accent_danger_dim())
                                        .items_center()
                                        .justify_center()
                                        .child(svg_icon_adaptive(
                                            ICON_SHIELD_ALERT,
                                            15.0,
                                            theme::accent_amber(),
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
                                            .text_color(theme::accent_amber()),
                                        )
                                        .child(
                                            text(move || {
                                                tr(store::lang(), TextKey::AsusGuardConflict)
                                            })
                                            .text_xs()
                                            .text_color(theme::text_secondary()),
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
                    .bg(theme::bg_surface())
                    .border_1()
                    .border_color(theme::border_subtle())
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
                            .bg(theme::accent_emerald_dim())
                            .items_center()
                            .justify_center()
                            .child(svg_icon_adaptive(
                                ICON_SHIELD_CHECK,
                                15.0,
                                theme::accent_emerald(),
                            )),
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
                                    .text_color(theme::text_primary()),
                            )
                            .child(
                                text(move || tr(store::lang(), TextKey::AsusGuardClear))
                                    .text_xs()
                                    .text_color(theme::accent_emerald()),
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
        .bg(theme::bg_surface())
        .border_1()
        .border_color(theme::border_subtle())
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
        row = row.border_t_1().border_color(theme::border_subtle());
    }
    row.child(
        text(move || tr(store::lang(), label_key))
            .text_xs()
            .font_weight(FontWeight::MEDIUM)
            .text_color(theme::text_muted())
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
                    .text_color(theme::text_primary()),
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
                                .gradient_from(theme::accent_cyan_dim())
                                .gradient_to(theme::accent_violet_dim())
                                .border_1()
                                .border_color(theme::border_default())
                                .items_center()
                                .justify_center()
                                .child(svg_icon_adaptive(ICON_STUDIO, 18.0, theme::accent_cyan())),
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
                                                .text_color(theme::text_primary()),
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
                                    .text_color(theme::text_muted()),
                                ),
                        ),
                ),
        )
        .child(
            text(move || tr(store::lang(), TextKey::AboutDescription))
                .text_xs()
                .text_color(theme::text_secondary()),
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
