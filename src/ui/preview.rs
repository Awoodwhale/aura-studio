//! Real-time 30 FPS Direct2D Canvas visualizing your PC case's 6 ARGB fans
//! synchronized frame-by-frame with the physical USB HID output and active UI language.

use std::f32::consts::{FRAC_PI_2, TAU};

use nsh_core::canvas::{CanvasGradient, CanvasTextAlign, CanvasTextBaseline, LineCap};
use nsh_core::prelude::*;

use crate::i18n::{self, ResolvedLang, TextKey, tr};
use crate::store::{self, EditTarget};
use crate::ui::theme::{rgb_u8, rgba_u8};

const CANVAS_H: f32 = 250.0;

pub fn live_case_preview() -> impl IntoElement {
    let canvas_w = signal(760.0_f32);

    view()
        .w_full()
        .rounded(px(14.0))
        .bg(rgb(0x0D1017))
        .border_1()
        .border_color(rgb(0x212737))
        .overflow_hidden()
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .px_4()
                .py_2()
                .border_b_1()
                .border_color(rgb(0x1B2030))
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .child(view().size(px(8.0)).rounded_full().bg(move || {
                            let on = store::state().with(|s| s.config.get().master_power);
                            if on { rgb(0x00D4FF) } else { rgb(0x475569) }
                        }))
                        .child(
                            text(move || tr(store::lang(), TextKey::PreviewTitle))
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(0xE2E8F0)),
                        ),
                )
                .child(
                    text(move || {
                        let lang = store::lang();
                        let (cfg, snap) =
                            store::state().with(|s| (s.config.get(), s.snapshot.get()));
                        let mode_lbl = if !cfg.master_power {
                            tr(lang, TextKey::PreviewLightsOff)
                        } else if cfg.sync_all {
                            i18n::effect_label(lang, cfg.global_effect.mode)
                        } else {
                            tr(lang, TextKey::PreviewPerChannelMode)
                        };
                        let total_fans: u8 = cfg
                            .channels
                            .iter()
                            .filter(|c| c.enabled)
                            .map(|c| c.fan_count)
                            .sum();
                        i18n::fans_status_fmt(lang, total_fans, mode_lbl, snap.connected)
                    })
                    .text_xs()
                    .text_color(rgb(0x94A3B8)),
                ),
        )
        .child(
            canvas(move || {
                let w = canvas_w.get().max(420.0);
                let lang = store::lang();
                let (cfg, snap, tgt) = store::state()
                    .with(|s| (s.config.get(), s.snapshot.get(), s.target.get()));
                draw_case_scene(w, CANVAS_H, lang, &cfg, &snap, tgt)
            })
            .w_full()
            .h(px(CANVAS_H))
            .on_layout(move |ev: &Bounds<Points>| {
                let w = ev.size.width.0;
                if w > 100.0 && (w - canvas_w.get_untracked()).abs() > 1.0 {
                    canvas_w.set(w);
                }
            }),
        )
}

