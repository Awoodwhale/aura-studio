//! Curated 128-Preset Gallery & Interactive Lighting Configuration Guide page.
//!
//! Architecture & performance:
//! - Native NSH responsive CSS Grid with keyed `each()` rows and lazy viewport culling.
//! - Strictly `SourceOver` fast path in Direct2D 34px gradient banners (zero additive blending,
//!   zero drop shadows, single shared `grid_w` layout signal).
//! - Direct Studio linkage (`Fine-Tune`) applies any preset and opens `AppPage::Studio`.
//! - 100% adaptive Light & Dark theme tokens (`theme::*()` + `icons::svg_icon_adaptive*()`).
//! - Never reads `s.frame` — zero 30 FPS redraw wakeups on this page.

use std::f32::consts::TAU;
use std::sync::Arc;

use nsh_base::{button, input};
use nsh_core::canvas::CanvasGradient;
use nsh_core::prelude::*;

use crate::engine::MAX_CUSTOM_PRESET_NAME_LEN;
use crate::engine::config::{EffectConfig, EffectMode, Preset, ZoneKind};
use crate::engine::effects::sample_palette3;
use crate::engine::presets_catalog::{
    PARAMETER_TIPS, ParameterTip, PresetScenario, SETUP_RECIPES, SetupRecipe, find_preset_meta,
};
use crate::i18n::{self, TextKey, tr};
use crate::store::{self, AppPage, PresetsSubView};
use crate::ui::controls::{
    TogglePalette, card, cyan_cta_button, pill_badge, styled_tooltip, toggle_button, track_width,
};
use crate::ui::icons::{
    self, ICON_ARROW_RIGHT, ICON_BOOK, ICON_CHECK, ICON_GPU, ICON_LINK, ICON_PENCIL, ICON_PLUS,
    ICON_PRESETS, ICON_STUDIO, ICON_TRASH, ICON_X,
};
use crate::ui::theme::{self, rgb_u8, rgba_u8};

const BANNER_H: f32 = 34.0;

/// Main Presets Gallery + Interactive Lighting Configuration Guide page.
pub fn presets_page() -> impl IntoElement {
    let draft_name = signal(String::new());
    let is_gallery = move || store::presets_tab() == PresetsSubView::Gallery;

    view()
        .w_full()
        .gap_4()
        .child(header_and_save_bar(draft_name, is_gallery))
        .child(subview_switcher_bar())
        .child(when(is_gallery, gallery_section).otherwise(guide_section))
}

// ===========================================================================
// 1. Page Header + Inline `+ Save Current` Bar (hidden on Guide tab)
// ===========================================================================

fn header_and_save_bar(
    draft_name: Signal<String>,
    is_gallery: impl Fn() -> bool + Copy + 'static,
) -> impl IntoElement {
    let save_action = move || {
        let name = draft_name.get_untracked();
        store::save_custom_preset(name, vec!["Custom".to_string()]);
        draft_name.set(String::new());
    };

    view()
        .w_full()
        .flex_row()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap_3()
        .child(
            view()
                .flex_1()
                .min_w(px(220.0))
                .gap_1()
                .child(
                    text(move || tr(store::lang(), TextKey::PresetsTitle))
                        .text_lg()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme::text_primary()),
                )
                .child(
                    text(move || tr(store::lang(), TextKey::PresetsSubtitle))
                        .text_xs()
                        .text_color(theme::text_secondary()),
                ),
        )
        .child(when(is_gallery, move || {
            view()
                .flex_row()
                .items_center()
                .gap_2()
                .p(px(5.0))
                .rounded(px(10.0))
                .bg(theme::bg_card())
                .border_1()
                .border_color(theme::border_subtle())
                .child(
                    input()
                        .value(move || draft_name.get())
                        .on_change(move |val: &str| draft_name.set(val.to_owned()))
                        .on_submit(move |_: &str| save_action())
                        .max_length(MAX_CUSTOM_PRESET_NAME_LEN as u32)
                        .placeholder(move || {
                            tr(store::lang(), TextKey::PlaceholderNewPreset).to_string()
                        })
                        .placeholder_color(|| Hsla::from(rgb(theme::current_palette().text_muted)))
                        .caret_color(|| Hsla::from(rgb(theme::current_palette().accent_cyan)))
                        .w(px(196.0))
                        .h(px(30.0))
                        .px_2p5()
                        .rounded(px(7.0))
                        .bg(theme::bg_surface())
                        .border_1()
                        .border_color(theme::border_default())
                        .text_xs()
                        .text_color(theme::text_primary()),
                )
                .child(
                    cyan_cta_button(30.0, 7.0, save_action)
                        .px_3()
                        .gap_1p5()
                        .child(icons::svg_icon_adaptive(
                            ICON_PLUS,
                            13.0,
                            theme::accent_cyan(),
                        ))
                        .child(
                            text(move || tr(store::lang(), TextKey::BtnSavePreset))
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(theme::accent_cyan()),
                        ),
                )
        }))
}

// ===========================================================================
// 2. Segmented Top Sub-View Switcher (`Gallery (N)` | `Lighting Guide`)
// ===========================================================================

fn subview_tab_button(
    tab: PresetsSubView,
    icon_svg: &'static str,
    label: impl Fn() -> String + 'static,
) -> impl IntoElement {
    let active = move || store::presets_tab() == tab;
    let color = move || {
        if active() {
            theme::accent_cyan()
        } else {
            theme::text_secondary()
        }
    };

    toggle_button(30.0, 7.0, TogglePalette::cyan_transparent(), active, move || {
        store::set_presets_tab(tab);
    })
    .px_3p5()
    .active(|s| s.opacity(0.84))
    .gap_1p5()
    .child(icons::svg_icon_adaptive_reactive(icon_svg, 13.0, color))
    .child(
        text(label)
            .text_xs()
            .font_weight(FontWeight::MEDIUM)
            .tabular_nums()
            .text_color(color),
    )
}

