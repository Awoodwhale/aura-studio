//! Adaptive Light & Dark SaaS Settings, Rendering Pipeline, Hardware Diagnostics & Service Guard page.

use std::path::Path;

use nsh_base::{button, input, switch};
use nsh_core::prelude::*;

use crate::engine::config::{AppTheme, CloseBehavior, FontPreset, FontScalePreset};
use crate::engine::ControllerStatus;
use crate::i18n::{self, Language, TextKey, tr};
use crate::store;
use crate::telemetry::{PawnIoInstallStage, PawnIoState};
use crate::ui::controls::{
    action_button, card, cyan_cta_button, pill_badge, refresh_devices_button, section_title,
    styled_switch, surface_button,
};
use crate::ui::fonts;
use crate::ui::icons::{
    ICON_BUG, ICON_CHECK, ICON_COPY, ICON_CUBE, ICON_DEVICES, ICON_EXTERNAL_LINK, ICON_GITHUB,
    ICON_GLOBE, ICON_KEYBOARD, ICON_MONITOR, ICON_MOON, ICON_REFRESH, ICON_SEARCH,
    ICON_SHIELD_ALERT, ICON_SHIELD_CHECK, ICON_STUDIO, ICON_SUN, ICON_TAG, ICON_TRASH, ICON_TYPE,
    ICON_UPLOAD, ICON_USER, ICON_X, ICON_ZAP, svg_icon_adaptive, svg_icon_adaptive_reactive,
};
use crate::ui::theme;

pub fn settings_page() -> impl IntoElement {
    view()
        .w_full()
        .max_w(px(940.0))
        .gap_5()
        .child(page_header())
        .child(general_card())
        .child(typography_card())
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
// Card 2 — Typography & Custom Fonts
// ---------------------------------------------------------------------------

fn typography_card() -> impl IntoElement {
    let show_system_fonts = signal(false);
    let font_query = signal(String::new());

    let can_reset = move || {
        store::font_preset() != FontPreset::ModernSans
            || store::font_scale() != FontScalePreset::Standard
    };

    card()
        .gap_3p5()
        .child(
            // Header: Type icon badge + Typography title + conditional Reset Default button
            view()
                .w_full()
                .flex_row()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap_3()
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_2p5()
                        .child(
                            view()
                                .size(px(26.0))
                                .flex_shrink_0()
                                .rounded(px(7.0))
                                .bg(theme::accent_cyan_dim())
                                .border_1()
                                .border_color(theme::border_subtle())
                                .items_center()
                                .justify_center()
                                .child(svg_icon_adaptive(ICON_TYPE, 14.0, theme::accent_cyan())),
                        )
                        .child(section_title(move || {
                            tr(store::lang(), TextKey::SettingsGroupTypography)
                        })),
                )
                .child(when(can_reset, || {
                    surface_button(26.0, 7.0, store::reset_font_defaults)
                        .px_2p5()
                        .gap_1p5()
                        .child(svg_icon_adaptive(
                            ICON_REFRESH,
                            11.5,
                            theme::text_secondary(),
                        ))
                        .child(
                            text(move || tr(store::lang(), TextKey::BtnResetFontDefault))
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(theme::text_secondary()),
                        )
                })),
        )
        .child(typography_specimen_box())
        .child(
            // Curated 5 built-in font presets grid (each card rendered in its own real font stack)
            view()
                .w_full()
                .gap_2()
                .child(
                    text(move || tr(store::lang(), TextKey::LabelFontPreset))
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::text_secondary()),
                )
                .child(
                    view()
                        .w_full()
                        .grid()
                        .grid_cols(move || {
                            let w = store::content_w();
                            if w < 460.0 {
                                1u16
                            } else if w < 740.0 {
                                2u16
                            } else {
                                3u16
                            }
                        })
                        .gap_2p5()
                        .children(FontPreset::BUILTIN.iter().copied().map(font_preset_card)),
                ),
        )
        .child(divider())
        .child(font_scale_row())
        .child(divider())
        .child(custom_font_section(show_system_fonts, font_query))
}

fn typography_specimen_box() -> impl IntoElement {
    view()
        .w_full()
        .rounded(px(10.0))
        .bg(theme::bg_surface())
        .border_1()
        .border_color(theme::border_subtle())
        .overflow_hidden()
        .flex_row()
        .child(view().w(px(3.0)).flex_shrink_0().bg(theme::accent_cyan()))
        .child(
            view()
                .flex_1()
                .min_w(px(0.0))
                .px_3p5()
                .py_3()
                .gap_1p5()
                .child(
                    view()
                        .w_full()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .justify_between()
                        .gap_2()
                        .child(
                            text(move || tr(store::lang(), TextKey::FontSpecimenLabel))
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(theme::text_muted()),
                        )
                        .child(
                            view()
                                .px_2()
                                .py_0p5()
                                .rounded_full()
                                .bg(theme::bg_elevated())
                                .border_1()
                                .border_color(theme::border_subtle())
                                .child(
                                    text(move || format!("{}%", store::font_scale().percent()))
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .tabular_nums()
                                        .text_color(theme::text_secondary()),
                                ),
                        ),
                )
                .child(
                    text(move || tr(store::lang(), TextKey::FontSpecimenHeadline))
                        .text_base()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::text_primary()),
                )
                .child(
                    text(move || tr(store::lang(), TextKey::FontSpecimenBody))
                        .text_xs()
                        .tabular_nums()
                        .text_color(theme::text_secondary()),
                ),
        )
}

