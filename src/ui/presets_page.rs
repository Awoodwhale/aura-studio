//! Curated 20-Preset Gallery & Interactive Lighting Configuration Guide page for Aura Studio v2.
//!
//! Performance architecture:
//! - Strictly `SourceOver` fast path in Direct2D banners (zero additive blending, zero drop shadows).
//! - Single shared `grid_w: Signal<f32>` on the gallery container instead of 20 per-card layout
//!   signals.
//! - Guide & Recipes sub-view uses 100% pure native NSH `view()` layout with zero extra canvases.
//! - Never reads `s.frame` — zero 30 FPS redraw wakeups on this page.

use std::f32::consts::TAU;

use nsh_base::{button, input};
use nsh_core::canvas::CanvasGradient;
use nsh_core::prelude::*;

use crate::engine::config::{EffectConfig, EffectMode, Preset, ZoneKind};
use crate::engine::effects::sample_palette3;
use crate::engine::presets_catalog::{
    PARAMETER_TIPS, ParameterTip, PresetScenario, SETUP_RECIPES, SetupRecipe, find_preset_meta,
};
use crate::i18n::{self, TextKey, tr};
use crate::store::{self, PresetsSubView};
use crate::ui::controls::{card, status_badge};
use crate::ui::icons::{
    self, ICON_ARROW_RIGHT, ICON_BOOK, ICON_CHECK, ICON_GPU, ICON_LINK, ICON_PLUS, ICON_PRESETS,
    ICON_SUN, ICON_TRASH,
};
use crate::ui::theme::{self, rgb_u8, rgba_u8};

const BANNER_H: f32 = 76.0;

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
        .items_center()
        .justify_between()
        .gap_4()
        .child(
            view()
                .flex_1()
                .min_w(px(0.0))
                .gap_1()
                .child(
                    text(move || tr(store::lang(), TextKey::PresetsTitle))
                        .text_lg()
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(theme::TEXT_PRIMARY)),
                )
                .child(
                    text(move || tr(store::lang(), TextKey::PresetsSubtitle))
                        .text_xs()
                        .text_color(rgb(theme::TEXT_SECONDARY)),
                ),
        )
        .child(when(is_gallery, move || {
            view()
                .flex_row()
                .items_center()
                .gap_2()
                .p(px(5.0))
                .rounded(px(10.0))
                .bg(rgb(theme::BG_CARD))
                .border_1()
                .border_color(rgb(theme::BORDER_SUBTLE))
                .child(
                    input()
                        .value(move || draft_name.get())
                        .on_change(move |val: &str| draft_name.set(val.to_owned()))
                        .on_submit(move |_: &str| save_action())
                        .placeholder(move || {
                            tr(store::lang(), TextKey::PlaceholderNewPreset).to_string()
                        })
                        .placeholder_color(|| Hsla::from(rgb(theme::TEXT_MUTED)))
                        .caret_color(|| Hsla::from(rgb(theme::ACCENT_CYAN)))
                        .w(px(196.0))
                        .h(px(30.0))
                        .px_2p5()
                        .rounded(px(7.0))
                        .bg(rgb(theme::BG_SURFACE))
                        .border_1()
                        .border_color(rgb(theme::BORDER_DEFAULT))
                        .text_xs()
                        .text_color(rgb(theme::TEXT_PRIMARY)),
                )
                .child(
                    button()
                        .on_press(save_action)
                        .cursor_pointer()
                        .h(px(30.0))
                        .px_3()
                        .rounded(px(7.0))
                        .bg(rgb(theme::ACCENT_CYAN_DIM))
                        .border_1()
                        .border_color(rgb(theme::ACCENT_CYAN))
                        .hover(|s| {
                            s.bg(rgb(0x143652))
                                .border_color(rgb(theme::ACCENT_CYAN_BRIGHT))
                        })
                        .active(|s| s.opacity(0.8))
                        .flex_row()
                        .items_center()
                        .gap_1p5()
                        .child(icons::svg_icon(ICON_PLUS, 13.0, theme::ACCENT_CYAN))
                        .child(
                            text(move || tr(store::lang(), TextKey::BtnSavePreset))
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(theme::ACCENT_CYAN)),
                        ),
                )
        }))
}

// ===========================================================================
// 2. Segmented Top Sub-View Switcher (`Gallery (N)` | `Lighting Guide`)
// ===========================================================================