fn subview_switcher_bar() -> impl IntoElement {
    let is_gallery = move || store::presets_tab() == PresetsSubView::Gallery;

    view()
        .w_full()
        .flex_row()
        .items_center()
        .justify_between()
        .gap_3()
        .child(
            view()
                .flex_row()
                .items_center()
                .gap_1p5()
                .p(px(4.0))
                .rounded(px(10.0))
                .bg(theme::bg_card())
                .border_1()
                .border_color(theme::border_subtle())
                .child(subview_tab_button(
                    PresetsSubView::Gallery,
                    ICON_PRESETS,
                    || {
                        let count = store::state().with(|s| s.config.get().presets.len());
                        format!(
                            "{} ({count})",
                            tr(store::lang(), TextKey::PresetsTabGallery)
                        )
                    },
                ))
                .child(subview_tab_button(
                    PresetsSubView::Guide,
                    ICON_BOOK,
                    || tr(store::lang(), TextKey::PresetsTabGuide).to_string(),
                )),
        )
        .child(when(is_gallery, || {
            view()
                .px_2p5()
                .py_1()
                .rounded_full()
                .bg(theme::bg_card())
                .border_1()
                .border_color(theme::border_subtle())
                .flex_row()
                .items_center()
                .gap_1p5()
                .child(icons::svg_icon_adaptive(
                    ICON_PRESETS,
                    11.5,
                    theme::accent_cyan(),
                ))
                .child(
                    text(move || {
                        let (total, shown) = store::state().with(|s| {
                            let cfg = s.config.get();
                            let filter = s.vibe_filter.get();
                            let total = cfg.presets.len();
                            let shown = cfg
                                .presets
                                .iter()
                                .filter(|p| preset_matches_filter(p, &filter))
                                .count();
                            (total, shown)
                        });
                        if shown == total {
                            format!("{total}")
                        } else {
                            format!("{shown} / {total}")
                        }
                    })
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .tabular_nums()
                    .text_color(theme::text_secondary()),
                )
        }))
}

// ===========================================================================
// 3. Gallery Sub-View: Scenario Filter Pills + 4-Column Compact Card Grid
// ===========================================================================

fn gallery_section() -> impl IntoElement {
    view()
        .w_full()
        .gap_3()
        .child(scenario_filter_bar())
        .child(preset_cards_grid())
}

fn scenario_filter_pill(
    filter_id: &'static str,
    is_gpu_highlight: bool,
    label_fn: impl Fn() -> String + 'static,
) -> impl IntoElement {
    let selected = move || store::vibe_filter().eq_ignore_ascii_case(filter_id);
    let gpu_soft_bg = theme::adaptive(0xF5F3FF, 0x1A1530);
    let gpu_soft_border = theme::adaptive(0xC4B5FD, 0x4C3575);
    let gpu_selected_hover = theme::adaptive(0xDDD6FE, 0x2B2050);
    let gpu_selected_fg = theme::adaptive(0x6D28D9, 0xDDD6FE);

    let palette = if is_gpu_highlight {
        TogglePalette {
            active_bg: theme::accent_violet_dim(),
            active_border: theme::accent_violet(),
            active_hover: gpu_selected_hover,
            inactive_bg: gpu_soft_bg,
            inactive_border: gpu_soft_border,
        }
    } else {
        TogglePalette {
            active_bg: theme::accent_cyan_dim(),
            active_border: theme::accent_cyan(),
            active_hover: theme::accent_cyan_hover(),
            inactive_bg: theme::bg_card(),
            inactive_border: theme::border_subtle(),
        }
    };
    let fg_active = if is_gpu_highlight {
        gpu_selected_fg
    } else {
        theme::accent_cyan()
    };
    let fg_inactive = if is_gpu_highlight {
        theme::accent_violet()
    } else {
        theme::text_secondary()
    };

    toggle_button(27.0, 999.0, palette, selected, move || {
        store::set_vibe_filter(filter_id);
    })
    .px_2p5()
    .hover(move |s| {
        if selected() {
            s.bg(palette.active_hover)
        } else {
            s.bg(theme::bg_hover()).border_color(theme::border_default())
        }
    })
    .justify_center()
    .gap_1p5()
    .child(when(
        move || is_gpu_highlight,
        move || {
            icons::svg_icon_adaptive_reactive(ICON_GPU, 11.5, move || {
                if selected() { fg_active } else { fg_inactive }
            })
        },
    ))
    .child(
        text(label_fn)
            .text_xs()
            .font_weight(FontWeight::MEDIUM)
            .tabular_nums()
            .text_color(move || if selected() { fg_active } else { fg_inactive }),
    )
}

fn scenario_filter_bar() -> impl IntoElement {
    let active_scenario = move || PresetScenario::from_id(&store::vibe_filter());

    view()
        .w_full()
        .gap_1p5()
        .child(
            view()
                .w_full()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap_1p5()
                .child(scenario_filter_pill("all", false, || {
                    let count = store::state().with(|s| s.config.get().presets.len());
                    format!("{} ({count})", tr(store::lang(), TextKey::ScenarioAll))
                }))
                .children(PresetScenario::ALL.iter().copied().map(|scenario| {
                    let is_gpu = scenario == PresetScenario::Gpu;
                    scenario_filter_pill(scenario.id(), is_gpu, move || {
                        let count = store::state().with(|s| {
                            s.config
                                .get()
                                .presets
                                .iter()
                                .filter(|p| preset_matches_filter(p, scenario.id()))
                                .count()
                        });
                        format!("{} ({count})", scenario.label(store::lang()))
                    })
                }))
                .child(scenario_filter_pill("custom", false, || {
                    let count = store::state().with(|s| {
                        s.config
                            .get()
                            .presets
                            .iter()
                            .filter(|p| !p.is_builtin())
                            .count()
                    });
                    if count > 0 {
                        format!("{} ({count})", tr(store::lang(), TextKey::ScenarioCustom))
                    } else {
                        tr(store::lang(), TextKey::ScenarioCustom).to_string()
                    }
                })),
        )
        .child(when(
            move || active_scenario().is_some(),
            move || {
                text(move || {
                    active_scenario()
                        .map(|sc| sc.description(store::lang()))
                        .unwrap_or("")
                })
                .text_xs()
                .text_color(theme::text_muted())
            },
        ))
}