fn draw_case_scene(
    w: f32,
    h: f32,
    lang: ResolvedLang,
    cfg: &crate::engine::config::AppConfig,
    snap: &crate::engine::LiveSnapshot,
    target: EditTarget,
) -> Painter {
    let mut p = Painter::new();

    // 1. Subtle technical grid background
    p = p.fill_color(rgb(0x0B0E15)).fill_rect(0.0, 0.0, w, h);

    p = p.stroke_color(rgba_u8(148, 163, 184, 16)).line_width(1.0);
    let grid_step = 28.0;
    let mut gx = grid_step;
    while gx < w {
        p = p.begin_path().move_to(gx, 0.0).line_to(gx, h).stroke();
        gx += grid_step;
    }
    let mut gy = grid_step;
    while gy < h {
        p = p.begin_path().move_to(0.0, gy).line_to(w, gy).stroke();
        gy += grid_step;
    }

    // 2. Two visual bays matching your actual wiring:
    //    Left Bay: ARGB_1 (1 rear fan)
    //    Right Bay: ARGB_2 (5 case fans in 3 + 2 grid)
    let pad = 16.0;
    let gap = 14.0;
    let left_w = ((w - pad * 2.0 - gap) * 0.28).clamp(150.0, 220.0);
    let right_x = pad + left_w + gap;
    let right_w = (w - right_x - pad).max(260.0);
    let bay_y = 12.0;
    let bay_h = h - 24.0;

    let ch1_selected = matches!(target, EditTarget::Global | EditTarget::Channel(1));
    let ch2_selected = matches!(target, EditTarget::Global | EditTarget::Channel(2));

    let left_title = i18n::bay_title_single_fmt(lang, cfg.channels[1].fan_count, cfg.channels[1].enabled);
    let right_title = i18n::bay_title_group_fmt(lang, cfg.channels[2].fan_count, cfg.channels[2].enabled);

    p = draw_bay_panel(
        p,
        pad,
        bay_y,
        left_w,
        bay_h,
        &left_title,
        ch1_selected && cfg.channels[1].enabled,
    );

    p = draw_bay_panel(
        p,
        right_x,
        bay_y,
        right_w,
        bay_h,
        &right_title,
        ch2_selected && cfg.channels[2].enabled,
    );

    let blade_angle = if cfg.master_power {
        snap.anim_time * 1.4
    } else {
        0.0
    };

    // 3. Draw ARGB_1 fan(s) inside left bay
    let ch1_leds = &snap.channel_frames[1];
    let ch1_fans = cfg.channels[1].fan_count.min(2) as usize;
    let ch1_active = cfg.master_power && cfg.channels[1].enabled;
    if ch1_fans == 1 {
        let cx = pad + left_w * 0.5;
        let cy = bay_y + 28.0 + (bay_h - 36.0) * 0.5;
        let r = ((left_w - 36.0).min(bay_h - 56.0) * 0.44).clamp(32.0, 62.0);
        p = draw_rgb_fan(p, cx, cy, r, ch1_leds, blade_angle, ch1_active, "FAN 1");
    } else if ch1_fans >= 2 {
        let r = ((left_w - 40.0).min((bay_h - 52.0) * 0.48) * 0.42).clamp(24.0, 42.0);
        let cx = pad + left_w * 0.5;
        let top_y = bay_y + 34.0 + (bay_h - 46.0) * 0.27;
        let bot_y = bay_y + 34.0 + (bay_h - 46.0) * 0.75;
        p = draw_rgb_fan(p, cx, top_y, r, ch1_leds, blade_angle, ch1_active, "F1");
        p = draw_rgb_fan(p, cx, bot_y, r, ch1_leds, blade_angle, ch1_active, "F2");
    }

    // 4. Draw ARGB_2 fans (default 5 fans: 3 top row + 2 bottom row centered)
    let ch2_leds = &snap.channel_frames[2];
    let ch2_fans = cfg.channels[2].fan_count.min(6) as usize;
    let ch2_active = cfg.master_power && cfg.channels[2].enabled;
    if ch2_fans > 0 {
        let top_count = if ch2_fans <= 3 { ch2_fans } else { 3 };
        let bot_count = ch2_fans.saturating_sub(3);
        let rows = if bot_count > 0 { 2.0 } else { 1.0 };
        let inner_top = bay_y + 30.0;
        let inner_h = bay_h - 38.0;
        let cell_w = (right_w - 28.0) / (top_count.max(1) as f32);
        let cell_h = inner_h / rows;
        let r = (cell_w.min(cell_h) * 0.41).clamp(24.0, 46.0);

        for i in 0..top_count {
            let cx = right_x + 14.0 + cell_w * (i as f32 + 0.5);
            let cy = inner_top + cell_h * 0.5;
            let lbl = format!("FAN {}", i + 2);
            p = draw_rgb_fan(
                p,
                cx,
                cy,
                r,
                ch2_leds,
                blade_angle + i as f32 * 0.4,
                ch2_active,
                &lbl,
            );
        }
        if bot_count > 0 {
            let bot_span = cell_w * (bot_count as f32);
            let bot_start_x = right_x + (right_w - bot_span) * 0.5;
            for i in 0..bot_count {
                let cx = bot_start_x + cell_w * (i as f32 + 0.5);
                let cy = inner_top + cell_h * 1.5;
                let lbl = format!("FAN {}", top_count + i + 2);
                p = draw_rgb_fan(
                    p,
                    cx,
                    cy,
                    r,
                    ch2_leds,
                    blade_angle + (top_count + i) as f32 * 0.4,
                    ch2_active,
                    &lbl,
                );
            }
        }
    }

    // 5. Optional mini pill in top-right corner if ARGB_0 (empty header) is enabled
    if cfg.channels[0].enabled {
        let avg = average_rgb(&snap.channel_frames[0]);
        let badge = tr(lang, TextKey::PreviewCh0EnabledBadge);
        let bw = 112.0;
        let bx = right_x + right_w - bw - 8.0;
        let by = bay_y + 7.0;
        p = p
            .fill_color(rgba_u8(avg[0], avg[1], avg[2], 45))
            .begin_path()
            .round_rect(
                bounds(point(px(bx), px(by)), size(px(bw), px(18.0))),
                px(9.0),
            )
            .fill()
            .fill_color(rgb_u8(avg[0], avg[1], avg[2]))
            .begin_path()
            .arc(bx + 10.0, by + 9.0, 4.0, 0.0, TAU)
            .fill()
            .font("10px sans-serif")
            .fill_color(rgb(0xCBD5E1))
            .text_align(CanvasTextAlign::Left)
            .text_baseline(CanvasTextBaseline::Middle)
            .fill_text(badge, bx + 18.0, by + 9.5);
    }

    p
}

