//! Studio-grade collapsible Direct2D hardware lighting visualizer for Aura Studio v2.
//!
//! - Dynamically renders ANY discovered controller topology (`CaseFan`, `LedStrip`, `AioPump`,
//!   `Motherboard`, `Ram`, `Gpu`, `Custom`) with smooth optical bloom, aerodynamic 7-blade swept
//!   curved turbines, continuous interpolated ARGB diffuser rings, infinity-mirror AIO blocks,
//!   sculpted triple-fan GPUs, and frosted silicone neon tubes.
//! - Collapses cleanly via `nsh_base::collapsible()` into a sleek 44pt ambient light ribbon bar,
//!   halting continuous 30 FPS canvas redraws for 0% idle GPU overhead.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use nsh_base::{button, collapsible};
use nsh_core::canvas::{CanvasGradient, CanvasTextAlign, CanvasTextBaseline, LineCap};
use nsh_core::prelude::*;

use crate::engine::LiveFrameSnapshot;
use crate::engine::config::{AppConfig, EffectMode, ZoneConfig, ZoneKind};
use crate::engine::effects::sample_palette3;
use crate::i18n::{self, ResolvedLang, TextKey, tr};
use crate::store::{self, EditTarget};
use crate::ui::icons::{self, ICON_CHEVRON_DOWN, ICON_CHEVRON_UP};
use crate::ui::theme::{self, rgb_u8, rgba_u8};

const STAGE_H: f32 = 264.0;
const RIBBON_H: f32 = 12.0;

/// Top-level collapsible Live Chassis Preview card mounted at the top of Lighting Studio.
pub fn collapsible_preview_card() -> impl IntoElement {
    let stage_w = signal(840.0_f32);
    let ribbon_w = signal(220.0_f32);

    collapsible()
        .open(move || !store::preview_collapsed())
        .reveal(true)
        .w_full()
        .rounded(px(14.0))
        .bg(rgb(0x0B0F18))
        .border_1()
        .border_color(rgb(theme::BORDER_SUBTLE))
        .overflow_hidden()
        .child(preview_header_bar(ribbon_w))
        .content(
            view()
                .w_full()
                .border_t_1()
                .border_color(rgb(theme::BORDER_SUBTLE))
                .child(
                    canvas(move || {
                        let w = stage_w.get().max(460.0);
                        let lang = store::lang();
                        let (cfg, frame, tgt) = store::state().with(|s| {
                            (s.config.get(), s.frame.get(), s.target.get())
                        });
                        draw_studio_stage(w, STAGE_H, lang, &cfg, &frame, &tgt)
                    })
                    .w_full()
                    .h(px(STAGE_H))
                    .on_layout(move |ev: &Bounds<Points>| {
                        let w = ev.size.width.0;
                        if w > 120.0 && (w - stage_w.get_untracked()).abs() > 1.0 {
                            stage_w.set(w);
                        }
                    }),
                ),
        )
}

/// Sleek 44pt header bar that transforms into an ambient gradient ribbon summary when collapsed.
fn preview_header_bar(ribbon_w: Signal<f32>) -> impl IntoElement {
    let collapsed = store::preview_collapsed;

    view()
        .w_full()
        .h(px(44.0))
        .px_4()
        .flex_row()
        .items_center()
        .justify_between()
        .gap_3()
        .child(
            // Left: Live indicator dot + Preview title + active mode pill
            view()
                .flex_row()
                .items_center()
                .gap_2p5()
                .flex_shrink(0.0)
                .child(view().size(px(8.0)).rounded_full().bg(move || {
                    let cfg = store::state().with(|s| s.config.get());
                    if !cfg.master_power {
                        rgb(theme::TEXT_MUTED)
                    } else {
                        let c = store::current_effect().primary;
                        rgb_u8(c.r, c.g, c.b)
                    }
                }))
                .child(
                    text(move || tr(store::lang(), TextKey::PreviewTitle))
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(theme::TEXT_PRIMARY)),
                )
                .child(
                    view()
                        .px_2()
                        .py_0p5()
                        .rounded_full()
                        .bg(rgb(theme::BG_SURFACE))
                        .border_1()
                        .border_color(rgb(theme::BORDER_SUBTLE))
                        .child(
                            text(move || {
                                let lang = store::lang();
                                let cfg = store::state().with(|s| s.config.get());
                                if !cfg.master_power {
                                    tr(lang, TextKey::PreviewLightsOff)
                                } else if cfg.sync_all {
                                    i18n::effect_mode_label(lang, cfg.global_effect.mode)
                                } else {
                                    tr(lang, TextKey::PreviewPerZoneMode)
                                }
                            })
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(theme::TEXT_SECONDARY)),
                        ),
                ),
        )
        .child(
            // Center: Slim live multi-stop ambient ribbon + zero-GPU hint when collapsed
            when(collapsed, move || {
                view()
                    .flex_1()
                    .min_w(px(80.0))
                    .max_w(px(380.0))
                    .flex_row()
                    .items_center()
                    .gap_3()
                    .child(
                        canvas(move || {
                            let w = ribbon_w.get().max(80.0);
                            let cfg = store::state().with(|s| s.config.get());
                            draw_collapsed_ambient_ribbon(w, RIBBON_H, &cfg)
                        })
                        .flex_1()
                        .h(px(RIBBON_H))
                        .on_layout(move |ev: &Bounds<Points>| {
                            let w = ev.size.width.0;
                            if w > 40.0 && (w - ribbon_w.get_untracked()).abs() > 1.0 {
                                ribbon_w.set(w);
                            }
                        }),
                    )
                    .child(
                        text(move || tr(store::lang(), TextKey::PreviewCollapsedHint))
                            .text_xs()
                            .text_color(rgb(theme::TEXT_MUTED)),
                    )
            }),
        )
        .child(
            // Right: Expand/Collapse toggle pill
            view()
                .flex_row()
                .items_center()
                .gap_2()
                .flex_shrink(0.0)
                .child(
                    button()
                        .on_press(|| store::toggle_preview_collapsed())
                        .cursor_pointer()
                        .h(px(26.0))
                        .px_2p5()
                        .rounded(px(7.0))
                        .bg(rgb(theme::BG_SURFACE))
                        .border_1()
                        .border_color(rgb(theme::BORDER_DEFAULT))
                        .hover(|s| {
                            s.bg(rgb(theme::BG_HOVER))
                                .border_color(rgb(theme::BORDER_STRONG))
                        })
                        .active(|s| s.opacity(0.8))
                        .flex_row()
                        .items_center()
                        .gap_1()
                        .child(
                            text(move || {
                                let lang = store::lang();
                                if collapsed() {
                                    tr(lang, TextKey::PreviewExpand)
                                } else {
                                    tr(lang, TextKey::PreviewCollapse)
                                }
                            })
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(theme::TEXT_PRIMARY)),
                        )
                        .child(
                            when(collapsed, || {
                                icons::svg_icon(ICON_CHEVRON_DOWN, 13.0, theme::TEXT_SECONDARY)
                            })
                            .otherwise(|| {
                                icons::svg_icon(ICON_CHEVRON_UP, 13.0, theme::TEXT_SECONDARY)
                            }),
                        ),
                ),
        )
}

/// Renders the smooth pill-shaped ambient light ribbon inside the collapsed 44pt header bar.
/// Reads only `AppConfig` (NOT the 30 FPS frame signal) so collapsed preview uses 0% idle GPU.
fn draw_collapsed_ambient_ribbon(w: f32, h: f32, cfg: &AppConfig) -> Painter {
    let mut p = Painter::new();
    let r = h * 0.5;

    // Frosted dark diffuser housing
    p = p
        .fill_color(rgb(0x111725))
        .stroke_color(rgba_u8(148, 163, 184, 34))
        .line_width(1.0)
        .begin_path()
        .round_rect(bounds(point(px(0.5), px(0.5)), size(px(w - 1.0), px(h - 1.0))), px(r))
        .fill()
        .stroke();

    if !cfg.master_power || cfg.global_effect.mode == EffectMode::Off {
        return p;
    }

    let eff = &cfg.global_effect;
    let bright = (eff.brightness as f32 / 100.0).clamp(0.12, 1.0);
    let mut grad = CanvasGradient::linear(point(px(2.0), px(0.0)), point(px(w - 2.0), px(0.0)));

    match eff.mode {
        EffectMode::RainbowWave | EffectMode::ColorCycle => {
            let stops: &[(f32, [u8; 3])] = &[
                (0.00, [0, 229, 255]),
                (0.22, [59, 130, 246]),
                (0.45, [139, 92, 246]),
                (0.68, [236, 72, 153]),
                (0.86, [255, 107, 26]),
                (1.00, [0, 229, 255]),
            ];
            for &(pos, [cr, cg, cb]) in stops {
                grad = grad.add_color_stop(
                    percentage(pos),
                    rgba_u8(
                        (cr as f32 * bright) as u8,
                        (cg as f32 * bright) as u8,
                        (cb as f32 * bright) as u8,
                        235,
                    ),
                );
            }
        }
        EffectMode::Static => {
            let c = eff.primary.scale(bright);
            grad = grad
                .add_color_stop(percentage(0.0), rgba_u8(c.r, c.g, c.b, 175))
                .add_color_stop(percentage(0.5), rgba_u8(c.r, c.g, c.b, 245))
                .add_color_stop(percentage(1.0), rgba_u8(c.r, c.g, c.b, 175));
        }
        _ => {
            let smooth = eff.smoothness as f32 / 100.0;
            for step in 0..=8 {
                let u = step as f32 / 8.0;
                let c = sample_palette3(eff.primary, eff.secondary, eff.tertiary, u, smooth)
                    .scale(bright);
                grad = grad.add_color_stop(percentage(u), rgba_u8(c.r, c.g, c.b, 240));
            }
        }
    }

    p = p
        .fill_style(grad)
        .begin_path()
        .round_rect(
            bounds(point(px(2.0), px(2.0)), size(px((w - 4.0).max(2.0)), px(h - 4.0))),
            px((h - 4.0) * 0.5),
        )
        .fill();

    // Subtle glossy glass top highlight
    p = p
        .fill_color(rgba_u8(255, 255, 255, 42))
        .begin_path()
        .round_rect(
            bounds(point(px(6.0), px(2.4)), size(px((w - 12.0).max(2.0)), px(2.2))),
            px(1.1),
        )
        .fill();

    p
}