fn preset_matches_filter(preset: &Preset, filter: &str) -> bool {
    let f = filter.trim();
    if f.is_empty() || f.eq_ignore_ascii_case("all") {
        return true;
    }
    if f.eq_ignore_ascii_case("custom") {
        return !preset.is_builtin();
    }
    if let Some(scenario) = PresetScenario::from_id(f) {
        return find_preset_meta(&preset.id).is_some_and(|meta| meta.scenario == scenario);
    }
    find_preset_meta(&preset.id)
        .map(|meta| meta.scenario.id().eq_ignore_ascii_case(f))
        .unwrap_or(false)
        || preset
            .vibe_tags
            .iter()
            .any(|tag| tag.trim().eq_ignore_ascii_case(f))
}

fn filtered_presets() -> Vec<Preset> {
    let (presets, filter) = store::state().with(|s| (s.config.get().presets, s.vibe_filter.get()));
    presets
        .into_iter()
        .filter(|p| preset_matches_filter(p, &filter))
        .collect()
}

fn responsive_preset_cols(w: f32) -> u16 {
    if w < 560.0 {
        2
    } else if w < 840.0 {
        3
    } else if w < 1260.0 {
        4
    } else {
        5
    }
}

fn preset_cards_grid() -> impl IntoElement {
    let grid_w = signal(880.0_f32);
    let editing_id: Signal<Option<String>> = signal(None);
    let editing_name: Signal<String> = signal(String::new());

    // Exit inline rename cleanly whenever the user switches scenario/custom filters.
    effect(move || {
        let _filter = store::vibe_filter();
        if editing_id.get_untracked().is_some() {
            editing_id.set(None);
            editing_name.set(String::new());
        }
    });

    view()
        .w_full()
        .grid()
        .grid_cols(move || responsive_preset_cols(store::content_w()))
        .gap_2p5()
        .on_layout(track_width(grid_w, 120.0))
        .child(each(
            filtered_presets,
            |p| p.id.clone(),
            move |preset_sig, _| preset_card(preset_sig, grid_w, editing_id, editing_name),
        ))
}

fn scenario_badge_colors(
    scenario: PresetScenario,
) -> (AdaptiveColor, AdaptiveColor, AdaptiveColor) {
    match scenario {
        PresetScenario::Gpu => (
            theme::accent_violet(),
            theme::accent_violet_dim(),
            theme::adaptive(0xC4B5FD, 0x5B3FB3),
        ),
        PresetScenario::Gaming => (
            theme::accent_pink(),
            theme::accent_danger_dim(),
            theme::adaptive(0xF9A8D4, 0x832952),
        ),
        PresetScenario::WorkFocus => (
            theme::accent_cyan(),
            theme::accent_cyan_dim(),
            theme::adaptive(0x7DD3FC, 0x1E5476),
        ),
        PresetScenario::Cinema => (
            theme::accent_violet(),
            theme::accent_violet_dim(),
            theme::adaptive(0xC4B5FD, 0x5B3FB3),
        ),
        PresetScenario::Ambient => (
            theme::accent_emerald(),
            theme::accent_emerald_dim(),
            theme::adaptive(0x6EE7B7, 0x155D45),
        ),
        PresetScenario::Minimal => (
            theme::text_secondary(),
            theme::bg_surface(),
            theme::border_default(),
        ),
        PresetScenario::Reactive => (
            theme::accent_amber(),
            theme::accent_warn_dim(),
            theme::adaptive(0xFCD34D, 0x7A5416),
        ),
    }
}