fn draw_bay_panel(
    mut p: Painter,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    title: &str,
    highlighted: bool,
) -> Painter {
    let border = if highlighted {
        rgba_u8(0, 212, 255, 110)
    } else {
        rgba_u8(51, 65, 85, 120)
    };
    p = p
        .fill_color(rgba_u8(19, 24, 36, 225))
        .stroke_color(border)
        .line_width(1.2)
        .begin_path()
        .round_rect(bounds(point(px(x), px(y)), size(px(w), px(h))), px(10.0))
        .fill()
        .stroke();

    p = p
        .font("600 11px sans-serif")
        .fill_color(if highlighted {
            rgb(0xCBD5E1)
        } else {
            rgb(0x64748B)
        })
        .text_align(CanvasTextAlign::Left)
        .text_baseline(CanvasTextBaseline::Top)
        .fill_text(title, x + 12.0, y + 8.0);
    p
}

#[allow(clippy::too_many_arguments)]
fn draw_rgb_fan(
    mut p: Painter,
    cx: f32,
    cy: f32,
    radius: f32,
    leds: &[[u8; 3]],
    blade_angle: f32,
    active: bool,
    label: &str,
) -> Painter {
    let avg = if active { average_rgb(leds) } else { [0, 0, 0] };
    let avg_luma = (avg[0] as u16 + avg[1] as u16 + avg[2] as u16) / 3;

    // 1. Ambient radial back-glow behind fan shroud
    if active && avg_luma > 8 {
        let glow_r = radius * 1.45;
        let grad = CanvasGradient::radial(
            point(px(cx), px(cy)),
            px(radius * 0.25),
            point(px(cx), px(cy)),
            px(glow_r),
        )
        .add_color_stop(percentage(0.0), rgba_u8(avg[0], avg[1], avg[2], 78))
        .add_color_stop(percentage(0.6), rgba_u8(avg[0], avg[1], avg[2], 26))
        .add_color_stop(percentage(1.0), rgba_u8(avg[0], avg[1], avg[2], 0));
        p = p
            .fill_style(grad)
            .begin_path()
            .arc(cx, cy, glow_r, 0.0, TAU)
            .fill();
    }

    // 2. Square machined outer fan frame with rounded corners & 4 screw holes
    let box_half = radius * 1.04;
    p = p
        .fill_color(rgb(0x111520))
        .stroke_color(rgb(0x283146))
        .line_width(1.2)
        .begin_path()
        .round_rect(
            bounds(
                point(px(cx - box_half), px(cy - box_half)),
                size(px(box_half * 2.0), px(box_half * 2.0)),
            ),
            px(radius * 0.24),
        )
        .fill()
        .stroke();

    let screw_off = box_half - radius * 0.16;
    let screw_r = (radius * 0.055).max(1.8);
    p = p.fill_color(rgb(0x263043));
    for (sx, sy) in [
        (-screw_off, -screw_off),
        (screw_off, -screw_off),
        (-screw_off, screw_off),
        (screw_off, screw_off),
    ] {
        p = p.begin_path().arc(cx + sx, cy + sy, screw_r, 0.0, TAU).fill();
    }

    // 3. Inner dark circular air tunnel
    let ring_r = radius * 0.86;
    p = p
        .fill_color(rgb(0x090C12))
        .begin_path()
        .arc(cx, cy, ring_r, 0.0, TAU)
        .fill();

    // 4. 7 translucent fan blades softly tinted by live RGB
    let blade_count = 7;
    let inner_r = radius * 0.30;
    let outer_r = ring_r - 3.5;
    let blade_col = if active && avg_luma > 8 {
        rgba_u8(
            (38 + (avg[0] as u16 / 4)).min(255) as u8,
            (46 + (avg[1] as u16 / 4)).min(255) as u8,
            (62 + (avg[2] as u16 / 4)).min(255) as u8,
            215,
        )
    } else {
        rgba_u8(34, 41, 56, 200)
    };
    p = p
        .stroke_color(blade_col)
        .line_width((radius * 0.15).clamp(3.0, 7.5))
        .line_cap(LineCap::Round);
    for b in 0..blade_count {
        let a = blade_angle + (b as f32 / blade_count as f32) * TAU;
        let x1 = cx + inner_r * a.cos();
        let y1 = cy + inner_r * a.sin();
        let x2 = cx + outer_r * (a + 0.32).cos();
        let y2 = cy + outer_r * (a + 0.32).sin();
        p = p.begin_path().move_to(x1, y1).line_to(x2, y2).stroke();
    }

    // 5. Per-LED ARGB Ring
    let count = leds.len().max(1);
    let led_dot_r = (TAU * ring_r / (count as f32 * 2.5)).clamp(2.2, 5.2);
    p = p
        .stroke_color(rgb(0x1E2638))
        .line_width(led_dot_r * 1.4)
        .begin_path()
        .arc(cx, cy, ring_r, 0.0, TAU)
        .stroke();

    let seg_sweep = TAU / count as f32;
    for (i, &[r, g, b]) in leds.iter().enumerate() {
        let a0 = -FRAC_PI_2 + i as f32 * seg_sweep;
        let a1 = a0 + seg_sweep + 0.04;
        let mid = a0 + seg_sweep * 0.5;
        let lx = cx + ring_r * mid.cos();
        let ly = cy + ring_r * mid.sin();

        let luma = (r as u16 + g as u16 + b as u16) / 3;
        if active && luma > 4 {
            p = p
                .stroke_color(rgba_u8(r, g, b, 190))
                .line_width(led_dot_r * 1.35)
                .begin_path()
                .arc(cx, cy, ring_r, a0, a1)
                .stroke();
            p = p
                .fill_color(rgb_u8(
                    r.saturating_add(45),
                    g.saturating_add(45),
                    b.saturating_add(45),
                ))
                .begin_path()
                .arc(lx, ly, led_dot_r * 0.65, 0.0, TAU)
                .fill();
        } else {
            p = p
                .fill_color(rgb(0x1E2536))
                .begin_path()
                .arc(lx, ly, led_dot_r * 0.45, 0.0, TAU)
                .fill();
        }
    }

    // 6. Central hub cap
    p = p
        .fill_color(rgb(0x161B28))
        .stroke_color(if active && avg_luma > 8 {
            rgba_u8(avg[0], avg[1], avg[2], 180)
        } else {
            rgb(0x334155)
        })
        .line_width(1.6)
        .begin_path()
        .arc(cx, cy, inner_r, 0.0, TAU)
        .fill()
        .stroke();

    p = p
        .font("600 9px sans-serif")
        .fill_color(rgb(0x94A3B8))
        .text_align(CanvasTextAlign::Center)
        .text_baseline(CanvasTextBaseline::Middle)
        .fill_text(label, cx, cy);

    p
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
