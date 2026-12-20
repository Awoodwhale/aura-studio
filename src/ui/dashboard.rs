//! Main Logitech G HUB-inspired dark RGB console dashboard (multi-language + ASUS conflict guard).

use std::f32::consts::{FRAC_PI_2, TAU};
use std::time::Duration;

use nsh_base::{button, input};
use nsh_core::canvas::{CanvasGradient, LineCap};
use nsh_core::prelude::*;

use crate::engine::config::{CloseBehavior, EffectMode, Rgb};
use crate::i18n::{self, Language, TextKey, tr};
use crate::store::{self, EditTarget};
use crate::ui::controls::{action_button, card, labeled_slider, section_title, styled_switch};
use crate::ui::preview::live_case_preview;
use crate::ui::theme::{self, COLOR_SWATCHES, rgb_u8};

/// Root view mounted inside the main desktop window.
/// Its 30 FPS preview refresh timer is owned by this window's scope, so closing the
/// window to the system tray automatically stops UI polling (0% UI CPU in background!).
pub fn console_view() -> impl IntoElement {
    set_interval(Duration::from_millis(33), || {
        store::refresh_snapshot();
    });
    // Refresh ASUS LightingService conflict status every 4 seconds while console is open.
    set_interval(Duration::from_secs(4), || {
        store::refresh_asus_conflict();
    });

    view()
        .flex_1()
        .flex_row()
        .bg(rgb(theme::BG_APP))
        .text_color(rgb(theme::TEXT_PRIMARY))
        .child(sidebar())
        .child(main_stage())
}

fn brand_logo_badge() -> impl IntoElement {
    canvas(|| {
        let s = 26.0_f32;
        let c = s * 0.5;
        let ring_r = 8.4_f32;
        let conic = CanvasGradient::conic(radians(-FRAC_PI_2), point(px(c), px(c)))
            .add_color_stop(percentage(0.0), rgb(0x00E5FF))
            .add_color_stop(percentage(0.38), rgb(0x8B5CF6))
            .add_color_stop(percentage(0.68), rgb(0xEC4899))
            .add_color_stop(percentage(1.0), rgb(0x00E5FF));

        let mut p = Painter::new()
            .fill_color(rgb(0x131824))
            .stroke_color(rgb(0x334155))
            .line_width(1.1)
            .begin_path()
            .round_rect(bounds(point(px(0.6), px(0.6)), size(px(s - 1.2), px(s - 1.2))), px(6.2))
            .fill()
            .stroke()
            .stroke_style(conic)
            .line_width(2.2)
            .begin_path()
            .arc(c, c, ring_r, 0.0, TAU)
            .stroke()
            .stroke_color(rgb(0x475569))
            .line_width(2.0)
            .line_cap(LineCap::Round);

        for i in 0..5 {
            let a = -FRAC_PI_2 + (i as f32 / 5.0) * TAU;
            let x1 = c + 2.8 * a.cos();
            let y1 = c + 2.8 * a.sin();
            let x2 = c + 6.4 * (a + 0.35).cos();
            let y2 = c + 6.4 * (a + 0.35).sin();
            p = p.begin_path().move_to(x1, y1).line_to(x2, y2).stroke();
        }

        p.fill_color(rgb(0x1E2536))
            .begin_path()
            .arc(c, c, 3.4, 0.0, TAU)
            .fill()
            .fill_color(rgb(0x38BDF8))
            .begin_path()
            .arc(c, c, 1.8, 0.0, TAU)
            .fill()
    })
    .size(px(26.0))
}

