//! Lighting Studio page:
//! - Collapsible 3D Live Chassis Preview
//! - Adaptive Light & Dark Zone Scope selector + Active Preset linkage + Live/Sandbox Preview mode
//! - Pending Draft Action Strip (`Apply to Hardware` / `Discard`)
//! - Responsive native CSS Grid of all 14 Effect Modes with inline SVG glyphs & category accents
//! - Studio Tuning Toolbar + collapsible Inline Tuning Tutorial Guide
//! - Color & 3-Stop Palette Studio (NSH 2D HSB color_area + Hue slider + Hex field + 12 swatches)
//! - Motion & Tuning deck with live 24-LED diffuser + waveform Direct2D simulator strip

use std::f32::consts::TAU;
use std::sync::Arc;

use nsh_base::{
    ColorChannel, ColorFormat, ColorPickerEvent, ColorSpace, button, color_area, color_field,
    color_picker, color_slider,
};
use nsh_core::canvas::{CanvasGradient, LineCap, LineJoin};
use nsh_core::prelude::*;

use crate::engine::config::{
    AppConfig, EffectCategory, EffectConfig, EffectMode, Rgb, TempSource, ZoneKind,
};
use crate::engine::effects::{RenderContext, render_effect, sample_palette3};
use crate::i18n::{self, ResolvedLang, TextKey, tr};
use crate::store::{self, AppPage, EditTarget, PresetsSubView};
use crate::ui::controls::{
    TogglePalette, card, divider, labeled_slider, section_title, styled_switch, styled_tooltip,
    toggle_button, track_width,
};
use crate::ui::icons::{
    self, ICON_ACTIVITY, ICON_ARROW_RIGHT, ICON_BOOK, ICON_CHECK, ICON_EYE, ICON_INFO, ICON_LINK,
    ICON_PALETTE, ICON_PRESETS, ICON_THERMOMETER, ICON_UNDO, ICON_VOLUME, ICON_ZAP,
};
use crate::ui::preview::collapsible_preview_card;
use crate::ui::theme::{self, COLOR_SWATCHES, rgb_u8, rgba_u8};

/// Main Lighting Studio workspace.
pub fn studio_page() -> impl IntoElement {
    view()
        .w_full()
        .gap_4()
        .child(collapsible_preview_card())
        .child(zone_scope_bar())
        .child(draft_action_strip())
        .child(effect_modes_card())
        .child(studio_tuning_toolbar())
        .child(inline_tuning_tutorial_card())
        .child(
            view()
                .w_full()
                .grid()
                .grid_cols(move || {
                    if store::content_w() < 780.0 {
                        1u16
                    } else {
                        2u16
                    }
                })
                .items_start()
                .gap_4()
                .child(color_studio_card())
                .child(motion_tuning_card()),
        )
        .child(contextual_tip_strip())
}

// ===========================================================================
// 1. Zone Scope Selector Bar + Active Preset Linkage + Quick Preview Toggle
// ===========================================================================

fn active_preset_label(lang: ResolvedLang, cfg: &AppConfig, target: &EditTarget) -> Option<String> {
    let target_is_gpu = match target {
        EditTarget::Zone(id) => cfg
            .zones
            .iter()
            .find(|z| &z.id == id)
            .is_some_and(|z| z.kind == ZoneKind::Gpu),
        EditTarget::Global => false,
    };

    let preset_id = if target_is_gpu {
        cfg.active_gpu_preset_id
            .as_deref()
            .or(cfg.active_preset_id.as_deref())
    } else {
        cfg.active_preset_id.as_deref()
    }?;

    let fallback = cfg
        .presets
        .iter()
        .find(|p| p.id == preset_id)
        .map(|p| p.name.as_str())
        .unwrap_or(preset_id);
    Some(i18n::preset_name(lang, preset_id, fallback).to_string())
}

fn format_scope_label(lang: ResolvedLang, cfg: &AppConfig, tgt: &EditTarget) -> String {
    match tgt {
        EditTarget::Global => tr(lang, TextKey::EditingGlobal).to_string(),
        EditTarget::Zone(id) => {
            let name = cfg
                .zones
                .iter()
                .find(|z| &z.id == id)
                .map(|z| z.name.as_str())
                .unwrap_or(id.as_str());
            i18n::editing_zone_fmt(lang, name)
        }
    }
}

fn zone_scope_bar() -> impl IntoElement {
    let is_global = move || matches!(store::state().with(|s| s.target.get()), EditTarget::Global);

    view()
        .w_full()
        .px_3p5()
        .py_2p5()
        .rounded(px(12.0))
        .bg(theme::bg_card())
        .border_1()
        .border_color(theme::border_subtle())
        .flex_row()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap_2p5()
        .child(
            // Left: `Sync All` + dynamic per-zone pills
            view()
                .flex_1()
                .min_w(px(260.0))
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap_1p5()
                .child(
                    toggle_button(28.0, 8.0, TogglePalette::cyan_surface(), is_global, || {
                        store::set_target(EditTarget::Global);
                    })
                    .px_2p5()
                    .gap_1p5()
                    .child(icons::svg_icon_adaptive_reactive(ICON_LINK, 13.0, move || {
                        if is_global() {
                            theme::accent_cyan()
                        } else {
                            theme::text_secondary()
                        }
                    }))
                    .child(
                        text(move || tr(store::lang(), TextKey::ScopeSyncAll))
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(move || {
                                if is_global() {
                                    theme::accent_cyan()
                                } else {
                                    theme::text_primary()
                                }
                            }),
                    ),
                )
                .child(
                    view()
                        .w(px(1.0))
                        .h(px(16.0))
                        .mx_1()
                        .bg(theme::border_subtle()),
                )
                .child(each(
                    move || store::effective_studio_config().zones,
                    |z| (z.id.clone(), z.kind),
                    |zone_sig, _| {
                        let initial_zone = zone_sig.get_untracked();
                        let zid: Arc<str> = Arc::from(initial_zone.id.as_str());
                        let zone_kind = initial_zone.kind;
                        let id_for_press = Arc::clone(&zid);
                        let is_selected = computed(move || {
                            store::state().with(|s| match s.target.get() {
                                EditTarget::Zone(ref t) => t.as_str() == zid.as_ref(),
                                EditTarget::Global => false,
                            })
                        });

                        toggle_button(
                            28.0,
                            8.0,
                            TogglePalette::cyan_surface(),
                            move || is_selected.get(),
                            move || store::set_target(EditTarget::Zone(id_for_press.to_string())),
                        )
                        .px_2p5()
                        .gap_1p5()
                        .child(icons::svg_icon_adaptive_reactive(
                            icons::icon_for_zone_kind(zone_kind.id()),
                            13.0,
                            move || {
                                if is_selected.get() {
                                    theme::accent_cyan()
                                } else {
                                    theme::text_secondary()
                                }
                            },
                        ))
                        .child(view().size(px(7.0)).rounded_full().bg(move || {
                            let cfg = store::effective_studio_config();
                            let z = zone_sig.get();
                            if !cfg.master_power || !z.enabled {
                                return theme::text_muted();
                            }
                            let c = if cfg.sync_all {
                                cfg.global_effect.primary
                            } else {
                                z.effect.primary
                            };
                            theme::solid(rgb_u8(c.r, c.g, c.b))
                        }))
                        .child(
                            text(move || zone_sig.get().name)
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(move || {
                                    let z = zone_sig.get();
                                    if is_selected.get() {
                                        theme::accent_cyan()
                                    } else if z.enabled {
                                        theme::text_primary()
                                    } else {
                                        theme::text_muted()
                                    }
                                }),
                        )
                    },
                )),
        )
        .child(
            // Right: Active Preset linkage pill + Quick Sandbox Mode indicator pill
            view()
                .flex_row()
                .items_center()
                .gap_2()
                .flex_shrink(0.0)
                .child(active_preset_pill())
                .child(quick_sandbox_pill()),
        )
}

