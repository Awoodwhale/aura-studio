//! Lighting Studio page: collapsible Live Chassis Preview, Zone Scope selector,
//! 14-effect mode grid with category tabs, Color & 3-Stop Palette Studio (real NSH
//! 2D HSB color_area + Hue color_slider + Hex color_field + 12 designer swatches),
//! and Motion & Tuning deck with contextual Thermal / Audio Reactive controls.

use std::f32::consts::TAU;

use nsh_base::{
    ColorChannel, ColorFormat, ColorPickerEvent, ColorSpace, button, color_area, color_field,
    color_picker, color_slider, tooltip,
};
use nsh_core::canvas::CanvasGradient;
use nsh_core::prelude::*;

use crate::engine::config::{EffectCategory, EffectMode, Rgb, TempSource, ZoneKind};
use crate::engine::effects::sample_palette3;
use crate::engine::presets_catalog::{QUICK_GPU_PRESET_IDS, find_preset_meta};
use crate::i18n::{self, TextKey, tr};
use crate::store::{self, EditTarget};
use crate::ui::controls::{card, labeled_slider, section_title, status_badge, styled_switch};
use crate::ui::icons::{
    self, ICON_ARROW_RIGHT, ICON_CHECK, ICON_GPU, ICON_INFO, ICON_LINK, ICON_PALETTE,
    ICON_THERMOMETER, ICON_VOLUME,
};
use crate::ui::preview::collapsible_preview_card;
use crate::ui::theme::{self, COLOR_SWATCHES, rgb_u8, rgba_u8};

/// Main Lighting Studio workspace.
pub fn studio_page() -> impl IntoElement {
    let is_gpu_target = move || {
        store::state().with(|s| match s.target.get() {
            EditTarget::Zone(ref id) => s
                .config
                .get()
                .zones
                .iter()
                .any(|z| &z.id == id && z.kind == ZoneKind::Gpu),
            EditTarget::Global => false,
        })
    };

    view()
        .w_full()
        .gap_4()
        .child(collapsible_preview_card())
        .child(zone_scope_bar())
        .child(when(is_gpu_target, gpu_quick_presets_strip))
        .child(effect_modes_card())
        .child(
            view()
                .w_full()
                .flex_row()
                .items_start()
                .gap_4()
                .child(color_studio_card())
                .child(motion_tuning_card()),
        )
        .child(contextual_tip_strip())
}

/// Compact inline GPU quick-presets bar shown in Lighting Studio whenever a GPU zone is selected.
fn gpu_quick_presets_strip() -> impl IntoElement {
    view()
        .w_full()
        .px_3p5()
        .py_2p5()
        .rounded(px(12.0))
        .bg(rgb(theme::BG_CARD))
        .border_1()
        .border_color(rgba_u8(139, 92, 246, 90))
        .gap_2()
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
                        .items_center()
                        .gap_1p5()
                        .child(icons::svg_icon(ICON_GPU, 13.0, 0xC4B5FD))
                        .child(
                            text(move || tr(store::lang(), TextKey::StudioGpuQuickPresets))
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(theme::TEXT_PRIMARY)),
                        ),
                )
                .child(
                    button()
                        .on_press(|| store::open_gpu_presets())
                        .cursor_pointer()
                        .h(px(24.0))
                        .px_2()
                        .rounded(px(6.0))
                        .bg(rgb(theme::ACCENT_VIOLET_DIM))
                        .border_1()
                        .border_color(rgba_u8(139, 92, 246, 120))
                        .hover(|s| {
                            s.bg(rgb(0x2B2050))
                                .border_color(rgb(theme::ACCENT_VIOLET))
                        })
                        .active(|s| s.opacity(0.82))
                        .flex_row()
                        .items_center()
                        .gap_1()
                        .child(
                            text(move || tr(store::lang(), TextKey::StudioViewAllGpuPresets))
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(rgb(0xDDD6FE)),
                        )
                        .child(icons::svg_icon(ICON_ARROW_RIGHT, 11.5, 0xDDD6FE)),
                ),
        )
        .child(
            view()
                .w_full()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap_1p5()
                .children(QUICK_GPU_PRESET_IDS.iter().copied().filter_map(|preset_id| {
                    let meta = find_preset_meta(preset_id)?;
                    let active = move || {
                        store::state().with(|s| {
                            s.config.get().active_gpu_preset_id.as_deref() == Some(preset_id)
                        })
                    };
                    Some(
                        button()
                            .on_press(move || store::apply_preset_gpu_only(preset_id))
                            .cursor_pointer()
                            .h(px(27.0))
                            .px_2p5()
                            .rounded_full()
                            .border_1()
                            .border_color(move || {
                                if active() {
                                    rgb(theme::ACCENT_VIOLET)
                                } else {
                                    rgb(theme::BORDER_SUBTLE)
                                }
                            })
                            .bg(move || {
                                if active() {
                                    rgb(theme::ACCENT_VIOLET_DIM)
                                } else {
                                    rgb(theme::BG_SURFACE)
                                }
                            })
                            .hover(|s| {
                                s.bg(rgb(theme::BG_HOVER))
                                    .border_color(rgb(theme::BORDER_DEFAULT))
                            })
                            .active(|s| s.opacity(0.82))
                            .flex_row()
                            .items_center()
                            .gap_1p5()
                            .child(
                                view()
                                    .size(px(8.0))
                                    .rounded_full()
                                    .border_1()
                                    .border_color(rgba_u8(255, 255, 255, 65))
                                    .bg(rgb_u8(meta.primary.r, meta.primary.g, meta.primary.b)),
                            )
                            .child(
                                text(move || meta.name(store::lang()))
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(move || {
                                        if active() {
                                            rgb(0xEDE9FE)
                                        } else {
                                            rgb(theme::TEXT_SECONDARY)
                                        }
                                    }),
                            ),
                    )
                })),
        )
}

