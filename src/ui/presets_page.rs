//! Curated Presets Gallery page: Save Current bar, Vibe Tag filter pills, and a 3-column
//! aesthetic card grid with rich 3-stop smooth Direct2D gradient banners.

use std::f32::consts::TAU;

use nsh_base::{button, input};
use nsh_core::canvas::{CanvasGradient, Composite};
use nsh_core::prelude::*;

use crate::engine::config::{EffectMode, Preset};
use crate::engine::effects::sample_palette3;
use crate::i18n::{self, TextKey, tr};
use crate::store;
use crate::ui::icons::{self, ICON_CHECK, ICON_PLUS, ICON_TRASH};
use crate::ui::theme::{self, rgb_u8, rgba_u8};

/// Canonical vibe filter list `(filter_id, i18n_tag_label_key)`.
const VIBE_FILTERS: &[(&str, &str)] = &[
    ("all", "All"),
    ("cyberpunk", "Cyberpunk"),
    ("nordic", "Nordic"),
    ("cozy", "Cozy Desk"),
    ("vaporwave", "Vaporwave"),
    ("stealth", "Stealth"),
    ("nature", "Nature"),
    ("reactive", "Reactive"),
    ("minimal", "Minimal"),
    ("custom", "Custom"),
];

/// Main Presets Gallery page.
pub fn presets_page() -> impl IntoElement {
    let draft_name = signal(String::new());

    view()
        .w_full()
        .gap_4()
        .child(header_and_save_bar(draft_name))
        .child(vibe_filter_bar())
        .child(preset_cards_grid())
}

// ===========================================================================
// 1. Page Header + Inline `+ Save Current` Bar
// ===========================================================================

fn header_and_save_bar(draft_name: Signal<String>) -> impl IntoElement {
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
        .child(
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
                ),
        )
}

// ===========================================================================
// 2. Vibe Tag Filter Pills
// ===========================================================================

fn vibe_filter_bar() -> impl IntoElement {
    view()
        .w_full()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap_1p5()
        .children(VIBE_FILTERS.iter().copied().map(|(filter_id, tag_label)| {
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
                        rgb(theme::ACCENT_CYAN)
                    } else {
                        rgb(theme::BORDER_SUBTLE)
                    }
                })
                .bg(move || {
                    if selected() {
                        rgb(theme::ACCENT_CYAN_DIM)
                    } else {
                        rgb(theme::BG_CARD)
                    }
                })
                .hover(move |s| {
                    if selected() {
                        s.bg(rgb(0x14354F))
                    } else {
                        s.bg(rgb(theme::BG_HOVER))
                            .border_color(rgb(theme::BORDER_DEFAULT))
                    }
                })
                .items_center()
                .justify_center()
                .child(
                    text(move || i18n::vibe_tag_label(store::lang(), tag_label))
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
        }))
}

// ===========================================================================
// 3. 3-Column Aesthetic Preset Card Grid
// ===========================================================================

fn preset_matches_filter(preset: &Preset, filter: &str) -> bool {
    let f = filter.trim();
    if f.is_empty() || f.eq_ignore_ascii_case("all") {
        return true;
    }
    if f.eq_ignore_ascii_case("custom") {
        return !preset.is_builtin()
            || preset
                .vibe_tags
                .iter()
                .any(|t| t.eq_ignore_ascii_case("custom"));
    }
    preset.vibe_tags.iter().any(|tag| {
        let t = tag.trim();
        t.eq_ignore_ascii_case(f)
            || (f.eq_ignore_ascii_case("cozy")
                && (t.eq_ignore_ascii_case("cozy desk")
                    || t.eq_ignore_ascii_case("cozy-desk")
                    || t.eq_ignore_ascii_case("cozy_desk")))
    })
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
    view().w_full().gap_3p5().child(each(
        filtered_preset_rows,
        |row| {
            row.iter()
                .map(|p| p.id.as_str())
                .collect::<Vec<_>>()
                .join("|")
        },
        |row_sig, _| {
            let row = row_sig.get_untracked();
            let pad_slots = 3usize.saturating_sub(row.len());
            view()
                .w_full()
                .flex_row()
                .items_stretch()
                .gap_3p5()
                .children(row.into_iter().map(preset_card))
                .children((0..pad_slots).map(|_| view().flex_1().min_w(px(0.0))))
        },
    ))
}