/// Interactive Active Preset linkage pill that jumps straight to the Presets Gallery.
fn active_preset_pill() -> impl IntoElement {
    let has_preset = move || {
        let cfg = store::effective_studio_config();
        let tgt = store::state().with(|s| s.target.get());
        active_preset_label(store::lang(), &cfg, &tgt).is_some()
    };

    button()
        .on_press(|| {
            store::set_presets_tab(PresetsSubView::Gallery);
            store::set_page(AppPage::Presets);
        })
        .cursor_pointer()
        .h(px(28.0))
        .px_2p5()
        .rounded(px(8.0))
        .border_1()
        .border_color(move || {
            if has_preset() {
                theme::accent_violet()
            } else {
                theme::border_default()
            }
        })
        .bg(move || {
            if has_preset() {
                theme::accent_violet_dim()
            } else {
                theme::bg_surface()
            }
        })
        .hover(|s| {
            s.bg(theme::accent_violet_dim())
                .border_color(theme::accent_violet())
        })
        .active(|s| s.opacity(0.82))
        .flex_row()
        .items_center()
        .gap_1p5()
        .child(icons::svg_icon_adaptive_reactive(
            ICON_PRESETS,
            13.0,
            move || {
                if has_preset() {
                    theme::accent_violet()
                } else {
                    theme::text_secondary()
                }
            },
        ))
        .child(
            text(move || {
                let lang = store::lang();
                let cfg = store::effective_studio_config();
                let tgt = store::state().with(|s| s.target.get());
                match active_preset_label(lang, &cfg, &tgt) {
                    Some(name) => i18n::colon_pair(lang, tr(lang, TextKey::LabelCurrentPreset), &name),
                    None => tr(lang, TextKey::BtnBrowsePresets).to_string(),
                }
            })
            .max_w(px(220.0))
            .truncate()
            .text_xs()
            .font_weight(FontWeight::MEDIUM)
            .text_color(move || {
                if has_preset() {
                    theme::accent_violet()
                } else {
                    theme::text_primary()
                }
            }),
        )
        .child(icons::svg_icon_adaptive_reactive(
            ICON_ARROW_RIGHT,
            12.0,
            move || {
                if has_preset() {
                    theme::accent_violet()
                } else {
                    theme::text_muted()
                }
            },
        ))
}

/// Compact one-click toggle pill in the top scope bar for Live Sync vs Preview-Only Sandbox.
fn quick_sandbox_pill() -> impl IntoElement {
    let sandbox = store::preview_only;

    button()
        .on_press(|| {
            let cur = store::state().with(|s| s.preview_only.get_untracked());
            store::set_preview_only(!cur);
        })
        .cursor_pointer()
        .h(px(28.0))
        .px_2p5()
        .rounded(px(8.0))
        .border_1()
        .border_color(move || {
            if sandbox() {
                theme::accent_amber()
            } else {
                theme::border_subtle()
            }
        })
        .bg(move || {
            if sandbox() {
                theme::accent_warn_dim()
            } else {
                theme::bg_surface()
            }
        })
        .hover(move |s| {
            if sandbox() {
                s.bg(theme::accent_warn_dim())
                    .border_color(theme::accent_amber())
            } else {
                s.bg(theme::bg_hover()).border_color(theme::border_default())
            }
        })
        .active(|s| s.opacity(0.82))
        .flex_row()
        .items_center()
        .gap_1p5()
        .child(view().size(px(6.5)).rounded_full().bg(move || {
            if sandbox() {
                theme::accent_amber()
            } else {
                theme::accent_emerald()
            }
        }))
        .child(
            text(move || {
                let lang = store::lang();
                if sandbox() {
                    tr(lang, TextKey::ModePreviewSandbox)
                } else {
                    tr(lang, TextKey::ModeLiveSync)
                }
            })
            .text_xs()
            .font_weight(FontWeight::MEDIUM)
            .text_color(move || {
                if sandbox() {
                    theme::accent_amber()
                } else {
                    theme::text_secondary()
                }
            }),
        )
}

fn sync_mode_segment(
    want_sandbox: bool,
    icon_svg: &'static str,
    label_key: TextKey,
    accent: AdaptiveColor,
    palette: TogglePalette,
) -> impl IntoElement {
    let active = move || store::preview_only() == want_sandbox;

    toggle_button(24.0, 6.0, palette, active, move || {
        if store::state().with(|s| s.preview_only.get_untracked()) != want_sandbox {
            store::set_preview_only(want_sandbox);
        }
    })
    .px_2p5()
    .gap_1p5()
    .child(icons::svg_icon_adaptive_reactive(icon_svg, 12.0, move || {
        if active() { accent } else { theme::text_muted() }
    }))
    .child(
        text(move || tr(store::lang(), label_key))
            .text_xs()
            .font_weight(FontWeight::MEDIUM)
            .text_color(move || {
                if active() {
                    accent
                } else {
                    theme::text_secondary()
                }
            }),
    )
}

/// Segmented `Live Sync` / `Preview Only` control used in the Studio tuning workspace bar.
fn sync_mode_segmented_control() -> impl IntoElement {
    let amber_palette = TogglePalette {
        active_bg: theme::accent_warn_dim(),
        active_border: theme::accent_amber(),
        active_hover: theme::accent_warn_dim(),
        inactive_bg: theme::transparent(),
        inactive_border: theme::transparent(),
    };

    view()
        .flex_row()
        .items_center()
        .gap_0p5()
        .p(px(3.0))
        .rounded(px(9.0))
        .bg(theme::bg_surface())
        .border_1()
        .border_color(theme::border_subtle())
        .child(sync_mode_segment(
            false,
            ICON_ZAP,
            TextKey::ModeLiveSync,
            theme::accent_cyan(),
            TogglePalette::cyan_transparent(),
        ))
        .child(sync_mode_segment(
            true,
            ICON_EYE,
            TextKey::ModePreviewSandbox,
            theme::accent_amber(),
            amber_palette,
        ))
}

/// High-visibility Draft Action Strip displayed whenever unapplied sandbox edits exist.
fn draft_action_strip() -> impl IntoElement {
    when(store::has_pending_draft, || {
        view()
            .w_full()
            .px_4()
            .py_2p5()
            .rounded(px(12.0))
            .bg(theme::accent_warn_dim())
            .border_1()
            .border_color(theme::accent_amber())
            .flex_row()
            .items_center()
            .justify_between()
            .gap_3()
            .child(
                view()
                    .flex_1()
                    .min_w(px(0.0))
                    .flex_row()
                    .items_center()
                    .gap_2p5()
                    .child(
                        view()
                            .size(px(26.0))
                            .rounded(px(7.0))
                            .flex_shrink(0.0)
                            .bg(theme::adaptive(0xFDE68A, 0x3D2B10))
                            .border_1()
                            .border_color(theme::accent_amber())
                            .items_center()
                            .justify_center()
                            .child(icons::svg_icon_adaptive(
                                ICON_EYE,
                                14.0,
                                theme::accent_amber(),
                            )),
                    )
                    .child(
                        text(move || tr(store::lang(), TextKey::DraftPendingHint))
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(theme::text_primary()),
                    ),
            )
            .child(draft_commit_buttons(false))
    })
}

/// Reusable `Discard` + primary `Apply to Hardware` action pair for pending sandbox drafts.
fn draft_commit_buttons(compact: bool) -> impl IntoElement {
    let h_pt = if compact { 28.0 } else { 30.0 };

    view()
        .flex_row()
        .items_center()
        .gap_2()
        .flex_shrink(0.0)
        .child(
            button()
                .on_press(|| store::discard_draft())
                .cursor_pointer()
                .h(px(h_pt))
                .px_3()
                .rounded(px(8.0))
                .bg(theme::bg_card())
                .border_1()
                .border_color(theme::border_default())
                .hover(|s| s.bg(theme::bg_hover()).border_color(theme::border_strong()))
                .active(|s| s.opacity(0.8))
                .flex_row()
                .items_center()
                .gap_1p5()
                .child(icons::svg_icon_adaptive(
                    ICON_UNDO,
                    13.0,
                    theme::text_secondary(),
                ))
                .child(
                    text(move || tr(store::lang(), TextKey::BtnDiscardDraft))
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme::text_primary()),
                ),
        )
        .child(
            button()
                .on_press(|| store::apply_draft_to_hardware())
                .cursor_pointer()
                .h(px(h_pt))
                .px_3p5()
                .rounded(px(8.0))
                .bg(theme::accent_cyan())
                .border_1()
                .border_color(theme::accent_cyan_bright())
                .hover(|s| s.bg(theme::accent_cyan_bright()))
                .active(|s| s.opacity(0.85))
                .flex_row()
                .items_center()
                .gap_1p5()
                .child(icons::svg_icon_adaptive(
                    ICON_CHECK,
                    13.0,
                    theme::text_on_primary(),
                ))
                .child(
                    text(move || tr(store::lang(), TextKey::BtnApplyToHardware))
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme::text_on_primary()),
                ),
        )
}