// ===========================================================================
// 1. Zone Scope Selector Bar (`Sync All` + dynamic per-zone pills)
// ===========================================================================

fn zone_kind_id(kind: ZoneKind) -> &'static str {
    match kind {
        ZoneKind::CaseFan => "case_fan",
        ZoneKind::LedStrip => "led_strip",
        ZoneKind::AioPump => "aio_pump",
        ZoneKind::Motherboard => "motherboard",
        ZoneKind::Ram => "ram",
        ZoneKind::Gpu => "gpu",
        ZoneKind::Custom => "custom",
    }
}

fn zone_scope_bar() -> impl IntoElement {
    let is_global = move || matches!(store::state().with(|s| s.target.get()), EditTarget::Global);

    view()
        .w_full()
        .px_3p5()
        .py_2p5()
        .rounded(px(12.0))
        .bg(rgb(theme::BG_CARD))
        .border_1()
        .border_color(rgb(theme::BORDER_SUBTLE))
        .flex_row()
        .items_center()
        .justify_between()
        .gap_3()
        .child(
            view()
                .flex_1()
                .min_w(px(0.0))
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap_1p5()
                .child(
                    // `Sync All Zones` pill
                    button()
                        .on_press(|| store::set_target(EditTarget::Global))
                        .cursor_pointer()
                        .h(px(28.0))
                        .px_2p5()
                        .rounded(px(8.0))
                        .border_1()
                        .border_color(move || {
                            if is_global() {
                                rgb(theme::ACCENT_CYAN)
                            } else {
                                rgb(theme::BORDER_SUBTLE)
                            }
                        })
                        .bg(move || {
                            if is_global() {
                                rgb(theme::ACCENT_CYAN_DIM)
                            } else {
                                rgb(theme::BG_SURFACE)
                            }
                        })
                        .hover(|s| s.bg(rgb(theme::BG_HOVER)))
                        .flex_row()
                        .items_center()
                        .gap_1p5()
                        .child(icons::svg_icon_reactive(ICON_LINK, 13.0, move || {
                            if is_global() {
                                rgb(theme::ACCENT_CYAN)
                            } else {
                                rgb(theme::TEXT_SECONDARY)
                            }
                        }))
                        .child(
                            text(move || tr(store::lang(), TextKey::ScopeSyncAll))
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(move || {
                                    if is_global() {
                                        rgb(theme::ACCENT_CYAN)
                                    } else {
                                        rgb(theme::TEXT_PRIMARY)
                                    }
                                }),
                        ),
                )
                .child(view().w(px(1.0)).h(px(16.0)).mx_1().bg(rgb(theme::BORDER_SUBTLE)))
                .child(each(
                    move || store::state().with(|s| s.config.get().zones),
                    |z| (z.id.clone(), z.kind),
                    |zone_sig, _| {
                        let initial_zone = zone_sig.get_untracked();
                        let zone_id = initial_zone.id;
                        let zone_kind = initial_zone.kind;
                        let id_for_press = zone_id.clone();
                        let id_for_sel = zone_id.clone();
                        let is_selected = computed(move || {
                            store::state()
                                .with(|s| s.target.get() == EditTarget::Zone(id_for_sel.clone()))
                        });

                        button()
                            .on_press(move || {
                                store::set_target(EditTarget::Zone(id_for_press.clone()))
                            })
                            .cursor_pointer()
                            .h(px(28.0))
                            .px_2p5()
                            .rounded(px(8.0))
                            .border_1()
                            .border_color(move || {
                                if is_selected.get() {
                                    rgb(theme::ACCENT_CYAN)
                                } else {
                                    rgb(theme::BORDER_SUBTLE)
                                }
                            })
                            .bg(move || {
                                if is_selected.get() {
                                    rgb(theme::ACCENT_CYAN_DIM)
                                } else {
                                    rgb(theme::BG_SURFACE)
                                }
                            })
                            .hover(|s| s.bg(rgb(theme::BG_HOVER)))
                            .flex_row()
                            .items_center()
                            .gap_1p5()
                            .child(icons::svg_icon_reactive(
                                icons::icon_for_zone_kind(zone_kind_id(zone_kind)),
                                13.0,
                                move || {
                                    if is_selected.get() {
                                        rgb(theme::ACCENT_CYAN)
                                    } else {
                                        rgb(theme::TEXT_SECONDARY)
                                    }
                                },
                            ))
                            .child(view().size(px(7.0)).rounded_full().bg(move || {
                                let cfg = store::state().with(|s| s.config.get());
                                let z = zone_sig.get();
                                if !cfg.master_power || !z.enabled {
                                    return rgb(theme::TEXT_MUTED);
                                }
                                let c = if cfg.sync_all {
                                    cfg.global_effect.primary
                                } else {
                                    z.effect.primary
                                };
                                rgb_u8(c.r, c.g, c.b)
                            }))
                            .child(
                                text(move || zone_sig.get().name)
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(move || {
                                        let z = zone_sig.get();
                                        if is_selected.get() {
                                            rgb(theme::ACCENT_CYAN)
                                        } else if z.enabled {
                                            rgb(theme::TEXT_PRIMARY)
                                        } else {
                                            rgb(theme::TEXT_MUTED)
                                        }
                                    }),
                            )
                    },
                )),
        )
        .child(
            text(move || {
                let lang = store::lang();
                let (cfg, tgt) = store::state().with(|s| (s.config.get(), s.target.get()));
                match tgt {
                    EditTarget::Global => tr(lang, TextKey::EditingGlobal).to_string(),
                    EditTarget::Zone(ref id) => {
                        let name = cfg
                            .zones
                            .iter()
                            .find(|z| &z.id == id)
                            .map(|z| z.name.as_str())
                            .unwrap_or(id.as_str());
                        i18n::editing_zone_fmt(lang, name)
                    }
                }
            })
            .text_xs()
            .font_weight(FontWeight::MEDIUM)
            .text_color(rgb(theme::TEXT_MUTED)),
        )
}