// ===========================================================================
// Expanded Studio-Grade Hardware Stage Renderer
// ===========================================================================

fn draw_studio_stage(
    w: f32,
    h: f32,
    lang: ResolvedLang,
    cfg: &AppConfig,
    frame: &LiveFrameSnapshot,
    target: &EditTarget,
) -> Painter {
    let mut p = Painter::new();

    // 1. Dark glass studio backdrop with subtle radial spotlight vignette
    let bg_grad = CanvasGradient::radial(
        point(px(w * 0.5), px(h * 0.42)),
        px(20.0),
        point(px(w * 0.5), px(h * 0.5)),
        px(w.max(h) * 0.72),
    )
    .add_color_stop(percentage(0.0), rgb(0x101726))
    .add_color_stop(percentage(0.62), rgb(0x090D15))
    .add_color_stop(percentage(1.0), rgb(0x06090F));

    p = p.fill_style(bg_grad).fill_rect(0.0, 0.0, w, h);

    // 2. Ambient master wash across the chassis floor reflecting combined live LED color
    if cfg.master_power {
        let master_avg = overall_average_rgb(cfg, frame);
        let luma = (master_avg[0] as u16 + master_avg[1] as u16 + master_avg[2] as u16) / 3;
        if luma > 6 {
            let wash = CanvasGradient::radial(
                point(px(w * 0.5), px(h * 0.92)),
                px(10.0),
                point(px(w * 0.5), px(h * 0.85)),
                px(w * 0.58),
            )
            .add_color_stop(
                percentage(0.0),
                rgba_u8(master_avg[0], master_avg[1], master_avg[2], 32),
            )
            .add_color_stop(
                percentage(0.65),
                rgba_u8(master_avg[0], master_avg[1], master_avg[2], 10),
            )
            .add_color_stop(
                percentage(1.0),
                rgba_u8(master_avg[0], master_avg[1], master_avg[2], 0),
            );
            p = p.fill_style(wash).fill_rect(0.0, 0.0, w, h);
        }
    }

    // Delicate inner top glass specular hairline
    p = p
        .fill_color(rgba_u8(255, 255, 255, 14))
        .fill_rect(0.0, 0.0, w, 1.0);

    // 4. Universal dynamic multi-zone layout
    let zones = &cfg.zones;
    if zones.is_empty() {
        p = p
            .font("500 12px Segoe UI")
            .fill_color(rgb(theme::TEXT_MUTED))
            .text_align(CanvasTextAlign::Center)
            .text_baseline(CanvasTextBaseline::Middle)
            .fill_text(tr(lang, TextKey::StatusDisconnected), w * 0.5, h * 0.5);
        return p;
    }

    // Prioritize enabled zones cleanly; if user disabled some, still show enabled zones generously
    // and only render disabled zones if all zones are disabled or <= 3 total zones.
    let visible_indices: Vec<usize> = {
        let enabled: Vec<usize> = zones
            .iter()
            .enumerate()
            .filter(|(_, z)| z.enabled)
            .map(|(i, _)| i)
            .collect();
        if enabled.is_empty() {
            (0..zones.len()).collect()
        } else {
            enabled
        }
    };

    let pad_x = 16.0;
    let pad_y = 14.0;
    let gap = 12.0;
    let bay_h = h - pad_y * 2.0;
    let avail_w = (w - pad_x * 2.0 - gap * (visible_indices.len().saturating_sub(1) as f32))
        .max(200.0);

    let weights: Vec<f32> = visible_indices
        .iter()
        .map(|&idx| zone_visual_weight(&zones[idx]))
        .collect();
    let total_weight: f32 = weights.iter().sum::<f32>().max(1.0);

    let blade_angle = if cfg.master_power {
        frame.anim_time * 1.15
    } else {
        0.0
    };

    let mut cursor_x = pad_x;
    for (slot_i, &z_idx) in visible_indices.iter().enumerate() {
        let zone = &zones[z_idx];
        let bay_w = (avail_w * (weights[slot_i] / total_weight)).max(110.0);
        let selected = match target {
            EditTarget::Global => true,
            EditTarget::Zone(id) => id == &zone.id,
        };
        let active = cfg.master_power && zone.enabled;
        let empty_slice: &[[u8; 3]] = &[];
        let leds = frame
            .zone_leds
            .get(z_idx)
            .map(|v| v.as_slice())
            .unwrap_or(empty_slice);

        p = draw_zone_glass_bay(
            p,
            cursor_x,
            pad_y,
            bay_w,
            bay_h,
            zone,
            leds,
            selected,
            active,
            lang,
        );

        let inner_x = cursor_x + 12.0;
        let inner_y = pad_y + 30.0;
        let inner_w = (bay_w - 24.0).max(60.0);
        let inner_h = (bay_h - 40.0).max(60.0);

        p = match zone.kind {
            ZoneKind::CaseFan => draw_case_fan_zone(
                p,
                inner_x,
                inner_y,
                inner_w,
                inner_h,
                zone,
                leds,
                blade_angle,
                active,
            ),
            ZoneKind::AioPump => draw_aio_pump_zone(
                p,
                inner_x,
                inner_y,
                inner_w,
                inner_h,
                leds,
                frame.anim_time,
                active,
            ),
            ZoneKind::LedStrip => {
                draw_led_strip_zone(p, inner_x, inner_y, inner_w, inner_h, leds, active)
            }
            ZoneKind::Motherboard => {
                draw_motherboard_zone(p, inner_x, inner_y, inner_w, inner_h, leds, active)
            }
            ZoneKind::Ram => draw_ram_zone(p, inner_x, inner_y, inner_w, inner_h, leds, active),
            ZoneKind::Gpu => {
                draw_gpu_zone(p, inner_x, inner_y, inner_w, inner_h, leds, blade_angle, active)
            }
            ZoneKind::Custom => {
                draw_custom_zone(p, inner_x, inner_y, inner_w, inner_h, leds, active)
            }
        };

        cursor_x += bay_w + gap;
    }

    p
}