// ===========================================================================
// 2. Effect Modes Card (Category Tabs + Native 4-Column CSS Grid)
// ===========================================================================

fn category_id(cat: EffectCategory) -> &'static str {
    match cat {
        EffectCategory::All => "all",
        EffectCategory::Essential => "essential",
        EffectCategory::Ambient => "ambient",
        EffectCategory::Dynamic => "dynamic",
        EffectCategory::Reactive => "reactive",
    }
}

fn category_accent_adaptive(cat: EffectCategory) -> AdaptiveColor {
    match cat {
        EffectCategory::All | EffectCategory::Essential => theme::accent_cyan(),
        EffectCategory::Ambient => theme::accent_violet(),
        EffectCategory::Dynamic => theme::accent_pink(),
        EffectCategory::Reactive => theme::accent_emerald(),
    }
}

fn category_accent_dim_adaptive(cat: EffectCategory) -> AdaptiveColor {
    match cat {
        EffectCategory::All | EffectCategory::Essential => theme::accent_cyan_dim(),
        EffectCategory::Ambient => theme::accent_violet_dim(),
        EffectCategory::Dynamic => theme::adaptive(0xFCE7F3, 0x331426),
        EffectCategory::Reactive => theme::accent_emerald_dim(),
    }
}

fn category_accent_border_adaptive(cat: EffectCategory) -> AdaptiveColor {
    match cat {
        EffectCategory::All | EffectCategory::Essential => theme::adaptive(0xBAE6FD, 0x1E4B6E),
        EffectCategory::Ambient => theme::adaptive(0xDDD6FE, 0x3B2B6E),
        EffectCategory::Dynamic => theme::adaptive(0xFBCFE8, 0x5C1E42),
        EffectCategory::Reactive => theme::adaptive(0xA7F3D0, 0x164E3E),
    }
}

fn filtered_modes(cat: EffectCategory) -> Vec<EffectMode> {
    EffectMode::ALL
        .iter()
        .copied()
        .filter(|m| cat == EffectCategory::All || m.category() == cat)
        .collect()
}