// ===========================================================================
// 2. Effect Modes Card (Category Tabs + Responsive 4-Column Mode Grid)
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

fn category_accent(cat: EffectCategory) -> u32 {
    match cat {
        EffectCategory::All => theme::ACCENT_CYAN,
        EffectCategory::Essential => theme::ACCENT_CYAN,
        EffectCategory::Ambient => theme::ACCENT_VIOLET,
        EffectCategory::Dynamic => theme::ACCENT_PINK,
        EffectCategory::Reactive => theme::ACCENT_EMERALD,
    }
}

fn filtered_mode_rows(cat: EffectCategory) -> Vec<Vec<EffectMode>> {
    let items: Vec<EffectMode> = EffectMode::ALL
        .iter()
        .copied()
        .filter(|m| cat == EffectCategory::All || m.category() == cat)
        .collect();
    items.chunks(4).map(|chunk| chunk.to_vec()).collect()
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
                        .bg(rgb(theme::BG_SURFACE))
                        .border_1()
                        .border_color(rgb(theme::BORDER_SUBTLE))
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
                                        rgb(theme::BG_ACTIVE)
                                    } else {
                                        rgba(0x00000000)
                                    }
                                })
                                .hover(move |s| {
                                    if selected() {
                                        s.bg(rgb(theme::BG_ACTIVE))
                                    } else {
                                        s.bg(rgb(theme::BG_HOVER))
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
                                            rgb(theme::ACCENT_CYAN)
                                        } else {
                                            rgb(theme::TEXT_SECONDARY)
                                        }
                                    }),
                                )
                        })),
                ),
        )
        .child(
            view().gap_2().child(each(
                move || filtered_mode_rows(store::effect_category()),
                |row| {
                    row.iter()
                        .map(|m| m.id())
                        .collect::<Vec<_>>()
                        .join(",")
                },
                |row_sig, _| {
                    let row = row_sig.get_untracked();
                    let pad_slots = 4usize.saturating_sub(row.len());
                    view()
                        .w_full()
                        .flex_row()
                        .gap_2()
                        .children(row.into_iter().map(effect_mode_tile))
                        .children((0..pad_slots).map(|_| view().flex_1().min_w(px(0.0))))
                },
            )),
        )
}