fn preset_card(preset: Preset) -> impl IntoElement {
    let id_apply = preset.id.clone();
    let id_active = preset.id.clone();
    let id_title = preset.id.clone();
    let id_delete = preset.id.clone();
    let fallback_name = preset.name.clone();
    let is_custom = !preset.is_builtin();
    let eff = preset.global_effect.clone();
    let eff_for_canvas = eff.clone();
    let mode = eff.mode;
    let tags = preset.vibe_tags.clone();
    let banner_w = signal(280.0_f32);

    let is_active = computed(move || {
        store::state()
            .with(|s| s.config.get().active_preset_id.as_deref() == Some(id_active.as_str()))
    });

    view()
        .flex_1()
        .min_w(px(0.0))
        .rounded(px(14.0))
        .bg(rgb(theme::BG_CARD))
        .border_1()
        .border_color(move || {
            if is_active.get() {
                rgb(theme::ACCENT_CYAN)
            } else {
                rgb(theme::BORDER_SUBTLE)
            }
        })
        .overflow_hidden()
        .flex_col()
        .justify_between()
        .child(
            // Clickable Banner + Title + Swatch Info
            button()
                .on_press(move || store::apply_preset(&id_apply))
                .w_full()
                .cursor_pointer()
                .hover(|s| s.bg(rgb(theme::BG_SURFACE)))
                .active(|s| s.opacity(0.88))
                .flex_col()
                .child(
                    // Rich 3-Stop Smooth Gradient Canvas Banner with floating mode/active overlays
                    view()
                        .w_full()
                        .h(px(88.0))
                        .relative()
                        .child(
                            canvas(move || {
                                let w = banner_w.get().max(160.0);
                                draw_preset_banner(w, 88.0, &eff_for_canvas)
                            })
                            .w_full()
                            .h(px(88.0))
                            .on_layout(move |ev: &Bounds<Points>| {
                                let w = ev.size.width.0;
                                if w > 80.0 && (w - banner_w.get_untracked()).abs() > 1.0 {
                                    banner_w.set(w);
                                }
                            }),
                        )
                        .child(
                            // Floating Top Overlay Row (Mode Pill left, Active Checkmark Pill right)
                            view()
                                .absolute()
                                .left(px(0.0))
                                .right(px(0.0))
                                .top(px(0.0))
                                .p_2p5()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .pointer_events(PointerEvents::None)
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
                                .child(when(move || is_active.get(), || {
                                    view()
                                        .px_2()
                                        .py_0p5()
                                        .rounded_full()
                                        .bg(rgba_u8(16, 40, 59, 230))
                                        .border_1()
                                        .border_color(rgb(theme::ACCENT_CYAN))
                                        .flex_row()
                                        .items_center()
                                        .gap_1()
                                        .child(icons::svg_icon(ICON_CHECK, 11.0, theme::ACCENT_CYAN))
                                        .child(
                                            text(move || tr(store::lang(), TextKey::BadgeActive))
                                                .text_xs()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(rgb(theme::ACCENT_CYAN)),
                                        )
                                })),
                        ),
                )
                .child(
                    // Card Title & 3-Stop Swatch Dots
                    view()
                        .w_full()
                        .px_3p5()
                        .pt_3()
                        .pb_2()
                        .gap_1p5()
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
                        ),
                ),
        )
        .child(
            // Card Footer: Vibe Tag Pills + Delete Button for Custom Presets (isolated from Apply click!)
            view()
                .w_full()
                .px_3p5()
                .pb_3()
                .pt_1()
                .flex_row()
                .items_center()
                .justify_between()
                .gap_2()
                .child(
                    view()
                        .flex_1()
                        .min_w(px(0.0))
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .gap_1()
                        .children(tags.into_iter().take(3).map(|tag| {
                            view()
                                .px_2()
                                .py_0p5()
                                .rounded_full()
                                .bg(rgb(theme::BG_SURFACE))
                                .border_1()
                                .border_color(rgb(theme::BORDER_SUBTLE))
                                .child(
                                    text(move || i18n::vibe_tag_label(store::lang(), &tag))
                                        .text_xs()
                                        .text_color(rgb(theme::TEXT_MUTED)),
                                )
                        })),
                )
                .child(when(
                    move || is_custom,
                    move || {
                        let del_id = id_delete.clone();
                        button()
                            .on_press(move || store::delete_preset(&del_id))
                            .cursor_pointer()
                            .size(px(26.0))
                            .rounded(px(7.0))
                            .bg(rgb(theme::BG_SURFACE))
                            .border_1()
                            .border_color(rgb(theme::BORDER_SUBTLE))
                            .hover(|s| {
                                s.bg(rgb(theme::ACCENT_DANGER_DIM))
                                    .border_color(rgb(theme::ACCENT_DANGER))
                            })
                            .items_center()
                            .justify_center()
                            .child(icons::svg_icon(ICON_TRASH, 13.0, theme::ACCENT_DANGER))
                    },
                )),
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

/// Renders a lush 3-stop smooth gradient artwork banner reflecting the preset's exact palette
/// and lighting character.
fn draw_preset_banner(w: f32, h: f32, eff: &crate::engine::config::EffectConfig) -> Painter {
    let mut p = Painter::new();
    let smooth = eff.smoothness as f32 / 100.0;

    // 1. Diagonal 3-stop silk mesh base gradient
    let mut base = CanvasGradient::linear(point(px(0.0), px(0.0)), point(px(w), px(h * 0.92)));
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
        _ => {
            for s in 0..=12 {
                let u = s as f32 / 12.0;
                let c = sample_palette3(eff.primary, eff.secondary, eff.tertiary, u, smooth);
                base = base.add_color_stop(percentage(u), rgb_u8(c.r, c.g, c.b));
            }
        }
    }
    p = p.fill_style(base).fill_rect(0.0, 0.0, w, h);

    // 2. Soft overlapping studio light orbs (additive blend) for rich depth
    let orb1 = CanvasGradient::radial(
        point(px(w * 0.22), px(h * 0.30)),
        px(4.0),
        point(px(w * 0.22), px(h * 0.30)),
        px(w * 0.48),
    )
    .add_color_stop(
        percentage(0.0),
        rgba_u8(eff.primary.r, eff.primary.g, eff.primary.b, 118),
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
        rgba_u8(eff.secondary.r, eff.secondary.g, eff.secondary.b, 108),
    )
    .add_color_stop(
        percentage(1.0),
        rgba_u8(eff.secondary.r, eff.secondary.g, eff.secondary.b, 0),
    );

    p = p
        .save()
        .composite(Composite::Lighter)
        .fill_style(orb1)
        .fill_rect(0.0, 0.0, w, h)
        .fill_style(orb2)
        .fill_rect(0.0, 0.0, w, h)
        .restore();

    // 3. Subtle effect-character accent geometry (stars for Starlight, comet streak for Comet)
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
        .add_color_stop(percentage(0.72), rgba_u8(255, 255, 255, 90))
        .add_color_stop(percentage(1.0), rgba_u8(255, 255, 255, 210));
        p = p
            .save()
            .composite(Composite::Lighter)
            .stroke_style(streak)
            .line_width(3.0)
            .begin_path()
            .move_to(w * 0.15, h * 0.62)
            .line_to(w * 0.85, h * 0.38)
            .stroke()
            .restore();
    }

    // 4. Soft dark bottom vignette so the banner flows cleanly into the obsidian card surface
    let vignette = CanvasGradient::linear(point(px(0.0), px(h * 0.45)), point(px(0.0), px(h)))
        .add_color_stop(percentage(0.0), rgba_u8(19, 24, 35, 0))
        .add_color_stop(percentage(1.0), rgba_u8(19, 24, 35, 225));
    p = p.fill_style(vignette).fill_rect(0.0, h * 0.45, w, h * 0.55);

    p
}