fn subview_switcher_bar() -> impl IntoElement {
    let is_gallery = move || store::presets_tab() == PresetsSubView::Gallery;
    let is_guide = move || store::presets_tab() == PresetsSubView::Guide;

    view()
        .w_full()
        .flex_row()
        .items_center()
        .justify_between()
        .child(
            view()
                .flex_row()
                .items_center()
                .gap_1p5()
                .p(px(4.0))
                .rounded(px(10.0))
                .bg(rgb(theme::BG_CARD))
                .border_1()
                .border_color(rgb(theme::BORDER_SUBTLE))
                .child(
                    button()
                        .on_press(|| store::set_presets_tab(PresetsSubView::Gallery))
                        .cursor_pointer()
                        .h(px(30.0))
                        .px_3p5()
                        .rounded(px(7.0))
                        .border_1()
                        .border_color(move || {
                            if is_gallery() {
                                rgb(theme::ACCENT_CYAN)
                            } else {
                                rgba(0x00000000)
                            }
                        })
                        .bg(move || {
                            if is_gallery() {
                                rgb(theme::ACCENT_CYAN_DIM)
                            } else {
                                rgba(0x00000000)
                            }
                        })
                        .hover(move |s| {
                            if is_gallery() {
                                s.bg(rgb(0x14354F))
                            } else {
                                s.bg(rgb(theme::BG_HOVER))
                            }
                        })
                        .active(|s| s.opacity(0.84))
                        .flex_row()
                        .items_center()
                        .gap_1p5()
                        .child(icons::svg_icon_reactive(ICON_PRESETS, 13.0, move || {
                            if is_gallery() {
                                rgb(theme::ACCENT_CYAN)
                            } else {
                                rgb(theme::TEXT_SECONDARY)
                            }
                        }))
                        .child(
                            text(move || {
                                let count = store::state().with(|s| s.config.get().presets.len());
                                format!(
                                    "{} ({})",
                                    tr(store::lang(), TextKey::PresetsTabGallery),
                                    count
                                )
                            })
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .tabular_nums()
                            .text_color(move || {
                                if is_gallery() {
                                    rgb(theme::ACCENT_CYAN)
                                } else {
                                    rgb(theme::TEXT_SECONDARY)
                                }
                            }),
                        ),
                )
                .child(
                    button()
                        .on_press(|| store::set_presets_tab(PresetsSubView::Guide))
                        .cursor_pointer()
                        .h(px(30.0))
                        .px_3p5()
                        .rounded(px(7.0))
                        .border_1()
                        .border_color(move || {
                            if is_guide() {
                                rgb(theme::ACCENT_CYAN)
                            } else {
                                rgba(0x00000000)
                            }
                        })
                        .bg(move || {
                            if is_guide() {
                                rgb(theme::ACCENT_CYAN_DIM)
                            } else {
                                rgba(0x00000000)
                            }
                        })
                        .hover(move |s| {
                            if is_guide() {
                                s.bg(rgb(0x14354F))
                            } else {
                                s.bg(rgb(theme::BG_HOVER))
                            }
                        })
                        .active(|s| s.opacity(0.84))
                        .flex_row()
                        .items_center()
                        .gap_1p5()
                        .child(icons::svg_icon_reactive(ICON_BOOK, 13.0, move || {
                            if is_guide() {
                                rgb(theme::ACCENT_CYAN)
                            } else {
                                rgb(theme::TEXT_SECONDARY)
                            }
                        }))
                        .child(
                            text(move || tr(store::lang(), TextKey::PresetsTabGuide))
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(move || {
                                    if is_guide() {
                                        rgb(theme::ACCENT_CYAN)
                                    } else {
                                        rgb(theme::TEXT_SECONDARY)
                                    }
                                }),
                        ),
                ),
        )
}

// ===========================================================================
// 3. Gallery Sub-View: Scenario Filter Pills + 3-Column Card Grid
// ===========================================================================

fn gallery_section() -> impl IntoElement {
    view()
        .w_full()
        .gap_3p5()
        .child(scenario_filter_bar())
        .child(preset_cards_grid())
}