fn effect_mode_tile(mode: EffectMode) -> impl IntoElement {
    let active = move || store::current_effect().mode == mode;
    let cat_color = category_accent(mode.category());

    button()
        .on_press(move || {
            store::mutate_active_effect(|e| {
                e.mode = mode;
            });
        })
        .flex_1()
        .min_w(px(0.0))
        .h(px(38.0))
        .px_3()
        .rounded(px(9.0))
        .cursor_pointer()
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
                rgb(theme::BG_SURFACE)
            }
        })
        .hover(move |s| {
            if active() {
                s.bg(rgb(0x13334D)).border_color(rgb(theme::ACCENT_CYAN_BRIGHT))
            } else {
                s.bg(rgb(theme::BG_HOVER)).border_color(rgb(theme::BORDER_DEFAULT))
            }
        })
        .active(|s| s.opacity(0.8))
        .flex_row()
        .items_center()
        .justify_between()
        .gap_2()
        .child(
            view()
                .flex_row()
                .items_center()
                .gap_2()
                .min_w(px(0.0))
                .child(view().size(px(6.0)).rounded_full().flex_shrink(0.0).bg(
                    move || {
                        if active() {
                            rgb(theme::ACCENT_CYAN_BRIGHT)
                        } else {
                            rgb(cat_color)
                        }
                    },
                ))
                .child(
                    text(move || i18n::effect_mode_label(store::lang(), mode))
                        .truncate()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(move || {
                            if active() {
                                rgb(theme::TEXT_PRIMARY)
                            } else {
                                rgb(theme::TEXT_SECONDARY)
                            }
                        }),
                ),
        )
        .child(when(active, || {
            icons::svg_icon(ICON_CHECK, 13.0, theme::ACCENT_CYAN)
        }))
}