fn preset_card(
    preset_sig: ReadSignal<Preset>,
    grid_w: Signal<f32>,
    editing_id: Signal<Option<String>>,
    editing_name: Signal<String>,
) -> impl IntoElement {
    let preset = preset_sig.get_untracked();
    let pid: Arc<str> = Arc::from(preset.id.as_str());
    let (id_apply_banner, id_apply_body, id_active, id_gpu_active, id_title) = (
        Arc::clone(&pid),
        Arc::clone(&pid),
        Arc::clone(&pid),
        Arc::clone(&pid),
        Arc::clone(&pid),
    );
    let (id_secondary_action, id_tune, id_rename_btn, id_rename_commit, id_editing, id_delete) = (
        Arc::clone(&pid),
        Arc::clone(&pid),
        Arc::clone(&pid),
        Arc::clone(&pid),
        Arc::clone(&pid),
        Arc::clone(&pid),
    );
    let is_custom = !preset.is_builtin();
    let is_gpu_only = preset.gpu_only;
    let has_dual_gpu_split = preset.gpu_effect.is_some();
    let eff = preset.global_effect.clone();
    let eff_for_canvas = eff.clone();
    let gpu_eff_for_canvas = preset.gpu_effect.clone();
    let mode = eff.mode;
    let brightness = eff.brightness;
    let swatch_primary = eff.primary;
    let swatch_secondary = eff.secondary;
    let swatch_tertiary = eff.tertiary;

    let is_rig_active = computed(move || {
        store::state()
            .with(|s| s.config.get().active_preset_id.as_deref() == Some(id_active.as_ref()))
    });
    let is_gpu_active = computed(move || {
        store::state()
            .with(|s| s.config.get().active_gpu_preset_id.as_deref() == Some(id_gpu_active.as_ref()))
    });
    let is_renaming = computed(move || {
        is_custom && editing_id.get().as_deref() == Some(id_editing.as_ref())
    });
    let has_gpu_zone = computed(|| {
        store::state()
            .with(|s| s.config.get().zones.iter().any(|z| z.kind == ZoneKind::Gpu))
    });

    let violet_badge_fg = theme::adaptive(0x6D28D9, 0xDDD6FE);
    let violet_badge_border = theme::adaptive(0xC4B5FD, 0x6D4CD9);
    let cyan_badge_border = theme::adaptive(0x7DD3FC, 0x2675A6);

    let subtitle_row = move || {
        view()
            .w_full()
            .flex_row()
            .items_center()
            .justify_between()
            .gap_1p5()
            .child(
                text(move || {
                    format!(
                        "{} · {}%",
                        i18n::effect_mode_label(store::lang(), mode),
                        brightness
                    )
                })
                .flex_1()
                .min_w(px(0.0))
                .truncate()
                .text_size(px(11.0))
                .tabular_nums()
                .text_color(theme::text_muted()),
            )
            .child(
                view()
                    .flex_shrink(0.0)
                    .flex_row()
                    .items_center()
                    .gap_0p5()
                    .child(swatch_pip(swatch_primary))
                    .child(swatch_pip(swatch_secondary))
                    .child(swatch_pip(swatch_tertiary)),
            )
    };

    view()
        .min_w(px(0.0))
        .rounded(px(10.0))
        .bg(theme::bg_card())
        .border_1()
        .border_color(move || {
            if is_renaming.get() {
                theme::accent_cyan()
            } else if is_gpu_active.get() {
                theme::accent_violet()
            } else if is_rig_active.get() {
                theme::accent_cyan()
            } else {
                theme::border_subtle()
            }
        })
        .overflow_hidden()
        .flex_col()
        .justify_between()
        .child(
            view()
                .w_full()
                .flex_col()
                .child(
                    // Clickable Slim 34px Full-Bleed Pure SourceOver Gradient Banner
                    button()
                        .on_press(move || store::apply_preset(&id_apply_banner))
                        .w_full()
                        .h(px(BANNER_H))
                        .cursor_pointer()
                        .active(|s| s.opacity(0.88))
                        .border_b_1()
                        .border_color(theme::border_subtle())
                        .child(
                            canvas(move || {
                                let cols = responsive_preset_cols(store::content_w()) as f32;
                                let gap_total = 10.0 * (cols - 1.0);
                                let card_w = ((grid_w.get() - gap_total) / cols).max(110.0);
                                draw_preset_banner(
                                    card_w,
                                    BANNER_H,
                                    &eff_for_canvas,
                                    gpu_eff_for_canvas.as_ref(),
                                )
                            })
                            .w_full()
                            .h(px(BANNER_H)),
                        ),
                )
                .child(
                    when(
                        move || is_renaming.get(),
                        move || {
                            let commit_id_submit = Arc::clone(&id_rename_commit);
                            let commit_id_btn = Arc::clone(&id_rename_commit);
                            view()
                                .w_full()
                                .p_2p5()
                                .gap_1p5()
                                .child(
                                    view()
                                        .w_full()
                                        .flex_row()
                                        .items_center()
                                        .gap_1()
                                        .child(
                                            input()
                                                .value(move || editing_name.get())
                                                .on_change(move |val: &str| {
                                                    editing_name.set(val.to_owned());
                                                })
                                                .on_submit(move |val: &str| {
                                                    if store::rename_preset(&commit_id_submit, val)
                                                    {
                                                        editing_id.set(None);
                                                        editing_name.set(String::new());
                                                    }
                                                })
                                                .on_key_press(move |key: &str| {
                                                    if key == "Escape" {
                                                        editing_id.set(None);
                                                        editing_name.set(String::new());
                                                    }
                                                })
                                                .auto_focus(true)
                                                .select_text_on_focus(true)
                                                .max_length(MAX_CUSTOM_PRESET_NAME_LEN as u32)
                                                .placeholder(move || {
                                                    tr(
                                                        store::lang(),
                                                        TextKey::PlaceholderRenamePreset,
                                                    )
                                                    .to_string()
                                                })
                                                .placeholder_color(|| {
                                                    Hsla::from(rgb(
                                                        theme::current_palette().text_muted,
                                                    ))
                                                })
                                                .caret_color(|| {
                                                    Hsla::from(rgb(
                                                        theme::current_palette().accent_cyan,
                                                    ))
                                                })
                                                .flex_1()
                                                .min_w(px(0.0))
                                                .h(px(24.0))
                                                .px_2()
                                                .rounded(px(6.0))
                                                .bg(theme::bg_surface())
                                                .border_1()
                                                .border_color(theme::accent_cyan())
                                                .text_xs()
                                                .text_color(theme::text_primary()),
                                        )
                                        .child(
                                            button()
                                                .on_press(move || {
                                                    let next = editing_name.get_untracked();
                                                    if store::rename_preset(&commit_id_btn, &next) {
                                                        editing_id.set(None);
                                                        editing_name.set(String::new());
                                                    }
                                                })
                                                .cursor_pointer()
                                                .size(px(24.0))
                                                .flex_shrink(0.0)
                                                .rounded(px(6.0))
                                                .bg(theme::accent_cyan_dim())
                                                .border_1()
                                                .border_color(theme::accent_cyan())
                                                .hover(|s| s.bg(theme::accent_cyan_hover()))
                                                .active(|s| s.opacity(0.8))
                                                .items_center()
                                                .justify_center()
                                                .child(icons::svg_icon_adaptive(
                                                    ICON_CHECK,
                                                    11.5,
                                                    theme::accent_cyan(),
                                                ))
                                                .tooltip(styled_tooltip(
                                                    Placement::Top,
                                                    260.0,
                                                    move || {
                                                        tr(
                                                            store::lang(),
                                                            TextKey::TooltipConfirmRename,
                                                        )
                                                        .to_string()
                                                    },
                                                )),
                                        )
                                        .child(
                                            button()
                                                .on_press(move || {
                                                    editing_id.set(None);
                                                    editing_name.set(String::new());
                                                })
                                                .cursor_pointer()
                                                .size(px(24.0))
                                                .flex_shrink(0.0)
                                                .rounded(px(6.0))
                                                .bg(theme::bg_surface())
                                                .border_1()
                                                .border_color(theme::border_subtle())
                                                .hover(|s| {
                                                    s.bg(theme::bg_hover())
                                                        .border_color(theme::border_default())
                                                })
                                                .active(|s| s.opacity(0.8))
                                                .items_center()
                                                .justify_center()
                                                .child(icons::svg_icon_adaptive(
                                                    ICON_X,
                                                    11.0,
                                                    theme::text_muted(),
                                                ))
                                                .tooltip(styled_tooltip(
                                                    Placement::Top,
                                                    260.0,
                                                    move || {
                                                        tr(
                                                            store::lang(),
                                                            TextKey::TooltipCancelRename,
                                                        )
                                                        .to_string()
                                                    },
                                                )),
                                        ),
                                )
                                .child(subtitle_row())
                        },
                    )
                    .otherwise(move || {
                        let apply_body_id = Arc::clone(&id_apply_body);
                        let title_id = Arc::clone(&id_title);
                        // Clickable Compact Body (`p_2p5`, `gap_1p5`): Title + Status Badge + Mode Subtitle
                        button()
                            .on_press(move || store::apply_preset(&apply_body_id))
                            .w_full()
                            .cursor_pointer()
                            .hover(|s| s.bg(theme::bg_surface()))
                            .active(|s| s.opacity(0.88))
                            .p_2p5()
                            .gap_1p5()
                            .flex_col()
                            .child(
                                view()
                                    .w_full()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .gap_1p5()
                                    .child(
                                        text(move || {
                                            let current_name = preset_sig.get().name;
                                            i18n::preset_name(
                                                store::lang(),
                                                &title_id,
                                                &current_name,
                                            )
                                            .to_string()
                                        })
                                        .flex_1()
                                        .min_w(px(0.0))
                                        .truncate()
                                        .text_xs()
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(theme::text_primary()),
                                    )
                                    .child(
                                        view()
                                            .flex_shrink(0.0)
                                            .flex_row()
                                            .items_center()
                                            .gap_1()
                                            .child(
                                                when(
                                                    move || {
                                                        is_rig_active.get() || is_gpu_active.get()
                                                    },
                                                    move || {
                                                        let gpu_only_act = move || {
                                                            is_gpu_active.get()
                                                                && !is_rig_active.get()
                                                        };
                                                        view()
                                                            .px_1p5()
                                                            .py_0p5()
                                                            .rounded_full()
                                                            .bg(move || {
                                                                if gpu_only_act() {
                                                                    theme::accent_violet_dim()
                                                                } else {
                                                                    theme::accent_cyan_dim()
                                                                }
                                                            })
                                                            .border_1()
                                                            .border_color(move || {
                                                                if gpu_only_act() {
                                                                    violet_badge_border
                                                                } else {
                                                                    cyan_badge_border
                                                                }
                                                            })
                                                            .flex_row()
                                                            .items_center()
                                                            .gap_0p5()
                                                            .child(
                                                                icons::svg_icon_adaptive_reactive(
                                                                    ICON_CHECK,
                                                                    9.5,
                                                                    move || {
                                                                        if gpu_only_act() {
                                                                            violet_badge_fg
                                                                        } else {
                                                                            theme::accent_cyan()
                                                                        }
                                                                    },
                                                                ),
                                                            )
                                                            .child(
                                                                text(move || {
                                                                    if gpu_only_act() {
                                                                        tr(
                                                                            store::lang(),
                                                                            TextKey::BadgeGpuActive,
                                                                        )
                                                                    } else {
                                                                        tr(
                                                                            store::lang(),
                                                                            TextKey::BadgeActive,
                                                                        )
                                                                    }
                                                                })
                                                                .text_size(px(10.0))
                                                                .font_weight(FontWeight::MEDIUM)
                                                                .text_color(move || {
                                                                    if gpu_only_act() {
                                                                        violet_badge_fg
                                                                    } else {
                                                                        theme::accent_cyan()
                                                                    }
                                                                }),
                                                            )
                                                    },
                                                )
                                                .otherwise(move || {
                                                    when(
                                                        move || has_dual_gpu_split,
                                                        move || {
                                                            view()
                                                                .px_1p5()
                                                                .py_0p5()
                                                                .rounded_full()
                                                                .bg(theme::accent_violet_dim())
                                                                .border_1()
                                                                .border_color(violet_badge_border)
                                                                .child(
                                                                    text(move || {
                                                                        tr(
                                                                            store::lang(),
                                                                            TextKey::BadgeDualZone,
                                                                        )
                                                                    })
                                                                    .text_size(px(10.0))
                                                                    .font_weight(FontWeight::MEDIUM)
                                                                    .text_color(violet_badge_fg),
                                                                )
                                                        },
                                                    )
                                                    .otherwise(move || {
                                                        when(
                                                            move || is_gpu_only,
                                                            || {
                                                                icons::svg_icon_adaptive(
                                                                    ICON_GPU,
                                                                    11.5,
                                                                    theme::accent_violet(),
                                                                )
                                                            },
                                                        )
                                                    })
                                                }),
                                            ),
                                    ),
                            )
                            .child(subtitle_row())
                    }),
                ),
        )
        .child(
            // Compact Bottom Action Row (`h(px(24.0))`): Scope Pill + Studio Fine-Tune + Custom Delete
            view()
                .w_full()
                .px_2p5()
                .pb_2p5()
                .child(
                    view()
                        .w_full()
                        .h(px(24.0))
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap_1()
                        .child(
                            view()
                                .flex_1()
                                .min_w(px(0.0))
                                .flex_row()
                                .items_center()
                                .gap_1()
                                .child(when(
                                    move || is_gpu_only || has_gpu_zone.get(),
                                    move || {
                                        let act_id = id_secondary_action.clone();
                                        button()
                                            .on_press(move || {
                                                if is_gpu_only {
                                                    store::apply_preset_sync_all(&act_id);
                                                } else {
                                                    store::apply_preset_gpu_only(&act_id);
                                                }
                                            })
                                            .cursor_pointer()
                                            .h(px(24.0))
                                            .px_1p5()
                                            .min_w(px(0.0))
                                            .rounded(px(6.0))
                                            .bg(theme::bg_surface())
                                            .border_1()
                                            .border_color(theme::border_subtle())
                                            .hover(move |s| {
                                                if is_gpu_only {
                                                    s.bg(theme::accent_cyan_dim())
                                                        .border_color(theme::accent_cyan())
                                                } else {
                                                    s.bg(theme::accent_violet_dim())
                                                        .border_color(theme::accent_violet())
                                                }
                                            })
                                            .active(|s| s.opacity(0.8))
                                            .flex_row()
                                            .items_center()
                                            .gap_1()
                                            .child(icons::svg_icon_adaptive(
                                                if is_gpu_only { ICON_LINK } else { ICON_GPU },
                                                10.5,
                                                if is_gpu_only {
                                                    theme::accent_cyan()
                                                } else {
                                                    theme::accent_violet()
                                                },
                                            ))
                                            .child(
                                                text(move || {
                                                    if is_gpu_only {
                                                        tr(store::lang(), TextKey::BtnSyncAllRig)
                                                    } else {
                                                        tr(store::lang(), TextKey::BtnApplyGpuOnly)
                                                    }
                                                })
                                                .truncate()
                                                .text_size(px(10.5))
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(theme::text_secondary()),
                                            )
                                    },
                                )),
                        )
                        .child(
                            view()
                                .flex_shrink(0.0)
                                .flex_row()
                                .items_center()
                                .gap_1()
                                .child(
                                    // Direct Studio Linkage: Apply + Open 3D Lighting Studio
                                    button()
                                        .on_press(move || {
                                            store::apply_preset(&id_tune);
                                            store::set_page(AppPage::Studio);
                                        })
                                        .cursor_pointer()
                                        .h(px(24.0))
                                        .px_2()
                                        .rounded(px(6.0))
                                        .bg(theme::bg_surface())
                                        .border_1()
                                        .border_color(theme::border_subtle())
                                        .hover(|s| {
                                            s.bg(theme::accent_cyan_dim())
                                                .border_color(theme::accent_cyan())
                                        })
                                        .active(|s| s.opacity(0.8))
                                        .flex_row()
                                        .items_center()
                                        .gap_1()
                                        .child(icons::svg_icon_adaptive(
                                            ICON_STUDIO,
                                            10.5,
                                            theme::accent_cyan(),
                                        ))
                                        .child(
                                            text(move || {
                                                tr(store::lang(), TextKey::BtnTuneInStudio)
                                            })
                                            .text_size(px(10.5))
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(theme::text_secondary()),
                                        ),
                                )
                                .child(when(
                                    move || is_custom,
                                    move || {
                                        let rename_id = Arc::clone(&id_rename_btn);
                                        let del_id = Arc::clone(&id_delete);
                                        view()
                                            .flex_row()
                                            .items_center()
                                            .gap_1()
                                            .child(
                                                button()
                                                    .on_press(move || {
                                                        if is_renaming.get_untracked() {
                                                            editing_id.set(None);
                                                            editing_name.set(String::new());
                                                        } else {
                                                            editing_name.set(
                                                                preset_sig.get_untracked().name,
                                                            );
                                                            editing_id.set(Some(
                                                                rename_id.to_string(),
                                                            ));
                                                        }
                                                    })
                                                    .cursor_pointer()
                                                    .size(px(24.0))
                                                    .flex_shrink(0.0)
                                                    .rounded(px(6.0))
                                                    .bg(move || {
                                                        if is_renaming.get() {
                                                            theme::accent_cyan_dim()
                                                        } else {
                                                            theme::bg_surface()
                                                        }
                                                    })
                                                    .border_1()
                                                    .border_color(move || {
                                                        if is_renaming.get() {
                                                            theme::accent_cyan()
                                                        } else {
                                                            theme::border_subtle()
                                                        }
                                                    })
                                                    .hover(|s| {
                                                        s.bg(theme::accent_cyan_dim())
                                                            .border_color(theme::accent_cyan())
                                                    })
                                                    .active(|s| s.opacity(0.8))
                                                    .items_center()
                                                    .justify_center()
                                                    .child(icons::svg_icon_adaptive_reactive(
                                                        ICON_PENCIL,
                                                        11.5,
                                                        move || {
                                                            if is_renaming.get() {
                                                                theme::accent_cyan()
                                                            } else {
                                                                theme::text_secondary()
                                                            }
                                                        },
                                                    ))
                                                    .tooltip(styled_tooltip(
                                                        Placement::Top,
                                                        260.0,
                                                        move || {
                                                            tr(
                                                                store::lang(),
                                                                TextKey::TooltipRenamePreset,
                                                            )
                                                            .to_string()
                                                        },
                                                    )),
                                            )
                                            .child(
                                                button()
                                                    .on_press(move || {
                                                        if editing_id.get_untracked().as_deref()
                                                            == Some(del_id.as_ref())
                                                        {
                                                            editing_id.set(None);
                                                            editing_name.set(String::new());
                                                        }
                                                        store::delete_preset(&del_id);
                                                    })
                                                    .cursor_pointer()
                                                    .size(px(24.0))
                                                    .flex_shrink(0.0)
                                                    .rounded(px(6.0))
                                                    .bg(theme::bg_surface())
                                                    .border_1()
                                                    .border_color(theme::border_subtle())
                                                    .hover(|s| {
                                                        s.bg(theme::accent_danger_dim())
                                                            .border_color(theme::accent_danger())
                                                    })
                                                    .active(|s| s.opacity(0.8))
                                                    .items_center()
                                                    .justify_center()
                                                    .child(icons::svg_icon_adaptive(
                                                        ICON_TRASH,
                                                        11.5,
                                                        theme::accent_danger(),
                                                    ))
                                                    .tooltip(styled_tooltip(
                                                        Placement::Top,
                                                        260.0,
                                                        move || {
                                                            tr(
                                                                store::lang(),
                                                                TextKey::TooltipDeletePreset,
                                                            )
                                                            .to_string()
                                                        },
                                                    )),
                                            )
                                    },
                                )),
                        ),
                ),
        )
}