fn effect_modes_card() -> impl IntoElement {
    card()
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .gap_3()
                .child(section_title(move || {
                    tr(store::lang(), TextKey::SectionEffectModes)
                }))
                .child(
                    // Category filter pills
                    view()
                        .flex_row()
                        .items_center()
                        .gap_1()
                        .p(px(3.0))
                        .rounded(px(9.0))
                        .bg(theme::bg_surface())
                        .border_1()
                        .border_color(theme::border_subtle())
                        .children(EffectCategory::ALL.iter().copied().map(|cat| {
                            let selected = move || store::effect_category() == cat;
                            button()
                                .on_press(move || store::set_effect_category(cat))
                                .cursor_pointer()
                                .px_2p5()
                                .py_1()
                                .rounded(px(6.0))
                                .bg(move || {
                                    if selected() {
                                        theme::bg_active()
                                    } else {
                                        theme::transparent()
                                    }
                                })
                                .hover(move |s| {
                                    if selected() {
                                        s.bg(theme::bg_active())
                                    } else {
                                        s.bg(theme::bg_hover())
                                    }
                                })
                                .child(
                                    text(move || {
                                        i18n::effect_category_label(store::lang(), category_id(cat))
                                    })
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
        .child(
            // Native 4-column CSS Grid guarantees 100% identical column widths across every row
            view()
                .w_full()
                .grid()
                .grid_cols(move || {
                    let w = store::content_w();
                    if w < 640.0 {
                        2u16
                    } else if w < 880.0 {
                        3u16
                    } else {
                        4u16
                    }
                })
                .gap_2p5()
                .child(each(
                    move || filtered_modes(store::effect_category()),
                    |m| m.id(),
                    |mode_sig, _| effect_mode_tile(mode_sig.get_untracked()),
                )),
        )
}

fn effect_mode_tile(mode: EffectMode) -> impl IntoElement {
    let active = move || store::current_effect().mode == mode;
    let cat = mode.category();
    let cat_accent = category_accent_adaptive(cat);
    let cat_dim = category_accent_dim_adaptive(cat);
    let cat_border = category_accent_border_adaptive(cat);
    let glyph = icons::effect_mode_icon(mode);

    button()
        .on_press(move || {
            let cur = store::current_effect_untracked();
            let master_power = store::state().with(|s| {
                s.draft_config
                    .get_untracked()
                    .unwrap_or_else(|| s.config.get_untracked())
                    .master_power
            });
            if cur.mode == mode && (mode == EffectMode::Off || master_power) {
                return;
            }
            store::mutate_active_effect(|e| {
                e.mode = mode;
            });
        })
        .w_full()
        .min_w(px(0.0))
        .h(px(54.0))
        .px_3()
        .py_2()
        .rounded(px(10.0))
        .cursor_pointer()
        .border_1()
        .border_color(move || {
            if active() {
                theme::accent_cyan()
            } else {
                theme::border_subtle()
            }
        })
        .bg(move || {
            if active() {
                theme::accent_cyan_dim()
            } else {
                theme::bg_surface()
            }
        })
        .hover(move |s| {
            if active() {
                s.bg(theme::accent_cyan_hover())
                    .border_color(theme::accent_cyan_bright())
            } else {
                s.bg(theme::bg_hover()).border_color(theme::border_default())
            }
        })
        .active(|s| s.opacity(0.84))
        .flex_row()
        .items_center()
        .justify_between()
        .gap_2p5()
        .child(
            view()
                .flex_1()
                .min_w(px(0.0))
                .flex_row()
                .items_center()
                .gap_2p5()
                .child(
                    // Compact 28x28 category-tinted icon badge
                    view()
                        .size(px(28.0))
                        .rounded(px(7.0))
                        .flex_shrink(0.0)
                        .bg(cat_dim)
                        .border_1()
                        .border_color(cat_border)
                        .items_center()
                        .justify_center()
                        .child(icons::svg_icon_adaptive(glyph, 14.0, cat_accent)),
                )
                .child(
                    // Mode title + 1-line category micro-caption
                    view()
                        .flex_1()
                        .min_w(px(0.0))
                        .gap_0p5()
                        .child(
                            text(move || i18n::effect_mode_label(store::lang(), mode))
                                .truncate()
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(move || {
                                    if active() {
                                        theme::accent_cyan()
                                    } else {
                                        theme::text_primary()
                                    }
                                }),
                        )
                        .child(
                            text(move || {
                                i18n::effect_category_label(store::lang(), category_id(cat))
                            })
                            .truncate()
                            .text_size(px(10.5))
                            .text_color(theme::text_muted()),
                        ),
                ),
        )
        .child(when(active, || {
            // Crisp active checkmark pill
            view()
                .size(px(20.0))
                .rounded_full()
                .flex_shrink(0.0)
                .bg(theme::accent_cyan())
                .items_center()
                .justify_center()
                .child(icons::svg_icon_adaptive(
                    ICON_CHECK,
                    11.0,
                    theme::text_on_primary(),
                ))
        }))
}

// ===========================================================================
// 3. Studio Tuning Toolbar + Collapsible Inline Tuning Guide Card
// ===========================================================================

fn studio_tuning_toolbar() -> impl IntoElement {
    let tutorial_open = store::show_tuning_tutorial;

    view()
        .w_full()
        .px_3p5()
        .py_2()
        .rounded(px(11.0))
        .bg(theme::bg_card())
        .border_1()
        .border_color(theme::border_subtle())
        .flex_row()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap_3()
        .child(
            // Left: Active editing scope readout + Tuning Tutorial toggle button
            view()
                .flex_row()
                .items_center()
                .gap_2p5()
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .child(view().size(px(8.0)).rounded_full().bg(move || {
                            let cfg = store::effective_studio_config();
                            if !cfg.master_power {
                                return theme::text_muted();
                            }
                            let c = store::current_effect().primary;
                            theme::solid(rgb_u8(c.r, c.g, c.b))
                        }))
                        .child(
                            text(move || {
                                let lang = store::lang();
                                let cfg = store::effective_studio_config();
                                let tgt = store::state().with(|s| s.target.get());
                                format_scope_label(lang, &cfg, &tgt)
                            })
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(theme::text_primary()),
                        ),
                )
                .child(
                    view()
                        .w(px(1.0))
                        .h(px(16.0))
                        .bg(theme::border_subtle()),
                )
                .child(
                    button()
                        .on_press(|| store::toggle_tuning_tutorial())
                        .cursor_pointer()
                        .h(px(28.0))
                        .px_2p5()
                        .rounded(px(8.0))
                        .border_1()
                        .border_color(move || {
                            if tutorial_open() {
                                theme::accent_violet()
                            } else {
                                theme::border_subtle()
                            }
                        })
                        .bg(move || {
                            if tutorial_open() {
                                theme::accent_violet_dim()
                            } else {
                                theme::bg_surface()
                            }
                        })
                        .hover(move |s| {
                            if tutorial_open() {
                                s.bg(theme::accent_violet_dim())
                                    .border_color(theme::accent_violet())
                            } else {
                                s.bg(theme::bg_hover())
                                    .border_color(theme::border_default())
                            }
                        })
                        .active(|s| s.opacity(0.82))
                        .flex_row()
                        .items_center()
                        .gap_1p5()
                        .child(icons::svg_icon_adaptive_reactive(
                            ICON_BOOK,
                            13.0,
                            move || {
                                if tutorial_open() {
                                    theme::accent_violet()
                                } else {
                                    theme::text_secondary()
                                }
                            },
                        ))
                        .child(
                            text(move || tr(store::lang(), TextKey::BtnTuningTutorial))
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(move || {
                                    if tutorial_open() {
                                        theme::accent_violet()
                                    } else {
                                        theme::text_primary()
                                    }
                                }),
                        ),
                ),
        )
        .child(
            // Right: Segmented Live Sync / Preview Sandbox control + quick Apply/Discard when scrolled
            view()
                .flex_row()
                .items_center()
                .gap_2()
                .child(sync_mode_segmented_control())
                .child(when(store::has_pending_draft, || draft_commit_buttons(true))),
        )
}

fn tutorial_panel_header(
    icon_svg: &'static str,
    icon_bg: AdaptiveColor,
    icon_fg: AdaptiveColor,
    title_key: TextKey,
    body_key: TextKey,
) -> View {
    view()
        .gap_2()
        .child(
            view()
                .flex_row()
                .items_center()
                .gap_2()
                .child(
                    view()
                        .size(px(24.0))
                        .rounded(px(6.0))
                        .flex_shrink(0.0)
                        .bg(icon_bg)
                        .items_center()
                        .justify_center()
                        .child(icons::svg_icon_adaptive(icon_svg, 13.0, icon_fg)),
                )
                .child(
                    text(move || tr(store::lang(), title_key))
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme::text_primary()),
                ),
        )
        .child(
            text(move || tr(store::lang(), body_key))
                .text_xs()
                .text_color(theme::text_secondary()),
        )
}

fn guide_link_button(show_book_icon: bool, bg: AdaptiveColor) -> impl IntoElement {
    button()
        .on_press(|| store::open_presets_guide())
        .cursor_pointer()
        .flex_shrink(0.0)
        .h(px(26.0))
        .px_2p5()
        .rounded(px(7.0))
        .bg(bg)
        .border_1()
        .border_color(theme::border_default())
        .hover(|s| {
            s.bg(theme::accent_cyan_dim())
                .border_color(theme::accent_cyan())
        })
        .active(|s| s.opacity(0.82))
        .flex_row()
        .items_center()
        .gap_1p5()
        .child(when(
            move || show_book_icon,
            || icons::svg_icon_adaptive(ICON_BOOK, 12.0, theme::accent_cyan()),
        ))
        .child(
            text(move || tr(store::lang(), TextKey::StudioGuideLink))
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(theme::accent_cyan()),
        )
        .child(icons::svg_icon_adaptive(
            ICON_ARROW_RIGHT,
            12.0,
            theme::accent_cyan(),
        ))
}

fn inline_tuning_tutorial_card() -> impl IntoElement {
    when(store::show_tuning_tutorial, || {
        view()
            .w_full()
            .p_4()
            .rounded(px(12.0))
            .bg(theme::bg_card())
            .border_1()
            .border_color(theme::accent_violet())
            .gap_3()
            .child(
                view()
                    .w_full()
                    .grid()
                    .grid_cols(move || if store::content_w() < 680.0 { 1u16 } else { 2u16 })
                    .gap_4()
                    .child(
                        view()
                            .w_full()
                            .min_w(px(0.0))
                            .p_3p5()
                            .rounded(px(10.0))
                            .bg(theme::bg_surface())
                            .border_1()
                            .border_color(theme::border_subtle())
                            .child(tutorial_panel_header(
                                ICON_PALETTE,
                                theme::accent_cyan_dim(),
                                theme::accent_cyan(),
                                TextKey::TutorialColorTitle,
                                TextKey::TutorialColorBody,
                            )),
                    )
                    .child(
                        view()
                            .w_full()
                            .min_w(px(0.0))
                            .p_3p5()
                            .rounded(px(10.0))
                            .bg(theme::bg_surface())
                            .border_1()
                            .border_color(theme::border_subtle())
                            .justify_between()
                            .gap_2p5()
                            .child(tutorial_panel_header(
                                ICON_ACTIVITY,
                                theme::accent_violet_dim(),
                                theme::accent_violet(),
                                TextKey::TutorialMotionTitle,
                                TextKey::TutorialMotionBody,
                            ))
                            .child(
                                view()
                                    .w_full()
                                    .flex_row()
                                    .justify_end()
                                    .child(guide_link_button(true, theme::bg_card())),
                            ),
                    ),
            )
    })
}

// ===========================================================================
// 4. Left Deck Card — Color & 3-Stop Palette Studio (Real NSH Color Picker)
// ===========================================================================

fn active_slot_rgb() -> Rgb {
    let eff = store::current_effect();
    match store::color_slot() {
        0 => eff.primary,
        1 => eff.secondary,
        _ => eff.tertiary,
    }
}

fn set_active_slot_rgb(color: Rgb) {
    let slot = store::state().with(|s| s.color_slot.get_untracked());
    let cur = store::current_effect_untracked();
    let existing = match slot {
        0 => cur.primary,
        1 => cur.secondary,
        _ => cur.tertiary,
    };
    if existing == color {
        return;
    }
    store::mutate_active_effect(|e| match slot {
        0 => e.primary = color,
        1 => e.secondary = color,
        _ => e.tertiary = color,
    });
}

fn reset_target_preset_label(lang: ResolvedLang) -> Option<String> {
    let preset_id = store::reset_target_preset_id()?;
    let cfg = store::effective_studio_config();
    let fallback = cfg
        .presets
        .iter()
        .find(|p| p.id == preset_id)
        .map(|p| p.name.as_str())
        .unwrap_or(preset_id.as_str());
    Some(i18n::preset_name(lang, &preset_id, fallback).to_string())
}

fn reset_preset_default_pill() -> impl IntoElement {
    let modified = store::is_modified_from_preset_default;

    toggle_button(24.0, 999.0, TogglePalette::cyan_surface(), modified, || {
        store::reset_to_preset_default();
    })
    .px_2p5()
    .hover(move |s| {
        if modified() {
            s.bg(theme::accent_cyan_hover())
                .border_color(theme::accent_cyan_bright())
        } else {
            s.bg(theme::bg_hover()).border_color(theme::border_default())
        }
    })
    .active(|s| s.opacity(0.82))
    .transition_colors()
    .duration(180.0_f32)
    .ease_out()
    .gap_1()
    .child(icons::svg_icon_adaptive_reactive(ICON_UNDO, 12.0, move || {
        if modified() {
            theme::accent_cyan()
        } else {
            theme::text_muted()
        }
    }))
    .child(
        text(move || tr(store::lang(), TextKey::BtnResetPresetDefault))
            .text_xs()
            .font_weight(FontWeight::MEDIUM)
            .text_color(move || {
                if modified() {
                    theme::accent_cyan()
                } else {
                    theme::text_secondary()
                }
            })
            .transition_colors()
            .duration(180.0_f32)
            .ease_out(),
    )
    .tooltip(styled_tooltip(Placement::Top, 220.0, || {
        let lang = store::lang();
        let base = tr(lang, TextKey::TooltipResetPreset);
        match reset_target_preset_label(lang) {
            Some(name) => i18n::colon_pair(lang, base, &name),
            None => base.to_string(),
        }
    }))
}

fn color_studio_card() -> impl IntoElement {
    let bar_w = signal(380.0_f32);

    card()
        .flex_1()
        .min_w(px(0.0))
        .child(
            // Header row
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .gap_2()
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .child(icons::svg_icon_adaptive(
                            ICON_PALETTE,
                            14.0,
                            theme::accent_cyan(),
                        ))
                        .child(section_title(move || {
                            tr(store::lang(), TextKey::SectionColorStudio)
                        })),
                )
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_1p5()
                        .flex_shrink(0.0)
                        .child(reset_preset_default_pill())
                        .child(
                            // Crisp adaptive active Hex readout pill with live swatch dot
                            view()
                                .h(px(24.0))
                                .px_2p5()
                                .rounded_full()
                                .bg(theme::bg_surface())
                                .border_1()
                                .border_color(theme::border_default())
                                .flex_row()
                                .items_center()
                                .gap_1p5()
                                .child(
                                    view()
                                        .size(px(8.0))
                                        .rounded_full()
                                        .border_1()
                                        .border_color(theme::border_strong())
                                        .bg(move || {
                                            let c = active_slot_rgb();
                                            theme::solid(rgb_u8(c.r, c.g, c.b))
                                        }),
                                )
                                .child(
                                    text(move || active_slot_rgb().to_hex())
                                        .text_xs()
                                        .font_weight(FontWeight::MEDIUM)
                                        .tabular_nums()
                                        .text_color(theme::text_primary()),
                                ),
                        ),
                ),
        )
        .child(
            // Interactive 3-Stop Live Gradient Bar Canvas (click thirds to switch Primary/Secondary/Tertiary)
            view()
                .gap_1p5()
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(
                            text(move || tr(store::lang(), TextKey::ColorPalettePreview))
                                .text_xs()
                                .text_color(theme::text_muted()),
                        ),
                )
                .child(
                    canvas(move || {
                        let w = bar_w.get().max(160.0);
                        let eff = store::current_effect();
                        let slot = store::color_slot();
                        let is_dark = nsh_core::prelude::dark();
                        draw_palette3_bar(w, 30.0, &eff, slot, is_dark)
                    })
                    .w_full()
                    .h(px(30.0))
                    .cursor_pointer()
                    .on_layout(track_width(bar_w, 60.0))
                    .on_press(move |ev: &PressEvent| {
                        let w = bar_w.get_untracked().max(1.0);
                        let frac = (ev.position.x.0 / w).clamp(0.0, 1.0);
                        let next_slot = if frac < 0.33 {
                            0
                        } else if frac < 0.67 {
                            1
                        } else {
                            2
                        };
                        store::set_color_slot(next_slot);
                    }),
                ),
        )
        .child(
            // Primary / Secondary / Tertiary slot selector tabs (smartly dim unused slots)
            view()
                .flex_row()
                .gap_2()
                .child(color_slot_tab(0, TextKey::ColorPrimary))
                .child(color_slot_tab(1, TextKey::ColorSecondary))
                .child(color_slot_tab(2, TextKey::ColorTertiary)),
        )
        .child(
            // Real NSH 0.10.1 Color Picker Suite (2D HSB area + Hue spectrum slider + Hex field)
            color_picker()
                .value(move || {
                    let c = active_slot_rgb();
                    Some(theme::rgb_to_hsla(c.r, c.g, c.b))
                })
                .format(ColorFormat::Hex)
                .on_change(|e: &ColorPickerEvent| {
                    if let ColorPickerEvent::Change(hsla, _hex) = e {
                        let [r, g, b] = theme::hsla_to_rgb(*hsla);
                        set_active_slot_rgb(Rgb::new(r, g, b));
                    }
                })
                .w_full()
                .gap_3()
                .child(
                    color_area()
                        .w_full()
                        .h(px(144.0))
                        .cursor_pointer()
                        .panel_style(|s| {
                            s.rounded(px(9.0))
                                .border_1()
                                .border_color(theme::border_default())
                        })
                        .thumb_style(|s| {
                            s.size(px(14.0))
                                .rounded_full()
                                .border_2()
                                .border_color(theme::adaptive(0xFFFFFF, 0xFFFFFF))
                        })
                        .fill_thumb(true),
                )
                .child(
                    color_slider()
                        .color_space(ColorSpace::Hsb)
                        .channel(ColorChannel::Hue)
                        .w_full()
                        .h(px(20.0))
                        .cursor_pointer()
                        .justify_center()
                        .track_style(|s| {
                            s.h(px(10.0))
                                .rounded_full()
                                .border_1()
                                .border_color(theme::border_subtle())
                        })
                        .thumb_style(|s| {
                            s.size(px(14.0))
                                .rounded_full()
                                .border_2()
                                .border_color(theme::adaptive(0xFFFFFF, 0xFFFFFF))
                        })
                        .fill_thumb(true),
                )
                .child(
                    // Editable #RRGGBB ColorField + live color preview + RGB numeric readout
                    view()
                        .w_full()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap_2()
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .gap_2()
                                .child(
                                    view()
                                        .size(px(28.0))
                                        .rounded(px(7.0))
                                        .border_1()
                                        .border_color(theme::border_strong())
                                        .bg(move || {
                                            let c = active_slot_rgb();
                                            theme::solid(rgb_u8(c.r, c.g, c.b))
                                        }),
                                )
                                .child(
                                    color_field()
                                        .w(px(104.0))
                                        .h(px(28.0))
                                        .px_2p5()
                                        .rounded(px(7.0))
                                        .bg(theme::bg_surface())
                                        .border_1()
                                        .border_color(theme::border_default())
                                        .text_xs()
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(theme::text_primary()),
                                ),
                        )
                        .child(
                            text(move || {
                                let c = active_slot_rgb();
                                format!("R {:3}  ·  G {:3}  ·  B {:3}", c.r, c.g, c.b)
                            })
                            .text_xs()
                            .tabular_nums()
                            .text_color(theme::text_muted()),
                        ),
                ),
        )
        .child(quick_swatches_grid())
}