fn scenario_filter_pill(
    filter_id: &'static str,
    is_gpu_highlight: bool,
    label_fn: impl Fn() -> String + 'static,
) -> impl IntoElement {
    let selected = move || store::vibe_filter().eq_ignore_ascii_case(filter_id);

    button()
        .on_press(move || store::set_vibe_filter(filter_id))
        .cursor_pointer()
        .h(px(28.0))
        .px_3()
        .rounded_full()
        .border_1()
        .border_color(move || {
            if selected() {
                if is_gpu_highlight {
                    rgb(theme::ACCENT_VIOLET)
                } else {
                    rgb(theme::ACCENT_CYAN)
                }
            } else if is_gpu_highlight {
                rgba_u8(139, 92, 246, 95)
            } else {
                rgb(theme::BORDER_SUBTLE)
            }
        })
        .bg(move || {
            if selected() {
                if is_gpu_highlight {
                    rgb(theme::ACCENT_VIOLET_DIM)
                } else {
                    rgb(theme::ACCENT_CYAN_DIM)
                }
            } else if is_gpu_highlight {
                rgba_u8(31, 24, 56, 130)
            } else {
                rgb(theme::BG_CARD)
            }
        })
        .hover(move |s| {
            if selected() {
                if is_gpu_highlight {
                    s.bg(rgb(0x2B2050))
                } else {
                    s.bg(rgb(0x14354F))
                }
            } else {
                s.bg(rgb(theme::BG_HOVER))
                    .border_color(rgb(theme::BORDER_DEFAULT))
            }
        })
        .flex_row()
        .items_center()
        .justify_center()
        .gap_1p5()
        .child(when(move || is_gpu_highlight, move || {
            icons::svg_icon_reactive(ICON_GPU, 12.0, move || {
                if selected() {
                    rgb(0xC4B5FD)
                } else {
                    rgb(theme::ACCENT_VIOLET)
                }
            })
        }))
        .child(
            text(label_fn)
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .tabular_nums()
                .text_color(move || {
                    if selected() {
                        if is_gpu_highlight {
                            rgb(0xDDD6FE)
                        } else {
                            rgb(theme::ACCENT_CYAN)
                        }
                    } else if is_gpu_highlight {
                        rgb(0xC4B5FD)
                    } else {
                        rgb(theme::TEXT_SECONDARY)
                    }
                }),
        )
}

fn scenario_filter_bar() -> impl IntoElement {
    let active_scenario = move || PresetScenario::from_id(&store::vibe_filter());

    view()
        .w_full()
        .gap_2()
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
                .text_color(rgb(theme::TEXT_MUTED))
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
    // Graceful fallback if a legacy vibe filter ID was active
    find_preset_meta(&preset.id)
        .map(|meta| meta.scenario.id().eq_ignore_ascii_case(f))
        .unwrap_or(false)
        || preset
            .vibe_tags
            .iter()
            .any(|tag| tag.trim().eq_ignore_ascii_case(f))
}

fn filtered_preset_rows() -> Vec<Vec<Preset>> {
    let (presets, filter) = store::state().with(|s| (s.config.get().presets, s.vibe_filter.get()));
    let matched: Vec<Preset> = presets
        .into_iter()
        .filter(|p| preset_matches_filter(p, &filter))
        .collect();
    matched.chunks(3).map(|c| c.to_vec()).collect()
}

fn preset_cards_grid() -> impl IntoElement {
    let grid_w = signal(880.0_f32);

    view()
        .w_full()
        .gap_3p5()
        .on_layout(move |ev: &Bounds<Points>| {
            let w = ev.size.width.0;
            if w > 120.0 && (w - grid_w.get_untracked()).abs() > 1.0 {
                grid_w.set(w);
            }
        })
        .child(each(
            filtered_preset_rows,
            |row| {
                row.iter()
                    .map(|p| p.id.as_str())
                    .collect::<Vec<_>>()
                    .join("|")
            },
            move |row_sig, _| {
                let row = row_sig.get_untracked();
                let pad_slots = 3usize.saturating_sub(row.len());
                view()
                    .w_full()
                    .flex_row()
                    .items_stretch()
                    .gap_3p5()
                    .children(row.into_iter().map(|preset| preset_card(preset, grid_w)))
                    .children((0..pad_slots).map(|_| view().flex_1().min_w(px(0.0))))
            },
        ))
}

fn scenario_badge_colors(scenario: PresetScenario) -> (u32, u32) {
    match scenario {
        PresetScenario::Gpu => (0xC4B5FD, theme::ACCENT_VIOLET_DIM),
        PresetScenario::Gaming => (theme::ACCENT_PINK, theme::ACCENT_DANGER_DIM),
        PresetScenario::WorkFocus => (theme::ACCENT_CYAN, theme::ACCENT_CYAN_DIM),
        PresetScenario::Cinema => (theme::ACCENT_VIOLET, theme::ACCENT_VIOLET_DIM),
        PresetScenario::Ambient => (theme::ACCENT_EMERALD, theme::ACCENT_EMERALD_DIM),
        PresetScenario::Minimal => (theme::TEXT_SECONDARY, theme::BG_SURFACE),
        PresetScenario::Reactive => (theme::ACCENT_AMBER, theme::ACCENT_WARN_DIM),
    }
}