fn sidebar() -> impl IntoElement {
    let preset_name = signal(String::new());

    view()
        .w(px(262.0))
        .h_full()
        .bg(rgb(theme::BG_SIDEBAR))
        .border_r_1()
        .border_color(rgb(theme::BORDER_SUBTLE))
        .flex_col()
        .child(
            // Brand + Hardware Connection Header
            view()
                .p_4()
                .gap_2p5()
                .border_b_1()
                .border_color(rgb(theme::BORDER_SUBTLE))
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .gap_2()
                                .child(brand_logo_badge())
                                .child(
                                    text(move || tr(store::lang(), TextKey::BrandName))
                                        .text_sm()
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(rgb(theme::TEXT_PRIMARY)),
                                ),
                        )
                        .child(
                            text(move || tr(store::lang(), TextKey::BrandTagline))
                                .text_xs()
                                .text_color(rgb(theme::TEXT_MUTED)),
                        ),
                )
                .child(
                    // Hardware status pill
                    view()
                        .px_2p5()
                        .py_1p5()
                        .rounded(px(8.0))
                        .bg(rgb(theme::BG_SURFACE))
                        .border_1()
                        .border_color(rgb(theme::BORDER_SUBTLE))
                        .gap_0p5()
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .gap_1p5()
                                .child(view().size(px(7.0)).rounded_full().bg(move || {
                                    if store::state().with(|s| s.snapshot.get().connected) {
                                        rgb(theme::STATUS_OK)
                                    } else {
                                        rgb(theme::STATUS_WARN)
                                    }
                                }))
                                .child(
                                    text(move || {
                                        let lang = store::lang();
                                        let snap = store::state().with(|s| s.snapshot.get());
                                        if snap.connected {
                                            i18n::connected_fmt(lang, &snap.vid_pid)
                                        } else {
                                            tr(lang, TextKey::StatusDisconnected).to_string()
                                        }
                                    })
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(theme::TEXT_PRIMARY)),
                                ),
                        )
                        .child(
                            text(move || {
                                let lang = store::lang();
                                let snap = store::state().with(|s| s.snapshot.get());
                                if snap.connected {
                                    i18n::firmware_fmt(lang, &snap.firmware)
                                } else {
                                    snap.last_error.unwrap_or_else(|| {
                                        tr(lang, TextKey::HintDisableLightingService).to_string()
                                    })
                                }
                            })
                            .text_xs()
                            .text_color(rgb(theme::TEXT_MUTED)),
                        ),
                ),
        )
        .child(
            // Scrollable sidebar body
            scroll().flex_1().child(
                view()
                    .p_3()
                    .gap_3p5()
                    .child(language_switcher_card())
                    .child(
                        // Master Power + Sync switches
                        view()
                            .rounded(px(10.0))
                            .bg(rgb(theme::BG_SURFACE))
                            .border_1()
                            .border_color(rgb(theme::BORDER_SUBTLE))
                            .p_3()
                            .gap_2p5()
                            .child(styled_switch(
                                move || tr(store::lang(), TextKey::SwitchMasterPower),
                                || store::state().with(|s| s.config.get().master_power),
                                |on| {
                                    let cur = store::state()
                                        .with(|s| s.config.get_untracked().master_power);
                                    if cur != on {
                                        store::toggle_power();
                                    }
                                },
                            ))
                            .child(styled_switch(
                                move || tr(store::lang(), TextKey::SwitchSyncAll),
                                || store::state().with(|s| s.config.get().sync_all),
                                |sync| {
                                    let cur =
                                        store::state().with(|s| s.config.get_untracked().sync_all);
                                    if cur != sync {
                                        store::toggle_sync();
                                    }
                                },
                            )),
                    )
                    .child(
                        // Channel targets
                        view()
                            .gap_1p5()
                            .child(section_title(move || {
                                tr(store::lang(), TextKey::SectionChannels)
                            }))
                            .child(channel_nav_item(EditTarget::Global, None))
                            .child(channel_nav_item(EditTarget::Channel(1), Some(1)))
                            .child(channel_nav_item(EditTarget::Channel(2), Some(2)))
                            .child(channel_nav_item(EditTarget::Channel(0), Some(0))),
                    )
                    .child(
                        // Presets list + save custom preset
                        view()
                            .gap_2()
                            .child(section_title(move || {
                                tr(store::lang(), TextKey::SectionPresets)
                            }))
                            .child(presets_list())
                            .child(
                                view()
                                    .flex_row()
                                    .items_center()
                                    .gap_1p5()
                                    .child(
                                        input()
                                            .value(move || preset_name.get())
                                            .on_change(move |t: &str| preset_name.set(t.to_owned()))
                                            .placeholder(move || {
                                                tr(store::lang(), TextKey::PlaceholderNewPreset)
                                                    .to_string()
                                            })
                                            .placeholder_color(|| Hsla::from(rgb(theme::TEXT_MUTED)))
                                            .caret_color(|| Hsla::from(rgb(theme::ACCENT_CYAN)))
                                            .flex_1()
                                            .h(px(30.0))
                                            .px_2p5()
                                            .text_xs()
                                            .text_color(rgb(theme::TEXT_PRIMARY))
                                            .bg(rgb(theme::BG_SURFACE))
                                            .rounded(px(7.0))
                                            .border_1()
                                            .border_color(rgb(theme::BORDER_SUBTLE)),
                                    )
                                    .child(action_button(
                                        move || tr(store::lang(), TextKey::BtnSave),
                                        true,
                                        move || {
                                            let name = preset_name.get_untracked();
                                            store::save_custom_preset(name);
                                            preset_name.set(String::new());
                                        },
                                    )),
                            ),
                    ),
            ),
        )
        .child(
            // Footer: Close Behavior + Autostart + Reconnect + Tray hint
            view()
                .p_3()
                .gap_2p5()
                .border_t_1()
                .border_color(rgb(theme::BORDER_SUBTLE))
                .child(close_behavior_selector())
                .child(styled_switch(
                    move || tr(store::lang(), TextKey::SwitchAutostart),
                    || store::state().with(|s| s.autostart.get()),
                    |enabled| store::set_autostart(enabled),
                ))
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(
                            text(move || tr(store::lang(), TextKey::HintGlobalHotkey))
                                .text_xs()
                                .text_color(rgb(theme::TEXT_MUTED)),
                        )
                        .child(action_button(
                            move || tr(store::lang(), TextKey::BtnReconnect),
                            false,
                            || {
                                store::reconnect_hardware();
                            },
                        )),
                ),
        )
}