fn color_slot_tab(slot: u8, label_key: TextKey) -> impl IntoElement {
    let selected = move || store::color_slot() == slot;
    let used_by_mode = move || {
        let mode = store::current_effect().mode;
        match slot {
            0 => mode.uses_primary_color(),
            1 => mode.uses_secondary_color(),
            _ => mode.uses_tertiary_color(),
        }
    };

    toggle_button(30.0, 8.0, TogglePalette::cyan_surface(), selected, move || {
        store::set_color_slot(slot);
    })
    .flex_1()
    .px_2p5()
    .style_with(move |s| s.opacity(if used_by_mode() { 1.0 } else { 0.45 }))
    .justify_center()
    .gap_1p5()
        .child(
            view()
                .size(px(10.0))
                .rounded_full()
                .border_1()
                .border_color(theme::border_strong())
                .bg(move || {
                    let eff = store::current_effect();
                    let c = match slot {
                        0 => eff.primary,
                        1 => eff.secondary,
                        _ => eff.tertiary,
                    };
                    theme::solid(rgb_u8(c.r, c.g, c.b))
                }),
        )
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

fn draw_palette3_bar(
    w: f32,
    h: f32,
    eff: &EffectConfig,
    active_slot: u8,
    is_dark: bool,
) -> Painter {
    let mut p = Painter::new();
    let pad = 2.0;
    let bar_h = h - pad * 2.0;
    let r = bar_h * 0.34;

    let mut grad = CanvasGradient::linear(point(px(pad), px(0.0)), point(px(w - pad), px(0.0)));
    match eff.mode {
        EffectMode::RainbowWave | EffectMode::ColorCycle => {
            for (u, [cr, cg, cb]) in [
                (0.00_f32, [0, 229, 255]),
                (0.20, [59, 130, 246]),
                (0.40, [139, 92, 246]),
                (0.60, [236, 72, 153]),
                (0.80, [255, 107, 26]),
                (1.00, [0, 229, 255]),
            ] {
                grad = grad.add_color_stop(percentage(u), rgb_u8(cr, cg, cb));
            }
        }
        _ => {
            let smooth = eff.smoothness as f32 / 100.0;
            for s in 0..=16 {
                let u = s as f32 / 16.0;
                let c = sample_palette3(eff.primary, eff.secondary, eff.tertiary, u, smooth);
                grad = grad.add_color_stop(percentage(u), rgb_u8(c.r, c.g, c.b));
            }
        }
    }

    let border_col = if is_dark {
        rgba_u8(255, 255, 255, 34)
    } else {
        rgba_u8(15, 23, 42, 42)
    };

    p = p
        .fill_style(grad)
        .stroke_color(border_col)
        .line_width(1.0)
        .begin_path()
        .round_rect(
            bounds(point(px(pad), px(pad)), size(px(w - pad * 2.0), px(bar_h))),
            px(r),
        )
        .fill()
        .stroke();

    // Subtle top glass sheen (pure SourceOver)
    p = p
        .fill_color(rgba_u8(255, 255, 255, 28))
        .begin_path()
        .round_rect(
            bounds(
                point(px(pad + 4.0), px(pad + 2.0)),
                size(px((w - pad * 2.0 - 8.0).max(2.0)), px(bar_h * 0.28)),
            ),
            px(3.0),
        )
        .fill();

    // 3 interactive stop marker dots (Primary / Secondary / Tertiary)
    let cy = h * 0.5;
    let stops = [
        (0u8, 16.0_f32, eff.primary, eff.mode.uses_primary_color()),
        (1u8, w * 0.5, eff.secondary, eff.mode.uses_secondary_color()),
        (2u8, w - 16.0, eff.tertiary, eff.mode.uses_tertiary_color()),
    ];
    let halo_col = if is_dark {
        rgba_u8(11, 14, 20, 180)
    } else {
        rgba_u8(15, 23, 42, 140)
    };

    for (idx, sx, col, used) in stops {
        let is_active = active_slot == idx;
        let dot_r = if is_active { 7.0 } else { 5.2 };
        let alpha = if used { 255 } else { 115 };
        p = p
            .fill_color(halo_col)
            .begin_path()
            .arc(sx, cy, dot_r + 2.0, 0.0, TAU)
            .fill()
            .fill_color(rgba_u8(col.r, col.g, col.b, alpha))
            .stroke_color(if is_active {
                rgb(0xFFFFFF)
            } else {
                rgba_u8(241, 245, 249, 160)
            })
            .line_width(if is_active { 2.2 } else { 1.2 })
            .begin_path()
            .arc(sx, cy, dot_r, 0.0, TAU)
            .fill()
            .stroke();
    }

    p
}

fn quick_swatches_grid() -> impl IntoElement {
    let row = |range: std::ops::Range<usize>| {
        view()
            .w_full()
            .flex_row()
            .gap_2()
            .children(range.map(|idx| {
                let (sr, sg, sb, _en) = COLOR_SWATCHES[idx];
                let swatch_rgb = Rgb::new(sr, sg, sb);
                let is_match = move || active_slot_rgb() == swatch_rgb;

                button()
                    .on_press(move || set_active_slot_rgb(swatch_rgb))
                    .flex_1()
                    .h(px(26.0))
                    .rounded(px(7.0))
                    .cursor_pointer()
                    .bg(theme::solid(rgb_u8(sr, sg, sb)))
                    .border_2()
                    .border_color(move || {
                        if is_match() {
                            theme::text_primary()
                        } else {
                            theme::border_default()
                        }
                    })
                    .hover(|s| s.border_color(theme::text_primary()))
                    .active(|s| s.opacity(0.8))
                    .tooltip(styled_tooltip(Placement::Top, 250.0, move || {
                        i18n::swatch_name(store::lang(), idx).to_string()
                    }))
            }))
    };

    view()
        .w_full()
        .gap_2()
        .pt_1()
        .child(row(0..6))
        .child(row(6..12))
}

// ===========================================================================
// 5. Right Deck Card — Motion & Tuning + Live 24-LED Waveform Simulator Strip
// ===========================================================================

fn effect_pct_slider(
    label_key: TextKey,
    min: u8,
    max: u8,
    step: f64,
    accent: AdaptiveColor,
    get: fn(&EffectConfig) -> u8,
    set: fn(&mut EffectConfig, u8),
) -> impl IntoElement {
    labeled_slider(
        move || tr(store::lang(), label_key),
        move || format!("{}%", get(&store::current_effect())),
        min as f64,
        max as f64,
        step,
        accent,
        move || get(&store::current_effect()) as f64,
        move |v| {
            let clamped = v.round().clamp(min as f64, max as f64) as u8;
            if get(&store::current_effect_untracked()) == clamped {
                return;
            }
            store::mutate_active_effect(|e| set(e, clamped));
        },
    )
}

fn motion_tuning_card() -> impl IntoElement {
    let strip_w = signal(380.0_f32);

    card()
        .flex_1()
        .min_w(px(0.0))
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .child(section_title(move || {
                    tr(store::lang(), TextKey::SectionMotionTuning)
                }))
                .child(
                    // Adaptive active effect mode badge tinted by category
                    view()
                        .px_2p5()
                        .py_0p5()
                        .rounded_full()
                        .bg(move || {
                            category_accent_dim_adaptive(store::current_effect().mode.category())
                        })
                        .border_1()
                        .border_color(move || {
                            category_accent_border_adaptive(store::current_effect().mode.category())
                        })
                        .flex_row()
                        .items_center()
                        .gap_1p5()
                        .child(
                            text(move || {
                                i18n::effect_mode_label(store::lang(), store::current_effect().mode)
                            })
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(move || {
                                category_accent_adaptive(store::current_effect().mode.category())
                            }),
                        ),
                ),
        )
        .child(
            // Live Effect Motion & Gradient Simulator Strip (24-LED diffuser + waveform curve)
            view()
                .w_full()
                .gap_1p5()
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(
                            text(move || tr(store::lang(), TextKey::LabelLiveEffectStrip))
                                .text_xs()
                                .text_color(theme::text_muted()),
                        )
                        .child(
                            text(move || {
                                let eff = store::current_effect();
                                let dir = if eff.reverse { "←" } else { "→" };
                                format!("{}% · {}% {dir}", eff.brightness, eff.speed)
                            })
                            .text_xs()
                            .tabular_nums()
                            .text_color(theme::text_muted()),
                        ),
                )
                .child(
                    canvas(move || {
                        let w = strip_w.get().max(160.0);
                        let eff = store::current_effect();
                        let cfg = store::effective_studio_config();
                        let is_dark = nsh_core::prelude::dark();
                        if !cfg.master_power || eff.mode == EffectMode::Off {
                            return draw_live_motion_strip(
                                w,
                                36.0,
                                &[],
                                is_dark,
                                cfg.master_power,
                                eff.mode,
                            );
                        }
                        let (time_s, audio_peak) = if eff.mode == EffectMode::Static {
                            (0.0, 0.0)
                        } else {
                            store::state().with(|s| {
                                let frame = s.frame.get();
                                (frame.anim_time as f64, frame.audio_peak)
                            })
                        };
                        let (temp_c, cpu_load_pct) = if eff.mode == EffectMode::TemperatureSync {
                            let telem = store::state().with(|s| s.telemetry.get());
                            (
                                telem.gpu.as_ref().and_then(|g| g.temp_c).map(|t| t as f32),
                                telem.cpu_usage_pct,
                            )
                        } else {
                            (None, 0.0)
                        };
                        let ctx = RenderContext {
                            time_s,
                            zone_index: 0,
                            temp_c,
                            cpu_load_pct,
                            audio_peak,
                        };
                        let leds = render_effect(&eff, 24, &ctx);
                        draw_live_motion_strip(w, 36.0, &leds, is_dark, cfg.master_power, eff.mode)
                    })
                    .w_full()
                    .h(px(36.0))
                    .on_layout(track_width(strip_w, 60.0)),
                ),
        )
        .child(
            view()
                .w_full()
                .gap_3p5()
                .child(effect_pct_slider(
                    TextKey::LabelBrightness,
                    0,
                    100,
                    1.0,
                    theme::accent_cyan(),
                    |e| e.brightness,
                    |e, v| e.brightness = v,
                ))
                .child(effect_pct_slider(
                    TextKey::LabelSpeed,
                    1,
                    100,
                    1.0,
                    theme::accent_violet(),
                    |e| e.speed,
                    |e, v| e.speed = v,
                ))
                .child(effect_pct_slider(
                    TextKey::LabelWaveScale,
                    20,
                    200,
                    5.0,
                    theme::accent_cyan(),
                    |e| e.scale,
                    |e, v| e.scale = v,
                ))
                .child(effect_pct_slider(
                    TextKey::LabelZonePhase,
                    0,
                    100,
                    1.0,
                    theme::accent_pink(),
                    |e| e.zone_phase,
                    |e, v| e.zone_phase = v,
                ))
                .child(effect_pct_slider(
                    TextKey::LabelSmoothness,
                    0,
                    100,
                    1.0,
                    theme::accent_emerald(),
                    |e| e.smoothness,
                    |e, v| e.smoothness = v,
                )),
        )
        .child(divider())
        .child(styled_switch(
            move || tr(store::lang(), TextKey::SwitchReverse),
            move || store::current_effect().reverse,
            |rev| {
                store::mutate_active_effect(|e| {
                    e.reverse = rev;
                });
            },
        ))
        .child(when(
            || store::current_effect().mode == EffectMode::TemperatureSync,
            temperature_sync_panel,
        ))
        .child(when(
            || store::current_effect().mode == EffectMode::AudioReactive,
            audio_reactive_panel,
        ))
}