// ===========================================================================
// 3. Left Deck Card — Color & 3-Stop Palette Studio (Real NSH Color Picker)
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
    store::mutate_active_effect(|e| match slot {
        0 => e.primary = color,
        1 => e.secondary = color,
        _ => e.tertiary = color,
    });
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
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .child(icons::svg_icon(ICON_PALETTE, 14.0, theme::ACCENT_CYAN))
                        .child(section_title(move || {
                            tr(store::lang(), TextKey::SectionColorStudio)
                        })),
                )
                .child(status_badge(
                    move || active_slot_rgb().to_hex(),
                    theme::TEXT_PRIMARY,
                    theme::BG_SURFACE,
                )),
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
                                .text_color(rgb(theme::TEXT_MUTED)),
                        ),
                )
                .child(
                    canvas(move || {
                        let w = bar_w.get().max(160.0);
                        let eff = store::current_effect();
                        let slot = store::color_slot();
                        draw_palette3_bar(w, 30.0, &eff, slot)
                    })
                    .w_full()
                    .h(px(30.0))
                    .cursor_pointer()
                    .on_layout(move |ev: &Bounds<Points>| {
                        let w = ev.size.width.0;
                        if w > 60.0 && (w - bar_w.get_untracked()).abs() > 1.0 {
                            bar_w.set(w);
                        }
                    })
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
                                .border_color(rgb(theme::BORDER_DEFAULT))
                        })
                        .thumb_style(|s| {
                            s.size(px(14.0))
                                .rounded_full()
                                .border_2()
                                .border_color(rgb(0xFFFFFF))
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
                                .border_color(rgb(theme::BORDER_SUBTLE))
                        })
                        .thumb_style(|s| {
                            s.size(px(14.0))
                                .rounded_full()
                                .border_2()
                                .border_color(rgb(0xFFFFFF))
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
                                        .border_color(rgb(theme::BORDER_STRONG))
                                        .bg(move || {
                                            let c = active_slot_rgb();
                                            rgb_u8(c.r, c.g, c.b)
                                        }),
                                )
                                .child(
                                    color_field()
                                        .w(px(104.0))
                                        .h(px(28.0))
                                        .px_2p5()
                                        .rounded(px(7.0))
                                        .bg(rgb(theme::BG_SURFACE))
                                        .border_1()
                                        .border_color(rgb(theme::BORDER_DEFAULT))
                                        .text_xs()
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(rgb(theme::TEXT_PRIMARY)),
                                ),
                        )
                        .child(
                            text(move || {
                                let c = active_slot_rgb();
                                format!("R {:3}  ·  G {:3}  ·  B {:3}", c.r, c.g, c.b)
                            })
                            .text_xs()
                            .tabular_nums()
                            .text_color(rgb(theme::TEXT_MUTED)),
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

    button()
        .on_press(move || store::set_color_slot(slot))
        .flex_1()
        .h(px(30.0))
        .px_2p5()
        .rounded(px(8.0))
        .cursor_pointer()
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
        .style_with(move |s| {
            if used_by_mode() {
                s.opacity(1.0)
            } else {
                s.opacity(0.42)
            }
        })
        .flex_row()
        .items_center()
        .justify_center()
        .gap_1p5()
        .child(
            view()
                .size(px(10.0))
                .rounded_full()
                .border_1()
                .border_color(rgba_u8(255, 255, 255, 85))
                .bg(move || {
                    let eff = store::current_effect();
                    let c = match slot {
                        0 => eff.primary,
                        1 => eff.secondary,
                        _ => eff.tertiary,
                    };
                    rgb_u8(c.r, c.g, c.b)
                }),
        )
        .child(
            text(move || tr(store::lang(), label_key))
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

fn draw_palette3_bar(
    w: f32,
    h: f32,
    eff: &crate::engine::config::EffectConfig,
    active_slot: u8,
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

    p = p
        .fill_style(grad)
        .stroke_color(rgba_u8(255, 255, 255, 34))
        .line_width(1.0)
        .begin_path()
        .round_rect(
            bounds(point(px(pad), px(pad)), size(px(w - pad * 2.0), px(bar_h))),
            px(r),
        )
        .fill()
        .stroke();

    // Subtle top glass sheen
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

    for (idx, sx, col, used) in stops {
        let is_active = active_slot == idx;
        let dot_r = if is_active { 7.0 } else { 5.2 };
        let alpha = if used { 255 } else { 115 };
        p = p
            .fill_color(rgba_u8(11, 14, 20, 180))
            .begin_path()
            .arc(sx, cy, dot_r + 2.0, 0.0, TAU)
            .fill()
            .fill_color(rgba_u8(col.r, col.g, col.b, alpha))
            .stroke_color(if is_active {
                rgb(0xFFFFFF)
            } else {
                rgba_u8(241, 245, 249, 130)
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
                    .bg(rgb_u8(sr, sg, sb))
                    .border_2()
                    .border_color(move || {
                        if is_match() {
                            rgb(0xFFFFFF)
                        } else {
                            rgba_u8(255, 255, 255, 26)
                        }
                    })
                    .hover(|s| s.border_color(rgb(0xFFFFFF)))
                    .active(|s| s.opacity(0.8))
                    .tooltip(
                        tooltip()
                            .placement(Placement::Top)
                            .delay(250.0)
                            .px_2()
                            .py_1()
                            .rounded(px(6.0))
                            .bg(rgb(theme::BG_ELEVATED))
                            .border_1()
                            .border_color(rgb(theme::BORDER_DEFAULT))
                            .child(
                                text(move || i18n::swatch_name(store::lang(), idx))
                                    .text_xs()
                                    .text_color(rgb(theme::TEXT_PRIMARY)),
                            ),
                    )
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
// 4. Right Deck Card — Motion & Tuning + Contextual Reactive Controls
// ===========================================================================

fn motion_tuning_card() -> impl IntoElement {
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
                .child(status_badge(
                    move || {
                        i18n::effect_mode_label(store::lang(), store::current_effect().mode)
                            .to_string()
                    },
                    theme::ACCENT_CYAN,
                    theme::ACCENT_CYAN_DIM,
                )),
        )
        .child(
            view()
                .w_full()
                .gap_3p5()
                .child(labeled_slider(
                    move || tr(store::lang(), TextKey::LabelBrightness),
                    move || format!("{}%", store::current_effect().brightness),
                    0.0,
                    100.0,
                    1.0,
                    theme::ACCENT_CYAN,
                    move || store::current_effect().brightness as f64,
                    |v| {
                        store::mutate_active_effect(|e| {
                            e.brightness = v.round().clamp(0.0, 100.0) as u8;
                        });
                    },
                ))
                .child(labeled_slider(
                    move || tr(store::lang(), TextKey::LabelSpeed),
                    move || format!("{}%", store::current_effect().speed),
                    1.0,
                    100.0,
                    1.0,
                    theme::ACCENT_VIOLET,
                    move || store::current_effect().speed as f64,
                    |v| {
                        store::mutate_active_effect(|e| {
                            e.speed = v.round().clamp(1.0, 100.0) as u8;
                        });
                    },
                ))
                .child(labeled_slider(
                    move || tr(store::lang(), TextKey::LabelWaveScale),
                    move || format!("{}%", store::current_effect().scale),
                    20.0,
                    200.0,
                    5.0,
                    theme::ACCENT_CYAN,
                    move || store::current_effect().scale as f64,
                    |v| {
                        store::mutate_active_effect(|e| {
                            e.scale = v.round().clamp(20.0, 200.0) as u8;
                        });
                    },
                ))
                .child(labeled_slider(
                    move || tr(store::lang(), TextKey::LabelZonePhase),
                    move || format!("{}%", store::current_effect().zone_phase),
                    0.0,
                    100.0,
                    1.0,
                    theme::ACCENT_PINK,
                    move || store::current_effect().zone_phase as f64,
                    |v| {
                        store::mutate_active_effect(|e| {
                            e.zone_phase = v.round().clamp(0.0, 100.0) as u8;
                        });
                    },
                ))
                .child(labeled_slider(
                    move || tr(store::lang(), TextKey::LabelSmoothness),
                    move || format!("{}%", store::current_effect().smoothness),
                    0.0,
                    100.0,
                    1.0,
                    theme::ACCENT_EMERALD,
                    move || store::current_effect().smoothness as f64,
                    |v| {
                        store::mutate_active_effect(|e| {
                            e.smoothness = v.round().clamp(0.0, 100.0) as u8;
                        });
                    },
                )),
        )
        .child(view().w_full().h(px(1.0)).bg(rgb(theme::BORDER_SUBTLE)))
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

fn temperature_sync_panel() -> impl IntoElement {
    let source_pill = |src: TempSource, key: TextKey| {
        let selected = move || store::current_effect().temp_source == src;
        button()
            .on_press(move || {
                store::mutate_active_effect(|e| {
                    e.temp_source = src;
                });
            })
            .flex_1()
            .h(px(28.0))
            .px_2()
            .rounded(px(7.0))
            .cursor_pointer()
            .border_1()
            .border_color(move || {
                if selected() {
                    rgb(theme::ACCENT_CYAN)
                } else {
                    rgb(theme::BORDER_DEFAULT)
                }
            })
            .bg(move || {
                if selected() {
                    rgb(theme::ACCENT_CYAN_DIM)
                } else {
                    rgb(theme::BG_CARD)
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
        .w_full()
        .p_3()
        .rounded(px(10.0))
        .bg(rgb(theme::BG_SURFACE))
        .border_1()
        .border_color(rgb(theme::BORDER_DEFAULT))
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
                        .child(icons::svg_icon(ICON_THERMOMETER, 14.0, theme::ACCENT_AMBER))
                        .child(
                            text(move || tr(store::lang(), TextKey::LabelTempSource))
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(theme::TEXT_PRIMARY)),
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
                    .font_weight(FontWeight::SEMIBOLD)
                    .tabular_nums()
                    .text_color(rgb(theme::ACCENT_AMBER)),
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
            theme::ACCENT_CYAN,
            move || store::current_effect().cool_c as f64,
            |v| {
                let cool = v.round().clamp(20.0, 65.0) as u8;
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
            theme::ACCENT_DANGER,
            move || store::current_effect().hot_c as f64,
            |v| {
                let hot = v.round().clamp(45.0, 100.0) as u8;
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
        .bg(rgb(theme::BG_SURFACE))
        .border_1()
        .border_color(rgb(theme::BORDER_DEFAULT))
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
                        .child(icons::svg_icon(ICON_VOLUME, 14.0, theme::ACCENT_PINK))
                        .child(
                            text(move || tr(store::lang(), TextKey::LabelAudioSensitivity))
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(theme::TEXT_PRIMARY)),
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
                    .font_weight(FontWeight::SEMIBOLD)
                    .tabular_nums()
                    .text_color(rgb(theme::ACCENT_PINK)),
                ),
        )
        .child(labeled_slider(
            move || tr(store::lang(), TextKey::LabelAudioSensitivity),
            move || format!("{}%", store::current_effect().audio_sensitivity),
            20.0,
            200.0,
            5.0,
            theme::ACCENT_PINK,
            move || store::current_effect().audio_sensitivity as f64,
            |v| {
                store::mutate_active_effect(|e| {
                    e.audio_sensitivity = v.round().clamp(20.0, 200.0) as u8;
                });
            },
        ))
        .child(
            // Live animated segmented VU audio-level meter bar
            canvas(move || {
                let w = meter_w.get().max(120.0);
                let peak = store::state().with(|s| s.frame.get().audio_peak);
                let eff = store::current_effect();
                let level = (peak * (eff.audio_sensitivity as f32 / 100.0)).clamp(0.0, 1.0);
                draw_audio_level_bar(w, 16.0, level, &eff)
            })
            .w_full()
            .h(px(16.0))
            .on_layout(move |ev: &Bounds<Points>| {
                let w = ev.size.width.0;
                if w > 60.0 && (w - meter_w.get_untracked()).abs() > 1.0 {
                    meter_w.set(w);
                }
            }),
        )
}

fn draw_audio_level_bar(
    w: f32,
    h: f32,
    level: f32,
    eff: &crate::engine::config::EffectConfig,
) -> Painter {
    let mut p = Painter::new();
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
                .round_rect(bounds(point(px(x), px(0.5)), size(px(seg_w), px(h - 1.0))), px(3.0))
                .fill()
                .fill_color(rgb_u8(c.r, c.g, c.b))
                .begin_path()
                .round_rect(bounds(point(px(x), px(2.0)), size(px(seg_w), px(h - 4.0))), px(2.5))
                .fill();
        } else {
            p = p
                .fill_color(rgb(theme::BG_TRACK))
                .begin_path()
                .round_rect(bounds(point(px(x), px(3.0)), size(px(seg_w), px(h - 6.0))), px(2.0))
                .fill();
        }
    }

    p
}

// ===========================================================================
// 5. Slim Contextual Lighting Tip Strip (Never Reads `s.frame`!)
// ===========================================================================

fn contextual_tip_strip() -> impl IntoElement {
    view()
        .w_full()
        .px_3p5()
        .py_2p5()
        .rounded(px(10.0))
        .bg(rgb(theme::BG_SURFACE))
        .border_1()
        .border_color(rgb(theme::BORDER_SUBTLE))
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
                        .flex_shrink(0.0)
                        .child(icons::svg_icon(ICON_INFO, 14.0, theme::ACCENT_CYAN)),
                )
                .child(
                    text(move || {
                        let lang = store::lang();
                        let (cfg, tgt) =
                            store::state().with(|s| (s.config.get(), s.target.get()));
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
                    .text_color(rgb(theme::TEXT_SECONDARY)),
                ),
        )
        .child(
            button()
                .on_press(|| store::open_presets_guide())
                .cursor_pointer()
                .flex_shrink(0.0)
                .h(px(26.0))
                .px_2p5()
                .rounded(px(7.0))
                .bg(rgba(0x00000000))
                .border_1()
                .border_color(rgb(theme::BORDER_DEFAULT))
                .hover(|s| {
                    s.bg(rgb(theme::ACCENT_CYAN_DIM))
                        .border_color(rgb(theme::ACCENT_CYAN))
                })
                .active(|s| s.opacity(0.8))
                .flex_row()
                .items_center()
                .gap_1p5()
                .child(
                    text(move || tr(store::lang(), TextKey::StudioGuideLink))
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(theme::ACCENT_CYAN)),
                )
                .child(icons::svg_icon(ICON_ARROW_RIGHT, 12.0, theme::ACCENT_CYAN)),
        )
}