fn preset_card(preset: Preset, grid_w: Signal<f32>) -> impl IntoElement {
    let id_apply = preset.id.clone();
    let id_active = preset.id.clone();
    let id_gpu_active = preset.id.clone();
    let id_title = preset.id.clone();
    let id_desc = preset.id.clone();
    let id_badge = preset.id.clone();
    let id_secondary_action = preset.id.clone();
    let id_delete = preset.id.clone();
    let fallback_name = preset.name.clone();
    let is_custom = !preset.is_builtin();
    let is_gpu_only = preset.gpu_only;
    let has_dual_gpu_split = preset.gpu_effect.is_some();
    let eff = preset.global_effect.clone();
    let eff_for_canvas = eff.clone();
    let gpu_eff_for_canvas = preset.gpu_effect.clone();
    let mode = eff.mode;
    let brightness = eff.brightness;

    let is_rig_active = computed(move || {
        store::state()
            .with(|s| s.config.get().active_preset_id.as_deref() == Some(id_active.as_str()))
    });
    let is_gpu_active = computed(move || {
        store::state()
            .with(|s| s.config.get().active_gpu_preset_id.as_deref() == Some(id_gpu_active.as_str()))
    });
    let has_gpu_zone = computed(|| {
        store::state()
            .with(|s| s.config.get().zones.iter().any(|z| z.kind == ZoneKind::Gpu))
    });

    let (scen_fg, scen_bg) = find_preset_meta(&preset.id)
        .map(|m| scenario_badge_colors(m.scenario))
        .unwrap_or((theme::TEXT_SECONDARY, theme::BG_SURFACE));

    view()
        .flex_1()
        .min_w(px(0.0))
        .rounded(px(14.0))
        .bg(rgb(theme::BG_CARD))
        .border_1()
        .border_color(move || {
            if is_gpu_active.get() {
                rgb(theme::ACCENT_VIOLET)
            } else if is_rig_active.get() {
                rgb(theme::ACCENT_CYAN)
            } else {
                rgb(theme::BORDER_SUBTLE)
            }
        })
        .overflow_hidden()
        .flex_col()
        .justify_between()
        .child(
            // Clickable Banner + Title + Swatches + 1-Line Scenario Description
            button()
                .on_press(move || store::apply_preset(&id_apply))
                .w_full()
                .cursor_pointer()
                .hover(|s| s.bg(rgb(theme::BG_SURFACE)))
                .active(|s| s.opacity(0.88))
                .flex_col()
                .child(
                    // Rich 3-Stop Smooth SourceOver Gradient Banner (76pt)
                    view()
                        .w_full()
                        .h(px(BANNER_H))
                        .relative()
                        .child(
                            canvas(move || {
                                let card_w = ((grid_w.get() - 28.0) / 3.0).max(160.0);
                                draw_preset_banner(
                                    card_w,
                                    BANNER_H,
                                    &eff_for_canvas,
                                    gpu_eff_for_canvas.as_ref(),
                                )
                            })
                            .w_full()
                            .h(px(BANNER_H)),
                        )
                        .child(
                            // Floating Top Overlay Row (Mode + Dual-Zone Pills left, Active Pill right)
                            view()
                                .absolute()
                                .left(px(0.0))
                                .right(px(0.0))
                                .top(px(0.0))
                                .p_2()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .gap_1()
                                .pointer_events(PointerEvents::None)
                                .child(
                                    view()
                                        .flex_row()
                                        .items_center()
                                        .gap_1()
                                        .child(
                                            view()
                                                .px_2()
                                                .py_0p5()
                                                .rounded_full()
                                                .bg(rgba_u8(11, 14, 20, 188))
                                                .border_1()
                                                .border_color(rgba_u8(255, 255, 255, 36))
                                                .child(
                                                    text(move || {
                                                        i18n::effect_mode_label(store::lang(), mode)
                                                    })
                                                    .text_xs()
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(rgb(theme::TEXT_PRIMARY)),
                                                ),
                                        )
                                        .child(when(move || has_dual_gpu_split, || {
                                            view()
                                                .px_2()
                                                .py_0p5()
                                                .rounded_full()
                                                .bg(rgba_u8(31, 24, 56, 224))
                                                .border_1()
                                                .border_color(rgba_u8(167, 139, 250, 140))
                                                .child(
                                                    text(move || {
                                                        tr(store::lang(), TextKey::BadgeDualZone)
                                                    })
                                                    .text_xs()
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(rgb(0xDDD6FE)),
                                                )
                                        })),
                                )
                                .child(when(
                                    move || is_rig_active.get() || is_gpu_active.get(),
                                    move || {
                                        let gpu_only_act =
                                            move || is_gpu_active.get() && !is_rig_active.get();
                                        view()
                                            .px_2()
                                            .py_0p5()
                                            .rounded_full()
                                            .bg(move || {
                                                if gpu_only_act() {
                                                    rgba_u8(35, 24, 66, 236)
                                                } else {
                                                    rgba_u8(16, 40, 59, 232)
                                                }
                                            })
                                            .border_1()
                                            .border_color(move || {
                                                if gpu_only_act() {
                                                    rgb(theme::ACCENT_VIOLET)
                                                } else {
                                                    rgb(theme::ACCENT_CYAN)
                                                }
                                            })
                                            .flex_row()
                                            .items_center()
                                            .gap_1()
                                            .child(icons::svg_icon_reactive(
                                                ICON_CHECK,
                                                11.0,
                                                move || {
                                                    if gpu_only_act() {
                                                        rgb(0xDDD6FE)
                                                    } else {
                                                        rgb(theme::ACCENT_CYAN)
                                                    }
                                                },
                                            ))
                                            .child(
                                                text(move || {
                                                    if gpu_only_act() {
                                                        tr(store::lang(), TextKey::BadgeGpuActive)
                                                    } else {
                                                        tr(store::lang(), TextKey::BadgeActive)
                                                    }
                                                })
                                                .text_xs()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(move || {
                                                    if gpu_only_act() {
                                                        rgb(0xDDD6FE)
                                                    } else {
                                                        rgb(theme::ACCENT_CYAN)
                                                    }
                                                }),
                                            )
                                    },
                                )),
                        ),
                )
                .child(
                    // Card Title + 3-Color Swatches + 1-Line Recommended-For Description
                    view()
                        .w_full()
                        .px_3p5()
                        .pt_2p5()
                        .pb_2()
                        .gap_1()
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .gap_2()
                                .child(
                                    text(move || {
                                        i18n::preset_name(store::lang(), &id_title, &fallback_name)
                                            .to_string()
                                    })
                                    .truncate()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(theme::TEXT_PRIMARY)),
                                )
                                .child(
                                    view()
                                        .flex_row()
                                        .items_center()
                                        .gap_1()
                                        .flex_shrink(0.0)
                                        .child(swatch_pip(eff.primary))
                                        .child(swatch_pip(eff.secondary))
                                        .child(swatch_pip(eff.tertiary)),
                                ),
                        )
                        .child(
                            text(move || {
                                let lang = store::lang();
                                find_preset_meta(&id_desc)
                                    .map(|m| m.recommended_for(lang))
                                    .unwrap_or_else(|| tr(lang, TextKey::ScenarioCustom))
                            })
                            .truncate()
                            .text_xs()
                            .text_color(rgb(theme::TEXT_SECONDARY)),
                        ),
                ),
        )
        .child(
            // Card Footer: Brightness Chip + Scenario Badge + Secondary Action (`Sync All` / `GPU Only`) + Delete
            view()
                .w_full()
                .px_3p5()
                .pb_2p5()
                .pt_0p5()
                .flex_row()
                .items_center()
                .justify_between()
                .gap_1p5()
                .child(
                    view()
                        .flex_1()
                        .min_w(px(0.0))
                        .flex_row()
                        .items_center()
                        .gap_1p5()
                        .child(
                            // Brightness chip (`48%`)
                            view()
                                .px_2()
                                .py_0p5()
                                .rounded_full()
                                .bg(rgb(theme::BG_SURFACE))
                                .border_1()
                                .border_color(rgb(theme::BORDER_SUBTLE))
                                .flex_row()
                                .items_center()
                                .gap_1()
                                .flex_shrink(0.0)
                                .child(icons::svg_icon(ICON_SUN, 10.5, theme::TEXT_MUTED))
                                .child(
                                    text(format!("{brightness}%"))
                                        .text_xs()
                                        .tabular_nums()
                                        .text_color(rgb(theme::TEXT_SECONDARY)),
                                ),
                        )
                        .child(status_badge(
                            move || {
                                let lang = store::lang();
                                find_preset_meta(&id_badge)
                                    .map(|m| m.scenario.label(lang))
                                    .unwrap_or_else(|| tr(lang, TextKey::ScenarioCustom))
                                    .to_string()
                            },
                            scen_fg,
                            scen_bg,
                        )),
                )
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_1()
                        .flex_shrink(0.0)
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
                                    .px_2()
                                    .rounded(px(6.0))
                                    .bg(rgb(theme::BG_SURFACE))
                                    .border_1()
                                    .border_color(rgb(theme::BORDER_DEFAULT))
                                    .hover(move |s| {
                                        if is_gpu_only {
                                            s.bg(rgb(theme::ACCENT_CYAN_DIM))
                                                .border_color(rgb(theme::ACCENT_CYAN))
                                        } else {
                                            s.bg(rgb(theme::ACCENT_VIOLET_DIM))
                                                .border_color(rgb(theme::ACCENT_VIOLET))
                                        }
                                    })
                                    .active(|s| s.opacity(0.8))
                                    .flex_row()
                                    .items_center()
                                    .gap_1()
                                    .child(icons::svg_icon(
                                        if is_gpu_only { ICON_LINK } else { ICON_GPU },
                                        10.5,
                                        if is_gpu_only {
                                            theme::ACCENT_CYAN
                                        } else {
                                            0xC4B5FD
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
                                        .text_xs()
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(rgb(theme::TEXT_SECONDARY)),
                                    )
                            },
                        ))
                        .child(when(
                            move || is_custom,
                            move || {
                                let del_id = id_delete.clone();
                                button()
                                    .on_press(move || store::delete_preset(&del_id))
                                    .cursor_pointer()
                                    .size(px(24.0))
                                    .flex_shrink(0.0)
                                    .rounded(px(6.0))
                                    .bg(rgb(theme::BG_SURFACE))
                                    .border_1()
                                    .border_color(rgb(theme::BORDER_SUBTLE))
                                    .hover(|s| {
                                        s.bg(rgb(theme::ACCENT_DANGER_DIM))
                                            .border_color(rgb(theme::ACCENT_DANGER))
                                    })
                                    .items_center()
                                    .justify_center()
                                    .child(icons::svg_icon(ICON_TRASH, 12.0, theme::ACCENT_DANGER))
                            },
                        )),
                ),
        )
}