fn swatch_pip(c: crate::engine::config::Rgb) -> impl IntoElement {
    view()
        .size(px(7.0))
        .rounded_full()
        .border_1()
        .border_color(theme::border_default())
        .bg(rgb_u8(c.r, c.g, c.b))
}

/// Renders a crisp 34px 3-stop smooth gradient artwork banner strictly using the `SourceOver`
/// Direct2D fast path (no additive blending, no drop shadows, no hardcoded dark vignette).
/// Supports dual-zone Fan | GPU contrast split artwork when `gpu_eff` is present.
fn draw_preset_banner(
    w: f32,
    h: f32,
    eff: &EffectConfig,
    gpu_eff: Option<&EffectConfig>,
) -> Painter {
    let mut p = Painter::new();
    let smooth = eff.smoothness as f32 / 100.0;

    // 1. Horizontal 3-stop smooth gradient (or dual-zone Fan | GPU contrast split)
    let mut base = CanvasGradient::linear(point(px(0.0), px(0.0)), point(px(w), px(h * 0.45)));
    if let Some(gpu) = gpu_eff {
        base = base
            .add_color_stop(
                percentage(0.00),
                rgb_u8(eff.primary.r, eff.primary.g, eff.primary.b),
            )
            .add_color_stop(
                percentage(0.36),
                rgb_u8(eff.secondary.r, eff.secondary.g, eff.secondary.b),
            )
            .add_color_stop(
                percentage(0.52),
                rgb_u8(eff.tertiary.r, eff.tertiary.g, eff.tertiary.b),
            )
            .add_color_stop(
                percentage(0.74),
                rgb_u8(gpu.secondary.r, gpu.secondary.g, gpu.secondary.b),
            )
            .add_color_stop(
                percentage(1.00),
                rgb_u8(gpu.primary.r, gpu.primary.g, gpu.primary.b),
            );
    } else {
        match eff.mode {
            EffectMode::RainbowWave | EffectMode::ColorCycle => {
                for (u, [cr, cg, cb]) in [
                    (0.00_f32, [0, 229, 255]),
                    (0.25, [59, 130, 246]),
                    (0.50, [139, 92, 246]),
                    (0.75, [236, 72, 153]),
                    (1.00, [255, 107, 26]),
                ] {
                    base = base.add_color_stop(percentage(u), rgb_u8(cr, cg, cb));
                }
            }
            EffectMode::Off => {
                base = base
                    .add_color_stop(percentage(0.0), rgb(0x1E293B))
                    .add_color_stop(percentage(0.5), rgb(0x0F172A))
                    .add_color_stop(percentage(1.0), rgb(0x070A10));
            }
            _ => {
                for s in 0..=4 {
                    let u = s as f32 / 4.0;
                    let c = sample_palette3(eff.primary, eff.secondary, eff.tertiary, u, smooth);
                    base = base.add_color_stop(percentage(u), rgb_u8(c.r, c.g, c.b));
                }
            }
        }
    }
    p = p.fill_style(base).fill_rect(0.0, 0.0, w, h);

    // 2. Subtle top specular highlight strip (pure SourceOver, looks crisp in Light & Dark)
    if eff.mode != EffectMode::Off {
        let sheen = CanvasGradient::linear(point(px(0.0), px(0.0)), point(px(0.0), px(h)))
            .add_color_stop(percentage(0.0), rgba_u8(255, 255, 255, 42))
            .add_color_stop(percentage(0.45), rgba_u8(255, 255, 255, 0))
            .add_color_stop(percentage(1.0), rgba_u8(0, 0, 0, 26));
        p = p.fill_style(sheen).fill_rect(0.0, 0.0, w, h);
    }

    // 3. Minimal effect-character accent geometry (pure SourceOver)
    if eff.mode == EffectMode::Starlight {
        p = p.fill_color(rgba_u8(255, 255, 255, 200));
        for &(fx, fy, r) in &[
            (0.16_f32, 0.42_f32, 1.4_f32),
            (0.38, 0.30, 1.1),
            (0.58, 0.56, 1.6),
            (0.76, 0.36, 1.2),
            (0.88, 0.60, 1.4),
        ] {
            p = p.begin_path().arc(w * fx, h * fy, r, 0.0, TAU).fill();
        }
    } else if eff.mode == EffectMode::Comet {
        let streak = CanvasGradient::linear(
            point(px(w * 0.14), px(h * 0.68)),
            point(px(w * 0.86), px(h * 0.32)),
        )
        .add_color_stop(percentage(0.0), rgba_u8(255, 255, 255, 0))
        .add_color_stop(percentage(0.72), rgba_u8(255, 255, 255, 84))
        .add_color_stop(percentage(1.0), rgba_u8(255, 255, 255, 195));
        p = p
            .stroke_style(streak)
            .line_width(2.2)
            .begin_path()
            .move_to(w * 0.14, h * 0.68)
            .line_to(w * 0.86, h * 0.32)
            .stroke();
    }

    p
}