/// Pure `SourceOver` Direct2D painter drawing a continuous glowing 24-LED frosted diffuser
/// lightbar + subtle live luminance wave silhouette directly inside the Motion Tuning card.
fn draw_live_motion_strip(
    w: f32,
    h: f32,
    leds: &[[u8; 3]],
    is_dark: bool,
    master_power: bool,
    mode: EffectMode,
) -> Painter {
    let mut p = Painter::new();
    let pal = theme::palette_for(is_dark);

    // 1. Sleek smoked optical chamber recess (high-contrast optical backdrop in both Light & Dark)
    let chamber_bg = if is_dark {
        rgb(0x0A0E17)
    } else {
        rgb(0x141C2B)
    };
    p = p
        .fill_color(chamber_bg)
        .stroke_color(rgb(pal.border_default))
        .line_width(1.0)
        .begin_path()
        .round_rect(
            bounds(point(px(0.5), px(0.5)), size(px(w - 1.0), px(h - 1.0))),
            px(9.0),
        )
        .fill()
        .stroke();

    let bar_x = 9.0_f32;
    let bar_y = 6.5_f32;
    let bar_w = (w - bar_x * 2.0).max(20.0);
    let bar_h = 10.0_f32;
    let base_y = h - 4.0;

    if !master_power || mode == EffectMode::Off || leds.is_empty() {
        p = p
            .fill_color(rgba_u8(148, 163, 184, 26))
            .begin_path()
            .round_rect(
                bounds(point(px(bar_x), px(bar_y)), size(px(bar_w), px(bar_h))),
                px(5.0),
            )
            .fill()
            .stroke_color(rgba_u8(148, 163, 184, 58))
            .line_width(1.2)
            .begin_path()
            .move_to(bar_x, base_y - 2.0)
            .line_to(bar_x + bar_w, base_y - 2.0)
            .stroke();
        return p;
    }

    let n = leds.len();
    let denom = (n.saturating_sub(1)).max(1) as f32;

    let mut wash_grad = CanvasGradient::linear(point(px(bar_x), px(0.0)), point(px(bar_x + bar_w), px(0.0)));
    let mut bloom_grad = CanvasGradient::linear(point(px(bar_x), px(0.0)), point(px(bar_x + bar_w), px(0.0)));
    let mut core_grad = CanvasGradient::linear(point(px(bar_x), px(0.0)), point(px(bar_x + bar_w), px(0.0)));
    let mut wave_fill_grad = CanvasGradient::linear(point(px(bar_x), px(0.0)), point(px(bar_x + bar_w), px(0.0)));
    let mut wave_line_grad = CanvasGradient::linear(point(px(bar_x), px(0.0)), point(px(bar_x + bar_w), px(0.0)));

    for (i, &[r, g, b]) in leds.iter().enumerate() {
        let u = percentage(i as f32 / denom);
        wash_grad = wash_grad.add_color_stop(u, rgba_u8(r, g, b, 34));
        bloom_grad = bloom_grad.add_color_stop(u, rgba_u8(r, g, b, 82));
        core_grad = core_grad.add_color_stop(u, rgb_u8(r, g, b));
        wave_fill_grad = wave_fill_grad.add_color_stop(u, rgba_u8(r, g, b, 68));
        wave_line_grad = wave_line_grad.add_color_stop(
            u,
            rgba_u8(r.saturating_add(36), g.saturating_add(36), b.saturating_add(36), 235),
        );
    }

    // 2. Soft ambient optical chamber wash (pure SourceOver)
    p = p
        .fill_style(wash_grad)
        .begin_path()
        .round_rect(
            bounds(point(px(2.0), px(2.0)), size(px(w - 4.0), px(h - 4.0))),
            px(7.5),
        )
        .fill();

    // 3. Soft diffuser outer halo behind the continuous lightbar
    p = p
        .fill_style(bloom_grad)
        .begin_path()
        .round_rect(
            bounds(
                point(px(bar_x - 2.0), px(bar_y - 2.5)),
                size(px(bar_w + 4.0), px(bar_h + 5.0)),
            ),
            px(7.5),
        )
        .fill();

    // 4. Continuous glowing 24-LED frosted diffuser lightbar
    p = p
        .fill_style(core_grad)
        .stroke_color(rgba_u8(255, 255, 255, 38))
        .line_width(0.8)
        .begin_path()
        .round_rect(
            bounds(point(px(bar_x), px(bar_y)), size(px(bar_w), px(bar_h))),
            px(5.0),
        )
        .fill()
        .stroke();

    // Frosted top specular glass sheen
    p = p
        .fill_color(rgba_u8(255, 255, 255, 42))
        .begin_path()
        .round_rect(
            bounds(
                point(px(bar_x + 3.0), px(bar_y + 1.5)),
                size(px((bar_w - 6.0).max(2.0)), px(2.5)),
            ),
            px(1.25),
        )
        .fill();

    // Subtle 24-diode micro emitter cores along diffuser center
    let mid_y = bar_y + bar_h * 0.5;
    for (i, &[r, g, b]) in leds.iter().enumerate() {
        let peak = r.max(g).max(b);
        if peak > 18 {
            let x = bar_x + ((i as f32 + 0.5) / n as f32) * bar_w;
            let a = ((peak as f32 / 255.0) * 68.0).round() as u8;
            p = p
                .fill_color(rgba_u8(255, 255, 255, a))
                .begin_path()
                .arc(x, mid_y, 1.3, 0.0, TAU)
                .fill();
        }
    }

    // 5. Smooth live wave curve silhouette below the diffuser bar
    let pts: Vec<(f32, f32)> = leds
        .iter()
        .enumerate()
        .map(|(i, &[r, g, b])| {
            let x = bar_x + (i as f32 / denom) * bar_w;
            let luma = (0.299 * r as f32 + 0.587 * g as f32 + 0.114 * b as f32) / 255.0;
            let peak = r.max(g).max(b) as f32 / 255.0;
            let energy = (0.55 * luma + 0.45 * peak).clamp(0.0, 1.0);
            let y = base_y - (1.0 + energy * 10.5);
            (x, y)
        })
        .collect();

    if pts.len() >= 2 {
        let trace_curve = |mut p: Painter| {
            for win in pts.windows(2) {
                let ((x0, y0), (x1, y1)) = (win[0], win[1]);
                p = p.quadratic_curve_to(
                    point(px(x0), px(y0)),
                    point(px((x0 + x1) * 0.5), px((y0 + y1) * 0.5)),
                );
            }
            let last = pts[pts.len() - 1];
            p.line_to(last.0, last.1)
        };

        // Translucent filled wave area
        p = trace_curve(
            p.fill_style(wave_fill_grad)
                .begin_path()
                .move_to(pts[0].0, base_y)
                .line_to(pts[0].0, pts[0].1),
        )
        .line_to(pts[pts.len() - 1].0, base_y)
        .close_path()
        .fill();

        // Crisp glowing wave ridge curve
        p = trace_curve(
            p.stroke_style(wave_line_grad)
                .line_width(1.6)
                .line_cap(LineCap::Round)
                .line_join(LineJoin::Round)
                .begin_path()
                .move_to(pts[0].0, pts[0].1),
        )
        .stroke();
    }

    p
}