fn font_preset_copy(preset: FontPreset) -> (TextKey, TextKey) {
    match preset {
        FontPreset::ModernSans | FontPreset::Custom => (
            TextKey::FontPresetModernSansTitle,
            TextKey::FontPresetModernSansDesc,
        ),
        FontPreset::NotoSans => (
            TextKey::FontPresetNotoSansTitle,
            TextKey::FontPresetNotoSansDesc,
        ),
        FontPreset::TechGeometric => (
            TextKey::FontPresetTechGeometricTitle,
            TextKey::FontPresetTechGeometricDesc,
        ),
        FontPreset::DevMono => (
            TextKey::FontPresetDevMonoTitle,
            TextKey::FontPresetDevMonoDesc,
        ),
        FontPreset::EditorialSerif => (
            TextKey::FontPresetEditorialSerifTitle,
            TextKey::FontPresetEditorialSerifDesc,
        ),
    }
}

fn font_preset_card(preset: FontPreset) -> impl IntoElement {
    let selected = move || store::font_preset() == preset;
    let (title_key, desc_key) = font_preset_copy(preset);
    let own_stack = fonts::preset_font_stack(preset);
    let is_recommended = preset == FontPreset::ModernSans;

    button()
        .on_press(move || store::set_font_preset(preset))
        .cursor_pointer()
        .w_full()
        .min_w(px(0.0))
        .p_3()
        .rounded(px(10.0))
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
        .hover(move |s| {
            if selected() {
                s.bg(theme::accent_cyan_hover())
            } else {
                s.bg(theme::bg_hover())
                    .border_color(theme::border_default())
            }
        })
        .active(|s| s.opacity(0.84))
        .items_start()
        .justify_start()
        .gap_1p5()
        .child(
            view()
                .w_full()
                .flex_row()
                .items_center()
                .justify_between()
                .gap_2()
                .child(
                    view()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .gap_1p5()
                        .flex_1()
                        .min_w(px(0.0))
                        .child(
                            text(move || tr(store::lang(), title_key))
                                .font_family(own_stack)
                                .text_sm()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(move || {
                                    if selected() {
                                        theme::accent_cyan()
                                    } else {
                                        theme::text_primary()
                                    }
                                }),
                        )
                        .child(when(
                            move || is_recommended,
                            || {
                                pill_badge(
                                    move || tr(store::lang(), TextKey::BadgeRecommended).to_string(),
                                    theme::accent_emerald(),
                                    theme::accent_emerald_dim(),
                                    theme::accent_emerald(),
                                )
                            },
                        )),
                )
                .child(when(selected, || {
                    view()
                        .flex_shrink_0()
                        .items_center()
                        .justify_center()
                        .child(svg_icon_adaptive(ICON_CHECK, 14.0, theme::accent_cyan()))
                })),
        )
        .child(
            text(move || tr(store::lang(), desc_key))
                .font_family(own_stack)
                .text_xs()
                .text_color(theme::text_secondary()),
        )
}

fn font_scale_row() -> impl IntoElement {
    view()
        .flex_row()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap_3()
        .child(
            text(move || tr(store::lang(), TextKey::LabelFontScale))
                .text_sm()
                .font_weight(FontWeight::MEDIUM)
                .text_color(theme::text_primary()),
        )
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap_1p5()
                .p(px(3.0))
                .rounded(px(9.0))
                .bg(theme::bg_surface())
                .border_1()
                .border_color(theme::border_subtle())
                .children(FontScalePreset::ALL.iter().copied().map(font_scale_pill)),
        )
}

fn font_scale_pill(scale: FontScalePreset) -> impl IntoElement {
    let selected = move || store::font_scale() == scale;
    let label_key = match scale {
        FontScalePreset::Compact => TextKey::FontScaleCompact,
        FontScalePreset::Standard => TextKey::FontScaleStandard,
        FontScalePreset::Comfortable => TextKey::FontScaleComfortable,
        FontScalePreset::Large => TextKey::FontScaleLarge,
    };

    button()
        .on_press(move || store::set_font_scale(scale))
        .cursor_pointer()
        .px_2p5()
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
            text(move || tr(store::lang(), label_key))
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .tabular_nums()
                .text_color(move || {
                    if selected() {
                        theme::accent_cyan()
                    } else {
                        theme::text_secondary()
                    }
                }),
        )
}