// ===========================================================================
// 4. Interactive Lighting Guide & Best-Practice Recipes Sub-View (ZERO Canvases)
// ===========================================================================

fn guide_section() -> impl IntoElement {
    view()
        .w_full()
        .gap_6()
        .child(recipes_guide_section())
        .child(parameter_tips_section())
}

fn recipes_guide_section() -> impl IntoElement {
    view()
        .w_full()
        .gap_3p5()
        .child(
            view()
                .gap_1()
                .child(
                    text(move || tr(store::lang(), TextKey::GuideRecipesTitle))
                        .text_base()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme::text_primary()),
                )
                .child(
                    text(move || tr(store::lang(), TextKey::GuideRecipesSubtitle))
                        .text_xs()
                        .text_color(theme::text_secondary()),
                ),
        )
        .child(
            view()
                .w_full()
                .grid()
                .grid_cols(move || {
                    if store::content_w() < 700.0 {
                        1u16
                    } else {
                        2u16
                    }
                })
                .gap_3p5()
                .children(SETUP_RECIPES.iter().map(recipe_card)),
        )
}

fn recipe_card(recipe: &'static SetupRecipe) -> impl IntoElement {
    let [c0, c1, c2] = recipe.preview_colors;
    let (scen_fg, scen_bg, scen_border) = scenario_badge_colors(recipe.scenario);

    card()
        .min_w(px(0.0))
        .gap_3()
        .justify_between()
        .child(
            view()
                .w_full()
                .gap_2p5()
                .child(
                    // Pure native 6pt full-width 3-color rounded preview bar (zero canvas!)
                    view()
                        .w_full()
                        .h(px(6.0))
                        .rounded_full()
                        .overflow_hidden()
                        .flex_row()
                        .child(view().flex_1().h_full().bg(rgb_u8(c0.r, c0.g, c0.b)))
                        .child(view().flex_1().h_full().bg(rgb_u8(c1.r, c1.g, c1.b)))
                        .child(view().flex_1().h_full().bg(rgb_u8(c2.r, c2.g, c2.b))),
                )
                .child(
                    // Title + Mode badge + Scenario pill + Recipe highlight pill
                    view()
                        .w_full()
                        .gap_1p5()
                        .child(
                            text(move || recipe.title(store::lang()))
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
                                .child(pill_badge(
                                    move || {
                                        i18n::effect_mode_label(store::lang(), recipe.mode)
                                            .to_string()
                                    },
                                    theme::accent_cyan(),
                                    theme::accent_cyan_dim(),
                                    theme::adaptive(0x7DD3FC, 0x1E5476),
                                ))
                                .child(pill_badge(
                                    move || recipe.scenario.label(store::lang()).to_string(),
                                    scen_fg,
                                    scen_bg,
                                    scen_border,
                                ))
                                .child(pill_badge(
                                    move || recipe.badge(store::lang()).to_string(),
                                    theme::text_secondary(),
                                    theme::bg_surface(),
                                    theme::border_default(),
                                )),
                        ),
                )
                .child(
                    text(move || recipe.why_it_works(store::lang()))
                        .text_xs()
                        .text_color(theme::text_secondary()),
                ),
        )
        .child(
            view()
                .w_full()
                .gap_2p5()
                .child(
                    // Recommended parameters summary pill strip
                    view()
                        .w_full()
                        .px_3()
                        .py_2()
                        .rounded(px(8.0))
                        .bg(theme::bg_surface())
                        .border_1()
                        .border_color(theme::border_subtle())
                        .child(
                            text(move || recipe.recommended_params_summary(store::lang()))
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .tabular_nums()
                                .text_color(theme::text_primary()),
                        ),
                )
                .child(
                    // Primary 1-click Apply Recommended Recipe CTA
                    cyan_cta_button(32.0, 8.0, move || store::apply_recipe(recipe.id))
                        .w_full()
                        .px_3()
                        .justify_center()
                        .gap_1p5()
                        .child(
                            text(move || tr(store::lang(), TextKey::BtnApplyRecipe))
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(theme::accent_cyan()),
                        )
                        .child(icons::svg_icon_adaptive(
                            ICON_ARROW_RIGHT,
                            13.0,
                            theme::accent_cyan(),
                        )),
                ),
        )
}