fn close_behavior_selector() -> impl IntoElement {
    let option_btn = |behavior: CloseBehavior, key: TextKey| {
        let selected = move || store::close_behavior() == behavior;
        button()
            .on_press(move || store::set_close_behavior(behavior))
            .flex_1()
            .py_1()
            .px_2()
            .rounded(px(6.0))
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
    };

    view()
        .gap_1()
        .child(section_title(move || {
            tr(store::lang(), TextKey::LabelCloseBehavior)
        }))
        .child(
            view()
                .flex_row()
                .gap_1p5()
                .child(option_btn(
                    CloseBehavior::MinimizeToTray,
                    TextKey::CloseHideToTray,
                ))
                .child(option_btn(CloseBehavior::QuitApp, TextKey::CloseQuitApp)),
        )
}

fn language_switcher_card() -> impl IntoElement {
    view()
        .gap_1p5()
        .child(section_title(move || {
            tr(store::lang(), TextKey::LabelLanguage)
        }))
        .child(
            view()
                .flex_row()
                .gap_1()
                .children(Language::ALL.iter().copied().map(|lang_opt| {
                    let selected = move || store::selected_language() == lang_opt;
                    button()
                        .on_press(move || store::set_language(lang_opt))
                        .flex_1()
                        .py_1()
                        .px_1()
                        .rounded(px(6.0))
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
        )
}

fn channel_nav_item(target: EditTarget, ch_idx: Option<usize>) -> impl IntoElement {
    let is_selected = move || store::state().with(|s| s.target.get() == target);

    button()
        .on_press(move || store::select_target(target))
        .w_full()
        .px_2p5()
        .py_2()
        .rounded(px(8.0))
        .border_1()
        .border_color(move || {
            if is_selected() {
                rgb(theme::ACCENT_CYAN)
            } else {
                rgb(theme::BORDER_SUBTLE)
            }
        })
        .bg(move || {
            if is_selected() {
                rgb(theme::ACCENT_CYAN_DIM)
            } else {
                rgb(theme::BG_SURFACE)
            }
        })
        .hover(|s| s.bg(rgb(theme::BG_HOVER)))
        .flex_row()
        .items_center()
        .justify_between()
        .child(
            view()
                .gap_0p5()
                .child(
                    text(move || {
                        let lang = store::lang();
                        match ch_idx {
                            None => tr(lang, TextKey::NavGlobalTitle),
                            Some(i) => i18n::channel_nav_title(lang, i),
                        }
                    })
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(theme::TEXT_PRIMARY)),
                )
                .child(
                    text(move || {
                        let lang = store::lang();
                        match ch_idx {
                            None => tr(lang, TextKey::NavGlobalSubtitle),
                            Some(i) => i18n::channel_nav_subtitle(lang, i),
                        }
                    })
                    .text_xs()
                    .text_color(rgb(theme::TEXT_MUTED)),
                ),
        )
        .child(
            view()
                .size(px(10.0))
                .rounded_full()
                .border_1()
                .border_color(rgb(theme::BORDER_STRONG))
                .bg(move || {
                    let (cfg, snap) =
                        store::state().with(|s| (s.config.get(), s.snapshot.get()));
                    if !cfg.master_power {
                        return rgb(0x1E293B);
                    }
                    let idx = ch_idx.unwrap_or(2);
                    if !cfg.channels[idx].enabled {
                        return rgb(0x1E293B);
                    }
                    if let Some(&[r, g, b]) = snap.channel_frames[idx].first() {
                        rgb_u8(r, g, b)
                    } else {
                        rgb(0x1E293B)
                    }
                }),
        )
}

fn presets_list() -> impl IntoElement {
    let presets_sig = computed(|| store::state().with(|s| s.config.get().presets));

    view().gap_1().child(each(
        move || presets_sig.get(),
        |p| p.id.clone(),
        |preset_sig, _| {
            let preset = preset_sig.get_untracked();
            let id_for_select = preset.id.clone();
            let id_for_active = preset.id.clone();
            let id_for_name = preset.id.clone();
            let id_for_del = preset.id.clone();
            let fallback_name = preset.name.clone();
            let is_custom = preset.id.starts_with("custom-");
            let dot_rgb = preset.global_effect.primary;
            let mode = preset.global_effect.mode;

            view()
                .flex_row()
                .items_center()
                .gap_1()
                .child(
                    button()
                        .on_press(move || store::apply_preset(&id_for_select))
                        .flex_1()
                        .px_2p5()
                        .py_1p5()
                        .rounded(px(7.0))
                        .border_1()
                        .border_color(move || {
                            let active = store::state().with(|s| {
                                s.config.get().active_preset_id.as_deref()
                                    == Some(id_for_active.as_str())
                            });
                            if active {
                                rgb(theme::ACCENT_CYAN)
                            } else {
                                rgb(theme::BORDER_SUBTLE)
                            }
                        })
                        .bg(rgb(theme::BG_SURFACE))
                        .hover(|s| s.bg(rgb(theme::BG_HOVER)))
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .gap_2()
                                .child(
                                    view()
                                        .size(px(8.0))
                                        .rounded_full()
                                        .bg(rgb_u8(dot_rgb.r, dot_rgb.g, dot_rgb.b)),
                                )
                                .child(
                                    text(move || {
                                        i18n::preset_name(
                                            store::lang(),
                                            &id_for_name,
                                            &fallback_name,
                                        )
                                        .to_string()
                                    })
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(theme::TEXT_PRIMARY)),
                                ),
                        )
                        .child(
                            text(move || i18n::effect_label(store::lang(), mode))
                                .text_xs()
                                .text_color(rgb(theme::TEXT_MUTED)),
                        ),
                )
                .child(when(
                    move || is_custom,
                    move || {
                        let del_id = id_for_del.clone();
                        button()
                            .on_press(move || store::delete_preset(&del_id))
                            .px_2()
                            .py_1p5()
                            .rounded(px(7.0))
                            .bg(rgb(theme::BG_SURFACE))
                            .hover(|s| s.bg(rgb(0x3B1D24)))
                            .child(text("×").text_xs().text_color(rgb(theme::STATUS_ERR)))
                    },
                ))
        },
    ))
}