fn custom_font_section(
    show_system_fonts: Signal<bool>,
    font_query: Signal<String>,
) -> impl IntoElement {
    let has_active_custom = move || {
        store::font_preset() == FontPreset::Custom && store::custom_font_family().is_some()
    };

    view()
        .w_full()
        .gap_2p5()
        .child(
            view()
                .w_full()
                .flex_row()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap_2()
                .child(
                    text(move || tr(store::lang(), TextKey::LabelCustomFont))
                        .text_sm()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme::text_primary()),
                )
                .child(when(has_active_custom, || {
                    pill_badge(
                        move || {
                            let label = tr(store::lang(), TextKey::FontActiveCustomLabel);
                            let family = store::custom_font_family().unwrap_or_default();
                            let file_suffix = store::custom_font_path()
                                .and_then(|p| {
                                    Path::new(&p)
                                        .file_name()
                                        .map(|n| n.to_string_lossy().to_string())
                                })
                                .filter(|name| !name.is_empty());
                            match file_suffix {
                                Some(file) => format!("{label}: {family} ({file})"),
                                None => format!("{label}: {family}"),
                            }
                        },
                        theme::accent_cyan(),
                        theme::accent_cyan_dim(),
                        theme::accent_cyan(),
                    )
                })),
        )
        .child(
            view()
                .w_full()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap_2p5()
                .child(
                    cyan_cta_button(32.0, 8.0, store::import_custom_font_file)
                        .px_3()
                        .gap_1p5()
                        .child(svg_icon_adaptive(ICON_UPLOAD, 13.5, theme::accent_cyan()))
                        .child(
                            text(move || tr(store::lang(), TextKey::BtnImportFontFile))
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme::accent_cyan()),
                        ),
                )
                .child(
                    button()
                        .on_press(move || {
                            show_system_fonts.set(!show_system_fonts.get_untracked());
                        })
                        .cursor_pointer()
                        .h(px(32.0))
                        .px_3()
                        .rounded(px(8.0))
                        .border_1()
                        .border_color(move || {
                            if show_system_fonts.get() {
                                theme::accent_cyan()
                            } else {
                                theme::border_default()
                            }
                        })
                        .bg(move || {
                            if show_system_fonts.get() {
                                theme::accent_cyan_dim()
                            } else {
                                theme::bg_surface()
                            }
                        })
                        .hover(|s| {
                            s.bg(theme::bg_hover())
                                .border_color(theme::border_strong())
                        })
                        .active(|s| s.opacity(0.82))
                        .flex_row()
                        .items_center()
                        .gap_1p5()
                        .child(svg_icon_adaptive_reactive(ICON_SEARCH, 13.5, move || {
                            if show_system_fonts.get() {
                                theme::accent_cyan()
                            } else {
                                theme::text_secondary()
                            }
                        }))
                        .child(
                            text(move || {
                                let key = if show_system_fonts.get() {
                                    TextKey::BtnHideSystemFonts
                                } else {
                                    TextKey::BtnBrowseSystemFonts
                                };
                                tr(store::lang(), key)
                            })
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(move || {
                                if show_system_fonts.get() {
                                    theme::accent_cyan()
                                } else {
                                    theme::text_primary()
                                }
                            }),
                        ),
                ),
        )
        .child(when(
            move || show_system_fonts.get(),
            move || system_fonts_picker_panel(font_query),
        ))
}