fn swatch_pip(c: crate::engine::config::Rgb) -> impl IntoElement {
    view()
        .size(px(9.0))
        .rounded_full()
        .border_1()
        .border_color(rgba_u8(255, 255, 255, 55))
        .bg(rgb_u8(c.r, c.g, c.b))
}

/// Renders a lush 3-stop smooth gradient artwork banner strictly using the `SourceOver`
/// Direct2D fast path (no additive blending or drop shadows). Supports dual-zone Fan+GPU
/// split artwork when `gpu_eff` is present.
fn draw_preset_banner(
    w: f32,
    h: f32,
    eff: &EffectConfig,
    gpu_eff: Option<&EffectConfig>,
) -> Painter {
    let mut p = Painter::new();
    let smooth = eff.smoothness as f32 / 100.0;

    // 1. Diagonal 3-stop silk mesh base gradient (or dual-zone Fan | GPU contrast split)
    let mut base = CanvasGradient::linear(point(px(0.0), px(0.0)), point(px(w), px(h * 0.92)));
    if let Some(gpu) = gpu_eff {
        base = base
            .add_color_stop(percentage(0.00), rgb_u8(eff.primary.r, eff.primary.g, eff.primary.b))
            .add_color_stop(
                percentage(0.36),
                rgb_u8(eff.secondary.r, eff.secondary.g, eff.secondary.b),
            )
            .add_color_stop(
                percentage(0.56),
                rgb_u8(eff.tertiary.r, eff.tertiary.g, eff.tertiary.b),
            )
            .add_color_stop(
                percentage(0.76),
                rgb_u8(gpu.secondary.r, gpu.secondary.g, gpu.secondary.b),
            )
            .add_color_stop(percentage(1.00), rgb_u8(gpu.primary.r, gpu.primary.g, gpu.primary.b));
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
                    .add_color_stop(percentage(0.0), rgb(0x161D2C))
                    .add_color_stop(percentage(0.5), rgb(0x0D121C))
                    .add_color_stop(percentage(1.0), rgb(0x070A10));
            }
            _ => {
                for s in 0..=5 {
                    let u = s as f32 / 5.0;
                    let c = sample_palette3(eff.primary, eff.secondary, eff.tertiary, u, smooth);
                    base = base.add_color_stop(percentage(u), rgb_u8(c.r, c.g, c.b));
                }
            }
        }
    }
    p = p.fill_style(base).fill_rect(0.0, 0.0, w, h);

    // 2. Pure SourceOver translucent radial studio light orbs (skipped for Off stealth banner)
    if eff.mode != EffectMode::Off {
        let right_col = gpu_eff.map(|g| g.primary).unwrap_or(eff.secondary);
        let orb1 = CanvasGradient::radial(
            point(px(w * 0.22), px(h * 0.30)),
            px(4.0),
            point(px(w * 0.22), px(h * 0.30)),
            px(w * 0.48),
        )
        .add_color_stop(
            percentage(0.0),
            rgba_u8(eff.primary.r, eff.primary.g, eff.primary.b, 82),
        )
        .add_color_stop(
            percentage(1.0),
            rgba_u8(eff.primary.r, eff.primary.g, eff.primary.b, 0),
        );

        let orb2 = CanvasGradient::radial(
            point(px(w * 0.78), px(h * 0.65)),
            px(4.0),
            point(px(w * 0.78), px(h * 0.65)),
            px(w * 0.45),
        )
        .add_color_stop(
            percentage(0.0),
            rgba_u8(right_col.r, right_col.g, right_col.b, 88),
        )
        .add_color_stop(
            percentage(1.0),
            rgba_u8(right_col.r, right_col.g, right_col.b, 0),
        );

        p = p
            .fill_style(orb1)
            .fill_rect(0.0, 0.0, w, h)
            .fill_style(orb2)
            .fill_rect(0.0, 0.0, w, h);
    }

    // 3. Subtle effect-character accent geometry (pure SourceOver)
    if eff.mode == EffectMode::Starlight {
        p = p.fill_color(rgba_u8(255, 255, 255, 195));
        for &(fx, fy, r) in &[
            (0.18_f32, 0.45_f32, 1.8_f32),
            (0.36, 0.28, 1.3),
            (0.55, 0.52, 2.1),
            (0.71, 0.34, 1.5),
            (0.84, 0.56, 1.7),
            (0.44, 0.68, 1.2),
        ] {
            p = p.begin_path().arc(w * fx, h * fy, r, 0.0, TAU).fill();
        }
    } else if eff.mode == EffectMode::Comet {
        let streak = CanvasGradient::linear(
            point(px(w * 0.15), px(h * 0.62)),
            point(px(w * 0.85), px(h * 0.38)),
        )
        .add_color_stop(percentage(0.0), rgba_u8(255, 255, 255, 0))
        .add_color_stop(percentage(0.72), rgba_u8(255, 255, 255, 78))
        .add_color_stop(percentage(1.0), rgba_u8(255, 255, 255, 185));
        p = p
            .stroke_style(streak)
            .line_width(2.8)
            .begin_path()
            .move_to(w * 0.15, h * 0.62)
            .line_to(w * 0.85, h * 0.38)
            .stroke();
    }

    // 4. Soft dark bottom vignette flowing cleanly into the obsidian card surface
    let vignette = CanvasGradient::linear(point(px(0.0), px(h * 0.45)), point(px(0.0), px(h)))
        .add_color_stop(percentage(0.0), rgba_u8(19, 24, 35, 0))
        .add_color_stop(percentage(1.0), rgba_u8(19, 24, 35, 225));
    p = p.fill_style(vignette).fill_rect(0.0, h * 0.45, w, h * 0.55);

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
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(theme::TEXT_PRIMARY)),
                )
                .child(
                    text(move || tr(store::lang(), TextKey::GuideRecipesSubtitle))
                        .text_xs()
                        .text_color(rgb(theme::TEXT_SECONDARY)),
                ),
        )
        .child(
            view()
                .w_full()
                .gap_3p5()
                .children(SETUP_RECIPES.chunks(2).map(|pair| {
                    let pad = 2usize.saturating_sub(pair.len());
                    view()
                        .w_full()
                        .flex_row()
                        .items_stretch()
                        .gap_3p5()
                        .children(pair.iter().map(recipe_card))
                        .children((0..pad).map(|_| view().flex_1().min_w(px(0.0))))
                })),
        )
}