fn main_stage() -> impl IntoElement {
    scroll().flex_1().min_w(px(0.0)).h_full().child(
        view()
            .w_full()
            .p_5()
            .gap_4()
            .child(asus_conflict_banner())
            .child(live_case_preview())
            .child(effect_mode_card())
            .child(
                view()
                    .flex_row()
                    .gap_4()
                    .child(color_customizer_card())
                    .child(right_tuning_column()),
            )
            .child(when(
                || store::state().with(|s| s.toast_msg.get().is_some()),
                || {
                    view()
                        .px_3()
                        .py_2()
                        .rounded(px(8.0))
                        .bg(rgb(theme::ACCENT_CYAN_DIM))
                        .border_1()
                        .border_color(rgb(theme::ACCENT_CYAN))
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(
                            text(move || {
                                store::state().with(|s| s.toast_msg.get().unwrap_or_default())
                            })
                            .text_xs()
                            .text_color(rgb(theme::TEXT_PRIMARY)),
                        )
                        .child(
                            button()
                                .on_press(|| store::state().with(|s| s.toast_msg.set(None)))
                                .px_2()
                                .child(
                                    text(move || tr(store::lang(), TextKey::BtnDismiss))
                                        .text_xs()
                                        .text_color(rgb(theme::ACCENT_CYAN)),
                                ),
                        )
                },
            )),
    )
}