fn system_fonts_picker_panel(font_query: Signal<String>) -> impl IntoElement {
    let all_fonts = fonts::list_installed_system_fonts();
    let filtered_fonts = computed(move || {
        let q = font_query.get().trim().to_ascii_lowercase();
        all_fonts
            .iter()
            .filter(|fam| q.is_empty() || fam.to_ascii_lowercase().contains(&q))
            .take(60)
            .cloned()
            .collect::<Vec<String>>()
    });

    view()
        .w_full()
        .rounded(px(10.0))
        .bg(theme::bg_surface())
        .border_1()
        .border_color(theme::border_subtle())
        .p_3()
        .gap_2p5()
        .child(
            // Search input bar
            view()
                .w_full()
                .h(px(32.0))
                .px_2p5()
                .rounded(px(7.0))
                .bg(theme::bg_card())
                .border_1()
                .border_color(theme::border_default())
                .flex_row()
                .items_center()
                .gap_2()
                .child(svg_icon_adaptive(ICON_SEARCH, 13.5, theme::text_muted()))
                .child(
                    input()
                        .value(move || font_query.get())
                        .on_change(move |val: &str| font_query.set(val.to_owned()))
                        .placeholder(move || {
                            tr(store::lang(), TextKey::PlaceholderSearchFonts).to_string()
                        })
                        .placeholder_color(|| {
                            Hsla::from(rgb(theme::current_palette().text_muted))
                        })
                        .caret_color(|| Hsla::from(rgb(theme::current_palette().accent_cyan)))
                        .flex_1()
                        .min_w(px(0.0))
                        .h_full()
                        .bg(theme::transparent())
                        .text_xs()
                        .text_color(theme::text_primary()),
                )
                .child(when(
                    move || !font_query.get().is_empty(),
                    move || {
                        button()
                            .on_press(move || font_query.set(String::new()))
                            .cursor_pointer()
                            .size(px(20.0))
                            .rounded(px(5.0))
                            .hover(|s| s.bg(theme::bg_hover()))
                            .items_center()
                            .justify_center()
                            .child(svg_icon_adaptive(ICON_X, 12.0, theme::text_muted()))
                    },
                )),
        )
        .child(
            when(
                move || filtered_fonts.get().is_empty(),
                || {
                    view().w_full().py_4().items_center().justify_center().child(
                        text(move || tr(store::lang(), TextKey::FontNoMatches))
                            .text_xs()
                            .text_color(theme::text_muted()),
                    )
                },
            )
            .otherwise(move || {
                scroll()
                    .w_full()
                    .max_h(px(210.0))
                    .child(
                        view()
                            .w_full()
                            .grid()
                            .grid_cols(move || {
                                let w = store::content_w();
                                if w < 500.0 {
                                    1u16
                                } else if w < 760.0 {
                                    2u16
                                } else {
                                    3u16
                                }
                            })
                            .gap_2()
                            .child(each(
                                move || filtered_fonts.get(),
                                |fam| fam.clone(),
                                |fam_sig, _| system_font_chip(fam_sig.get_untracked()),
                            )),
                    )
            }),
        )
}

fn system_font_chip(family: String) -> impl IntoElement {
    let preview_stack = fonts::resolved_font_stack(FontPreset::Custom, Some(&family));
    let fam_for_sel = family.clone();
    let fam_for_click = family.clone();

    let selected = computed(move || {
        store::font_preset() == FontPreset::Custom
            && store::custom_font_family().as_deref() == Some(fam_for_sel.as_str())
    });

    button()
        .on_press(move || store::set_custom_system_font(&fam_for_click))
        .cursor_pointer()
        .w_full()
        .min_w(px(0.0))
        .h(px(34.0))
        .px_2p5()
        .rounded(px(8.0))
        .border_1()
        .border_color(move || {
            if selected.get() {
                theme::accent_cyan()
            } else {
                theme::border_subtle()
            }
        })
        .bg(move || {
            if selected.get() {
                theme::accent_cyan_dim()
            } else {
                theme::bg_card()
            }
        })
        .hover(move |s| {
            if selected.get() {
                s.bg(theme::accent_cyan_hover())
            } else {
                s.bg(theme::bg_hover())
                    .border_color(theme::border_default())
            }
        })
        .active(|s| s.opacity(0.84))
        .flex_row()
        .items_center()
        .justify_between()
        .gap_1p5()
        .child(
            text(family)
                .font_family(preview_stack)
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .truncate()
                .flex_1()
                .min_w(px(0.0))
                .text_color(move || {
                    if selected.get() {
                        theme::accent_cyan()
                    } else {
                        theme::text_primary()
                    }
                }),
        )
        .child(when(
            move || selected.get(),
            || svg_icon_adaptive(ICON_CHECK, 13.0, theme::accent_cyan()),
        ))
}

// ---------------------------------------------------------------------------
// Card 3 — Rendering & Performance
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
        .child(pawnio_switch_row())
}