fn recipe_card(recipe: &'static SetupRecipe) -> impl IntoElement {
    let [c0, c1, c2] = recipe.preview_colors;
    let (scen_fg, scen_bg) = scenario_badge_colors(recipe.scenario);

    card()
        .flex_1()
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
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(theme::TEXT_PRIMARY)),
                        )
                        .child(
                            view()
                                .flex_row()
                                .flex_wrap()
                                .items_center()
                                .gap_1p5()
                                .child(status_badge(
                                    move || {
                                        i18n::effect_mode_label(store::lang(), recipe.mode)
                                            .to_string()
                                    },
                                    theme::ACCENT_CYAN,
                                    theme::ACCENT_CYAN_DIM,
                                ))
                                .child(status_badge(
                                    move || recipe.scenario.label(store::lang()).to_string(),
                                    scen_fg,
                                    scen_bg,
                                ))
                                .child(status_badge(
                                    move || recipe.badge(store::lang()).to_string(),
                                    theme::TEXT_SECONDARY,
                                    theme::BG_SURFACE,
                                )),
                        ),
                )
                .child(
                    text(move || recipe.why_it_works(store::lang()))
                        .text_xs()
                        .text_color(rgb(theme::TEXT_SECONDARY)),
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
                        .bg(rgb(theme::BG_SURFACE))
                        .border_1()
                        .border_color(rgb(theme::BORDER_SUBTLE))
                        .child(
                            text(move || recipe.recommended_params_summary(store::lang()))
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .tabular_nums()
                                .text_color(rgb(theme::TEXT_PRIMARY)),
                        ),
                )
                .child(
                    // Primary 1-click Apply Recommended Recipe CTA
                    button()
                        .on_press(move || store::apply_recipe(recipe.id))
                        .w_full()
                        .h(px(32.0))
                        .px_3()
                        .rounded(px(8.0))
                        .cursor_pointer()
                        .bg(rgb(theme::ACCENT_CYAN_DIM))
                        .border_1()
                        .border_color(rgb(theme::ACCENT_CYAN))
                        .hover(|s| {
                            s.bg(rgb(0x14354F))
                                .border_color(rgb(theme::ACCENT_CYAN_BRIGHT))
                        })
                        .active(|s| s.opacity(0.82))
                        .flex_row()
                        .items_center()
                        .justify_center()
                        .gap_1p5()
                        .child(
                            text(move || tr(store::lang(), TextKey::BtnApplyRecipe))
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(theme::ACCENT_CYAN)),
                        )
                        .child(icons::svg_icon(ICON_ARROW_RIGHT, 13.0, theme::ACCENT_CYAN)),
                ),
        )
}