fn asus_conflict_banner() -> impl IntoElement {
    when(
        || {
            store::state()
                .with(|s| s.asus_conflict.get().has_lighting_conflict())
        },
        || {
            view()
                .px_4()
                .py_2p5()
                .rounded(px(10.0))
                .bg(rgb(0x2B1D0E))
                .border_1()
                .border_color(rgb(theme::STATUS_WARN))
                .flex_row()
                .items_center()
                .justify_between()
                .gap_3()
                .child(
                    view()
                        .flex_1()
                        .gap_0p5()
                        .child(
                            text(move || tr(store::lang(), TextKey::AsusConflictTitle))
                                .text_xs()
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgb(theme::STATUS_WARN)),
                        )
                        .child(
                            text(move || tr(store::lang(), TextKey::AsusConflictDesc))
                                .text_xs()
                                .text_color(rgb(theme::TEXT_SECONDARY)),
                        ),
                )
                .child(action_button(
                    move || tr(store::lang(), TextKey::BtnStopLightingService),
                    true,
                    || store::stop_asus_lighting_service(),
                ))
        },
    )
}

fn effect_mode_card() -> impl IntoElement {
    card()
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .child(section_title(move || {
                    tr(store::lang(), TextKey::SectionEffectModes)
                }))
                .child(
                    text(move || {
                        let lang = store::lang();
                        match store::state().with(|s| s.target.get()) {
                            EditTarget::Global => tr(lang, TextKey::EditingGlobal).to_string(),
                            EditTarget::Channel(i) => {
                                let stored_name = store::state()
                                    .with(|s| s.config.get().channels[i].name.clone());
                                let disp = i18n::display_channel_name(lang, i, &stored_name);
                                i18n::editing_channel_fmt(lang, disp)
                            }
                        }
                    })
                    .text_xs()
                    .text_color(rgb(theme::ACCENT_CYAN)),
                ),
        )
        .child(
            view()
                .gap_2()
                .child(mode_row(&EffectMode::ALL[0..4]))
                .child(mode_row(&EffectMode::ALL[4..8])),
        )
}

fn mode_row(modes: &'static [EffectMode]) -> impl IntoElement {
    view()
        .flex_row()
        .gap_2()
        .children(modes.iter().copied().map(|mode| {
            let active = move || store::active_effect().mode == mode;
            button()
                .on_press(move || store::set_mode(mode))
                .flex_1()
                .py_2p5()
                .px_3()
                .rounded(px(9.0))
                .border_1()
                .border_color(move || {
                    if active() {
                        rgb(theme::ACCENT_CYAN)
                    } else {
                        rgb(theme::BORDER_SUBTLE)
                    }
                })
                .bg(move || {
                    if active() {
                        rgb(theme::ACCENT_CYAN_DIM)
                    } else {
                        rgb(theme::BG_ELEVATED)
                    }
                })
                .hover(|s| s.bg(rgb(theme::BG_HOVER)))
                .active(|s| s.opacity(0.8))
                .items_center()
                .justify_center()
                .child(
                    text(move || i18n::effect_label(store::lang(), mode))
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(move || {
                            if active() {
                                rgb(theme::ACCENT_CYAN)
                            } else {
                                rgb(theme::TEXT_PRIMARY)
                            }
                        }),
                )
        }))
}