fn temperature_sync_panel() -> impl IntoElement {
    let source_pill = |src: TempSource, key: TextKey| {
        let selected = move || store::current_effect().temp_source == src;
        toggle_button(28.0, 7.0, TogglePalette::cyan_card(), selected, move || {
            if store::current_effect_untracked().temp_source == src {
                return;
            }
            store::mutate_active_effect(|e| e.temp_source = src);
        })
        .flex_1()
        .px_2()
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
    };

    view()
        .w_full()
        .p_3()
        .rounded(px(10.0))
        .bg(theme::bg_surface())
        .border_1()
        .border_color(theme::border_default())
        .gap_3()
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
                        .child(icons::svg_icon_adaptive(
                            ICON_THERMOMETER,
                            14.0,
                            theme::accent_amber(),
                        ))
                        .child(
                            text(move || tr(store::lang(), TextKey::LabelTempSource))
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(theme::text_primary()),
                        ),
                )
                .child(
                    text(move || {
                        let telem = store::state().with(|s| s.telemetry.get());
                        match store::current_effect().temp_source {
                            TempSource::Gpu => match telem.gpu.and_then(|g| g.temp_c) {
                                Some(t) => format!("{t}°C"),
                                None => "--°C".to_string(),
                            },
                            TempSource::CpuLoad => {
                                format!("{:.0}%", telem.cpu_usage_pct.clamp(0.0, 100.0))
                            }
                        }
                    })
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .tabular_nums()
                    .text_color(theme::accent_amber()),
                ),
        )
        .child(
            view()
                .flex_row()
                .gap_2()
                .child(source_pill(TempSource::Gpu, TextKey::TempSourceGpu))
                .child(source_pill(TempSource::CpuLoad, TextKey::TempSourceCpuLoad)),
        )
        .child(labeled_slider(
            move || tr(store::lang(), TextKey::LabelTempCool),
            move || format!("{}°C", store::current_effect().cool_c),
            20.0,
            65.0,
            1.0,
            theme::accent_cyan(),
            move || store::current_effect().cool_c as f64,
            |v| {
                let cool = v.round().clamp(20.0, 65.0) as u8;
                if store::current_effect_untracked().cool_c == cool {
                    return;
                }
                store::mutate_active_effect(|e| {
                    e.cool_c = cool;
                    if e.hot_c <= cool.saturating_add(4) {
                        e.hot_c = (cool + 5).min(100);
                    }
                });
            },
        ))
        .child(labeled_slider(
            move || tr(store::lang(), TextKey::LabelTempHot),
            move || format!("{}°C", store::current_effect().hot_c),
            45.0,
            100.0,
            1.0,
            theme::accent_danger(),
            move || store::current_effect().hot_c as f64,
            |v| {
                let hot = v.round().clamp(45.0, 100.0) as u8;
                if store::current_effect_untracked().hot_c == hot {
                    return;
                }
                store::mutate_active_effect(|e| {
                    e.hot_c = hot;
                    if e.cool_c >= hot.saturating_sub(4) {
                        e.cool_c = hot.saturating_sub(5).max(20);
                    }
                });
            },
        ))
}