fn pawnio_switch_row() -> impl IntoElement {
    let state_sig = computed(|| store::state().with(|s| s.telemetry.get().pawnio_state));
    let stage_sig = computed(store::pawnio_install_stage);
    let driver_detected_sig = computed(store::pawnio_driver_installed);

    let needs_install_action = move || {
        store::pawnio_enabled()
            && !stage_sig.get().is_busy()
            && (matches!(
                state_sig.get(),
                PawnIoState::DriverNotInstalled | PawnIoState::ModulesMissing
            ) || matches!(stage_sig.get(), PawnIoInstallStage::Failed(_)))
    };
    let can_uninstall = move || driver_detected_sig.get() && !stage_sig.get().is_busy();

    view()
        .w_full()
        .rounded(px(10.0))
        .bg(theme::bg_surface())
        .border_1()
        .border_color(theme::border_subtle())
        .px_3p5()
        .py_3()
        .gap_2()
        .child(
            view()
                .w_full()
                .flex_row()
                .items_center()
                .justify_between()
                .gap_3()
                .child(
                    view()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .flex_1()
                        .min_w(px(0.0))
                        .child(
                            text(move || tr(store::lang(), TextKey::SwitchPawnIo))
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(theme::text_primary()),
                        )
                        .child(
                            when(
                                move || stage_sig.get().is_busy(),
                                move || pawnio_progress_pill(stage_sig),
                            )
                            .otherwise(move || pawnio_status_pill(state_sig)),
                        ),
                )
                .child(
                    switch()
                        .checked(store::pawnio_enabled)
                        .on_change(|v: &bool| store::set_pawnio_enabled(*v))
                        .cursor_pointer()
                        .flex_shrink_0()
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
                        }),
                ),
        )
        .child(
            view().w_full().min_w(px(0.0)).pr_2().child(
                text(move || tr(store::lang(), TextKey::DescPawnIo))
                    .text_xs()
                    .text_color(theme::text_secondary()),
            ),
        )
        .child(when(
            move || stage_sig.get().is_busy(),
            move || pawnio_download_progress_panel(stage_sig),
        ))
        .child(when(
            move || {
                matches!(stage_sig.get(), PawnIoInstallStage::Failed(_))
                    || (!stage_sig.get().is_busy()
                        && matches!(state_sig.get(), PawnIoState::Error(_)))
            },
            move || {
                text(move || match stage_sig.get() {
                    PawnIoInstallStage::Failed(msg) => msg,
                    _ => match state_sig.get() {
                        PawnIoState::Error(msg) => msg,
                        _ => String::new(),
                    },
                })
                .text_xs()
                .text_color(theme::accent_amber())
            },
        ))
        .child(when(
            move || needs_install_action() || can_uninstall(),
            move || {
                view()
                    .w_full()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .pt_1()
                    .child(when(needs_install_action, move || {
                        action_button(
                            move || {
                                let key = if matches!(stage_sig.get(), PawnIoInstallStage::Failed(_))
                                {
                                    TextKey::BtnRetryInstall
                                } else {
                                    TextKey::BtnInstallPawnIo
                                };
                                tr(store::lang(), key)
                            },
                            true,
                            || store::install_pawnio_async(),
                        )
                    }))
                    .child(when(can_uninstall, || {
                        surface_button(28.0, 8.0, || store::uninstall_pawnio_async())
                            .px_2p5()
                            .gap_1p5()
                            .child(svg_icon_adaptive(
                                ICON_TRASH,
                                12.0,
                                theme::text_secondary(),
                            ))
                            .child(
                                text(move || tr(store::lang(), TextKey::BtnUninstallPawnIo))
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(theme::text_secondary()),
                            )
                    }))
            },
        ))
}

fn pawnio_download_progress_panel(stage_sig: Memo<PawnIoInstallStage>) -> impl IntoElement {
    view()
        .w_full()
        .rounded(px(8.0))
        .bg(theme::bg_elevated())
        .border_1()
        .border_color(theme::border_subtle())
        .px_3()
        .py_2p5()
        .gap_2()
        .child(
            view()
                .w_full()
                .flex_row()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap_2()
                .child(
                    text(move || i18n::pawnio_stage_label(store::lang(), &stage_sig.get()))
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme::text_primary()),
                )
                .child(
                    text(move || {
                        stage_sig
                            .get()
                            .format_progress_suffix()
                            .unwrap_or_default()
                    })
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .tabular_nums()
                    .text_color(theme::accent_cyan()),
                ),
        )
        .child(
            view()
                .w_full()
                .h(px(6.0))
                .rounded_full()
                .bg(theme::bg_track())
                .overflow_hidden()
                .child(
                    view()
                        .h_full()
                        .rounded_full()
                        .bg(theme::accent_cyan())
                        .w(move || {
                            let pct = match stage_sig.get() {
                                PawnIoInstallStage::DownloadingDriver(p)
                                | PawnIoInstallStage::DownloadingModules(p) => {
                                    if let Some(pct) = p.effective_percent() {
                                        pct as f32
                                    } else if p.downloaded_bytes > 0 {
                                        let kb = p.downloaded_bytes as f32 / 1024.0;
                                        (10.0 + 75.0 * (kb / (kb + 1024.0))).clamp(8.0, 88.0)
                                    } else {
                                        0.0
                                    }
                                }
                                PawnIoInstallStage::InstallingDriver
                                | PawnIoInstallStage::Uninstalling => 100.0,
                                PawnIoInstallStage::Idle | PawnIoInstallStage::Failed(_) => 0.0,
                            };
                            percentage(pct.clamp(4.0, 100.0) / 100.0)
                        })
                        .transition_all()
                        .duration(140.0_f32)
                        .ease_out(),
                ),
        )
}