fn color_customizer_card() -> impl IntoElement {
    let slot_color = move || {
        let eff = store::active_effect();
        let slot = store::state().with(|s| s.color_slot.get());
        if slot == 0 {
            eff.primary
        } else {
            eff.secondary
        }
    };

    card()
        .flex_1()
        .min_w(px(0.0))
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .child(section_title(move || {
                    tr(store::lang(), TextKey::SectionColorCustomizer)
                }))
                .child(
                    view()
                        .flex_row()
                        .gap_1p5()
                        .child(color_slot_tab(0, TextKey::ColorSlotPrimary))
                        .child(color_slot_tab(1, TextKey::ColorSlotSecondary)),
                ),
        )
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .px_3()
                .py_2()
                .rounded(px(8.0))
                .bg(rgb(theme::BG_ELEVATED))
                .border_1()
                .border_color(rgb(theme::BORDER_SUBTLE))
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .child(
                            view()
                                .size(px(20.0))
                                .rounded(px(6.0))
                                .border_1()
                                .border_color(rgb(theme::BORDER_STRONG))
                                .bg(move || {
                                    let c = slot_color();
                                    rgb_u8(c.r, c.g, c.b)
                                }),
                        )
                        .child(
                            text(move || slot_color().to_hex())
                                .text_sm()
                                .font_weight(FontWeight::BOLD)
                                .tabular_nums()
                                .text_color(rgb(theme::TEXT_PRIMARY)),
                        ),
                )
                .child(
                    text(move || {
                        let c = slot_color();
                        format!("R {}  G {}  B {}", c.r, c.g, c.b)
                    })
                    .text_xs()
                    .tabular_nums()
                    .text_color(rgb(theme::TEXT_SECONDARY)),
                ),
        )
        .child(
            view()
                .gap_2()
                .child(swatch_row(&COLOR_SWATCHES[0..6]))
                .child(swatch_row(&COLOR_SWATCHES[6..12])),
        )
        .child(
            view()
                .gap_2p5()
                .pt_1()
                .child(labeled_slider(
                    move || tr(store::lang(), TextKey::SliderRed),
                    0.0,
                    255.0,
                    1.0,
                    rgb(0xEF4444),
                    move || slot_color().r as f64,
                    |v| format!("{}", v.round() as u8),
                    |v| {
                        let eff = store::active_effect();
                        let slot = store::state().with(|s| s.color_slot.get_untracked());
                        let mut c = if slot == 0 { eff.primary } else { eff.secondary };
                        c.r = v.round().clamp(0.0, 255.0) as u8;
                        store::set_active_slot_color(c);
                    },
                ))
                .child(labeled_slider(
                    move || tr(store::lang(), TextKey::SliderGreen),
                    0.0,
                    255.0,
                    1.0,
                    rgb(0x22C55E),
                    move || slot_color().g as f64,
                    |v| format!("{}", v.round() as u8),
                    |v| {
                        let eff = store::active_effect();
                        let slot = store::state().with(|s| s.color_slot.get_untracked());
                        let mut c = if slot == 0 { eff.primary } else { eff.secondary };
                        c.g = v.round().clamp(0.0, 255.0) as u8;
                        store::set_active_slot_color(c);
                    },
                ))
                .child(labeled_slider(
                    move || tr(store::lang(), TextKey::SliderBlue),
                    0.0,
                    255.0,
                    1.0,
                    rgb(0x3B82F6),
                    move || slot_color().b as f64,
                    |v| format!("{}", v.round() as u8),
                    |v| {
                        let eff = store::active_effect();
                        let slot = store::state().with(|s| s.color_slot.get_untracked());
                        let mut c = if slot == 0 { eff.primary } else { eff.secondary };
                        c.b = v.round().clamp(0.0, 255.0) as u8;
                        store::set_active_slot_color(c);
                    },
                )),
        )
}

fn color_slot_tab(slot_id: u8, label_key: TextKey) -> impl IntoElement {
    let selected = move || store::state().with(|s| s.color_slot.get() == slot_id);
    button()
        .on_press(move || store::state().with(|s| s.color_slot.set(slot_id)))
        .px_2p5()
        .py_1()
        .rounded(px(6.0))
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
                rgb(theme::BG_ELEVATED)
            }
        })
        .flex_row()
        .items_center()
        .gap_1p5()
        .child(view().size(px(8.0)).rounded_full().bg(move || {
            let eff = store::active_effect();
            let c = if slot_id == 0 {
                eff.primary
            } else {
                eff.secondary
            };
            rgb_u8(c.r, c.g, c.b)
        }))
        .child(
            text(move || tr(store::lang(), label_key))
                .text_xs()
                .text_color(move || {
                    if selected() {
                        rgb(theme::ACCENT_CYAN)
                    } else {
                        rgb(theme::TEXT_SECONDARY)
                    }
                }),
        )
}