fn zone_visual_weight(z: &ZoneConfig) -> f32 {
    match z.kind {
        ZoneKind::CaseFan => {
            let units = z.device_count.clamp(1, 6) as f32;
            1.15 + (units - 1.0) * 0.62
        }
        ZoneKind::AioPump => 1.35,
        ZoneKind::LedStrip => 1.65,
        ZoneKind::Motherboard => 1.55,
        ZoneKind::Ram => 1.45,
        ZoneKind::Gpu => 1.70,
        ZoneKind::Custom => 1.4,
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_zone_glass_bay(
    mut p: Painter,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    zone: &ZoneConfig,
    leds: &[[u8; 3]],
    selected: bool,
    active: bool,
    lang: ResolvedLang,
) -> Painter {
    let avg = if active { average_rgb(leds) } else { [0, 0, 0] };
    let luma = (avg[0] as u16 + avg[1] as u16 + avg[2] as u16) / 3;

    // Subtle frosted dark glass card
    let fill = CanvasGradient::linear(point(px(x), px(y)), point(px(x), px(y + h)))
        .add_color_stop(percentage(0.0), rgba_u8(20, 27, 41, 172))
        .add_color_stop(percentage(1.0), rgba_u8(12, 16, 25, 195));

    let border = if selected && active {
        rgba_u8(56, 189, 248, 86)
    } else if selected {
        rgba_u8(148, 163, 184, 52)
    } else {
        rgba_u8(148, 163, 184, 22)
    };

    p = p
        .fill_style(fill)
        .stroke_color(border)
        .line_width(1.0)
        .begin_path()
        .round_rect(bounds(point(px(x), px(y)), size(px(w), px(h))), px(11.0))
        .fill()
        .stroke();

    // Subtle localized top rim reflection colored by the zone's live LED glow
    if active && luma > 8 {
        let rim = CanvasGradient::linear(point(px(x + 12.0), px(y)), point(px(x + w - 12.0), px(y)))
            .add_color_stop(percentage(0.0), rgba_u8(avg[0], avg[1], avg[2], 0))
            .add_color_stop(percentage(0.5), rgba_u8(avg[0], avg[1], avg[2], 125))
            .add_color_stop(percentage(1.0), rgba_u8(avg[0], avg[1], avg[2], 0));
        p = p
            .fill_style(rim)
            .fill_rect(x + 12.0, y + 0.5, (w - 24.0).max(4.0), 1.5);
    }

    // Live indicator dot + Zone title
    let dot_col = if active && luma > 6 {
        rgb_u8(avg[0], avg[1], avg[2])
    } else {
        rgb(0x334155)
    };
    p = p
        .fill_color(dot_col)
        .begin_path()
        .arc(x + 14.0, y + 15.0, 3.2, 0.0, TAU)
        .fill();

    p = p
        .font("600 11px Segoe UI")
        .fill_color(if selected {
            rgb(0xE2E8F0)
        } else {
            rgb(0x94A3B8)
        })
        .text_align(CanvasTextAlign::Left)
        .text_baseline(CanvasTextBaseline::Middle)
        .fill_text(&zone.name, x + 23.0, y + 15.0);

    // Show compact right-aligned badge ONLY when zone is disabled (keep enabled bays clean)
    if !zone.enabled {
        p = p
            .font("500 10px Segoe UI")
            .fill_color(rgb(theme::TEXT_MUTED))
            .text_align(CanvasTextAlign::Right)
            .text_baseline(CanvasTextBaseline::Middle)
            .fill_text(tr(lang, TextKey::PreviewDisabledTag), x + w - 12.0, y + 15.0);
    }

    p
}

// ---------------------------------------------------------------------------
// 1. Studio CaseFan Renderer (Swept 7-Blade Curved Turbine + Bloom Diffuser Ring)
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
fn draw_case_fan_zone(
    mut p: Painter,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    zone: &ZoneConfig,
    leds: &[[u8; 3]],
    blade_angle: f32,
    active: bool,
) -> Painter {
    let count = zone.device_count.clamp(1, 6) as usize;
    let centers_and_r = layout_fan_positions(x, y, w, h, count);

    for (i, (cx, cy, r)) in centers_and_r.into_iter().enumerate() {
        // When units are daisy-chained (non-parallel), slice the LED strip per fan;
        // when on a parallel ARGB splitter/hub, all fans share the full zone LED array.
        let fan_leds: &[[u8; 3]] = if !zone.parallel_units && count > 1 && leds.len() >= count {
            let chunk = leds.len() / count;
            let start = i * chunk;
            let end = if i + 1 == count { leds.len() } else { start + chunk };
            &leds[start..end]
        } else {
            leds
        };

        p = draw_studio_fan(
            p,
            cx,
            cy,
            r,
            fan_leds,
            blade_angle + (i as f32) * 0.42,
            active,
        );
    }

    p
}

fn layout_fan_positions(x: f32, y: f32, w: f32, h: f32, count: usize) -> Vec<(f32, f32, f32)> {
    let mut out = Vec::with_capacity(count);
    match count {
        1 => {
            let r = (w.min(h) * 0.42).clamp(28.0, 72.0);
            out.push((x + w * 0.5, y + h * 0.5, r));
        }
        2 => {
            if w >= h * 1.1 {
                let cell_w = w * 0.5;
                let r = (cell_w.min(h) * 0.41).clamp(24.0, 62.0);
                out.push((x + cell_w * 0.5, y + h * 0.5, r));
                out.push((x + cell_w * 1.5, y + h * 0.5, r));
            } else {
                let cell_h = h * 0.5;
                let r = (w.min(cell_h) * 0.41).clamp(22.0, 48.0);
                out.push((x + w * 0.5, y + cell_h * 0.5, r));
                out.push((x + w * 0.5, y + cell_h * 1.5, r));
            }
        }
        3 => {
            let cell_w = w / 3.0;
            let r = (cell_w.min(h) * 0.42).clamp(24.0, 58.0);
            for i in 0..3 {
                out.push((x + cell_w * (i as f32 + 0.5), y + h * 0.5, r));
            }
        }
        4 => {
            let cell_w = w * 0.5;
            let cell_h = h * 0.5;
            let r = (cell_w.min(cell_h) * 0.41).clamp(22.0, 46.0);
            for row in 0..2 {
                for col in 0..2 {
                    out.push((
                        x + cell_w * (col as f32 + 0.5),
                        y + cell_h * (row as f32 + 0.5),
                        r,
                    ));
                }
            }
        }
        _ => {
            // 5 fans (3 top + 2 centered bottom) or 6 fans (3 top + 3 bottom)
            let top_n = 3usize;
            let bot_n = count - top_n;
            let cell_w = w / 3.0;
            let cell_h = h * 0.5;
            let r = (cell_w.min(cell_h) * 0.42).clamp(22.0, 45.0);
            for col in 0..top_n {
                out.push((x + cell_w * (col as f32 + 0.5), y + cell_h * 0.5, r));
            }
            let bot_span = cell_w * (bot_n as f32);
            let bot_start = x + (w - bot_span) * 0.5;
            for col in 0..bot_n {
                out.push((bot_start + cell_w * (col as f32 + 0.5), y + cell_h * 1.5, r));
            }
        }
    }
    out
}

fn draw_studio_fan(
    mut p: Painter,
    cx: f32,
    cy: f32,
    radius: f32,
    leds: &[[u8; 3]],
    blade_angle: f32,
    active: bool,
) -> Painter {
    let avg = if active { average_rgb(leds) } else { [0, 0, 0] };
    let avg_luma = (avg[0] as u16 + avg[1] as u16 + avg[2] as u16) / 3;

    // 1. Multi-layered soft ambient optical halo behind the fan housing (pure SourceOver)
    if active && avg_luma > 6 {
        let outer_glow_r = radius * 1.52;
        let outer_halo = CanvasGradient::radial(
            point(px(cx), px(cy)),
            px(radius * 0.28),
            point(px(cx), px(cy)),
            px(outer_glow_r),
        )
        .add_color_stop(percentage(0.0), rgba_u8(avg[0], avg[1], avg[2], 74))
        .add_color_stop(percentage(0.55), rgba_u8(avg[0], avg[1], avg[2], 28))
        .add_color_stop(percentage(1.0), rgba_u8(avg[0], avg[1], avg[2], 0));

        p = p
            .fill_style(outer_halo)
            .begin_path()
            .arc(cx, cy, outer_glow_r, 0.0, TAU)
            .fill();
    }

    // 2. Sculpted circular anodized housing bezel (replaces v1 boxy square frame!)
    let bezel_r = radius * 1.02;
    let bezel_grad = CanvasGradient::linear(
        point(px(cx - bezel_r), px(cy - bezel_r)),
        point(px(cx + bezel_r), px(cy + bezel_r)),
    )
    .add_color_stop(percentage(0.0), rgb(0x1B2334))
    .add_color_stop(percentage(0.45), rgb(0x101521))
    .add_color_stop(percentage(1.0), rgb(0x0A0E16));

    p = p
        .fill_style(bezel_grad)
        .stroke_color(rgba_u8(148, 163, 184, 38))
        .line_width(1.1)
        .begin_path()
        .arc(cx, cy, bezel_r, 0.0, TAU)
        .fill()
        .stroke();

    // Subtle top-left metallic bevel specular highlight
    p = p
        .stroke_color(rgba_u8(255, 255, 255, 26))
        .line_width(1.0)
        .begin_path()
        .arc(cx, cy, bezel_r - 0.8, -PI * 0.85, -PI * 0.18)
        .stroke();

    // 3. Recessed dark air-tunnel cavity with radial depth vignette
    let ring_r = radius * 0.87;
    let cavity_r = ring_r - (radius * 0.045);
    let cavity_grad = CanvasGradient::radial(
        point(px(cx), px(cy)),
        px(radius * 0.15),
        point(px(cx), px(cy)),
        px(cavity_r),
    )
    .add_color_stop(percentage(0.0), rgb(0x0D121D))
    .add_color_stop(percentage(0.75), rgb(0x070A10))
    .add_color_stop(percentage(1.0), rgb(0x04060A));

    p = p
        .fill_style(cavity_grad)
        .begin_path()
        .arc(cx, cy, cavity_r, 0.0, TAU)
        .fill();

    // 4. 7 Aerodynamic swept curved turbine blades (filled Bezier airfoils catching local LED glow)
    let blade_count = 7usize;
    let hub_r = radius * 0.27;
    let root_r = hub_r * 0.94;
    let tip_r = cavity_r - 1.6;

    for b in 0..blade_count {
        let a = blade_angle + (b as f32 / blade_count as f32) * TAU;
        // Sample the local LED color right outside this blade's outer sweep
        let local_frac = ((a + 0.40 + FRAC_PI_2).rem_euclid(TAU)) / TAU;
        let local_rgb = if active {
            sample_led_ring(leds, local_frac)
        } else {
            [0, 0, 0]
        };
        let local_luma =
            (local_rgb[0] as u16 + local_rgb[1] as u16 + local_rgb[2] as u16) / 3;

        let p0x = cx + root_r * (a - 0.14).cos();
        let p0y = cy + root_r * (a - 0.14).sin();

        let c1_r = root_r + (tip_r - root_r) * 0.38;
        let c1x = cx + c1_r * (a + 0.03).cos();
        let c1y = cy + c1_r * (a + 0.03).sin();

        let c2_r = root_r + (tip_r - root_r) * 0.78;
        let c2x = cx + c2_r * (a + 0.24).cos();
        let c2y = cy + c2_r * (a + 0.24).sin();

        let p1x = cx + tip_r * (a + 0.36).cos();
        let p1y = cy + tip_r * (a + 0.36).sin();

        let ct_r = tip_r * 1.02;
        let ctx = cx + ct_r * (a + 0.51).cos();
        let cty = cy + ct_r * (a + 0.51).sin();

        let p2x = cx + (tip_r * 0.96) * (a + 0.64).cos();
        let p2y = cy + (tip_r * 0.96) * (a + 0.64).sin();

        let cr_r = root_r + (tip_r - root_r) * 0.44;
        let crx = cx + cr_r * (a + 0.36).cos();
        let cry = cy + cr_r * (a + 0.36).sin();

        let p3x = cx + root_r * (a + 0.20).cos();
        let p3y = cy + root_r * (a + 0.20).sin();

        // Frosted polycarbonate blade gradient: dark metallic root -> softly glowing LED-lit tip
        let (root_col, tip_col, spec_col) = if active && local_luma > 8 {
            (
                rgba_u8(
                    24 + (local_rgb[0] / 7),
                    30 + (local_rgb[1] / 7),
                    42 + (local_rgb[2] / 7),
                    220,
                ),
                rgba_u8(
                    44 + ((local_rgb[0] as u16 * 52) / 100).min(210) as u8,
                    50 + ((local_rgb[1] as u16 * 52) / 100).min(205) as u8,
                    66 + ((local_rgb[2] as u16 * 52) / 100).min(189) as u8,
                    200,
                ),
                rgba_u8(
                    local_rgb[0].saturating_add(90),
                    local_rgb[1].saturating_add(90),
                    local_rgb[2].saturating_add(90),
                    75,
                ),
            )
        } else {
            (
                rgba_u8(20, 26, 38, 225),
                rgba_u8(34, 42, 58, 195),
                rgba_u8(148, 163, 184, 34),
            )
        };

        let blade_grad =
            CanvasGradient::linear(point(px(p0x), px(p0y)), point(px(p1x), px(p1y)))
                .add_color_stop(percentage(0.0), root_col)
                .add_color_stop(percentage(1.0), tip_col);

        p = p
            .fill_style(blade_grad)
            .begin_path()
            .move_to(p0x, p0y)
            .bezier_curve_to(
                point(px(c1x), px(c1y)),
                point(px(c2x), px(c2y)),
                point(px(p1x), px(p1y)),
            )
            .quadratic_curve_to(point(px(ctx), px(cty)), point(px(p2x), px(p2y)))
            .quadratic_curve_to(point(px(crx), px(cry)), point(px(p3x), px(p3y)))
            .close_path()
            .fill();

        // Crisp aerodynamic leading-edge specular highlight
        p = p
            .stroke_color(spec_col)
            .line_width(0.9)
            .line_cap(LineCap::Round)
            .begin_path()
            .move_to(p0x, p0y)
            .bezier_curve_to(
                point(px(c1x), px(c1y)),
                point(px(c2x), px(c2y)),
                point(px(p1x), px(p1y)),
            )
            .stroke();
    }

    // 5. Continuous luminous ARGB diffuser ring (64 smoothly interpolated micro-segments + bloom)
    let ring_w = (radius * 0.088).clamp(2.8, 5.8);
    p = p
        .stroke_color(rgb(0x161D2B))
        .line_width(ring_w * 1.15)
        .begin_path()
        .arc(cx, cy, ring_r, 0.0, TAU)
        .stroke();

    if active && !leds.is_empty() {
        if is_uniform_leds(leds) {
            let [r, g, b] = leds[0];
            if (r as u16 + g as u16 + b as u16) > 6 {
                p = p
                    .stroke_color(rgba_u8(r, g, b, 52))
                    .line_width(ring_w * 2.35)
                    .begin_path()
                    .arc(cx, cy, ring_r, 0.0, TAU)
                    .stroke()
                    .stroke_color(rgba_u8(r, g, b, 240))
                    .line_width(ring_w)
                    .begin_path()
                    .arc(cx, cy, ring_r, 0.0, TAU)
                    .stroke()
                    .stroke_color(rgba_u8(
                        r.saturating_add(75),
                        g.saturating_add(75),
                        b.saturating_add(75),
                        160,
                    ))
                    .line_width((ring_w * 0.34).max(1.2))
                    .begin_path()
                    .arc(cx, cy, ring_r, 0.0, TAU)
                    .stroke();
            }
        } else {
            // Fast-path SourceOver segmented diffuser ring (24 segments — zero offscreen D2D effects!)
            let segs = 24usize;
            let seg_sweep = TAU / segs as f32;
            let overlap = 0.04;

            p = p.line_cap(LineCap::Butt);
            // Pass A: Soft outer optical bloom
            for i in 0..segs {
                let frac = (i as f32 + 0.5) / segs as f32;
                let [r, g, b] = sample_led_ring(leds, frac);
                if (r as u16 + g as u16 + b as u16) <= 10 {
                    continue;
                }
                let a0 = -FRAC_PI_2 + i as f32 * seg_sweep;
                let a1 = a0 + seg_sweep + overlap;
                p = p
                    .stroke_color(rgba_u8(r, g, b, 48))
                    .line_width(ring_w * 2.3)
                    .begin_path()
                    .arc(cx, cy, ring_r, a0, a1)
                    .stroke();
            }

            // Pass B: Crisp saturated frosted diffuser ring + hot bright core
            for i in 0..segs {
                let frac = (i as f32 + 0.5) / segs as f32;
                let [r, g, b] = sample_led_ring(leds, frac);
                let luma = r as u16 + g as u16 + b as u16;
                if luma <= 6 {
                    continue;
                }
                let a0 = -FRAC_PI_2 + i as f32 * seg_sweep;
                let a1 = a0 + seg_sweep + overlap;
                p = p
                    .stroke_color(rgba_u8(r, g, b, 240))
                    .line_width(ring_w)
                    .begin_path()
                    .arc(cx, cy, ring_r, a0, a1)
                    .stroke();
                if luma > 48 {
                    p = p
                        .stroke_color(rgba_u8(
                            r.saturating_add(80),
                            g.saturating_add(80),
                            b.saturating_add(80),
                            145,
                        ))
                        .line_width((ring_w * 0.34).max(1.1))
                        .begin_path()
                        .arc(cx, cy, ring_r, a0, a1)
                        .stroke();
                }
            }
        }
    }

    // 6. Brushed dark-metal center motor hub with luminous inner accent ring
    let hub_grad = CanvasGradient::radial(
        point(px(cx - hub_r * 0.25), px(cy - hub_r * 0.25)),
        px(1.0),
        point(px(cx), px(cy)),
        px(hub_r),
    )
    .add_color_stop(percentage(0.0), rgb(0x273247))
    .add_color_stop(percentage(0.55), rgb(0x141B29))
    .add_color_stop(percentage(1.0), rgb(0x0B0F18));

    p = p
        .fill_style(hub_grad)
        .stroke_color(rgba_u8(148, 163, 184, 55))
        .line_width(1.0)
        .begin_path()
        .arc(cx, cy, hub_r, 0.0, TAU)
        .fill()
        .stroke();

    // Inner luminous hub accent ring
    let accent_ring_col = if active && avg_luma > 8 {
        rgba_u8(
            avg[0].saturating_add(30),
            avg[1].saturating_add(30),
            avg[2].saturating_add(30),
            210,
        )
    } else {
        rgba_u8(71, 85, 105, 110)
    };
    p = p
        .stroke_color(accent_ring_col)
        .line_width((radius * 0.036).clamp(1.2, 2.2))
        .begin_path()
        .arc(cx, cy, hub_r * 0.62, 0.0, TAU)
        .stroke();

    // Tiny specular gleam dot on the dark center hub
    p = p
        .fill_color(rgba_u8(255, 255, 255, 28))
        .begin_path()
        .arc(cx - hub_r * 0.26, cy - hub_r * 0.26, (hub_r * 0.16).max(1.2), 0.0, TAU)
        .fill();

    p
}

// ---------------------------------------------------------------------------
// 2. Studio AIO Pump Infinity-Mirror Waterblock Renderer
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
fn draw_aio_pump_zone(
    mut p: Painter,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    leds: &[[u8; 3]],
    anim_time: f32,
    active: bool,
) -> Painter {
    let cx = x + w * 0.48;
    let cy = y + h * 0.5;
    let radius = (w.min(h) * 0.41).clamp(32.0, 68.0);
    let avg = if active { average_rgb(leds) } else { [0, 0, 0] };
    let avg_luma = (avg[0] as u16 + avg[1] as u16 + avg[2] as u16) / 3;

    // 1. Braided dual coolant tubes curving cleanly out to the right
    let tube_w = (radius * 0.16).clamp(5.0, 9.0);
    for &dy in &[-radius * 0.32, radius * 0.32] {
        let sx = cx + radius * 0.88;
        let sy = cy + dy;
        let ex = (x + w - 4.0).max(sx + 18.0);
        let ey = sy + dy * 0.35;
        p = p
            .stroke_color(rgb(0x161D2B))
            .line_width(tube_w)
            .line_cap(LineCap::Round)
            .begin_path()
            .move_to(sx, sy)
            .quadratic_curve_to(
                point(px((sx + ex) * 0.5), px(sy)),
                point(px(ex), px(ey)),
            )
            .stroke()
            .stroke_color(rgba_u8(148, 163, 184, 34))
            .line_width(1.2)
            .begin_path()
            .move_to(sx, sy - tube_w * 0.25)
            .quadratic_curve_to(
                point(px((sx + ex) * 0.5), px(sy - tube_w * 0.25)),
                point(px(ex), px(ey - tube_w * 0.25)),
            )
            .stroke();
    }

    // 2. Soft radial ambient glow behind pump cap
    if active && avg_luma > 6 {
        let halo_r = radius * 1.50;
        let halo = CanvasGradient::radial(
            point(px(cx), px(cy)),
            px(radius * 0.2),
            point(px(cx), px(cy)),
            px(halo_r),
        )
        .add_color_stop(percentage(0.0), rgba_u8(avg[0], avg[1], avg[2], 82))
        .add_color_stop(percentage(0.6), rgba_u8(avg[0], avg[1], avg[2], 26))
        .add_color_stop(percentage(1.0), rgba_u8(avg[0], avg[1], avg[2], 0));
        p = p
            .fill_style(halo)
            .begin_path()
            .arc(cx, cy, halo_r, 0.0, TAU)
            .fill();
    }

    // 3. Matte-obsidian cylindrical pump body + glossy mirror well
    let body_grad = CanvasGradient::linear(
        point(px(cx - radius), px(cy - radius)),
        point(px(cx + radius), px(cy + radius)),
    )
    .add_color_stop(percentage(0.0), rgb(0x212A3E))
    .add_color_stop(percentage(0.5), rgb(0x111724))
    .add_color_stop(percentage(1.0), rgb(0x090D16));

    p = p
        .fill_style(body_grad)
        .stroke_color(rgba_u8(148, 163, 184, 52))
        .line_width(1.3)
        .begin_path()
        .arc(cx, cy, radius, 0.0, TAU)
        .fill()
        .stroke();

    // Deep glossy infinity mirror cavity
    p = p
        .fill_color(rgb(0x04060B))
        .begin_path()
        .arc(cx, cy, radius * 0.88, 0.0, TAU)
        .fill();

    // 4. Four concentric infinity-mirror ARGB rings stepping into depth
    let depth_rings: &[(f32, f32, u8, f32)] = &[
        (0.82, 3.4, 238, 0.00),
        (0.64, 2.5, 160, 0.14),
        (0.48, 1.9, 102, 0.28),
        (0.34, 1.4, 62, 0.42),
    ];

    if active && !leds.is_empty() {
        let segs = 24usize;
        let seg_sweep = TAU / segs as f32;
        for &(r_scale, lw, alpha, phase_shift) in depth_rings {
            let rr = radius * r_scale;
            for i in 0..segs {
                let frac = ((i as f32 + 0.5) / segs as f32 + phase_shift).rem_euclid(1.0);
                let [r, g, b] = sample_led_ring(leds, frac);
                if (r as u16 + g as u16 + b as u16) <= 8 {
                    continue;
                }
                let a0 = -FRAC_PI_2 + i as f32 * seg_sweep;
                let a1 = a0 + seg_sweep + 0.04;
                p = p
                    .stroke_color(rgba_u8(r, g, b, alpha))
                    .line_width(lw)
                    .begin_path()
                    .arc(cx, cy, rr, a0, a1)
                    .stroke();
            }
        }
    } else {
        for &(r_scale, lw, _, _) in depth_rings {
            p = p
                .stroke_color(rgba_u8(51, 65, 85, 58))
                .line_width(lw * 0.7)
                .begin_path()
                .arc(cx, cy, radius * r_scale, 0.0, TAU)
                .stroke();
        }
    }

    // 5. Center glowing Aura diamond glyph inside the mirror core
    let glyph_r = radius * 0.17;
    let pulse = if active {
        0.82 + 0.18 * (anim_time * 2.2).sin()
    } else {
        0.3
    };
    let core_col = if active && avg_luma > 8 {
        rgba_u8(
            avg[0].saturating_add(55),
            avg[1].saturating_add(55),
            avg[2].saturating_add(55),
            (225.0 * pulse) as u8,
        )
    } else {
        rgba_u8(71, 85, 105, 120)
    };
    p = p
        .stroke_color(core_col)
        .line_width(1.6)
        .begin_path()
        .move_to(cx, cy - glyph_r)
        .line_to(cx + glyph_r * 0.82, cy)
        .line_to(cx, cy + glyph_r)
        .line_to(cx - glyph_r * 0.82, cy)
        .close_path()
        .stroke();

    // 6. Glossy glass specular arc across top-left of infinity lens
    let gloss = CanvasGradient::linear(
        point(px(cx - radius * 0.65), px(cy - radius * 0.65)),
        point(px(cx + radius * 0.2), px(cy + radius * 0.2)),
    )
    .add_color_stop(percentage(0.0), rgba_u8(255, 255, 255, 38))
    .add_color_stop(percentage(0.55), rgba_u8(255, 255, 255, 8))
    .add_color_stop(percentage(1.0), rgba_u8(255, 255, 255, 0));

    p = p
        .fill_style(gloss)
        .begin_path()
        .arc(cx, cy, radius * 0.84, -PI * 0.92, -PI * 0.10)
        .close_path()
        .fill();

    p
}

// ---------------------------------------------------------------------------
// 3. Studio Frosted Silicone LED Strip Renderer (Wall Wash + Continuous Neon Tube)
// ---------------------------------------------------------------------------

fn draw_led_strip_zone(
    mut p: Painter,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    leds: &[[u8; 3]],
    active: bool,
) -> Painter {
    let strip_x = x + 10.0;
    let strip_w = (w - 20.0).max(40.0);
    let cy = y + h * 0.5;
    let tube_h = (h * 0.14).clamp(14.0, 22.0);
    let tube_y = cy - tube_h * 0.5;

    // 1. Soft multi-point ambient wall-wash glow radiating vertically from the diffuser tube
    if active && !leds.is_empty() {
        let glow_pts = 5usize;
        let bloom_r = (h * 0.44).clamp(36.0, 74.0);
        for i in 0..glow_pts {
            let frac = (i as f32 + 0.5) / glow_pts as f32;
            let [r, g, b] = sample_led_linear(leds, frac);
            if (r as u16 + g as u16 + b as u16) <= 10 {
                continue;
            }
            let gx = strip_x + strip_w * frac;
            let halo = CanvasGradient::radial(
                point(px(gx), px(cy)),
                px(4.0),
                point(px(gx), px(cy)),
                px(bloom_r),
            )
            .add_color_stop(percentage(0.0), rgba_u8(r, g, b, 58))
            .add_color_stop(percentage(0.55), rgba_u8(r, g, b, 18))
            .add_color_stop(percentage(1.0), rgba_u8(r, g, b, 0));
            p = p
                .fill_style(halo)
                .begin_path()
                .arc(gx, cy, bloom_r, 0.0, TAU)
                .fill();
        }
    }

    // 2. Dark anodized aluminum diffuser channel housing + end caps
    p = p
        .fill_color(rgb(0x111724))
        .stroke_color(rgba_u8(148, 163, 184, 46))
        .line_width(1.1)
        .begin_path()
        .round_rect(
            bounds(
                point(px(strip_x - 3.0), px(tube_y - 3.0)),
                size(px(strip_w + 6.0), px(tube_h + 6.0)),
            ),
            px((tube_h + 6.0) * 0.5),
        )
        .fill()
        .stroke();

    // 3. Continuous multi-stop luminous silicone diffuser gradient
    if active && !leds.is_empty() {
        let stops = 16usize;
        let mut grad = CanvasGradient::linear(
            point(px(strip_x), px(cy)),
            point(px(strip_x + strip_w), px(cy)),
        );
        let mut core_grad = CanvasGradient::linear(
            point(px(strip_x), px(cy)),
            point(px(strip_x + strip_w), px(cy)),
        );
        for s in 0..=stops {
            let u = s as f32 / stops as f32;
            let [r, g, b] = sample_led_linear(leds, u);
            grad = grad.add_color_stop(percentage(u), rgba_u8(r, g, b, 245));
            core_grad = core_grad.add_color_stop(
                percentage(u),
                rgba_u8(
                    r.saturating_add(95),
                    g.saturating_add(95),
                    b.saturating_add(95),
                    190,
                ),
            );
        }

        p = p
            .fill_style(grad)
            .begin_path()
            .round_rect(
                bounds(point(px(strip_x), px(tube_y)), size(px(strip_w), px(tube_h))),
                px(tube_h * 0.5),
            )
            .fill();

        // Luminous hot inner core filament
        let core_h = (tube_h * 0.34).max(3.5);
        p = p
            .fill_style(core_grad)
            .begin_path()
            .round_rect(
                bounds(
                    point(px(strip_x + 4.0), px(cy - core_h * 0.5)),
                    size(px((strip_w - 8.0).max(4.0)), px(core_h)),
                ),
                px(core_h * 0.5),
            )
            .fill();
    } else {
        p = p
            .fill_color(rgb(0x171F30))
            .begin_path()
            .round_rect(
                bounds(point(px(strip_x), px(tube_y)), size(px(strip_w), px(tube_h))),
                px(tube_h * 0.5),
            )
            .fill();
    }

    // Subtle metallic diffuser end collars
    let cap_w = 8.0;
    for &cap_x in &[strip_x - 3.0, strip_x + strip_w - cap_w + 3.0] {
        p = p
            .fill_color(rgb(0x232E44))
            .begin_path()
            .round_rect(
                bounds(point(px(cap_x), px(tube_y - 2.0)), size(px(cap_w), px(tube_h + 4.0))),
                px(3.0),
            )
            .fill();
    }

    p
}

// ---------------------------------------------------------------------------
// 4. Studio Motherboard Aura Accent Renderer
// ---------------------------------------------------------------------------

fn draw_motherboard_zone(
    mut p: Painter,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    leds: &[[u8; 3]],
    active: bool,
) -> Painter {
    let board_w = (w * 0.86).clamp(86.0, 220.0);
    let board_h = (h * 0.84).clamp(90.0, 170.0);
    let bx = x + (w - board_w) * 0.5;
    let by = y + (h - board_h) * 0.5;
    let avg = if active { average_rgb(leds) } else { [0, 0, 0] };
    let avg_luma = (avg[0] as u16 + avg[1] as u16 + avg[2] as u16) / 3;

    // Ambient PCB edge halo
    if active && avg_luma > 8 {
        let glow = CanvasGradient::radial(
            point(px(bx + board_w * 0.5), px(by + board_h * 0.5)),
            px(10.0),
            point(px(bx + board_w * 0.5), px(by + board_h * 0.5)),
            px(board_w.max(board_h) * 0.72),
        )
        .add_color_stop(percentage(0.0), rgba_u8(avg[0], avg[1], avg[2], 58))
        .add_color_stop(percentage(1.0), rgba_u8(avg[0], avg[1], avg[2], 0));
        p = p.fill_style(glow).fill_rect(x, y, w, h);
    }

    // Matte-obsidian PCB silhouette
    p = p
        .fill_color(rgb(0x0F1420))
        .stroke_color(rgba_u8(148, 163, 184, 42))
        .line_width(1.1)
        .begin_path()
        .round_rect(
            bounds(point(px(bx), px(by)), size(px(board_w), px(board_h))),
            px(8.0),
        )
        .fill()
        .stroke();

    // Brushed VRM I/O armor shroud (left column) & chipset armor (bottom-right)
    let io_w = board_w * 0.24;
    let io_h = board_h * 0.58;
    p = p
        .fill_color(rgb(0x182133))
        .stroke_color(rgba_u8(148, 163, 184, 30))
        .line_width(1.0)
        .begin_path()
        .round_rect(
            bounds(point(px(bx + 8.0), px(by + 10.0)), size(px(io_w), px(io_h))),
            px(4.0),
        )
        .fill()
        .stroke();

    // CPU socket geometric frame
    let sock_s = (board_w * 0.24).min(board_h * 0.32);
    let sock_x = bx + io_w + 18.0;
    let sock_y = by + 18.0;
    p = p
        .fill_color(rgb(0x141B29))
        .stroke_color(rgba_u8(148, 163, 184, 28))
        .line_width(1.0)
        .begin_path()
        .round_rect(
            bounds(point(px(sock_x), px(sock_y)), size(px(sock_s), px(sock_s))),
            px(4.0),
        )
        .fill()
        .stroke();

    // Glowing I/O armor vertical accent bar + bottom Aura light strip
    let c0 = if active { sample_led_linear(leds, 0.15) } else { [34, 42, 58] };
    let c1 = if active { sample_led_linear(leds, 0.50) } else { [34, 42, 58] };
    let c2 = if active { sample_led_linear(leds, 0.85) } else { [34, 42, 58] };

    let io_grad = CanvasGradient::linear(
        point(px(bx + 14.0), px(by + 16.0)),
        point(px(bx + 14.0), px(by + io_h + 2.0)),
    )
    .add_color_stop(percentage(0.0), rgb_u8(c0[0], c0[1], c0[2]))
    .add_color_stop(percentage(0.5), rgb_u8(c1[0], c1[1], c1[2]))
    .add_color_stop(percentage(1.0), rgb_u8(c2[0], c2[1], c2[2]));

    p = p
        .fill_style(io_grad)
        .begin_path()
        .round_rect(
            bounds(
                point(px(bx + 13.0), px(by + 16.0)),
                size(px(4.5), px(io_h - 12.0)),
            ),
            px(2.2),
        )
        .fill();

    // Bottom architectural edge diffuser bar
    let bar_grad = CanvasGradient::linear(
        point(px(bx + 12.0), px(by + board_h - 14.0)),
        point(px(bx + board_w - 12.0), px(by + board_h - 14.0)),
    )
    .add_color_stop(percentage(0.0), rgb_u8(c0[0], c0[1], c0[2]))
    .add_color_stop(percentage(0.5), rgb_u8(c1[0], c1[1], c1[2]))
    .add_color_stop(percentage(1.0), rgb_u8(c2[0], c2[1], c2[2]));

    p = p
        .fill_style(bar_grad)
        .begin_path()
        .round_rect(
            bounds(
                point(px(bx + 12.0), px(by + board_h - 15.0)),
                size(px(board_w - 24.0), px(5.0)),
            ),
            px(2.5),
        )
        .fill();

    // Glowing chipset badge emblem (bottom-right armor)
    let chip_x = bx + board_w - 28.0;
    let chip_y = by + board_h - 38.0;
    p = p
        .fill_color(rgb_u8(c1[0], c1[1], c1[2]))
        .begin_path()
        .move_to(chip_x, chip_y - 7.0)
        .line_to(chip_x + 7.0, chip_y)
        .line_to(chip_x, chip_y + 7.0)
        .line_to(chip_x - 7.0, chip_y)
        .close_path()
        .fill();

    p
}

// ---------------------------------------------------------------------------
// 5. Studio Vertical DIMM RAM Heatspreader Array Renderer
// ---------------------------------------------------------------------------

fn draw_ram_zone(
    mut p: Painter,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    leds: &[[u8; 3]],
    active: bool,
) -> Painter {
    let sticks = 4usize;
    let stick_h = (h * 0.82).clamp(76.0, 156.0);
    let stick_w = ((w * 0.56) / sticks as f32).clamp(14.0, 22.0);
    let gap = (stick_w * 0.65).clamp(8.0, 16.0);
    let total_w = stick_w * sticks as f32 + gap * (sticks - 1) as f32;
    let start_x = x + (w - total_w) * 0.5;
    let top_y = y + (h - stick_h) * 0.5;

    let avg = if active { average_rgb(leds) } else { [0, 0, 0] };
    let avg_luma = (avg[0] as u16 + avg[1] as u16 + avg[2] as u16) / 3;

    if active && avg_luma > 8 {
        let halo = CanvasGradient::radial(
            point(px(x + w * 0.5), px(y + h * 0.5)),
            px(8.0),
            point(px(x + w * 0.5), px(y + h * 0.5)),
            px(total_w.max(stick_h) * 0.72),
        )
        .add_color_stop(percentage(0.0), rgba_u8(avg[0], avg[1], avg[2], 68))
        .add_color_stop(percentage(1.0), rgba_u8(avg[0], avg[1], avg[2], 0));
        p = p.fill_style(halo).fill_rect(x, y, w, h);
    }

    for s in 0..sticks {
        let sx = start_x + (s as f32) * (stick_w + gap);

        // Dark brushed-aluminum heatspreader body
        p = p
            .fill_color(rgb(0x141B29))
            .stroke_color(rgba_u8(148, 163, 184, 44))
            .line_width(1.0)
            .begin_path()
            .round_rect(
                bounds(point(px(sx), px(top_y)), size(px(stick_w), px(stick_h))),
                px(4.5),
            )
            .fill()
            .stroke();

        // Frosted vertical ARGB top light-bar down the center of each DIMM stick
        let bar_w = (stick_w * 0.44).clamp(5.0, 9.0);
        let bx = sx + (stick_w - bar_w) * 0.5;
        let by = top_y + 6.0;
        let bh = stick_h - 12.0;

        if active && !leds.is_empty() {
            let mut grad = CanvasGradient::linear(point(px(bx), px(by)), point(px(bx), px(by + bh)));
            for step in 0..=8 {
                let u = step as f32 / 8.0;
                // Slight lateral wave offset across the 4 DIMM sticks
                let shifted = (u + (s as f32) * 0.08).rem_euclid(1.0);
                let [r, g, b] = sample_led_linear(leds, shifted);
                grad = grad.add_color_stop(percentage(u), rgba_u8(r, g, b, 245));
            }
            p = p
                .fill_style(grad)
                .begin_path()
                .round_rect(
                    bounds(point(px(bx), px(by)), size(px(bar_w), px(bh))),
                    px(bar_w * 0.5),
                )
                .fill();
        } else {
            p = p
                .fill_color(rgb(0x1E2738))
                .begin_path()
                .round_rect(
                    bounds(point(px(bx), px(by)), size(px(bar_w), px(bh))),
                    px(bar_w * 0.5),
                )
                .fill();
        }
    }

    p
}

// ---------------------------------------------------------------------------
// 6. Studio Triple-Fan GPU Shroud Renderer (Ultra-Fast SourceOver, Zero Beziers)
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
fn draw_gpu_zone(
    mut p: Painter,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    leds: &[[u8; 3]],
    blade_angle: f32,
    active: bool,
) -> Painter {
    let card_w = (w * 0.90).clamp(112.0, 260.0);
    let max_card_h = (h * 0.66).min(106.0).max(54.0);
    let card_h = (card_w * 0.44).clamp(54.0, max_card_h);

    let cx = x + w * 0.5;
    let cy = y + h * 0.50;
    let gx = cx - card_w * 0.5 + 2.0;
    let gy = cy - card_h * 0.5 - 2.0;

    let avg = if active { average_rgb(leds) } else { [0, 0, 0] };
    let avg_luma = (avg[0] as u16 + avg[1] as u16 + avg[2] as u16) / 3;
    let lit = active && avg_luma > 6;

    let c_left = if lit {
        sample_led_linear(leds, 0.12)
    } else {
        [0, 0, 0]
    };
    let c_mid = if lit {
        sample_led_linear(leds, 0.50)
    } else {
        [0, 0, 0]
    };
    let c_right = if lit {
        sample_led_linear(leds, 0.88)
    } else {
        [0, 0, 0]
    };

    // 1. Subtle radial ambient underglow (pure SourceOver, skipped when off/dark)
    if lit {
        let glow = CanvasGradient::radial(
            point(px(cx), px(cy)),
            px(10.0),
            point(px(cx), px(cy)),
            px(card_w * 0.62),
        )
        .add_color_stop(percentage(0.0), rgba_u8(avg[0], avg[1], avg[2], 62))
        .add_color_stop(percentage(0.60), rgba_u8(avg[0], avg[1], avg[2], 18))
        .add_color_stop(percentage(1.0), rgba_u8(avg[0], avg[1], avg[2], 0));
        p = p.fill_style(glow).fill_rect(x, y, w, h);
    }

    // 2. Left brushed-steel I/O mounting bracket flange
    let flange_w = 5.0;
    p = p
        .fill_color(rgb(0x283244))
        .stroke_color(rgba_u8(148, 163, 184, 62))
        .line_width(1.0)
        .begin_path()
        .round_rect(
            bounds(
                point(px(gx - flange_w + 1.0), px(gy - 4.0)),
                size(px(flange_w), px(card_h + 12.0)),
            ),
            px(2.0),
        )
        .fill()
        .stroke();

    // 3. Bottom PCIe x16 connector tongue + gold-finger contact strip
    let pcie_x = gx + card_w * 0.14;
    let pcie_w = card_w * 0.44;
    let pcie_y = gy + card_h - 1.0;
    let pcie_h = 6.5;
    p = p
        .fill_color(rgb(0x161E2C))
        .stroke_color(rgba_u8(148, 163, 184, 34))
        .line_width(0.8)
        .begin_path()
        .round_rect(
            bounds(point(px(pcie_x), px(pcie_y)), size(px(pcie_w), px(pcie_h))),
            px(1.5),
        )
        .fill()
        .stroke()
        .fill_color(rgba_u8(217, 170, 72, 185))
        .fill_rect(pcie_x + 3.0, pcie_y + pcie_h - 2.6, (pcie_w - 6.0).max(8.0), 1.8);

    // 4. Sculpted dark anodized GPU shroud with beveled metallic gradient
    let shroud_grad = CanvasGradient::linear(
        point(px(gx), px(gy)),
        point(px(gx + card_w), px(gy + card_h)),
    )
    .add_color_stop(percentage(0.0), rgb(0x202A3D))
    .add_color_stop(percentage(0.45), rgb(0x121826))
    .add_color_stop(percentage(1.0), rgb(0x0B0F18));

    p = p
        .fill_style(shroud_grad)
        .stroke_color(rgba_u8(148, 163, 184, 58))
        .line_width(1.1)
        .begin_path()
        .round_rect(
            bounds(point(px(gx), px(gy)), size(px(card_w), px(card_h))),
            px(7.0),
        )
        .fill()
        .stroke();

    // 5. Recessed dark triple-fan well cavity
    let well_x = gx + 7.0;
    let well_y = gy + card_h * 0.28;
    let well_w = (card_w - 14.0).max(60.0);
    let well_h = (card_h * 0.64).max(26.0);
    p = p
        .fill_color(rgb(0x090D16))
        .stroke_color(rgba_u8(148, 163, 184, 24))
        .line_width(0.9)
        .begin_path()
        .round_rect(
            bounds(point(px(well_x), px(well_y)), size(px(well_w), px(well_h))),
            px(5.0),
        )
        .fill()
        .stroke();

    // 6. Three compact axial fans (batched 5-spoke rotating impellers — zero Bezier curves!)
    let cell_w = well_w / 3.0;
    let fan_r = (cell_w * 0.43).min(well_h * 0.45).clamp(8.0, 26.0);
    let fan_cy = well_y + well_h * 0.50;
    let hub_r = (fan_r * 0.30).max(3.2);
    let spoke_in = hub_r * 0.86;
    let spoke_out = (fan_r - 1.8).max(spoke_in + 2.0);
    let spoke_col = if lit {
        rgba_u8(
            48 + (avg[0] / 4),
            56 + (avg[1] / 4),
            72 + (avg[2] / 4),
            195,
        )
    } else {
        rgba_u8(51, 65, 85, 165)
    };
    let spoke_lw = (fan_r * 0.14).clamp(1.5, 2.8);

    for i in 0..3usize {
        let fan_cx = well_x + cell_w * (i as f32 + 0.5);

        // Circular dark fan cavity
        p = p
            .fill_color(rgb(0x05080F))
            .stroke_color(rgba_u8(148, 163, 184, 34))
            .line_width(0.9)
            .begin_path()
            .arc(fan_cx, fan_cy, fan_r, 0.0, TAU)
            .fill()
            .stroke();

        // Single batched 5-spoke rotating impeller stroke (matched to case-fan rotation speed)
        let a0 = blade_angle + (i as f32) * 0.55;
        let mut sp = p
            .stroke_color(spoke_col)
            .line_width(spoke_lw)
            .line_cap(LineCap::Round)
            .begin_path();
        for s in 0..5usize {
            let a = a0 + (s as f32) * (TAU / 5.0);
            let x0 = fan_cx + spoke_in * a.cos();
            let y0 = fan_cy + spoke_in * a.sin();
            let a_tip = a + 0.30;
            let x1 = fan_cx + spoke_out * a_tip.cos();
            let y1 = fan_cy + spoke_out * a_tip.sin();
            sp = sp.move_to(x0, y0).line_to(x1, y1);
        }
        p = sp.stroke();

        // Center hub cap
        p = p
            .fill_color(rgb(0x1B2436))
            .stroke_color(rgba_u8(148, 163, 184, 52))
            .line_width(0.9)
            .begin_path()
            .arc(fan_cx, fan_cy, hub_r, 0.0, TAU)
            .fill()
            .stroke();
    }

    // 7. Top Edge RGB Diffuser Strip (SourceOver halo + crisp diffuser bar + hot inner core)
    let strip_x = gx + 10.0;
    let strip_w = (card_w - 20.0).max(24.0);
    let strip_y = gy + 2.6;
    let strip_h = 4.0;

    if lit {
        let halo_grad = CanvasGradient::linear(
            point(px(strip_x), px(strip_y)),
            point(px(strip_x + strip_w), px(strip_y)),
        )
        .add_color_stop(percentage(0.0), rgba_u8(c_left[0], c_left[1], c_left[2], 62))
        .add_color_stop(percentage(0.5), rgba_u8(c_mid[0], c_mid[1], c_mid[2], 74))
        .add_color_stop(percentage(1.0), rgba_u8(c_right[0], c_right[1], c_right[2], 62));

        let bar_grad = CanvasGradient::linear(
            point(px(strip_x), px(strip_y)),
            point(px(strip_x + strip_w), px(strip_y)),
        )
        .add_color_stop(percentage(0.0), rgba_u8(c_left[0], c_left[1], c_left[2], 245))
        .add_color_stop(percentage(0.5), rgba_u8(c_mid[0], c_mid[1], c_mid[2], 248))
        .add_color_stop(percentage(1.0), rgba_u8(c_right[0], c_right[1], c_right[2], 245));

        p = p
            .fill_style(halo_grad)
            .begin_path()
            .round_rect(
                bounds(
                    point(px(strip_x - 3.0), px(strip_y - 2.4)),
                    size(px(strip_w + 6.0), px(strip_h + 4.8)),
                ),
                px(4.5),
            )
            .fill()
            .fill_style(bar_grad)
            .begin_path()
            .round_rect(
                bounds(point(px(strip_x), px(strip_y)), size(px(strip_w), px(strip_h))),
                px(strip_h * 0.5),
            )
            .fill()
            .fill_color(rgba_u8(
                c_mid[0].saturating_add(95),
                c_mid[1].saturating_add(95),
                c_mid[2].saturating_add(95),
                188,
            ))
            .begin_path()
            .round_rect(
                bounds(
                    point(px(strip_x + 4.0), px(strip_y + 1.2)),
                    size(px((strip_w - 8.0).max(8.0)), px(1.6)),
                ),
                px(0.8),
            )
            .fill();
    } else {
        p = p
            .fill_color(rgb(0x1E2738))
            .begin_path()
            .round_rect(
                bounds(point(px(strip_x), px(strip_y)), size(px(strip_w), px(strip_h))),
                px(strip_h * 0.5),
            )
            .fill();
    }

    // 8. Illuminated Side RGB Logo Bar + Accent Dash on the upper shroud fascia
    let logo_x = gx + 12.0;
    let logo_y = gy + card_h * 0.13;
    let logo_w = (card_w * 0.34).clamp(34.0, 86.0);
    let logo_h = (card_h * 0.095).clamp(4.2, 7.6);
    let dash_w = (card_w * 0.16).clamp(16.0, 40.0);
    let dash_x = gx + card_w - 12.0 - dash_w;
    let dash_h = (logo_h * 0.58).max(2.6);
    let dash_y = logo_y + (logo_h - dash_h) * 0.5;

    if lit {
        let logo_grad = CanvasGradient::linear(
            point(px(logo_x), px(logo_y)),
            point(px(logo_x + logo_w), px(logo_y)),
        )
        .add_color_stop(percentage(0.0), rgba_u8(c_left[0], c_left[1], c_left[2], 242))
        .add_color_stop(percentage(1.0), rgba_u8(c_mid[0], c_mid[1], c_mid[2], 242));

        p = p
            .fill_color(rgba_u8(c_mid[0], c_mid[1], c_mid[2], 58))
            .begin_path()
            .round_rect(
                bounds(
                    point(px(logo_x - 2.0), px(logo_y - 1.8)),
                    size(px(logo_w + 4.0), px(logo_h + 3.6)),
                ),
                px(4.0),
            )
            .fill()
            .fill_style(logo_grad)
            .begin_path()
            .round_rect(
                bounds(point(px(logo_x), px(logo_y)), size(px(logo_w), px(logo_h))),
                px(logo_h * 0.5),
            )
            .fill()
            .fill_color(rgba_u8(c_right[0], c_right[1], c_right[2], 215))
            .begin_path()
            .round_rect(
                bounds(point(px(dash_x), px(dash_y)), size(px(dash_w), px(dash_h))),
                px(dash_h * 0.5),
            )
            .fill();
    } else {
        p = p
            .fill_color(rgb(0x1B2334))
            .begin_path()
            .round_rect(
                bounds(point(px(logo_x), px(logo_y)), size(px(logo_w), px(logo_h))),
                px(logo_h * 0.5),
            )
            .fill()
            .begin_path()
            .round_rect(
                bounds(point(px(dash_x), px(dash_y)), size(px(dash_w), px(dash_h))),
                px(dash_h * 0.5),
            )
            .fill();
    }

    p
}

// ---------------------------------------------------------------------------
// 7. Custom Zone Frosted Capsule Diffuser Renderer
// ---------------------------------------------------------------------------

fn draw_custom_zone(
    p: Painter,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    leds: &[[u8; 3]],
    active: bool,
) -> Painter {
    draw_led_strip_zone(p, x, y, w, h, leds, active)
}

// ===========================================================================
// Color Sampling & Interpolation Helpers
// ===========================================================================

fn is_uniform_leds(leds: &[[u8; 3]]) -> bool {
    let Some(&first) = leds.first() else {
        return true;
    };
    leds.iter().all(|&c| {
        (c[0] as i16 - first[0] as i16).abs() <= 2
            && (c[1] as i16 - first[1] as i16).abs() <= 2
            && (c[2] as i16 - first[2] as i16).abs() <= 2
    })
}

fn sample_led_ring(leds: &[[u8; 3]], frac: f32) -> [u8; 3] {
    if leds.is_empty() {
        return [0, 0, 0];
    }
    if leds.len() == 1 {
        return leds[0];
    }
    let f = frac.rem_euclid(1.0) * (leds.len() as f32);
    let i0 = (f.floor() as usize) % leds.len();
    let i1 = (i0 + 1) % leds.len();
    let t = f - f.floor();
    lerp_u8_rgb(leds[i0], leds[i1], t)
}

fn sample_led_linear(leds: &[[u8; 3]], frac: f32) -> [u8; 3] {
    if leds.is_empty() {
        return [0, 0, 0];
    }
    if leds.len() == 1 {
        return leds[0];
    }
    let f = frac.clamp(0.0, 1.0) * ((leds.len() - 1) as f32);
    let i0 = (f.floor() as usize).min(leds.len() - 1);
    let i1 = (i0 + 1).min(leds.len() - 1);
    let t = f - f.floor();
    lerp_u8_rgb(leds[i0], leds[i1], t)
}

#[inline]
fn lerp_u8_rgb(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    let t = t.clamp(0.0, 1.0);
    [
        (a[0] as f32 + (b[0] as f32 - a[0] as f32) * t).round() as u8,
        (a[1] as f32 + (b[1] as f32 - a[1] as f32) * t).round() as u8,
        (a[2] as f32 + (b[2] as f32 - a[2] as f32) * t).round() as u8,
    ]
}

fn average_rgb(leds: &[[u8; 3]]) -> [u8; 3] {
    if leds.is_empty() {
        return [0, 0, 0];
    }
    let (mut sr, mut sg, mut sb) = (0u64, 0u64, 0u64);
    for &[r, g, b] in leds {
        sr += r as u64;
        sg += g as u64;
        sb += b as u64;
    }
    let n = leds.len() as u64;
    [(sr / n) as u8, (sg / n) as u8, (sb / n) as u8]
}

fn overall_average_rgb(cfg: &AppConfig, frame: &LiveFrameSnapshot) -> [u8; 3] {
    let (mut sr, mut sg, mut sb, mut cnt) = (0u64, 0u64, 0u64, 0u64);
    for (idx, zone) in cfg.zones.iter().enumerate() {
        if !zone.enabled {
            continue;
        }
        if let Some(leds) = frame.zone_leds.get(idx) {
            for &[r, g, b] in leds {
                sr += r as u64;
                sg += g as u64;
                sb += b as u64;
                cnt += 1;
            }
        }
    }
    if cnt == 0 {
        [0, 0, 0]
    } else {
        [(sr / cnt) as u8, (sg / cnt) as u8, (sb / cnt) as u8]
    }
}