fn audio_reactive_panel() -> impl IntoElement {
    let meter_w = signal(340.0_f32);

    view()
        .w_full()
        .p_3()
        .rounded(px(10.0))
        .bg(theme::bg_surface())
        .border_1()
        .border_color(theme::border_default())
        .gap_3()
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
                        .child(icons::svg_icon_adaptive(
                            ICON_VOLUME,
                            14.0,
                            theme::accent_pink(),
                        ))
                        .child(
                            text(move || tr(store::lang(), TextKey::LabelAudioSensitivity))
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(theme::text_primary()),
                        ),
                )
                .child(
                    text(move || {
                        let peak = store::state().with(|s| s.frame.get().audio_peak);
                        let sens = store::current_effect().audio_sensitivity as f32 / 100.0;
                        let pct = ((peak * sens).clamp(0.0, 1.0) * 100.0).round() as u32;
                        format!("{pct}%")
                    })
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .tabular_nums()
                    .text_color(theme::accent_pink()),
                ),
        )
        .child(effect_pct_slider(
            TextKey::LabelAudioSensitivity,
            20,
            200,
            5.0,
            theme::accent_pink(),
            |e| e.audio_sensitivity,
            |e, v| e.audio_sensitivity = v,
        ))
        .child(
            // Live animated segmented VU audio-level meter bar
            canvas(move || {
                let w = meter_w.get().max(120.0);
                let peak = store::state().with(|s| s.frame.get().audio_peak);
                let eff = store::current_effect();
                let is_dark = nsh_core::prelude::dark();
                let level = (peak * (eff.audio_sensitivity as f32 / 100.0)).clamp(0.0, 1.0);
                draw_audio_level_bar(w, 16.0, level, &eff, is_dark)
            })
            .w_full()
            .h(px(16.0))
            .on_layout(track_width(meter_w, 60.0)),
        )
}

fn draw_audio_level_bar(
    w: f32,
    h: f32,
    level: f32,
    eff: &EffectConfig,
    is_dark: bool,
) -> Painter {
    let mut p = Painter::new();
    let pal = theme::palette_for(is_dark);
    let segs = 24usize;
    let gap = 3.0;
    let seg_w = ((w - gap * (segs - 1) as f32) / segs as f32).max(3.0);
    let smooth = eff.smoothness as f32 / 100.0;

    for i in 0..segs {
        let u = (i as f32 + 0.5) / segs as f32;
        let x = (i as f32) * (seg_w + gap);
        let lit = u <= level + 0.02;
        if lit {
            let c = sample_palette3(eff.primary, eff.secondary, eff.tertiary, u, smooth);
            p = p
                .fill_color(rgba_u8(c.r, c.g, c.b, 55))
                .begin_path()
                .round_rect(
                    bounds(point(px(x), px(0.5)), size(px(seg_w), px(h - 1.0))),
                    px(3.0),
                )
                .fill()
                .fill_color(rgb_u8(c.r, c.g, c.b))
                .begin_path()
                .round_rect(
                    bounds(point(px(x), px(2.0)), size(px(seg_w), px(h - 4.0))),
                    px(2.5),
                )
                .fill();
        } else {
            p = p
                .fill_color(rgb(pal.bg_track))
                .begin_path()
                .round_rect(
                    bounds(point(px(x), px(3.0)), size(px(seg_w), px(h - 6.0))),
                    px(2.0),
                )
                .fill();
        }
    }

    p
}

// ===========================================================================
// 6. Slim Contextual Lighting Tip Strip (Never Reads `s.frame`!)
// ===========================================================================

fn contextual_tip_strip() -> impl IntoElement {
    view()
        .w_full()
        .px_3p5()
        .py_2p5()
        .rounded(px(10.0))
        .bg(theme::bg_surface())
        .border_1()
        .border_color(theme::border_subtle())
        .flex_row()
        .items_center()
        .justify_between()
        .gap_3()
        .child(
            view()
                .flex_1()
                .min_w(px(0.0))
                .flex_row()
                .items_center()
                .gap_2p5()
                .child(
                    view().flex_shrink(0.0).child(icons::svg_icon_adaptive(
                        ICON_INFO,
                        14.0,
                        theme::accent_cyan(),
                    )),
                )
                .child(
                    text(move || {
                        let lang = store::lang();
                        let cfg = store::effective_studio_config();
                        let tgt = store::state().with(|s| s.target.get());
                        let key = match tgt {
                            EditTarget::Zone(_) => TextKey::TipPerZoneOverride,
                            EditTarget::Global => {
                                let has_gpu = cfg.zones.iter().any(|z| z.kind == ZoneKind::Gpu);
                                match cfg.global_effect.mode {
                                    EffectMode::Static | EffectMode::Off => TextKey::TipStaticIdle,
                                    EffectMode::TemperatureSync => TextKey::TipReactiveTemp,
                                    EffectMode::AudioReactive => TextKey::TipReactiveAudio,
                                    EffectMode::AuroraSilk
                                    | EffectMode::GradientFlow
                                    | EffectMode::PlasmaFlow
                                    | EffectMode::RainbowWave
                                    | EffectMode::Breathing
                                    | EffectMode::ColorCycle => {
                                        if has_gpu {
                                            TextKey::TipGpuSync
                                        } else {
                                            TextKey::TipFlowPhase
                                        }
                                    }
                                    EffectMode::Starlight
                                    | EffectMode::NeonPulse
                                    | EffectMode::Comet
                                    | EffectMode::CyberFire => TextKey::TipFlowPhase,
                                }
                            }
                        };
                        tr(lang, key)
                    })
                    .truncate()
                    .text_xs()
                    .text_color(theme::text_secondary()),
                ),
        )
        .child(guide_link_button(false, theme::transparent()))
}