fn pawnio_progress_pill(stage_sig: Memo<PawnIoInstallStage>) -> impl IntoElement {
    view()
        .px_2p5()
        .py_0p5()
        .rounded_full()
        .bg(theme::accent_cyan_dim())
        .border_1()
        .border_color(theme::accent_cyan())
        .flex_row()
        .items_center()
        .justify_center()
        .gap_1p5()
        .child(
            view()
                .size(px(12.0))
                .items_center()
                .justify_center()
                .child(svg_icon_adaptive(ICON_REFRESH, 11.0, theme::accent_cyan()))
                .animate_spin(),
        )
        .child(
            text(move || i18n::pawnio_stage_label(store::lang(), &stage_sig.get()))
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(theme::accent_cyan()),
        )
}

fn pawnio_status_pill(state_sig: Memo<PawnIoState>) -> impl IntoElement {
    let colors = move || match state_sig.get() {
        PawnIoState::Disabled => (
            theme::text_secondary(),
            theme::bg_elevated(),
            theme::border_default(),
        ),
        PawnIoState::Connected { .. } => (
            theme::accent_emerald(),
            theme::accent_emerald_dim(),
            theme::accent_emerald(),
        ),
        PawnIoState::DriverNotInstalled | PawnIoState::ModulesMissing => (
            theme::accent_amber(),
            theme::accent_warn_dim(),
            theme::accent_amber(),
        ),
        PawnIoState::Error(_) => (
            theme::accent_danger(),
            theme::accent_danger_dim(),
            theme::accent_danger(),
        ),
    };

    view()
        .px_2p5()
        .py_0p5()
        .rounded_full()
        .bg(move || colors().1)
        .border_1()
        .border_color(move || colors().2)
        .items_center()
        .justify_center()
        .child(
            text(move || {
                let lang = store::lang();
                match state_sig.get() {
                    PawnIoState::Disabled => tr(lang, TextKey::PawnIoStatusDisabled).to_string(),
                    PawnIoState::Connected { version } => {
                        let base = tr(lang, TextKey::PawnIoStatusConnected);
                        if version.is_empty() || version == "unknown" {
                            base.to_string()
                        } else {
                            format!("{base} · v{version}")
                        }
                    }
                    PawnIoState::DriverNotInstalled => {
                        tr(lang, TextKey::PawnIoStatusDriverMissing).to_string()
                    }
                    PawnIoState::ModulesMissing => {
                        tr(lang, TextKey::PawnIoStatusModulesMissing).to_string()
                    }
                    PawnIoState::Error(_) => tr(lang, TextKey::PawnIoStatusError).to_string(),
                }
            })
            .text_xs()
            .font_weight(FontWeight::MEDIUM)
            .tabular_nums()
            .text_color(move || colors().0),
        )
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

fn diagnostics_and_guard_card() -> impl IntoElement {
    let status_sig = computed(|| store::state().with(|s| s.status.get()));
    let controllers_sig = computed(move || {
        status_sig
            .get()
            .effective_controllers()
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
// Card 4 — About Aura Studio (Open-Source App Showcase)
// ---------------------------------------------------------------------------

fn about_card() -> impl IntoElement {
    card()
        .gap_4()
        .child(section_title(move || {
            tr(store::lang(), TextKey::SettingsGroupAbout)
        }))
        .child(about_hero_header())
        .child(
            view().w_full().min_w(px(0.0)).child(
                text(move || tr(store::lang(), TextKey::AboutDescription))
                    .text_xs()
                    .text_color(theme::text_secondary()),
            ),
        )
        .child(about_highlights_grid())
        .child(about_project_info_table())
}

fn about_hero_header() -> impl IntoElement {
    view()
        .w_full()
        .flex_row()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap_3p5()
        .child(
            // Left: App emblem container + Brand Name + Version & Open-Source badges + Tagline
            view()
                .flex_row()
                .items_center()
                .gap_3p5()
                .flex_1()
                .min_w(px(240.0))
                .child(
                    view()
                        .size(px(56.0))
                        .flex_shrink_0()
                        .rounded(px(14.0))
                        .bg(theme::bg_elevated())
                        .border_1()
                        .border_color(theme::border_default())
                        .items_center()
                        .justify_center()
                        .child(crate::ui::titlebar::app_logo_image(48.0)),
                )
                .child(
                    view()
                        .flex_1()
                        .min_w(px(0.0))
                        .gap_1()
                        .child(
                            view()
                                .flex_row()
                                .flex_wrap()
                                .items_center()
                                .gap_2()
                                .child(
                                    text(move || tr(store::lang(), TextKey::BrandName))
                                        .text_lg()
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(theme::text_primary()),
                                )
                                .child(pill_badge(
                                    || format!("v{}", env!("CARGO_PKG_VERSION")),
                                    theme::accent_cyan(),
                                    theme::accent_cyan_dim(),
                                    theme::accent_cyan(),
                                ))
                                .child(pill_badge(
                                    || tr(store::lang(), TextKey::AboutOpenSourceBadge).to_string(),
                                    theme::accent_emerald(),
                                    theme::accent_emerald_dim(),
                                    theme::accent_emerald(),
                                )),
                        )
                        .child(
                            text(move || tr(store::lang(), TextKey::AboutTagline))
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(theme::text_secondary()),
                        ),
                ),
        )
        .child(
            // Right: Primary GitHub Repo CTA + Releases + Issues secondary buttons
            view()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap_2()
                .flex_shrink_0()
                .child(
                    cyan_cta_button(32.0, 8.0, || {
                        store::open_external_url(store::GITHUB_REPO_URL)
                    })
                    .px_3()
                    .gap_1p5()
                    .child(svg_icon_adaptive(ICON_GITHUB, 14.0, theme::accent_cyan()))
                    .child(
                        text(move || tr(store::lang(), TextKey::AboutBtnGitHub))
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme::accent_cyan()),
                    )
                    .child(svg_icon_adaptive(
                        ICON_EXTERNAL_LINK,
                        11.5,
                        theme::accent_cyan(),
                    )),
                )
                .child(
                    surface_button(32.0, 8.0, || {
                        store::open_external_url(store::GITHUB_RELEASES_URL)
                    })
                    .px_2p5()
                    .gap_1p5()
                    .child(svg_icon_adaptive(ICON_TAG, 13.0, theme::text_secondary()))
                    .child(
                        text(move || tr(store::lang(), TextKey::AboutBtnReleases))
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(theme::text_primary()),
                    ),
                )
                .child(
                    surface_button(32.0, 8.0, || {
                        store::open_external_url(store::GITHUB_ISSUES_URL)
                    })
                    .px_2p5()
                    .gap_1p5()
                    .child(svg_icon_adaptive(ICON_BUG, 13.0, theme::text_secondary()))
                    .child(
                        text(move || tr(store::lang(), TextKey::AboutBtnIssues))
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(theme::text_primary()),
                    ),
                ),
        )
}

fn about_highlights_grid() -> impl IntoElement {
    view()
        .w_full()
        .grid()
        .grid_cols(move || if store::content_w() < 620.0 { 1u16 } else { 2u16 })
        .gap_2p5()
        .child(about_highlight_tile(
            ICON_ZAP,
            theme::accent_cyan(),
            theme::accent_cyan_dim(),
            TextKey::AboutHighlightEngineTitle,
            TextKey::AboutHighlightEngineBody,
        ))
        .child(about_highlight_tile(
            ICON_STUDIO,
            theme::accent_violet(),
            theme::accent_violet_dim(),
            TextKey::AboutHighlightSyncTitle,
            TextKey::AboutHighlightSyncBody,
        ))
        .child(about_highlight_tile(
            ICON_CUBE,
            theme::accent_amber(),
            theme::accent_warn_dim(),
            TextKey::AboutHighlight3dTitle,
            TextKey::AboutHighlight3dBody,
        ))
        .child(about_highlight_tile(
            ICON_SHIELD_CHECK,
            theme::accent_emerald(),
            theme::accent_emerald_dim(),
            TextKey::AboutHighlightSafeTitle,
            TextKey::AboutHighlightSafeBody,
        ))
}

fn about_highlight_tile(
    icon: &'static str,
    accent_fg: AdaptiveColor,
    accent_bg: AdaptiveColor,
    title_key: TextKey,
    body_key: TextKey,
) -> impl IntoElement {
    view()
        .w_full()
        .min_w(px(0.0))
        .rounded(px(10.0))
        .bg(theme::bg_surface())
        .border_1()
        .border_color(theme::border_subtle())
        .p_3()
        .flex_row()
        .items_start()
        .gap_3()
        .child(
            view()
                .size(px(32.0))
                .flex_shrink_0()
                .rounded(px(8.0))
                .bg(accent_bg)
                .items_center()
                .justify_center()
                .child(svg_icon_adaptive(icon, 16.0, accent_fg)),
        )
        .child(
            view()
                .flex_1()
                .min_w(px(0.0))
                .gap_1()
                .child(
                    text(move || tr(store::lang(), title_key))
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::text_primary()),
                )
                .child(
                    text(move || tr(store::lang(), body_key))
                        .text_xs()
                        .text_color(theme::text_secondary()),
                ),
        )
}

fn about_project_info_table() -> impl IntoElement {
    view()
        .w_full()
        .rounded(px(10.0))
        .bg(theme::bg_surface())
        .border_1()
        .border_color(theme::border_subtle())
        .overflow_hidden()
        .child(about_info_row(
            ICON_USER,
            TextKey::AboutLabelAuthor,
            false,
            about_link_button(store::GITHUB_AUTHOR_URL, || {
                view()
                    .flex_row()
                    .items_center()
                    .gap_1p5()
                    .child(
                        text(store::GITHUB_AUTHOR_NAME)
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme::text_primary()),
                    )
                    .child(
                        text(format!("({})", store::GITHUB_AUTHOR_HANDLE))
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(theme::accent_cyan()),
                    )
                    .child(svg_icon_adaptive(
                        ICON_EXTERNAL_LINK,
                        11.5,
                        theme::accent_cyan(),
                    ))
            }),
        ))
        .child(about_info_row(
            ICON_GITHUB,
            TextKey::AboutLabelRepository,
            true,
            view()
                .flex_row()
                .flex_wrap()
                .items_center()
                .justify_end()
                .gap_2()
                .min_w(px(0.0))
                .child(about_link_button(store::GITHUB_REPO_URL, || {
                    view()
                        .flex_row()
                        .items_center()
                        .gap_1p5()
                        .min_w(px(0.0))
                        .child(
                            text(store::GITHUB_REPO_URL)
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .truncate()
                                .text_color(theme::accent_cyan()),
                        )
                        .child(svg_icon_adaptive(
                            ICON_EXTERNAL_LINK,
                            11.5,
                            theme::accent_cyan(),
                        ))
                }))
                .child(
                    surface_button(26.0, 7.0, || store::copy_repo_url())
                        .px_2()
                        .gap_1()
                        .flex_shrink_0()
                        .bg(theme::bg_elevated())
                        .child(svg_icon_adaptive(ICON_COPY, 12.0, theme::text_secondary()))
                        .child(
                            text(move || tr(store::lang(), TextKey::AboutBtnCopyUrl))
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(theme::text_primary()),
                        ),
                ),
        ))
        .child(about_info_row(
            ICON_DEVICES,
            TextKey::AboutLabelRuntime,
            true,
            text("Rust 2024 · NSH (Direct2D / D3D11) · Win32 HID · NVAPI · NVML · DXGI")
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_right()
                .text_color(theme::text_primary()),
        ))
        .child(about_info_row(
            ICON_SHIELD_CHECK,
            TextKey::AboutLabelTelemetry,
            true,
            view()
                .flex_row()
                .flex_wrap()
                .items_center()
                .justify_end()
                .gap_2()
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_1p5()
                        .child(
                            view()
                                .size(px(7.0))
                                .flex_shrink_0()
                                .rounded_full()
                                .bg(move || {
                                    if store::pawnio_enabled() {
                                        theme::accent_cyan()
                                    } else {
                                        theme::accent_emerald()
                                    }
                                }),
                        )
                        .child(
                            text(move || {
                                let key = if store::pawnio_enabled() {
                                    TextKey::AboutArchPawnIo
                                } else {
                                    TextKey::AboutArchUserMode
                                };
                                tr(store::lang(), key)
                            })
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(move || {
                                if store::pawnio_enabled() {
                                    theme::accent_cyan()
                                } else {
                                    theme::accent_emerald()
                                }
                            }),
                        ),
                )
                .child(
                    text(format!("v{}", env!("CARGO_PKG_VERSION")))
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .tabular_nums()
                        .text_color(theme::text_muted()),
                ),
        ))
}