fn parameter_tips_section() -> impl IntoElement {
    let top_row = &PARAMETER_TIPS[..PARAMETER_TIPS.len().min(3)];
    let bottom_row = if PARAMETER_TIPS.len() > 3 {
        &PARAMETER_TIPS[3..]
    } else {
        &[]
    };

    view()
        .w_full()
        .gap_3p5()
        .child(
            view()
                .gap_1()
                .child(
                    text(move || tr(store::lang(), TextKey::GuideParamsTitle))
                        .text_base()
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(theme::TEXT_PRIMARY)),
                )
                .child(
                    text(move || tr(store::lang(), TextKey::GuideParamsSubtitle))
                        .text_xs()
                        .text_color(rgb(theme::TEXT_SECONDARY)),
                ),
        )
        .child(
            view()
                .w_full()
                .gap_3p5()
                .child(
                    view()
                        .w_full()
                        .flex_row()
                        .items_stretch()
                        .gap_3p5()
                        .children(top_row.iter().map(param_tip_card)),
                )
                .child(
                    view()
                        .w_full()
                        .flex_row()
                        .items_stretch()
                        .gap_3p5()
                        .children(bottom_row.iter().map(param_tip_card)),
                ),
        )
}

fn param_tip_card(tip: &'static ParameterTip) -> impl IntoElement {
    let is_gamma = tip.key == "gamma_correction";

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
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(theme::TEXT_PRIMARY)),
                )
                .child(when(
                    move || is_gamma,
                    || {
                        let gamma_on =
                            move || store::state().with(|s| s.config.get().gamma_correction);
                        view()
                            .px_2()
                            .py_0p5()
                            .rounded_full()
                            .border_1()
                            .border_color(move || {
                                if gamma_on() {
                                    rgba_u8(16, 185, 129, 110)
                                } else {
                                    rgba_u8(245, 158, 11, 110)
                                }
                            })
                            .bg(move || {
                                if gamma_on() {
                                    rgb(theme::ACCENT_EMERALD_DIM)
                                } else {
                                    rgb(theme::ACCENT_WARN_DIM)
                                }
                            })
                            .child(
                                text(move || if gamma_on() { "ON" } else { "OFF" })
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .tabular_nums()
                                    .text_color(move || {
                                        if gamma_on() {
                                            rgb(theme::ACCENT_EMERALD)
                                        } else {
                                            rgb(theme::ACCENT_AMBER)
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
                .bg(rgb(theme::ACCENT_CYAN_DIM))
                .border_1()
                .border_color(rgba_u8(56, 189, 248, 72))
                .gap_0p5()
                .child(
                    text(move || tr(store::lang(), TextKey::LabelSweetSpot))
                        .text_xs()
                        .text_color(rgb(theme::TEXT_SECONDARY)),
                )
                .child(
                    text(move || tip.sweet_spot(store::lang()))
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .tabular_nums()
                        .text_color(rgb(theme::ACCENT_CYAN)),
                ),
        )
        .child(
            text(move || tip.summary(store::lang()))
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(theme::TEXT_PRIMARY)),
        )
        .child(
            text(move || tip.detail(store::lang()))
                .text_xs()
                .text_color(rgb(theme::TEXT_SECONDARY)),
        )
}