fn parameter_tips_section() -> impl IntoElement {
    view()
        .w_full()
        .gap_3p5()
        .child(
            view()
                .gap_1()
                .child(
                    text(move || tr(store::lang(), TextKey::GuideParamsTitle))
                        .text_base()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme::text_primary()),
                )
                .child(
                    text(move || tr(store::lang(), TextKey::GuideParamsSubtitle))
                        .text_xs()
                        .text_color(theme::text_secondary()),
                ),
        )
        .child(
            view()
                .w_full()
                .grid()
                .grid_cols(move || {
                    let w = store::content_w();
                    if w < 620.0 {
                        1u16
                    } else if w < 940.0 {
                        2u16
                    } else {
                        3u16
                    }
                })
                .gap_3p5()
                .children(PARAMETER_TIPS.iter().map(param_tip_card)),
        )
}

fn param_tip_card(tip: &'static ParameterTip) -> impl IntoElement {
    let is_gamma = tip.key == "gamma_correction";
    let ok_border = theme::adaptive(0x6EE7B7, 0x155D45);
    let warn_border = theme::adaptive(0xFCD34D, 0x7A5416);

    card()
        .flex_1()
        .min_w(px(0.0))
        .gap_2p5()
        .child(
            view()
                .w_full()
                .flex_row()
                .items_center()
                .justify_between()
                .gap_2()
                .child(
                    text(move || tip.name(store::lang()))
                        .text_sm()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme::text_primary()),
                )
                .child(when(
                    move || is_gamma,
                    move || {
                        let gamma_on =
                            move || store::state().with(|s| s.config.get().gamma_correction);
                        view()
                            .px_2()
                            .py_0p5()
                            .rounded_full()
                            .border_1()
                            .border_color(move || if gamma_on() { ok_border } else { warn_border })
                            .bg(move || {
                                if gamma_on() {
                                    theme::accent_emerald_dim()
                                } else {
                                    theme::accent_warn_dim()
                                }
                            })
                            .child(
                                text(move || if gamma_on() { "ON" } else { "OFF" })
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .tabular_nums()
                                    .text_color(move || {
                                        if gamma_on() {
                                            theme::accent_emerald()
                                        } else {
                                            theme::accent_amber()
                                        }
                                    }),
                            )
                    },
                )),
        )
        .child(
            // Cyan Sweet-Spot recommended range badge
            view()
                .w_full()
                .px_2p5()
                .py_1p5()
                .rounded(px(7.0))
                .bg(theme::accent_cyan_dim())
                .border_1()
                .border_color(theme::adaptive(0x7DD3FC, 0x1E5476))
                .gap_0p5()
                .child(
                    text(move || tr(store::lang(), TextKey::LabelSweetSpot))
                        .text_xs()
                        .text_color(theme::text_secondary()),
                )
                .child(
                    text(move || tip.sweet_spot(store::lang()))
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .tabular_nums()
                        .text_color(theme::accent_cyan()),
                ),
        )
        .child(
            text(move || tip.summary(store::lang()))
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(theme::text_primary()),
        )
        .child(
            text(move || tip.detail(store::lang()))
                .text_xs()
                .text_color(theme::text_secondary()),
        )
}