fn about_info_row(
    icon: &'static str,
    label_key: TextKey,
    top_border: bool,
    value_el: impl IntoElement,
) -> impl IntoElement {
    let mut row = view()
        .w_full()
        .px_3p5()
        .py_2p5()
        .flex_row()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap_3();
    if top_border {
        row = row.border_t_1().border_color(theme::border_subtle());
    }
    row.child(
        view()
            .flex_row()
            .items_center()
            .gap_2()
            .flex_shrink_0()
            .child(svg_icon_adaptive(icon, 13.5, theme::text_muted()))
            .child(
                text(move || tr(store::lang(), label_key))
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(theme::text_muted()),
            ),
    )
    .child(
        view()
            .flex_1()
            .min_w(px(180.0))
            .items_end()
            .child(value_el),
    )
}

fn about_link_button<E: IntoElement>(
    url: &'static str,
    content: impl FnOnce() -> E,
) -> impl IntoElement {
    button()
        .on_press(move || store::open_external_url(url))
        .cursor_pointer()
        .max_w(percentage(1.0))
        .min_w(px(0.0))
        .px_2p5()
        .py_1()
        .rounded(px(7.0))
        .bg(theme::bg_elevated())
        .border_1()
        .border_color(theme::border_subtle())
        .hover(|s| {
            s.bg(theme::bg_hover())
                .border_color(theme::accent_cyan())
        })
        .active(|s| s.opacity(0.82))
        .transition_colors()
        .duration(160.0_f32)
        .ease_out()
        .items_center()
        .justify_center()
        .child(content())
}