fn swatch_row(swatches: &'static [(&'static str, Rgb)]) -> impl IntoElement {
    view()
        .flex_row()
        .gap_2()
        .children(swatches.iter().map(|&(_name, c)| {
            button()
                .on_press(move || store::set_active_slot_color(c))
                .flex_1()
                .h(px(26.0))
                .rounded(px(7.0))
                .bg(rgb_u8(c.r, c.g, c.b))
                .border_1()
                .border_color(rgb(theme::BORDER_STRONG))
                .hover(|s| s.brightness(1.12))
                .active(|s| s.opacity(0.8))
        }))
}

fn right_tuning_column() -> impl IntoElement {
    view()
        .flex_1()
        .min_w(px(0.0))
        .gap_4()
        .child(
            card()
                .child(section_title(move || {
                    tr(store::lang(), TextKey::SectionDynamicTuning)
                }))
                .child(labeled_slider(
                    move || tr(store::lang(), TextKey::SliderBrightness),
                    0.0,
                    100.0,
                    1.0,
                    rgb(theme::ACCENT_CYAN),
                    || store::active_effect().brightness as f64,
                    |v| format!("{}%", v.round() as u8),
                    |v| store::set_brightness(v.round().clamp(0.0, 100.0) as u8),
                ))
                .child(labeled_slider(
                    move || tr(store::lang(), TextKey::SliderSpeed),
                    1.0,
                    100.0,
                    1.0,
                    rgb(theme::ACCENT_VIOLET),
                    || store::active_effect().speed as f64,
                    |v| format!("{}%", v.round() as u8),
                    |v| store::set_speed(v.round().clamp(1.0, 100.0) as u8),
                ))
                .child(styled_switch(
                    move || tr(store::lang(), TextKey::SwitchReverseFlow),
                    || store::active_effect().reverse,
                    |rev| store::set_reverse(rev),
                )),
        )
        .child(hardware_calibration_card())
}

fn hardware_calibration_card() -> impl IntoElement {
    let active_ch = move || match store::state().with(|s| s.target.get()) {
        EditTarget::Global => 2,
        EditTarget::Channel(i) => i.min(2),
    };

    card()
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .child(section_title(move || {
                    tr(store::lang(), TextKey::SectionHardwareCalibration)
                }))
                .child(
                    text(move || {
                        let ch = active_ch();
                        let lang = store::lang();
                        let stored_name =
                            store::state().with(|s| s.config.get().channels[ch].name.clone());
                        i18n::display_channel_name(lang, ch, &stored_name).to_string()
                    })
                    .text_xs()
                    .text_color(rgb(theme::TEXT_SECONDARY)),
                ),
        )
        .child(styled_switch(
            move || tr(store::lang(), TextKey::SwitchEnableChannel),
            move || {
                let ch = active_ch();
                store::state().with(|s| s.config.get().channels[ch].enabled)
            },
            move |enabled| {
                let ch = match store::state().with(|s| s.target.get_untracked()) {
                    EditTarget::Global => 2,
                    EditTarget::Channel(i) => i.min(2),
                };
                store::set_channel_enabled(ch, enabled);
            },
        ))
        .child(labeled_slider(
            move || tr(store::lang(), TextKey::SliderLedCount),
            4.0,
            60.0,
            1.0,
            rgb(theme::ACCENT_CYAN),
            move || {
                let ch = active_ch();
                store::state().with(|s| s.config.get().channels[ch].led_count as f64)
            },
            |v| i18n::led_count_fmt(store::lang(), v.round() as u16),
            move |v| {
                let ch = match store::state().with(|s| s.target.get_untracked()) {
                    EditTarget::Global => 2,
                    EditTarget::Channel(i) => i.min(2),
                };
                store::set_channel_led_count(ch, v.round().clamp(4.0, 120.0) as u16);
            },
        ))
        .child(labeled_slider(
            move || tr(store::lang(), TextKey::SliderFanCount),
            0.0,
            6.0,
            1.0,
            rgb(theme::ACCENT_VIOLET),
            move || {
                let ch = active_ch();
                store::state().with(|s| s.config.get().channels[ch].fan_count as f64)
            },
            |v| i18n::fan_count_fmt(store::lang(), v.round() as u8),
            move |v| {
                let ch = match store::state().with(|s| s.target.get_untracked()) {
                    EditTarget::Global => 2,
                    EditTarget::Channel(i) => i.min(2),
                };
                store::set_channel_fan_count(ch, v.round().clamp(0.0, 6.0) as u8);
            },
        ))
}
