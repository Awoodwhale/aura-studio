//! Interactive 3D dual-chamber tempered-glass PC chassis lighting visualizer.
//!
//! Architecture & Performance Guarantees:
//! - Pure `SourceOver` vector polygons, arcs, ellipses, and gradients ONLY — zero `Composite::Lighter`
//!   and zero `.shadow()` inside `canvas()`, maintaining `< 1.5 ms/frame` at 30 FPS.
//! - Uses a clean outer card `view()` + `when(!preview_collapsed)` and persists stage width in
//!   `store::state().preview_stage_w`, avoiding layout stalls on tab switches.
//! - Shared `compute_zone_placements` layout engine powers both 3D rendering (back-to-front painter's
//!   order) and pointer hit-testing (front-to-back) for pixel-accurate click-to-select, hover
//!   highlight, drag-to-reposition, and one-click mount orientation toggles.
//! - Full adaptive Light & Dark photography-studio staging and Preview-Only sandbox draft support.

use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::sync::Arc;

use nsh_base::button;
use nsh_core::canvas::{CanvasGradient, CanvasTextAlign, CanvasTextBaseline, LineCap, LineJoin};
use nsh_core::prelude::*;

use crate::engine::LiveFrameSnapshot;
use crate::engine::config::{
    AppConfig, ChassisMount, ChassisProportions, ChassisSlotLayout, EffectMode, ZoneConfig,
    ZoneKind,
};
use crate::engine::effects::sample_palette3;
use crate::i18n::{self, ResolvedLang, TextKey, tr};
use crate::store::{self, EditTarget};
use crate::ui::controls::{TogglePalette, surface_button, toggle_button, track_width};
use crate::ui::icons::{
    self, ICON_CHEVRON_DOWN, ICON_CHEVRON_UP, ICON_CUBE, ICON_LINK, ICON_MOVE, ICON_REFRESH,
};
use crate::ui::theme::{self, rgb_u8, rgba_u8};

const BASE_STAGE_H: f32 = 324.0;
const BASE_BODY_L: f32 = 445.0;
const RIBBON_H: f32 = 12.0;

#[inline]
fn stage_height_for_props(props: ChassisProportions) -> f32 {
    (BASE_STAGE_H * props.height.clamp(0.78, 1.32)).clamp(256.0, 428.0)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ResizeEdge {
    Left,
    Right,
    Bottom,
    BottomRight,
}

#[derive(Clone, Copy)]
struct PreviewInteraction {
    stage_w: Signal<f32>,
    hovered_zone: Signal<Option<String>>,
    dragging_zone: Signal<Option<String>>,
    drag_offset: Signal<(f32, f32)>,
    live_drag_pos: Signal<Option<(String, f32, f32)>>,
    hovered_edge: Signal<Option<ResizeEdge>>,
    resizing_edge: Signal<Option<(ResizeEdge, f32, f32, ChassisProportions)>>,
    live_props: Signal<Option<ChassisProportions>>,
}

fn effective_config_untracked() -> AppConfig {
    store::state().with(|s| {
        s.draft_config
            .get_untracked()
            .unwrap_or_else(|| s.config.get_untracked())
    })
}

// ===========================================================================
// Public Entrypoint: Collapsible Interactive 3D PC Chassis Preview Card
// ===========================================================================

/// Top-level collapsible Interactive 3D PC Chassis Preview mounted at the top of Lighting Studio.
pub fn collapsible_preview_card() -> impl IntoElement {
    let ribbon_w = signal(220.0_f32);
    let ix = PreviewInteraction {
        stage_w: store::state().with(|s| s.preview_stage_w),
        hovered_zone: signal(None),
        dragging_zone: signal(None),
        drag_offset: signal((0.0, 0.0)),
        live_drag_pos: signal(None),
        hovered_edge: signal(None),
        resizing_edge: signal(None),
        live_props: signal(None),
    };

    // Clear active component drag state cleanly if layout-edit mode is exited externally
    effect(move || {
        if !store::preview_edit_layout() {
            if ix.dragging_zone.get_untracked().is_some() {
                ix.dragging_zone.set(None);
            }
            if ix.live_drag_pos.get_untracked().is_some() {
                ix.live_drag_pos.set(None);
            }
        }
    });

    view()
        .w_full()
        .rounded(px(14.0))
        .bg(theme::bg_card())
        .border_1()
        .border_color(theme::border_subtle())
        .overflow_hidden()
        .child(preview_header_bar(ribbon_w))
        .child(when(
            move || !store::preview_collapsed(),
            move || {
                view()
                    .w_full()
                    .border_t_1()
                    .border_color(theme::border_subtle())
                    .child(interactive_chassis_canvas(ix))
                    .child(preview_footer_strip())
            },
        ))
}

// ===========================================================================
// 1. Header Bar (`44pt` adaptive bar + collapsed zero-GPU ambient ribbon)
// ===========================================================================

fn preview_header_bar(ribbon_w: Signal<f32>) -> impl IntoElement {
    let collapsed = store::preview_collapsed;
    let edit_layout = store::preview_edit_layout;

    view()
        .w_full()
        .min_h(px(44.0))
        .px_4()
        .py_1p5()
        .flex_row()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap_2p5()
        .child(
            // Left: Live color dot + Preview title + 3D Interactive badge + active mode + draft pill
            view()
                .flex_row()
                .items_center()
                .gap_2()
                .flex_shrink_0()
                .child(view().size(px(8.0)).rounded_full().bg(move || {
                    let cfg = store::effective_studio_config();
                    if !cfg.master_power {
                        theme::text_muted()
                    } else {
                        let c = store::current_effect().primary;
                        theme::solid(rgb_u8(c.r, c.g, c.b))
                    }
                }))
                .child(
                    text(move || tr(store::lang(), TextKey::PreviewTitle))
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::text_primary()),
                )
                .child(
                    view()
                        .px_2()
                        .py_0p5()
                        .rounded_full()
                        .bg(theme::accent_cyan_dim())
                        .border_1()
                        .border_color(theme::border_subtle())
                        .flex_row()
                        .items_center()
                        .gap_1()
                        .child(icons::svg_icon_adaptive(
                            ICON_CUBE,
                            11.5,
                            theme::accent_cyan(),
                        ))
                        .child(
                            text(move || tr(store::lang(), TextKey::Preview3dBadge))
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(theme::accent_cyan()),
                        ),
                )
                .child(
                    view()
                        .px_2()
                        .py_0p5()
                        .rounded_full()
                        .bg(theme::bg_surface())
                        .border_1()
                        .border_color(theme::border_subtle())
                        .child(
                            text(move || {
                                let lang = store::lang();
                                let cfg = store::effective_studio_config();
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
                            .text_color(theme::text_secondary()),
                        ),
                )
                .child(when(store::has_pending_draft, || {
                    view()
                        .px_2()
                        .py_0p5()
                        .rounded_full()
                        .bg(theme::accent_warn_dim())
                        .border_1()
                        .border_color(theme::accent_amber())
                        .child(
                            text(move || tr(store::lang(), TextKey::ModePreviewSandbox))
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme::accent_amber()),
                        )
                })),
        )
        .child(
            // Center: Slim live multi-stop ambient ribbon + zero-GPU hint when collapsed
            when(collapsed, move || {
                view()
                    .flex_1()
                    .min_w(px(80.0))
                    .max_w(px(360.0))
                    .flex_row()
                    .items_center()
                    .gap_3()
                    .child(
                        canvas(move || {
                            let w = ribbon_w.get().max(80.0);
                            let cfg = store::effective_studio_config();
                            let is_dark = nsh_core::prelude::dark();
                            draw_collapsed_ambient_ribbon(w, RIBBON_H, &cfg, is_dark)
                        })
                        .flex_1()
                        .h(px(RIBBON_H))
                        .on_layout(track_width(ribbon_w, 40.0)),
                    )
                    .child(
                        text(move || tr(store::lang(), TextKey::PreviewCollapsedHint))
                            .text_xs()
                            .text_color(theme::text_muted()),
                    )
            }),
        )
        .child(
            // Right: Reset Layout (when editing) + Edit Layout toggle (when expanded) + Expand/Collapse
            view()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap_2()
                .flex_shrink_0()
                .child(when(move || !collapsed(), chassis_size_quick_pills))
                .child(when(
                    move || !collapsed() && edit_layout(),
                    || {
                        surface_button(26.0, 7.0, || store::reset_all_zone_layouts())
                            .px_2p5()
                            .gap_1p5()
                            .child(icons::svg_icon_adaptive(
                                ICON_REFRESH,
                                12.0,
                                theme::text_secondary(),
                            ))
                            .child(
                                text(move || tr(store::lang(), TextKey::BtnResetLayout))
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(theme::text_secondary()),
                            )
                    },
                ))
                .child(when(
                    move || !collapsed(),
                    move || {
                        let edit_pal = TogglePalette {
                            active_bg: theme::accent_cyan_dim(),
                            active_border: theme::accent_cyan(),
                            active_hover: theme::bg_hover(),
                            inactive_bg: theme::bg_surface(),
                            inactive_border: theme::border_default(),
                        };
                        toggle_button(26.0, 7.0, edit_pal, edit_layout, || {
                            store::toggle_preview_edit_layout();
                        })
                        .px_2p5()
                        .hover(|s| {
                            s.bg(theme::bg_hover())
                                .border_color(theme::border_strong())
                        })
                        .active(|s| s.opacity(0.8))
                        .gap_1p5()
                        .child(icons::svg_icon_adaptive_reactive(
                            ICON_MOVE,
                            12.5,
                            move || {
                                if edit_layout() {
                                    theme::accent_cyan()
                                } else {
                                    theme::text_secondary()
                                }
                            },
                        ))
                        .child(
                            text(move || {
                                let lang = store::lang();
                                if edit_layout() {
                                    tr(lang, TextKey::BtnDoneLayout)
                                } else {
                                    tr(lang, TextKey::BtnEditLayout)
                                }
                            })
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(move || {
                                if edit_layout() {
                                    theme::accent_cyan()
                                } else {
                                    theme::text_primary()
                                }
                            }),
                        )
                    },
                ))
                .child(
                    surface_button(26.0, 7.0, || store::toggle_preview_collapsed())
                        .px_2p5()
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
                            .text_color(theme::text_primary()),
                        )
                        .child(
                            when(collapsed, || {
                                icons::svg_icon_adaptive(
                                    ICON_CHEVRON_DOWN,
                                    13.0,
                                    theme::text_secondary(),
                                )
                            })
                            .otherwise(|| {
                                icons::svg_icon_adaptive(
                                    ICON_CHEVRON_UP,
                                    13.0,
                                    theme::text_secondary(),
                                )
                            }),
                        ),
                ),
        )
}

/// Renders the smooth pill-shaped ambient light ribbon inside the collapsed 44pt header bar.
/// Reads only `AppConfig` (NOT the 30 FPS frame signal) so collapsed preview uses 0% idle GPU.
fn draw_collapsed_ambient_ribbon(w: f32, h: f32, cfg: &AppConfig, is_dark: bool) -> Painter {
    let mut p = Painter::new();
    let r = h * 0.5;

    let (housing_bg, housing_border) = if is_dark {
        (rgb(0x111725), rgba_u8(148, 163, 184, 38))
    } else {
        (rgb(0xE2E8F0), rgba_u8(100, 116, 139, 64))
    };

    p = p
        .fill_color(housing_bg)
        .stroke_color(housing_border)
        .line_width(1.0)
        .begin_path()
        .round_rect(
            bounds(point(px(0.5), px(0.5)), size(px(w - 1.0), px(h - 1.0))),
            px(r),
        )
        .fill()
        .stroke();

    if !cfg.master_power || cfg.global_effect.mode == EffectMode::Off {
        return p;
    }

    let eff = &cfg.global_effect;
    let bright = (eff.brightness as f32 / 100.0).clamp(0.14, 1.0);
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
                        240,
                    ),
                );
            }
        }
        EffectMode::Static => {
            let c = eff.primary.scale(bright);
            grad = grad
                .add_color_stop(percentage(0.0), rgba_u8(c.r, c.g, c.b, 185))
                .add_color_stop(percentage(0.5), rgba_u8(c.r, c.g, c.b, 248))
                .add_color_stop(percentage(1.0), rgba_u8(c.r, c.g, c.b, 185));
        }
        _ => {
            let smooth = eff.smoothness as f32 / 100.0;
            for step in 0..=8 {
                let u = step as f32 / 8.0;
                let c = sample_palette3(eff.primary, eff.secondary, eff.tertiary, u, smooth)
                    .scale(bright);
                grad = grad.add_color_stop(percentage(u), rgba_u8(c.r, c.g, c.b, 242));
            }
        }
    }

    p = p
        .fill_style(grad)
        .begin_path()
        .round_rect(
            bounds(
                point(px(2.0), px(2.0)),
                size(px((w - 4.0).max(2.0)), px(h - 4.0)),
            ),
            px((h - 4.0) * 0.5),
        )
        .fill();

    // Subtle top specular gleam
    p = p
        .fill_color(rgba_u8(255, 255, 255, if is_dark { 42 } else { 72 }))
        .begin_path()
        .round_rect(
            bounds(
                point(px(6.0), px(2.4)),
                size(px((w - 12.0).max(2.0)), px(2.2)),
            ),
            px(1.1),
        )
        .fill();

    p
}

// ===========================================================================
// 2. Interactive 3D Canvas Element + Pointer Click / Hover / Drag Handlers
// ===========================================================================

fn interactive_chassis_canvas(ix: PreviewInteraction) -> impl IntoElement {
    let commit_active_resize = move || {
        if ix.resizing_edge.get_untracked().is_none() {
            return;
        }
        if let Some(p) = ix.live_props.get_untracked() {
            store::set_chassis_proportions(p);
        }
        ix.resizing_edge.set(None);
        ix.live_props.set(None);
    };

    let commit_active_drag = move || {
        commit_active_resize();
        let Some(drag_id) = ix.dragging_zone.get_untracked() else {
            return;
        };
        if let Some((ref pos_id, nx, ny)) = ix.live_drag_pos.get_untracked() {
            if pos_id == &drag_id {
                let cfg = effective_config_untracked();
                let mount = cfg
                    .zones
                    .iter()
                    .find(|z| z.id == drag_id)
                    .map(|z| {
                        z.layout
                            .map(|l| l.mount)
                            .unwrap_or_else(|| default_mount_for_kind(z.kind))
                    })
                    .unwrap_or(ChassisMount::Auto);
                store::set_zone_layout(&drag_id, ChassisSlotLayout::clamped(nx, ny, mount));
            }
        }
        ix.dragging_zone.set(None);
        ix.live_drag_pos.set(None);
    };

    let active_props_reactive = move || {
        ix.live_props
            .get()
            .unwrap_or_else(store::chassis_proportions)
    };

    canvas(move || {
        let w = ix.stage_w.get().max(420.0);
        let cfg = store::effective_studio_config();
        let props = ix.live_props.get().unwrap_or(cfg.chassis_proportions);
        let h = stage_height_for_props(props);
        let (frame, tgt) = store::state().with(|s| (s.frame.get(), s.target.get()));
        let hover_id = ix.hovered_zone.get();
        let drag_id = ix.dragging_zone.get();
        let drag_override = ix.live_drag_pos.get();
        let font_empty = store::canvas_font_spec(500, 12.0);
        let font_pill = store::canvas_font_spec(600, 10.5);
        let font_gpu_badge = store::canvas_font_spec(700, 8.5);
        let ctx = StageRenderCtx {
            w,
            h,
            props,
            lang: store::lang(),
            is_dark: nsh_core::prelude::dark(),
            edit_layout: store::preview_edit_layout(),
            cfg: &cfg,
            frame: &frame,
            target: &tgt,
            hovered_id: hover_id.as_deref(),
            dragging_id: drag_id.as_deref(),
            live_drag: drag_override.as_ref().map(|(id, x, y)| (id.as_str(), *x, *y)),
            hovered_edge: ix.hovered_edge.get(),
            resizing_edge: ix.resizing_edge.get().map(|(e, _, _, _)| e),
            font_empty: &font_empty,
            font_pill: &font_pill,
            font_gpu_badge: &font_gpu_badge,
        };
        draw_3d_chassis_stage(&ctx)
    })
    .w_full()
    .h(move || px(stage_height_for_props(active_props_reactive())))
    .cursor(move || {
        if let Some((edge, _, _, _)) = ix.resizing_edge.get() {
            return cursor_for_resize_edge(edge);
        }
        if let Some(edge) = ix.hovered_edge.get() {
            return cursor_for_resize_edge(edge);
        }
        if ix.dragging_zone.get().is_some() {
            Cursor::Grabbing
        } else if ix.hovered_zone.get().is_some() {
            if store::preview_edit_layout() {
                Cursor::Grab
            } else {
                Cursor::Pointer
            }
        } else {
            Cursor::Default
        }
    })
    .on_layout(track_width(ix.stage_w, 120.0))
    .on_press_down(move |ev: &PressEvent| {
        let (mx, my) = (ev.position.x.0, ev.position.y.0);
        let w = ix.stage_w.get_untracked().max(420.0);
        let cfg = effective_config_untracked();
        let props = ix.live_props.get_untracked().unwrap_or(cfg.chassis_proportions);
        let h = stage_height_for_props(props);
        let m = ChassisMetrics::compute(w, h, props);

        // Priority 1: Direct chassis edge / corner drag-to-resize
        if let Some(edge) = hit_test_resize_edge(&m, mx, my) {
            ix.resizing_edge.set(Some((edge, mx, my, props)));
            ix.live_props.set(Some(props));
            ix.dragging_zone.set(None);
            ix.live_drag_pos.set(None);
            return;
        }

        // Priority 2: Click-to-select component (and start component drag in Edit Layout mode)
        let edit_mode = store::state().with(|s| s.preview_edit_layout.get_untracked());
        let placements = compute_zone_placements(w, h, props, &cfg, None);

        if let Some(hit) = hit_test_placements(&placements, mx, my) {
            store::set_target(EditTarget::Zone(hit.zone_id.clone()));
            if edit_mode {
                ix.dragging_zone.set(Some(hit.zone_id.clone()));
                ix.drag_offset.set((mx - hit.cx, my - hit.cy));
                ix.live_drag_pos.set(Some((hit.zone_id.clone(), hit.nx, hit.ny)));
            }
        } else {
            store::set_target(EditTarget::Global);
            ix.dragging_zone.set(None);
            ix.live_drag_pos.set(None);
        }
    })
    .on_mouse_move(move |ev: &MouseEvent| {
        let (mx, my) = (ev.position.x.0, ev.position.y.0);
        let w = ix.stage_w.get_untracked().max(420.0);

        if let Some((edge, sx, sy, start_p)) = ix.resizing_edge.get_untracked() {
            if ev.pressed_button.is_some() {
                let (dx, dy) = (mx - sx, my - sy);
                let (next_w, next_h) = match edge {
                    ResizeEdge::Left => (start_p.width - (dx * 2.0) / BASE_BODY_L, start_p.height),
                    ResizeEdge::Right => (start_p.width + (dx * 2.0) / BASE_BODY_L, start_p.height),
                    ResizeEdge::Bottom => (start_p.width, start_p.height + dy / BASE_STAGE_H),
                    ResizeEdge::BottomRight => (
                        start_p.width + (dx * 2.0) / BASE_BODY_L,
                        start_p.height + dy / BASE_STAGE_H,
                    ),
                };
                ix.live_props.set(Some(ChassisProportions::clamped(next_w, next_h)));
                return;
            }
            commit_active_resize();
        }

        let cfg = effective_config_untracked();
        let props = ix.live_props.get_untracked().unwrap_or(cfg.chassis_proportions);
        let h = stage_height_for_props(props);
        let edit_mode = store::state().with(|s| s.preview_edit_layout.get_untracked());

        if let Some(drag_id) = ix.dragging_zone.get_untracked() {
            if ev.pressed_button.is_some() && edit_mode {
                let metrics = ChassisMetrics::compute(w, h, props);
                let (off_x, off_y) = ix.drag_offset.get_untracked();
                let (nx, ny) = metrics.screen_to_norm(mx - off_x, my - off_y);
                ix.live_drag_pos.set(Some((drag_id, nx, ny)));
                return;
            }
            commit_active_drag();
        }

        let metrics = ChassisMetrics::compute(w, h, props);
        let next_edge = hit_test_resize_edge(&metrics, mx, my);
        if ix.hovered_edge.get_untracked() != next_edge {
            ix.hovered_edge.set(next_edge);
        }
        if next_edge.is_some() {
            if ix.hovered_zone.get_untracked().is_some() {
                ix.hovered_zone.set(None);
            }
            return;
        }

        let placements = compute_zone_placements(w, h, props, &cfg, None);
        let next_hover = hit_test_placements(&placements, mx, my).map(|p| p.zone_id.clone());
        if ix.hovered_zone.get_untracked() != next_hover {
            ix.hovered_zone.set(next_hover);
        }
    })
    .on_mouse_up(move |_ev: &MouseEvent| {
        commit_active_drag();
    })
    .on_mouse_leave(move |_: &MouseEvent| {
        commit_active_drag();
        if ix.hovered_edge.get_untracked().is_some() {
            ix.hovered_edge.set(None);
        }
        if ix.hovered_zone.get_untracked().is_some() {
            ix.hovered_zone.set(None);
        }
    })
}

fn cursor_for_resize_edge(edge: ResizeEdge) -> Cursor {
    match edge {
        ResizeEdge::Left | ResizeEdge::Right => Cursor::EwResize,
        ResizeEdge::Bottom => Cursor::NsResize,
        ResizeEdge::BottomRight => Cursor::NwseResize,
    }
}

fn hit_test_resize_edge(m: &ChassisMetrics, mx: f32, my: f32) -> Option<ResizeEdge> {
    let corner_x = m.ox + m.body_l + m.depth_x * 0.72;
    let corner_y = m.oy + m.case_h - m.depth_y * 0.25;
    if (mx - corner_x).abs() <= 16.0 && (my - corner_y).abs() <= 16.0 {
        return Some(ResizeEdge::BottomRight);
    }

    let left_x = m.ox;
    if (mx - left_x).abs() <= 13.0 && my >= m.oy + 8.0 && my <= m.oy + m.case_h - 8.0 {
        return Some(ResizeEdge::Left);
    }

    let right_x = m.ox + m.body_l + m.depth_x;
    if (mx - right_x).abs() <= 13.0
        && my >= m.oy - m.depth_y + 8.0
        && my <= m.oy + m.case_h - m.depth_y - 8.0
    {
        return Some(ResizeEdge::Right);
    }

    let bot_y = m.oy + m.case_h;
    if (my - bot_y).abs() <= 12.0 && mx >= m.ox + 18.0 && mx <= m.ox + m.body_l - 18.0 {
        return Some(ResizeEdge::Bottom);
    }

    None
}

/// Compact 3-segment PC form-factor switcher (`Compact` / `Mid-Tower` / `Wide Case`) in preview header.
fn chassis_size_quick_pills() -> impl IntoElement {
    let presets: &[(TextKey, ChassisProportions)] = &[
        (TextKey::SizeCompact, ChassisProportions::COMPACT),
        (TextKey::SizeMidTower, ChassisProportions::MID_TOWER),
        (TextKey::SizeWide, ChassisProportions::WIDE_SHOWCASE),
    ];

    view()
        .h(px(26.0))
        .p(px(2.0))
        .rounded(px(7.0))
        .bg(theme::bg_surface())
        .border_1()
        .border_color(theme::border_subtle())
        .flex_row()
        .items_center()
        .gap_0p5()
        .children(presets.iter().copied().map(|(label_key, target_props)| {
            let is_active = move || {
                let cur = store::chassis_proportions();
                (cur.width - target_props.width).abs() < 0.05
                    && (cur.height - target_props.height).abs() < 0.06
            };
            button()
                .on_press(move || store::set_chassis_proportions(target_props))
                .cursor_pointer()
                .h(px(20.0))
                .px_2()
                .rounded(px(5.0))
                .bg(move || {
                    if is_active() {
                        theme::accent_cyan_dim()
                    } else {
                        theme::transparent()
                    }
                })
                .hover(move |s| {
                    if is_active() {
                        s.bg(theme::accent_cyan_dim())
                    } else {
                        s.bg(theme::bg_hover())
                    }
                })
                .items_center()
                .justify_center()
                .child(
                    text(move || tr(store::lang(), label_key))
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(move || {
                            if is_active() {
                                theme::accent_cyan()
                            } else {
                                theme::text_muted()
                            }
                        }),
                )
        }))
}

// ===========================================================================
// 3. Slim Contextual Footer Strip (Click Hint / Drag Hint + Mount Pills)
// ===========================================================================

fn preview_footer_strip() -> impl IntoElement {
    let edit_layout = store::preview_edit_layout;

    view()
        .w_full()
        .px_4()
        .py_2()
        .bg(theme::bg_surface())
        .border_t_1()
        .border_color(theme::border_subtle())
        .flex_row()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap_2p5()
        .child(
            // Left: Contextual click or drag instruction
            view()
                .flex_row()
                .items_center()
                .gap_1p5()
                .child(when(edit_layout, || {
                    icons::svg_icon_adaptive(ICON_MOVE, 12.5, theme::accent_cyan())
                }))
                .child(
                    text(move || {
                        let lang = store::lang();
                        if edit_layout() {
                            tr(lang, TextKey::PreviewDragHint)
                        } else {
                            tr(lang, TextKey::PreviewClickHint)
                        }
                    })
                    .text_xs()
                    .text_color(move || {
                        if edit_layout() {
                            theme::accent_cyan()
                        } else {
                            theme::text_muted()
                        }
                    }),
                ),
        )
        .child(
            // Right: Selected target badge OR Mount Orientation Pills when editing layout
            dynamic(move || {
                let is_editing = store::preview_edit_layout();
                let tgt = store::state().with(|s| s.target.get());
                let cfg = store::effective_studio_config();

                untracked(move || {
                    if is_editing {
                        if let EditTarget::Zone(ref zid) = tgt {
                            if let Some(zone) = cfg.zones.iter().find(|z| &z.id == zid) {
                                let mounts: Option<&'static [ChassisMount]> = match zone.kind {
                                    ZoneKind::CaseFan => Some(ChassisMount::FAN_MOUNTS),
                                    ZoneKind::Gpu => Some(ChassisMount::GPU_MOUNTS),
                                    _ => None,
                                };
                                if let Some(mount_list) = mounts {
                                    return mount_selector_pills(zone.id.clone(), zone.name.clone(), zone.kind, mount_list)
                                        .into_element();
                                }
                            }
                        }
                    }
                    selected_target_pill().into_element()
                })
            }),
        )
}

fn selected_target_pill() -> impl IntoElement {
    view()
        .px_2p5()
        .py_0p5()
        .rounded_full()
        .bg(theme::accent_cyan_dim())
        .border_1()
        .border_color(theme::border_default())
        .flex_row()
        .items_center()
        .gap_1p5()
        .child(
            when(
                || matches!(store::state().with(|s| s.target.get()), EditTarget::Global),
                || icons::svg_icon_adaptive(ICON_LINK, 11.5, theme::accent_cyan()),
            )
            .otherwise(|| {
                view().size(px(6.5)).rounded_full().bg(move || {
                    let cfg = store::effective_studio_config();
                    let tgt = store::state().with(|s| s.target.get());
                    if !cfg.master_power {
                        return theme::text_muted();
                    }
                    if let EditTarget::Zone(ref id) = tgt {
                        if let Some(z) = cfg.zones.iter().find(|z| &z.id == id) {
                            if !z.enabled {
                                return theme::text_muted();
                            }
                            let c = if cfg.sync_all {
                                cfg.global_effect.primary
                            } else {
                                z.effect.primary
                            };
                            return theme::solid(rgb_u8(c.r, c.g, c.b));
                        }
                    }
                    theme::accent_cyan()
                })
            }),
        )
        .child(
            text(move || {
                let lang = store::lang();
                let tgt = store::state().with(|s| s.target.get());
                let cfg = store::effective_studio_config();
                match tgt {
                    EditTarget::Global => tr(lang, TextKey::ScopeSyncAll).to_string(),
                    EditTarget::Zone(ref id) => cfg
                        .zones
                        .iter()
                        .find(|z| &z.id == id)
                        .map(|z| z.name.clone())
                        .unwrap_or_else(|| tr(lang, TextKey::ScopeSyncAll).to_string()),
                }
            })
            .text_xs()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(theme::accent_cyan()),
        )
}

fn mount_selector_pills(
    zone_id: String,
    zone_name: String,
    zone_kind: ZoneKind,
    mounts: &'static [ChassisMount],
) -> impl IntoElement {
    let mut row = view()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap_1()
        .child(
            text(move || format!("{zone_name}:"))
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme::text_secondary())
                .mr_1(),
        );

    let zid: Arc<str> = Arc::from(zone_id.as_str());
    for &mount in mounts {
        let zid_active = Arc::clone(&zid);
        let zid_click = Arc::clone(&zid);
        let is_active = computed(move || {
            let cfg = store::effective_studio_config();
            let cur = cfg
                .zones
                .iter()
                .find(|z| z.id.as_str() == zid_active.as_ref())
                .and_then(|z| z.layout.map(|l| l.mount))
                .unwrap_or_else(|| default_mount_for_kind(zone_kind));
            cur == mount
        });

        row = row.child(
            toggle_button(
                22.0,
                6.0,
                TogglePalette::cyan_card(),
                move || is_active.get(),
                move || apply_zone_mount(&zid_click, mount),
            )
            .px_2()
            .hover(|s| s.bg(theme::bg_hover()))
            .justify_center()
            .child(
                text(move || mount_label(store::lang(), mount))
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(move || {
                        if is_active.get() {
                            theme::accent_cyan()
                        } else {
                            theme::text_secondary()
                        }
                    }),
            ),
        );
    }

    row
}

fn mount_label(lang: ResolvedLang, mount: ChassisMount) -> &'static str {
    let key = match mount {
        ChassisMount::Auto => TextKey::MountAuto,
        ChassisMount::Rear => TextKey::MountRear,
        ChassisMount::Top => TextKey::MountTop,
        ChassisMount::Side => TextKey::MountSide,
        ChassisMount::Bottom => TextKey::MountBottom,
        ChassisMount::Front => TextKey::MountFront,
        ChassisMount::GpuHorizontal => TextKey::MountGpuHorizontal,
        ChassisMount::GpuVertical => TextKey::MountGpuVertical,
    };
    tr(lang, key)
}

fn default_mount_for_kind(kind: ZoneKind) -> ChassisMount {
    match kind {
        ZoneKind::Gpu => ChassisMount::GpuHorizontal,
        _ => ChassisMount::Auto,
    }
}

/// Applies a new `ChassisMount` to a zone, snapping cleanly onto the matching 3D chassis rail
/// so switching e.g. Top <-> Side <-> Bottom <-> Rear <-> Front feels immediately intuitive.
fn apply_zone_mount(zone_id: &str, mount: ChassisMount) {
    let cfg = effective_config_untracked();
    let existing = cfg.zones.iter().find(|z| z.id == zone_id);
    let (nx, ny) = match mount {
        ChassisMount::Rear => (0.09, 0.39),
        ChassisMount::Top => (0.48, 0.14),
        ChassisMount::Side => (0.81, 0.49),
        ChassisMount::Bottom => (0.48, 0.85),
        ChassisMount::Front => (0.91, 0.48),
        ChassisMount::GpuHorizontal => existing
            .and_then(|z| z.layout.map(|l| (l.x, l.y)))
            .unwrap_or((0.42, 0.65)),
        ChassisMount::GpuVertical => existing
            .and_then(|z| z.layout.map(|l| (l.x, l.y)))
            .unwrap_or((0.45, 0.62)),
        ChassisMount::Auto => {
            // Recompute smart default coordinates for this zone
            let default_xy = existing
                .map(|z| smart_default_layout_for_zone(&cfg, &z.id))
                .unwrap_or((0.48, 0.48));
            default_xy
        }
    };
    store::set_zone_layout(zone_id, ChassisSlotLayout::clamped(nx, ny, mount));
}

// ===========================================================================
// 4. 3D Dual-Chamber Chassis Geometry & Shared Hit-Testing / Placement Engine
// ===========================================================================

#[derive(Debug, Clone, Copy)]
struct RectF {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

impl RectF {
    fn from_center(cx: f32, cy: f32, half_w: f32, half_h: f32) -> Self {
        Self {
            x: cx - half_w,
            y: cy - half_h,
            w: half_w * 2.0,
            h: half_h * 2.0,
        }
    }

    fn contains(&self, px: f32, py: f32) -> bool {
        px >= self.x && px <= self.x + self.w && py >= self.y && py <= self.y + self.h
    }

    fn union(self, other: Self) -> Self {
        let min_x = self.x.min(other.x);
        let min_y = self.y.min(other.y);
        let max_x = (self.x + self.w).max(other.x + other.w);
        let max_y = (self.y + self.h).max(other.y + other.h);
        Self {
            x: min_x,
            y: min_y,
            w: (max_x - min_x).max(1.0),
            h: (max_y - min_y).max(1.0),
        }
    }

    fn expand(self, pad: f32) -> Self {
        Self {
            x: self.x - pad,
            y: self.y - pad,
            w: self.w + pad * 2.0,
            h: self.h + pad * 2.0,
        }
    }

    fn clamp_within(self, max_w: f32, max_h: f32, margin: f32) -> Self {
        let x0 = self.x.clamp(margin, (max_w - margin - 4.0).max(margin));
        let y0 = self.y.clamp(margin, (max_h - margin - 4.0).max(margin));
        let x1 = (self.x + self.w).clamp(x0 + 4.0, (max_w - margin).max(x0 + 4.0));
        let y1 = (self.y + self.h).clamp(y0 + 4.0, (max_h - margin).max(y0 + 4.0));
        Self {
            x: x0,
            y: y0,
            w: x1 - x0,
            h: y1 - y0,
        }
    }
}

/// Exact 3D oblique-cabinet projection metrics for the dual-chamber panoramic PC chassis.
///
/// Coordinate axes inside the 3D tower:
/// - `x ∈ [0, body_l]`: Rear I/O wall (`0`) to Front glass seam (`body_l`)
/// - `y ∈ [0, case_h]`: Top radiator roof (`0`) to Bottom case deck (`case_h`)
/// - `z ∈ [0, 1]`: Near tempered glass (`0.0`) receding to Back motherboard tray (`1.0`)
///
/// Projection: `proj(x, y, z) = (ox + x + z * depth_x, oy + y - z * depth_y)`.
#[derive(Debug, Clone, Copy)]
struct ChassisMetrics {
    stage_w: f32,
    stage_h: f32,
    ox: f32,
    oy: f32,
    body_l: f32,
    case_h: f32,
    depth_x: f32,
    depth_y: f32,
    shroud_h: f32,
    /// Interior screen bounds corresponding to `nx ∈ [0.08..=0.92]`, `ny ∈ [0.10..=0.90]`.
    left_x: f32,
    right_x: f32,
    top_y: f32,
    bot_y: f32,
}

impl ChassisMetrics {
    fn compute(stage_w: f32, stage_h: f32, props: ChassisProportions) -> Self {
        let w = stage_w.max(420.0);
        let h = stage_h.max(240.0);
        let case_h = (h - 76.0).clamp(176.0, 344.0);
        let depth_x = (case_h * 0.25).clamp(42.0, 74.0);
        let depth_y = (depth_x * 0.34).clamp(14.0, 25.0);
        let max_body_l = (w - depth_x - 44.0).max(236.0);
        let body_l = (BASE_BODY_L * props.width.clamp(0.58, 1.35)).clamp(232.0, max_body_l);
        let total_w = body_l + depth_x;
        let ox = (w - total_w) * 0.5;
        let oy = 18.0 + depth_y;
        let shroud_h = (case_h * 0.135).clamp(26.0, 42.0);

        let left_x = ox + depth_x * 0.44;
        let right_x = ox + body_l + depth_x * 0.50;
        let top_y = oy + 12.0;
        let bot_y = oy + case_h - (shroud_h * 0.55);

        Self {
            stage_w: w,
            stage_h: h,
            ox,
            oy,
            body_l,
            case_h,
            depth_x,
            depth_y,
            shroud_h,
            left_x,
            right_x,
            top_y,
            bot_y,
        }
    }

    #[inline]
    fn proj(&self, x: f32, y: f32, z: f32) -> (f32, f32) {
        (
            self.ox + x + z * self.depth_x,
            self.oy + y - z * self.depth_y,
        )
    }

    /// Convert normalized interior coordinates `(0.08..=0.92, 0.10..=0.90)` to canvas `(cx, cy)`.
    #[inline]
    fn norm_to_screen(&self, nx: f32, ny: f32) -> (f32, f32) {
        let u = ((nx.clamp(0.08, 0.92) - 0.08) / 0.84).clamp(0.0, 1.0);
        let v = ((ny.clamp(0.10, 0.90) - 0.10) / 0.80).clamp(0.0, 1.0);
        (
            self.left_x + u * (self.right_x - self.left_x),
            self.top_y + v * (self.bot_y - self.top_y),
        )
    }

    /// Inverse conversion from canvas `(sx, sy)` back to normalized `(nx, ny)` clamped to chassis interior.
    #[inline]
    fn screen_to_norm(&self, sx: f32, sy: f32) -> (f32, f32) {
        let u = ((sx - self.left_x) / (self.right_x - self.left_x).max(1.0)).clamp(0.0, 1.0);
        let v = ((sy - self.top_y) / (self.bot_y - self.top_y).max(1.0)).clamp(0.0, 1.0);
        (0.08 + u * 0.84, 0.10 + v * 0.80)
    }

    /// Total safe visual clamping rectangle strictly inside the 3D chassis outer envelope.
    fn chassis_clip_bounds(&self) -> (f32, f32, f32, f32) {
        (
            self.ox + 5.0,
            self.oy - self.depth_y + 5.0,
            self.ox + self.body_l + self.depth_x - 5.0,
            self.oy + self.case_h - 5.0,
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RenderPlacementMode {
    FanRear,
    FanTop,
    FanSide,
    FanBottom,
    FanFront,
    /// Coordinated 3-top-radiator + N-side-intake showcase bank for 4..8 fan zones in Auto mode.
    FanAutoSplitTopSide,
    GpuHorizontal,
    GpuVertical,
    AioPump,
    LedStrip,
    Motherboard,
    Ram,
}

#[derive(Debug, Clone)]
struct FanUnitSpec {
    cx: f32,
    cy: f32,
    radius: f32,
    matrix: [f32; 6],
    /// Local LED slice index among the zone's fans
    unit_idx: usize,
    /// Visual sub-rail group (0 = primary rail, 1 = secondary side rail in AutoSplit)
    group: u8,
}

#[derive(Debug, Clone)]
struct ResolvedZonePlacement {
    zone_index: usize,
    zone_id: String,
    nx: f32,
    ny: f32,
    render_mode: RenderPlacementMode,
    cx: f32,
    cy: f32,
    primary_box: RectF,
    hit_boxes: Vec<RectF>,
    fan_units: Vec<FanUnitSpec>,
    z_order: u8,
}

const MATRIX_IDENTITY: [f32; 6] = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
/// Horizontal top/bottom deck perspective: unforeshortened X scale `0.96` matches
/// vertical side-wall Y scale `0.96` 1:1 so every 120mm fan shares identical physical size.
const MATRIX_HORIZ_DECK: [f32; 6] = [0.96, 0.0, -0.44, 0.48, 0.0, 0.0];

/// Exact 3D side-wall affine matrix parallel to the chassis oblique projection `(depth_x, -depth_y)`.
#[inline]
fn matrix_wall_side_angled(m: &ChassisMetrics) -> [f32; 6] {
    let sx = 0.56_f32;
    let slope = (m.depth_y / m.depth_x.max(1.0)).clamp(0.24, 0.42);
    [sx, -sx * slope, 0.0, 0.96, 0.0, 0.0]
}

/// Unified physical 120mm fan radius shared across rear, side-wall, top-radiator, and bottom-deck fans
/// so all fans in the 3D chassis look identically sized regardless of orientation.
#[inline]
fn standard_fan_radius(m: &ChassisMetrics) -> f32 {
    let by_h = (m.case_h * 0.112).clamp(21.0, 30.5);
    let by_depth = ((m.depth_x * 0.44) / 0.56).clamp(21.0, 30.5);
    by_h.min(by_depth)
}

fn visible_zone_indices(cfg: &AppConfig) -> Vec<usize> {
    let enabled: Vec<usize> = cfg
        .zones
        .iter()
        .enumerate()
        .filter(|(_, z)| z.enabled)
        .map(|(i, _)| i)
        .collect();
    if enabled.is_empty() {
        (0..cfg.zones.len()).collect()
    } else {
        enabled
    }
}

/// Computes smart default `(nx, ny)` for a specific zone ID without reading persisted `layout`.
fn smart_default_layout_for_zone(cfg: &AppConfig, target_zone_id: &str) -> (f32, f32) {
    let vis = visible_zone_indices(cfg);
    let mut small_fan_seen = 0usize;
    let mut large_fan_seen = 0usize;
    let mut strip_seen = 0usize;
    let mut gpu_seen = 0usize;

    for idx in vis {
        let z = &cfg.zones[idx];
        let xy = default_slot_for_zone(
            z,
            &mut small_fan_seen,
            &mut large_fan_seen,
            &mut strip_seen,
            &mut gpu_seen,
        )
        .0;
        if z.id == target_zone_id {
            return xy;
        }
    }
    (0.48, 0.48)
}

fn default_slot_for_zone(
    zone: &ZoneConfig,
    small_fan_seen: &mut usize,
    large_fan_seen: &mut usize,
    strip_seen: &mut usize,
    gpu_seen: &mut usize,
) -> ((f32, f32), RenderPlacementMode) {
    match zone.kind {
        ZoneKind::CaseFan => {
            let count = zone.device_count.clamp(1, 8);
            if count <= 2 {
                let slot = *small_fan_seen;
                *small_fan_seen += 1;
                match slot {
                    0 => ((0.09, 0.42), RenderPlacementMode::FanRear),
                    1 => ((0.48, 0.88), RenderPlacementMode::FanBottom),
                    _ => ((0.91, 0.48), RenderPlacementMode::FanFront),
                }
            } else {
                let slot = *large_fan_seen;
                *large_fan_seen += 1;
                match slot {
                    0 if count >= 4 => ((0.46, 0.88), RenderPlacementMode::FanAutoSplitTopSide),
                    0 => ((0.48, 0.88), RenderPlacementMode::FanBottom),
                    1 => ((0.48, 0.14), RenderPlacementMode::FanTop),
                    _ => ((0.81, 0.49), RenderPlacementMode::FanSide),
                }
            }
        }
        ZoneKind::Gpu => {
            let slot = *gpu_seen;
            *gpu_seen += 1;
            let ny = if slot == 0 { 0.56 } else { 0.74 };
            ((0.41, ny), RenderPlacementMode::GpuHorizontal)
        }
        ZoneKind::AioPump => ((0.38, 0.34), RenderPlacementMode::AioPump),
        ZoneKind::Ram => ((0.55, 0.33), RenderPlacementMode::Ram),
        ZoneKind::Motherboard => ((0.33, 0.46), RenderPlacementMode::Motherboard),
        ZoneKind::LedStrip | ZoneKind::Custom => {
            let slot = *strip_seen;
            *strip_seen += 1;
            let ny = if slot == 0 { 0.88 } else { 0.12 };
            ((0.49, ny), RenderPlacementMode::LedStrip)
        }
    }
}

/// Shared layout & hit-box solver used identically by BOTH the 3D renderer and mouse hit-testing!
fn compute_zone_placements(
    stage_w: f32,
    stage_h: f32,
    props: ChassisProportions,
    cfg: &AppConfig,
    live_drag: Option<(&str, f32, f32)>,
) -> Vec<ResolvedZonePlacement> {
    let m = ChassisMetrics::compute(stage_w, stage_h, props);
    let vis = visible_zone_indices(cfg);
    let mut small_fan_seen = 0usize;
    let mut large_fan_seen = 0usize;
    let mut strip_seen = 0usize;
    let mut gpu_seen = 0usize;

    let mut placements = Vec::with_capacity(vis.len());

    for z_idx in vis {
        let zone = &cfg.zones[z_idx];
        let ((def_nx, def_ny), def_mode) = default_slot_for_zone(
            zone,
            &mut small_fan_seen,
            &mut large_fan_seen,
            &mut strip_seen,
            &mut gpu_seen,
        );

        let (mut nx, mut ny, stored_mount) = match zone.layout {
            Some(l) => (l.x.clamp(0.08, 0.92), l.y.clamp(0.10, 0.90), l.mount),
            None => (def_nx, def_ny, default_mount_for_kind(zone.kind)),
        };

        if let Some((drag_id, dx, dy)) = live_drag {
            if drag_id == zone.id {
                nx = dx.clamp(0.08, 0.92);
                ny = dy.clamp(0.10, 0.90);
            }
        }

        let render_mode = match zone.kind {
            ZoneKind::CaseFan => match stored_mount {
                ChassisMount::Auto => def_mode,
                ChassisMount::Rear => RenderPlacementMode::FanRear,
                ChassisMount::Top => RenderPlacementMode::FanTop,
                ChassisMount::Side => RenderPlacementMode::FanSide,
                ChassisMount::Bottom => RenderPlacementMode::FanBottom,
                ChassisMount::Front => RenderPlacementMode::FanFront,
                _ => def_mode,
            },
            ZoneKind::Gpu => match stored_mount {
                ChassisMount::GpuVertical => RenderPlacementMode::GpuVertical,
                _ => RenderPlacementMode::GpuHorizontal,
            },
            ZoneKind::AioPump => RenderPlacementMode::AioPump,
            ZoneKind::LedStrip | ZoneKind::Custom => RenderPlacementMode::LedStrip,
            ZoneKind::Motherboard => RenderPlacementMode::Motherboard,
            ZoneKind::Ram => RenderPlacementMode::Ram,
        };

        let (raw_cx, raw_cy) = m.norm_to_screen(nx, ny);
        let (def_cx, def_cy) = m.norm_to_screen(def_nx, def_ny);

        let (cx, cy, primary_box, hit_boxes, fan_units, z_order) = match render_mode {
            RenderPlacementMode::FanAutoSplitTopSide
            | RenderPlacementMode::FanTop
            | RenderPlacementMode::FanBottom
            | RenderPlacementMode::FanRear
            | RenderPlacementMode::FanFront
            | RenderPlacementMode::FanSide => {
                let count = zone.device_count.clamp(1, 8) as usize;
                let (units, pbox, hboxes) = compute_fan_group_geometry(
                    &m,
                    render_mode,
                    count,
                    (raw_cx, raw_cy),
                    (raw_cx - def_cx, raw_cy - def_cy),
                );
                (raw_cx, raw_cy, pbox, hboxes, units, 3u8)
            }
            RenderPlacementMode::GpuHorizontal => {
                let card_w = (m.body_l * 0.47).clamp(112.0, 246.0);
                let side_h = (m.case_h * 0.135).clamp(24.0, 34.0);
                let extrude_dx = (m.depth_x * 0.48).clamp(20.0, 36.0);
                let extrude_dy = (m.depth_y * 0.50).clamp(8.0, 13.0);
                let (min_x, min_y, max_x, max_y) = m.chassis_clip_bounds();
                let clamped_cx = raw_cx.clamp(
                    min_x + card_w * 0.5 + 8.0,
                    (max_x - card_w * 0.5 - extrude_dx - 4.0).max(min_x + card_w * 0.5 + 8.0),
                );
                let clamped_cy = raw_cy.clamp(
                    min_y + side_h * 0.5 + extrude_dy + 4.0,
                    (max_y - side_h * 0.5 - 6.0).max(min_y + side_h * 0.5 + extrude_dy + 4.0),
                );
                let b = RectF {
                    x: clamped_cx - card_w * 0.5 - 5.0,
                    y: clamped_cy - side_h * 0.5 - extrude_dy - 2.0,
                    w: card_w + extrude_dx + 8.0,
                    h: side_h + extrude_dy + 6.0,
                }
                .clamp_within(m.stage_w, m.stage_h, 4.0);
                (clamped_cx, clamped_cy, b, vec![b], Vec::new(), 6u8)
            }
            RenderPlacementMode::GpuVertical => {
                let card_w = (m.body_l * 0.45).clamp(110.0, 236.0);
                let card_h = (m.case_h * 0.29).clamp(50.0, 74.0);
                let extrude_dx = 12.0;
                let extrude_dy = 4.5;
                let (min_x, min_y, max_x, max_y) = m.chassis_clip_bounds();
                let clamped_cx = raw_cx.clamp(
                    min_x + card_w * 0.5 + 8.0,
                    (max_x - card_w * 0.5 - extrude_dx - 4.0).max(min_x + card_w * 0.5 + 8.0),
                );
                let clamped_cy = raw_cy.clamp(
                    min_y + card_h * 0.5 + extrude_dy + 4.0,
                    (max_y - card_h * 0.5 - 6.0).max(min_y + card_h * 0.5 + extrude_dy + 4.0),
                );
                let b = RectF {
                    x: clamped_cx - card_w * 0.5 - 4.0,
                    y: clamped_cy - card_h * 0.5 - extrude_dy - 2.0,
                    w: card_w + extrude_dx + 7.0,
                    h: card_h + extrude_dy + 6.0,
                }
                .clamp_within(m.stage_w, m.stage_h, 4.0);
                (clamped_cx, clamped_cy, b, vec![b], Vec::new(), 6u8)
            }
            RenderPlacementMode::AioPump => {
                let r = (m.case_h * 0.145).clamp(24.0, 33.0);
                let (min_x, min_y, max_x, max_y) = m.chassis_clip_bounds();
                let clamped_cx = raw_cx.clamp(min_x + r + 8.0, max_x - r - 8.0);
                let clamped_cy = raw_cy.clamp(min_y + r + 8.0, max_y - r - 8.0);
                let b = RectF::from_center(clamped_cx, clamped_cy, r + 5.0, r + 5.0)
                    .clamp_within(m.stage_w, m.stage_h, 4.0);
                (clamped_cx, clamped_cy, b, vec![b], Vec::new(), 4u8)
            }
            RenderPlacementMode::Ram => {
                let total_w = (m.body_l * 0.115).clamp(44.0, 60.0);
                let stick_h = (m.case_h * 0.30).clamp(56.0, 72.0);
                let (min_x, min_y, max_x, max_y) = m.chassis_clip_bounds();
                let clamped_cx = raw_cx.clamp(min_x + total_w * 0.5 + 6.0, max_x - total_w * 0.5 - 6.0);
                let clamped_cy = raw_cy.clamp(min_y + stick_h * 0.5 + 6.0, max_y - stick_h * 0.5 - 6.0);
                let b = RectF::from_center(clamped_cx, clamped_cy, total_w * 0.5 + 5.0, stick_h * 0.5 + 5.0)
                    .clamp_within(m.stage_w, m.stage_h, 4.0);
                (clamped_cx, clamped_cy, b, vec![b], Vec::new(), 2u8)
            }
            RenderPlacementMode::Motherboard => {
                let half_w = (m.body_l * 0.14).clamp(52.0, 74.0);
                let half_h = (m.case_h * 0.27).clamp(48.0, 64.0);
                let (min_x, min_y, max_x, max_y) = m.chassis_clip_bounds();
                let clamped_cx = raw_cx.clamp(min_x + half_w + 6.0, max_x - half_w - 6.0);
                let clamped_cy = raw_cy.clamp(min_y + half_h + 6.0, max_y - half_h - 6.0);
                let b = RectF::from_center(clamped_cx, clamped_cy, half_w, half_h)
                    .clamp_within(m.stage_w, m.stage_h, 4.0);
                (clamped_cx, clamped_cy, b, vec![b], Vec::new(), 1u8)
            }
            RenderPlacementMode::LedStrip => {
                let strip_w = (m.body_l * 0.58).clamp(180.0, 320.0);
                let strip_h = 16.0;
                let (min_x, min_y, max_x, max_y) = m.chassis_clip_bounds();
                let clamped_cx = raw_cx.clamp(min_x + strip_w * 0.5 + 6.0, max_x - strip_w * 0.5 - 6.0);
                let clamped_cy = raw_cy.clamp(min_y + 12.0, max_y - 10.0);
                let b = RectF::from_center(clamped_cx, clamped_cy, strip_w * 0.5 + 4.0, strip_h * 0.5 + 4.0)
                    .clamp_within(m.stage_w, m.stage_h, 4.0);
                (clamped_cx, clamped_cy, b, vec![b], Vec::new(), 5u8)
            }
        };

        placements.push(ResolvedZonePlacement {
            zone_index: z_idx,
            zone_id: zone.id.clone(),
            nx,
            ny,
            render_mode,
            cx,
            cy,
            primary_box,
            hit_boxes,
            fan_units,
            z_order,
        });
    }

    // Painter's back-to-front order (hit-testing reverses this to pick frontmost component first)
    placements.sort_by_key(|p| (p.z_order, p.zone_index));
    placements
}

fn hit_test_placements<'a>(
    placements: &'a [ResolvedZonePlacement],
    mx: f32,
    my: f32,
) -> Option<&'a ResolvedZonePlacement> {
    placements
        .iter()
        .rev()
        .find(|p| p.hit_boxes.iter().any(|b| b.contains(mx, my)))
}

fn transformed_fan_half_extents(matrix: [f32; 6], radius: f32) -> (f32, f32) {
    let hx = (matrix[0].abs() + matrix[2].abs()) * radius * 1.04;
    let hy = (matrix[1].abs() + matrix[3].abs()) * radius * 1.04;
    (hx, hy)
}

fn compute_fan_group_geometry(
    m: &ChassisMetrics,
    mode: RenderPlacementMode,
    count: usize,
    (anchor_cx, anchor_cy): (f32, f32),
    (drag_dx, drag_dy): (f32, f32),
) -> (Vec<FanUnitSpec>, RectF, Vec<RectF>) {
    let (min_x, min_y, max_x, max_y) = m.chassis_clip_bounds();
    let mut units = Vec::with_capacity(count);

    match mode {
        RenderPlacementMode::FanAutoSplitTopSide => {
            // Coordinated dual-rail showcase: 3 horizontal deck fans + remaining right side-wall fans!
            let top_n = if count <= 4 { 2 } else { 3 };
            let side_n = count.saturating_sub(top_n).max(1);
            let std_r = standard_fan_radius(m);

            // Horizontal deck rail (top radiator or dragged onto bottom PSU shroud deck)
            let max_r_by_deck_w =
                ((m.body_l * 0.88) / (top_n as f32 * 2.06 + 0.90)).clamp(16.0, 30.5);
            let top_r = std_r.min(max_r_by_deck_w);
            let (top_hx, top_hy) = transformed_fan_half_extents(MATRIX_HORIZ_DECK, top_r);
            let top_pitch = (top_r * 2.06).min(
                ((m.body_l * 0.86) - 2.0 * top_hx).max(top_r * 1.6)
                    / top_n.saturating_sub(1).max(1) as f32,
            );
            let top_span = top_pitch * (top_n.saturating_sub(1) as f32);
            let deck_center_x = m.ox + m.depth_x * 0.50 + m.body_l * 0.50;
            let top_mid_x = (deck_center_x + drag_dx).clamp(
                min_x + top_span * 0.5 + top_hx + 4.0,
                (max_x - top_span * 0.5 - top_hx - 4.0)
                    .max(min_x + top_span * 0.5 + top_hx + 4.0),
            );
            let deck_bot_limit = (m.oy + m.case_h - m.shroud_h - top_hy - 1.0)
                .min(max_y - top_hy - 4.0);
            let top_y = (deck_bot_limit + drag_dy).clamp(
                min_y + top_hy + 4.0,
                deck_bot_limit.max(min_y + top_hy + 4.0),
            );

            for i in 0..top_n {
                let fx = top_mid_x - top_span * 0.5 + (i as f32) * top_pitch;
                units.push(FanUnitSpec {
                    cx: fx,
                    cy: top_y,
                    radius: top_r,
                    matrix: MATRIX_HORIZ_DECK,
                    unit_idx: i,
                    group: 0,
                });
            }

            // Right-side vertical intake rail mounted FLUSH on the 3D angled right side panel!
            let wall_mat = matrix_wall_side_angled(m);
            let max_r_by_wall_w = ((m.depth_x * 0.44) / wall_mat[0]).clamp(16.0, 30.5);
            let usable_wall_h = (m.case_h - m.shroud_h - 20.0).max(80.0);
            let max_r_by_wall_h = (usable_wall_h / (side_n as f32 * 2.22)).clamp(15.0, 30.5);
            let side_r = std_r.min(max_r_by_wall_w).min(max_r_by_wall_h);
            let (side_hx, side_hy) = transformed_fan_half_extents(wall_mat, side_r);
            let side_pitch = (side_r * 2.12).min((usable_wall_h - 2.0 * side_hy).max(side_r * 1.6) / side_n.saturating_sub(1).max(1) as f32);
            let side_span = side_pitch * (side_n.saturating_sub(1) as f32);

            // Center cleanly inside the right 3D glass wall parallelogram (`z = 0.50`)
            let wall_center_x = m.ox + m.body_l + m.depth_x * 0.50;
            let side_x = wall_center_x.clamp(
                m.ox + m.body_l + side_hx + 2.0,
                (m.ox + m.body_l + m.depth_x - side_hx - 2.0).max(m.ox + m.body_l + side_hx + 2.0),
            );
            let wall_top_y = m.oy - m.depth_y * 0.50 + 10.0;
            let wall_bot_y = m.oy + m.case_h - m.shroud_h - m.depth_y * 0.50 - 8.0;
            let wall_center_y = (wall_top_y + wall_bot_y) * 0.5;
            let side_mid_y = wall_center_y.clamp(
                wall_top_y + side_span * 0.5 + side_hy,
                (wall_bot_y - side_span * 0.5 - side_hy).max(wall_top_y + side_span * 0.5 + side_hy),
            );

            for j in 0..side_n {
                let fy = side_mid_y - side_span * 0.5 + (j as f32) * side_pitch;
                units.push(FanUnitSpec {
                    cx: side_x,
                    cy: fy,
                    radius: side_r,
                    matrix: wall_mat,
                    unit_idx: top_n + j,
                    group: 1,
                });
            }
        }
        RenderPlacementMode::FanTop | RenderPlacementMode::FanBottom => {
            let std_r = standard_fan_radius(m);
            let max_span = m.body_l * 0.86;
            let max_r_by_span = (max_span / (count as f32 * 2.06 + 0.90)).clamp(15.0, 30.5);
            let r = std_r.min(max_r_by_span);
            let (hx, hy) = transformed_fan_half_extents(MATRIX_HORIZ_DECK, r);
            let pitch = (r * 2.06).min(
                (max_span - 2.0 * hx).max(r * 1.4) / count.saturating_sub(1).max(1) as f32,
            );
            let span = pitch * (count.saturating_sub(1) as f32);
            let cx = anchor_cx.clamp(
                min_x + span * 0.5 + hx + 4.0,
                (max_x - span * 0.5 - hx - 4.0).max(min_x + span * 0.5 + hx + 4.0),
            );
            let deck_bot_limit = (m.oy + m.case_h - m.shroud_h - hy - 1.0).min(max_y - hy - 4.0);
            let cy = anchor_cy.clamp(min_y + hy + 4.0, deck_bot_limit.max(min_y + hy + 4.0));
            for i in 0..count {
                let fx = cx - span * 0.5 + (i as f32) * pitch;
                units.push(FanUnitSpec {
                    cx: fx,
                    cy,
                    radius: r,
                    matrix: MATRIX_HORIZ_DECK,
                    unit_idx: i,
                    group: 0,
                });
            }
        }
        RenderPlacementMode::FanRear | RenderPlacementMode::FanFront => {
            let std_r = standard_fan_radius(m);
            let wall_mat = matrix_wall_side_angled(m);
            let max_h = (m.case_h - m.shroud_h - 14.0).max(80.0);
            let rows = count.min(4);
            let cols = (count + rows - 1) / rows;
            let max_r_by_wall = ((m.depth_x * 0.44) / wall_mat[0]).clamp(15.0, 30.5);
            let r = std_r
                .min(max_h / (rows as f32 * 2.18))
                .min(max_r_by_wall)
                .clamp(15.0, 30.5);
            let (hx, hy) = transformed_fan_half_extents(wall_mat, r);
            let pitch_y = r * 2.08;
            let pitch_x = hx * 2.05;
            let span_y = pitch_y * (rows.saturating_sub(1) as f32);
            let span_x = pitch_x * (cols.saturating_sub(1) as f32);
            let cx = anchor_cx.clamp(
                min_x + span_x * 0.5 + hx + 3.0,
                (max_x - span_x * 0.5 - hx - 3.0).max(min_x + span_x * 0.5 + hx + 3.0),
            );
            let cy = anchor_cy.clamp(
                min_y + span_y * 0.5 + hy + 4.0,
                (max_y - span_y * 0.5 - hy - 4.0).max(min_y + span_y * 0.5 + hy + 4.0),
            );
            for i in 0..count {
                let col = i / rows;
                let row = i % rows;
                let fx = cx - span_x * 0.5 + (col as f32) * pitch_x;
                let fy = cy - span_y * 0.5 + (row as f32) * pitch_y;
                units.push(FanUnitSpec {
                    cx: fx,
                    cy: fy,
                    radius: r,
                    matrix: wall_mat,
                    unit_idx: i,
                    group: 0,
                });
            }
        }
        RenderPlacementMode::FanSide => {
            let (cols, rows) = match count {
                1..=3 => (1usize, count),
                4 => (2, 2),
                5..=6 => (2, 3),
                _ => (2, 4),
            };
            let max_h = m.case_h * 0.74;
            let r = standard_fan_radius(m)
                .min(max_h / (rows as f32 * 2.20))
                .clamp(14.5, 30.5);
            let pitch = r * 2.16;
            let span_x = pitch * (cols.saturating_sub(1) as f32);
            let span_y = pitch * (rows.saturating_sub(1) as f32);
            let cx = anchor_cx.clamp(
                min_x + span_x * 0.5 + r + 4.0,
                (max_x - span_x * 0.5 - r - 4.0).max(min_x + span_x * 0.5 + r + 4.0),
            );
            let cy = anchor_cy.clamp(
                min_y + span_y * 0.5 + r + 4.0,
                (max_y - span_y * 0.5 - r - 4.0).max(min_y + span_y * 0.5 + r + 4.0),
            );
            for i in 0..count {
                let col = i % cols;
                let row = i / cols;
                let row_items = if row + 1 == rows && count % cols != 0 {
                    count % cols
                } else {
                    cols
                };
                let row_span = pitch * (row_items.saturating_sub(1) as f32);
                let fx = cx - row_span * 0.5 + (col as f32) * pitch;
                let fy = cy - span_y * 0.5 + (row as f32) * pitch;
                units.push(FanUnitSpec {
                    cx: fx,
                    cy: fy,
                    radius: r,
                    matrix: MATRIX_IDENTITY,
                    unit_idx: i,
                    group: 0,
                });
            }
        }
        _ => {}
    }

    // Build tight per-group bounding boxes so split Top+Side rails NEVER steal clicks from GPU/AIO!
    let mut group0: Option<RectF> = None;
    let mut group1: Option<RectF> = None;
    for u in &units {
        let (hx, hy) = transformed_fan_half_extents(u.matrix, u.radius);
        let rect = RectF::from_center(u.cx, u.cy, hx, hy);
        if u.group == 0 {
            group0 = Some(match group0 {
                Some(acc) => acc.union(rect),
                None => rect,
            });
        } else {
            group1 = Some(match group1 {
                Some(acc) => acc.union(rect),
                None => rect,
            });
        }
    }

    let mut hit_boxes = Vec::with_capacity(2);
    if let Some(g0) = group0 {
        hit_boxes.push(g0.expand(4.0).clamp_within(m.stage_w, m.stage_h, 4.0));
    }
    if let Some(g1) = group1 {
        hit_boxes.push(g1.expand(4.0).clamp_within(m.stage_w, m.stage_h, 4.0));
    }
    let primary_box = hit_boxes
        .first()
        .copied()
        .unwrap_or_else(|| RectF::from_center(anchor_cx, anchor_cy, 24.0, 24.0));

    (units, primary_box, hit_boxes)
}

// ===========================================================================
// 5. Master 3D PC Chassis Stage Renderer (Light & Dark Adaptive, SourceOver)
// ===========================================================================

#[derive(Clone, Copy)]
struct StagePalette {
    bg_center: u32,
    bg_mid: u32,
    bg_edge: u32,
    floor_top: u32,
    floor_bot: u32,
    horizon_rgba: [u8; 4],
    floor_shadow_alpha: u8,
    floor_rgb_bounce_alpha: u8,
    frame_top: u32,
    frame_mid: u32,
    frame_dark: u32,
    frame_stroke: [u8; 4],
    roof_light: u32,
    roof_dark: u32,
    roof_mesh_rgba: [u8; 4],
    glass_seam_rgba: [u8; 4],
    glass_sheen_alpha: u8,
    accent_hex: u32,
    accent_rgb: [u8; 3],
    pill_bg: [u8; 4],
    pill_border: [u8; 4],
    pill_text: u32,
}

fn stage_palette(is_dark: bool) -> StagePalette {
    if is_dark {
        StagePalette {
            bg_center: 0x121A2B,
            bg_mid: 0x0A0E17,
            bg_edge: 0x06090F,
            floor_top: 0x0E1422,
            floor_bot: 0x06080E,
            horizon_rgba: [148, 163, 184, 24],
            floor_shadow_alpha: 135,
            floor_rgb_bounce_alpha: 42,
            frame_top: 0x263147,
            frame_mid: 0x171F30,
            frame_dark: 0x0E131F,
            frame_stroke: [148, 163, 184, 62],
            roof_light: 0x1F293D,
            roof_dark: 0x111726,
            roof_mesh_rgba: [148, 163, 184, 34],
            glass_seam_rgba: [186, 230, 253, 88],
            glass_sheen_alpha: 18,
            accent_hex: theme::DARK_PALETTE.accent_cyan,
            accent_rgb: [56, 189, 248],
            pill_bg: [11, 16, 27, 218],
            pill_border: [148, 163, 184, 72],
            pill_text: 0xF1F5F9,
        }
    } else {
        // Crisp architectural silver-white photography cyclorama framing an anodized titanium
        // & smoked-glass PC chassis so live RGB colors remain vibrant and razor-sharp!
        StagePalette {
            bg_center: 0xF8FAFC,
            bg_mid: 0xEEF2F7,
            bg_edge: 0xDFE6F0,
            floor_top: 0xE6ECF5,
            floor_bot: 0xD7E0EC,
            horizon_rgba: [100, 116, 139, 44],
            floor_shadow_alpha: 68,
            floor_rgb_bounce_alpha: 34,
            frame_top: 0x94A3B8,
            frame_mid: 0x475569,
            frame_dark: 0x1E293B,
            frame_stroke: [51, 65, 85, 110],
            roof_light: 0xCBD5E1,
            roof_dark: 0x64748B,
            roof_mesh_rgba: [30, 41, 59, 64],
            glass_seam_rgba: [255, 255, 255, 155],
            glass_sheen_alpha: 26,
            accent_hex: theme::LIGHT_PALETTE.accent_cyan,
            accent_rgb: [2, 132, 199],
            pill_bg: [255, 255, 255, 235],
            pill_border: [148, 163, 184, 130],
            pill_text: 0x0F172A,
        }
    }
}

#[inline]
fn rgba_arr(c: [u8; 4]) -> Rgba {
    rgba_u8(c[0], c[1], c[2], c[3])
}

#[inline]
fn rgb_luma(c: [u8; 3]) -> u16 {
    (c[0] as u16 + c[1] as u16 + c[2] as u16) / 3
}

#[inline]
fn path_rrect(p: Painter, x: f32, y: f32, w: f32, h: f32, r: f32) -> Painter {
    p.begin_path()
        .round_rect(bounds(point(px(x), px(y)), size(px(w), px(h))), px(r))
}

#[inline]
fn path_quad(p: Painter, q: [(f32, f32); 4]) -> Painter {
    p.begin_path()
        .move_to(q[0].0, q[0].1)
        .line_to(q[1].0, q[1].1)
        .line_to(q[2].0, q[2].1)
        .line_to(q[3].0, q[3].1)
        .close_path()
}

#[inline]
fn path_circle(p: Painter, cx: f32, cy: f32, r: f32) -> Painter {
    p.begin_path().arc(cx, cy, r, 0.0, TAU)
}

#[inline]
fn fill_rrect(p: Painter, x: f32, y: f32, w: f32, h: f32, r: f32, fill: Rgba) -> Painter {
    path_rrect(p.fill_color(fill), x, y, w, h, r).fill()
}

#[inline]
fn fill_stroke_rrect(
    p: Painter,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
    fill: Rgba,
    stroke: Rgba,
    lw: f32,
) -> Painter {
    path_rrect(
        p.fill_color(fill).stroke_color(stroke).line_width(lw),
        x,
        y,
        w,
        h,
        r,
    )
    .fill()
    .stroke()
}

fn fill_radial_glow(
    p: Painter,
    cx: f32,
    cy: f32,
    r_in: f32,
    r_out: f32,
    col: [u8; 3],
    a_inner: u8,
    mid_stop: Option<(f32, u8)>,
) -> Painter {
    let mut g = CanvasGradient::radial(
        point(px(cx), px(cy)),
        px(r_in),
        point(px(cx), px(cy)),
        px(r_out),
    )
    .add_color_stop(percentage(0.0), rgba_u8(col[0], col[1], col[2], a_inner));
    if let Some((stop, a_mid)) = mid_stop {
        g = g.add_color_stop(percentage(stop), rgba_u8(col[0], col[1], col[2], a_mid));
    }
    g = g.add_color_stop(percentage(1.0), rgba_u8(col[0], col[1], col[2], 0));
    path_circle(p.fill_style(g), cx, cy, r_out).fill()
}

fn linear_grad_2(x0: f32, y0: f32, x1: f32, y1: f32, c0: Rgba, c1: Rgba) -> CanvasGradient {
    CanvasGradient::linear(point(px(x0), px(y0)), point(px(x1), px(y1)))
        .add_color_stop(percentage(0.0), c0)
        .add_color_stop(percentage(1.0), c1)
}

fn linear_grad_3(
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    c0: Rgba,
    mid: f32,
    c1: Rgba,
    c2: Rgba,
) -> CanvasGradient {
    CanvasGradient::linear(point(px(x0), px(y0)), point(px(x1), px(y1)))
        .add_color_stop(percentage(0.0), c0)
        .add_color_stop(percentage(mid), c1)
        .add_color_stop(percentage(1.0), c2)
}

struct StageRenderCtx<'a> {
    w: f32,
    h: f32,
    props: ChassisProportions,
    lang: ResolvedLang,
    is_dark: bool,
    edit_layout: bool,
    cfg: &'a AppConfig,
    frame: &'a LiveFrameSnapshot,
    target: &'a EditTarget,
    hovered_id: Option<&'a str>,
    dragging_id: Option<&'a str>,
    live_drag: Option<(&'a str, f32, f32)>,
    hovered_edge: Option<ResizeEdge>,
    resizing_edge: Option<ResizeEdge>,
    font_empty: &'a str,
    font_pill: &'a str,
    font_gpu_badge: &'a str,
}

fn draw_3d_chassis_stage(ctx: &StageRenderCtx<'_>) -> Painter {
    let mut p = Painter::new();
    let pal = stage_palette(ctx.is_dark);
    let m = ChassisMetrics::compute(ctx.w, ctx.h, ctx.props);
    let master_avg = if ctx.cfg.master_power {
        overall_average_rgb(ctx.cfg, ctx.frame)
    } else {
        [0, 0, 0]
    };

    // Layer 0: Photography Studio Backdrop, Cyclorama Floor & Live RGB Bounce
    let bg_grad = CanvasGradient::radial(
        point(px(ctx.w * 0.5), px(ctx.h * 0.36)),
        px(24.0),
        point(px(ctx.w * 0.5), px(ctx.h * 0.48)),
        px(ctx.w.max(ctx.h) * 0.72),
    )
    .add_color_stop(percentage(0.0), rgb(pal.bg_center))
    .add_color_stop(percentage(0.62), rgb(pal.bg_mid))
    .add_color_stop(percentage(1.0), rgb(pal.bg_edge));
    p = p.fill_style(bg_grad).fill_rect(0.0, 0.0, ctx.w, ctx.h);

    let floor_y = m.oy + m.case_h - 10.0;
    let floor_grad = linear_grad_2(0.0, floor_y, 0.0, ctx.h, rgb(pal.floor_top), rgb(pal.floor_bot));
    p = p
        .fill_style(floor_grad)
        .fill_rect(0.0, floor_y, ctx.w, (ctx.h - floor_y).max(1.0))
        .fill_color(rgba_arr(pal.horizon_rgba))
        .fill_rect(0.0, floor_y, ctx.w, 1.0);

    // Soft studio contact shadow beneath the 3D tower (pure SourceOver ellipse)
    let shadow_cx = m.ox + (m.body_l + m.depth_x) * 0.5;
    let shadow_cy = m.oy + m.case_h + 10.0;
    let shadow_rx = (m.body_l + m.depth_x) * 0.54;
    p = p.save().translate(shadow_cx, shadow_cy).scale(1.0, 14.0 / shadow_rx);
    p = fill_radial_glow(
        p,
        0.0,
        0.0,
        shadow_rx * 0.15,
        shadow_rx,
        [2, 6, 15],
        pal.floor_shadow_alpha,
        Some((0.65, pal.floor_shadow_alpha / 3)),
    )
    .restore();

    // Live ambient RGB reflection pool on the studio floor beneath the tempered glass
    if ctx.cfg.master_power && rgb_luma(master_avg) > 8 {
        let bounce_rx = m.body_l * 0.58;
        p = p
            .save()
            .translate(shadow_cx, shadow_cy + 3.0)
            .scale(1.0, 16.0 / bounce_rx);
        p = fill_radial_glow(
            p,
            0.0,
            0.0,
            10.0,
            bounce_rx,
            master_avg,
            pal.floor_rgb_bounce_alpha,
            Some((0.60, pal.floor_rgb_bounce_alpha / 3)),
        )
        .restore();
    }

    // Layer 1 & 2: 3D Chassis Shell, Interior Chamber & Motherboard
    p = draw_chassis_feet(p, &m, &pal);
    p = draw_chassis_interior_shell(p, &m, &pal, master_avg, ctx.cfg.master_power);
    p = draw_motherboard_backdrop(p, &m);
    p = draw_chassis_psu_shroud(p, &m, &pal, master_avg, ctx.cfg.master_power);
    p = draw_chassis_top_roof(p, &m, &pal);

    if ctx.edit_layout {
        p = draw_edit_mode_grid(p, &m, &pal);
    }

    if ctx.cfg.zones.is_empty() {
        p = draw_chassis_front_glass_overlay(p, &m, &pal, master_avg, false);
        return p
            .font(ctx.font_empty)
            .fill_color(rgb(theme::palette_for(ctx.is_dark).text_muted))
            .text_align(CanvasTextAlign::Center)
            .text_baseline(CanvasTextBaseline::Middle)
            .fill_text(
                tr(ctx.lang, TextKey::StatusDisconnected),
                m.ox + m.body_l * 0.5,
                m.oy + m.case_h * 0.5,
            );
    }

    // Layer 3: Hardware Components (Back-to-Front Painter's Order)
    let placements = compute_zone_placements(ctx.w, ctx.h, ctx.props, ctx.cfg, ctx.live_drag);
    let blade_angle = if ctx.cfg.master_power {
        ctx.frame.anim_time * 1.25
    } else {
        0.0
    };
    let empty_leds: &[[u8; 3]] = &[];

    for pl in &placements {
        let zone = &ctx.cfg.zones[pl.zone_index];
        let active = ctx.cfg.master_power && zone.enabled;
        let leds = ctx
            .frame
            .zone_leds
            .get(pl.zone_index)
            .map(Vec::as_slice)
            .unwrap_or(empty_leds);

        p = match pl.render_mode {
            RenderPlacementMode::FanAutoSplitTopSide
            | RenderPlacementMode::FanTop
            | RenderPlacementMode::FanBottom
            | RenderPlacementMode::FanRear
            | RenderPlacementMode::FanFront
            | RenderPlacementMode::FanSide => {
                draw_chassis_fan_assembly(p, &m, pl, zone, leds, blade_angle, active)
            }
            RenderPlacementMode::GpuHorizontal => {
                draw_3d_gpu_horizontal(p, &m, pl, leds, active, ctx.font_gpu_badge)
            }
            RenderPlacementMode::GpuVertical => {
                draw_3d_gpu_vertical(p, &m, pl, leds, blade_angle, active)
            }
            RenderPlacementMode::AioPump => {
                draw_3d_aio_pump(p, &m, pl, leds, ctx.frame.anim_time, active)
            }
            RenderPlacementMode::Ram => draw_3d_ram_array(p, pl, leds, active),
            RenderPlacementMode::Motherboard => draw_3d_motherboard_rgb(p, pl, leds, active),
            RenderPlacementMode::LedStrip => draw_3d_led_strip(p, pl, leds, active),
        };
    }

    // Layer 4: Panoramic Tempered Glass Front Overlay & Pillarless Edge Seam
    p = draw_chassis_front_glass_overlay(p, &m, &pal, master_avg, ctx.cfg.master_power);

    // Layer 5: Interactive Corner Selection Brackets & Floating Zone Pills
    for pl in &placements {
        let zone = &ctx.cfg.zones[pl.zone_index];
        let flags = SelectionFlags {
            active: ctx.cfg.master_power && zone.enabled,
            is_selected: matches!(ctx.target, EditTarget::Zone(id) if id == &pl.zone_id),
            is_hovered: ctx.hovered_id == Some(pl.zone_id.as_str()),
            is_dragging: ctx.dragging_id == Some(pl.zone_id.as_str()),
            edit_layout: ctx.edit_layout,
        };
        if flags.is_dragging || flags.is_selected || flags.is_hovered || flags.edit_layout {
            let leds = ctx
                .frame
                .zone_leds
                .get(pl.zone_index)
                .map(Vec::as_slice)
                .unwrap_or(empty_leds);
            p = draw_zone_selection_overlay(
                p,
                &m,
                pl,
                zone,
                leds,
                flags,
                &pal,
                ctx.lang,
                ctx.font_pill,
            );
        }
    }

    // Layer 6: Interactive Edge/Corner Resize Grips & Live Proportions Pill
    draw_chassis_resize_handles(
        p,
        &m,
        &pal,
        ctx.props,
        ctx.edit_layout,
        (ctx.hovered_edge, ctx.resizing_edge),
        ctx.font_pill,
    )
}

fn draw_chassis_resize_handles(
    mut p: Painter,
    m: &ChassisMetrics,
    pal: &StagePalette,
    props: ChassisProportions,
    edit_layout: bool,
    (hovered_edge, resizing_edge): (Option<ResizeEdge>, Option<ResizeEdge>),
    font_pill: &str,
) -> Painter {
    let active_edge = resizing_edge.or(hovered_edge);
    let show_all = edit_layout || resizing_edge.is_some();
    if !show_all && active_edge.is_none() {
        return p;
    }

    let [ar, ag, ab] = pal.accent_rgb;
    let draw_edge_pill = |p: Painter, cx: f32, cy: f32, pw: f32, ph: f32, highlight: bool| {
        let fill = if highlight {
            rgba_u8(ar, ag, ab, 225)
        } else {
            rgba_u8(pal.pill_bg[0], pal.pill_bg[1], pal.pill_bg[2], 195)
        };
        let stroke = if highlight {
            rgba_u8(255, 255, 255, 210)
        } else {
            rgba_u8(ar, ag, ab, 140)
        };
        fill_stroke_rrect(
            p,
            cx - pw * 0.5,
            cy - ph * 0.5,
            pw,
            ph,
            pw.min(ph) * 0.5,
            fill,
            stroke,
            1.1,
        )
    };

    if show_all || active_edge == Some(ResizeEdge::Left) {
        let hi = active_edge == Some(ResizeEdge::Left);
        let (pw, ph) = if hi { (7.0, 42.0) } else { (5.0, 32.0) };
        p = draw_edge_pill(p, m.ox, m.oy + m.case_h * 0.5, pw, ph, hi);
    }

    if show_all || active_edge == Some(ResizeEdge::Right) {
        let hi = active_edge == Some(ResizeEdge::Right);
        let (pw, ph) = if hi { (7.0, 42.0) } else { (5.0, 32.0) };
        p = draw_edge_pill(
            p,
            m.ox + m.body_l + m.depth_x,
            m.oy + m.case_h * 0.5 - m.depth_y * 0.5,
            pw,
            ph,
            hi,
        );
    }

    if show_all || active_edge == Some(ResizeEdge::Bottom) {
        let hi = active_edge == Some(ResizeEdge::Bottom);
        let (pw, ph) = if hi { (46.0, 6.5) } else { (34.0, 5.0) };
        p = draw_edge_pill(p, m.ox + m.body_l * 0.5, m.oy + m.case_h, pw, ph, hi);
    }

    if show_all || active_edge == Some(ResizeEdge::BottomRight) {
        let hi = active_edge == Some(ResizeEdge::BottomRight);
        let cx = m.ox + m.body_l + m.depth_x * 0.72;
        let cy = m.oy + m.case_h - m.depth_y * 0.25;
        let r = if hi { 7.5 } else { 5.5 };
        p = path_circle(
            p.fill_color(if hi {
                rgba_u8(ar, ag, ab, 235)
            } else {
                rgba_u8(pal.pill_bg[0], pal.pill_bg[1], pal.pill_bg[2], 210)
            })
            .stroke_color(if hi {
                rgba_u8(255, 255, 255, 220)
            } else {
                rgba_u8(ar, ag, ab, 165)
            })
            .line_width(1.3),
            cx,
            cy,
            r,
        )
        .fill()
        .stroke();
    }

    if resizing_edge.is_some() {
        let label = format!(
            "{}% × {}%",
            (props.width * 100.0).round() as u32,
            (props.height * 100.0).round() as u32
        );
        let (pill_w, pill_h) = (96.0, 20.0);
        let px_x = (m.ox + (m.body_l + m.depth_x) * 0.5 - pill_w * 0.5)
            .clamp(8.0, m.stage_w - pill_w - 8.0);
        let px_y = (m.oy - m.depth_y - pill_h - 4.0).max(4.0);
        p = fill_stroke_rrect(
            p,
            px_x,
            px_y,
            pill_w,
            pill_h,
            10.0,
            rgba_u8(pal.pill_bg[0], pal.pill_bg[1], pal.pill_bg[2], 240),
            rgba_u8(ar, ag, ab, 210),
            1.1,
        )
        .font(font_pill)
        .fill_color(rgb(pal.accent_hex))
        .text_align(CanvasTextAlign::Center)
        .text_baseline(CanvasTextBaseline::Middle)
        .fill_text(&label, px_x + pill_w * 0.5, px_y + pill_h * 0.5);
    }

    p
}

// ===========================================================================
// 6. 3D Dual-Chamber Aquarium PC Chassis Structure Sub-Renderers
// ===========================================================================

fn draw_chassis_feet(mut p: Painter, m: &ChassisMetrics, pal: &StagePalette) -> Painter {
    let (foot_h, foot_w) = (9.0, 34.0);
    let near_y = m.oy + m.case_h;
    let far_y = near_y - m.depth_y;

    for &fx in &[m.ox + m.depth_x + 26.0, m.ox + m.body_l + m.depth_x - 54.0] {
        p = path_quad(
            p.fill_color(rgb(pal.frame_dark)),
            [
                (fx, far_y),
                (fx + foot_w * 0.85, far_y),
                (fx + foot_w * 0.78, far_y + foot_h * 0.85),
                (fx + 3.0, far_y + foot_h * 0.85),
            ],
        )
        .fill();
    }

    for &fx in &[m.ox + 22.0, m.ox + m.body_l - 54.0] {
        let foot_grad = linear_grad_3(
            fx,
            near_y,
            fx + foot_w,
            near_y + foot_h,
            rgb(pal.frame_top),
            0.55,
            rgb(pal.frame_mid),
            rgb(pal.frame_dark),
        );
        p = path_quad(
            p.fill_style(foot_grad)
                .stroke_color(rgba_arr(pal.frame_stroke))
                .line_width(0.9),
            [
                (fx, near_y - 1.0),
                (fx + foot_w, near_y - 1.0),
                (fx + foot_w - 4.0, near_y + foot_h),
                (fx + 4.0, near_y + foot_h),
            ],
        )
        .fill()
        .stroke();
    }
    p
}

fn draw_chassis_interior_shell(
    mut p: Painter,
    m: &ChassisMetrics,
    pal: &StagePalette,
    avg: [u8; 3],
    power_on: bool,
) -> Painter {
    let btl = m.proj(0.0, 0.0, 1.0);
    let btr = m.proj(m.body_l, 0.0, 1.0);
    let bbr = m.proj(m.body_l, m.case_h, 1.0);
    let bbl = m.proj(0.0, m.case_h, 1.0);
    let ntl = m.proj(0.0, 0.0, 0.0);
    let nbl = m.proj(0.0, m.case_h, 0.0);
    let back_quad = [btl, btr, bbr, bbl];

    // 1. Back Wall (Recessed dark obsidian motherboard chamber)
    let back_grad = linear_grad_3(
        btl.0,
        btl.1,
        bbr.0,
        bbr.1,
        rgb(0x101624),
        0.55,
        rgb(0x0B101B),
        rgb(0x080C14),
    );
    p = path_quad(p.fill_style(back_grad), back_quad).fill();

    // Right-hand dual-chamber vertical cable-routing grommet trough
    let cable_x = btl.0 + m.body_l * 0.72;
    p = p
        .fill_color(rgb(0x080C14))
        .fill_rect(cable_x, btl.1 + 18.0, 14.0, m.case_h - m.shroud_h - 32.0);
    for g in 0..3 {
        p = fill_stroke_rrect(
            p,
            cable_x + 2.0,
            btl.1 + 34.0 + (g as f32) * 44.0,
            10.0,
            26.0,
            4.0,
            rgb(0x131B2B),
            rgba_u8(148, 163, 184, 24),
            0.8,
        );
    }

    // 2. Interior Left Rear Wall
    let rear_grad = linear_grad_2(ntl.0, ntl.1, btl.0, btl.1, rgb(0x182133), rgb(0x0D1320));
    p = path_quad(
        p.fill_style(rear_grad)
            .stroke_color(rgba_u8(148, 163, 184, 32))
            .line_width(0.9),
        [ntl, btl, bbl, nbl],
    )
    .fill()
    .stroke();

    // PCIe horizontal slot bracket louvers on lower rear wall
    let mut lp = p
        .stroke_color(rgba_u8(148, 163, 184, 34))
        .line_width(2.0)
        .begin_path();
    for slot in 0..5 {
        let sy = m.case_h * 0.56 + (slot as f32) * 10.5;
        let (p0x, p0y) = m.proj(0.0, sy, 0.22);
        let (p1x, p1y) = m.proj(0.0, sy, 0.80);
        lp = lp.move_to(p0x, p0y).line_to(p1x, p1y);
    }
    p = lp.stroke();

    // 3. Subtle interior ambient RGB light wash cast onto chamber walls
    if power_on && rgb_luma(avg) > 8 {
        let (wash_cx, wash_cy) = (btl.0 + m.body_l * 0.45, btl.1 + m.case_h * 0.48);
        let wash = CanvasGradient::radial(
            point(px(wash_cx), px(wash_cy)),
            px(16.0),
            point(px(wash_cx), px(wash_cy)),
            px(m.body_l * 0.52),
        )
        .add_color_stop(percentage(0.0), rgba_u8(avg[0], avg[1], avg[2], 46))
        .add_color_stop(percentage(0.55), rgba_u8(avg[0], avg[1], avg[2], 16))
        .add_color_stop(percentage(1.0), rgba_u8(avg[0], avg[1], avg[2], 0));
        p = path_quad(p.fill_style(wash), back_quad).fill();
    }

    p.stroke_color(rgba_u8(
        pal.frame_stroke[0],
        pal.frame_stroke[1],
        pal.frame_stroke[2],
        44,
    ))
    .line_width(1.0)
    .begin_path()
    .move_to(btl.0, btl.1)
    .line_to(bbl.0, bbl.1)
    .stroke()
}

fn draw_motherboard_backdrop(mut p: Painter, m: &ChassisMetrics) -> Painter {
    let (mb_w, mb_h) = (m.body_l * 0.62, m.case_h * 0.69);
    let (bx, by) = m.proj(m.body_l * 0.04, m.case_h * 0.14, 1.0);

    // Matte ATX PCB plate & brushed VRM heatsinks
    p = fill_stroke_rrect(p, bx, by, mb_w, mb_h, 5.0, rgb(0x0E131F), rgba_u8(148, 163, 184, 34), 1.0);
    let vrm_w = mb_w * 0.17;
    p = fill_stroke_rrect(p, bx + 6.0, by + 7.0, vrm_w, mb_h * 0.50, 3.0, rgb(0x182134), rgba_u8(148, 163, 184, 32), 0.8);
    p = fill_stroke_rrect(p, bx + 12.0 + vrm_w, by + 7.0, mb_w * 0.34, 13.0, 2.5, rgb(0x182134), rgba_u8(148, 163, 184, 32), 0.8);

    // CPU socket retention bracket & 4 vertical DDR5 DIMM slots
    let sock_s = (mb_h * 0.28).clamp(32.0, 44.0);
    let (sock_x, sock_y) = (bx + mb_w * 0.31, by + mb_h * 0.19);
    p = fill_stroke_rrect(p, sock_x, sock_y, sock_s, sock_s, 4.0, rgb(0x121928), rgba_u8(148, 163, 184, 34), 0.9);
    for s in 0..4 {
        p = fill_stroke_rrect(
            p,
            sock_x + sock_s + 14.0 + (s as f32) * 7.5,
            sock_y - sock_s * 0.14,
            4.2,
            sock_s * 1.32,
            1.5,
            rgb(0x161F30),
            rgba_u8(148, 163, 184, 24),
            0.6,
        );
    }

    // Armored steel PCIe x16 slot & lower-right chipset heatsink
    p = fill_stroke_rrect(p, bx + mb_w * 0.12, by + mb_h * 0.67, mb_w * 0.44, 5.5, 1.5, rgb(0x28354C), rgba_u8(148, 163, 184, 48), 0.8);
    let (chip_w, chip_h) = (mb_w * 0.24, mb_h * 0.22);
    fill_stroke_rrect(p, bx + mb_w - chip_w - 8.0, by + mb_h - chip_h - 8.0, chip_w, chip_h, 3.5, rgb(0x172033), rgba_u8(148, 163, 184, 28), 0.8)
}

fn draw_chassis_psu_shroud(
    mut p: Painter,
    m: &ChassisMetrics,
    pal: &StagePalette,
    avg: [u8; 3],
    power_on: bool,
) -> Painter {
    let deck_y = m.case_h - m.shroud_h;
    let nl = m.proj(0.0, deck_y, 0.0);
    let nr = m.proj(m.body_l, deck_y, 0.0);
    let fr = m.proj(m.body_l, deck_y, 1.0);
    let fl = m.proj(0.0, deck_y, 1.0);
    let bl = m.proj(0.0, m.case_h, 0.0);
    let br = m.proj(m.body_l, m.case_h, 0.0);
    let fbr = m.proj(m.body_l, m.case_h, 1.0);
    let deck_quad = [nl, nr, fr, fl];

    // 1. 3D Top Deck of PSU Shroud
    let deck_grad = linear_grad_2(nl.0, nl.1, fl.0, fl.1, rgb(0x161E2F), rgb(0x0E1420));
    p = path_quad(
        p.fill_style(deck_grad)
            .stroke_color(rgba_u8(148, 163, 184, 34))
            .line_width(0.9),
        deck_quad,
    )
    .fill()
    .stroke();

    let lit = power_on && rgb_luma(avg) > 8;
    if lit {
        let deck_wash = linear_grad_3(
            nl.0,
            nl.1,
            nr.0,
            nr.1,
            rgba_u8(avg[0], avg[1], avg[2], 8),
            0.45,
            rgba_u8(avg[0], avg[1], avg[2], 38),
            rgba_u8(avg[0], avg[1], avg[2], 12),
        );
        p = path_quad(p.fill_style(deck_wash), deck_quad).fill();
    }

    // 2. Near Front Fascia & Right Angled Bevel
    let fascia_grad = linear_grad_2(nl.0, nl.1, bl.0, bl.1, rgb(pal.frame_mid), rgb(pal.frame_dark));
    p = path_quad(
        p.fill_style(fascia_grad)
            .stroke_color(rgba_arr(pal.frame_stroke))
            .line_width(1.0),
        [nl, nr, br, bl],
    )
    .fill()
    .stroke();
    p = path_quad(
        p.fill_color(rgb(pal.frame_dark))
            .stroke_color(rgba_arr(pal.frame_stroke))
            .line_width(0.9),
        [nr, fr, fbr, br],
    )
    .fill()
    .stroke();

    let strip_col = if lit {
        rgba_u8(avg[0], avg[1], avg[2], 140)
    } else {
        rgba_u8(148, 163, 184, 38)
    };
    p.fill_color(strip_col)
        .fill_rect(nl.0 + 16.0, nl.1 + 1.2, (m.body_l - 32.0).max(20.0), 1.6)
}

fn draw_chassis_top_roof(mut p: Painter, m: &ChassisMetrics, pal: &StagePalette) -> Painter {
    let ntl = m.proj(0.0, 0.0, 0.0);
    let ntr = m.proj(m.body_l, 0.0, 0.0);
    let ftr = m.proj(m.body_l, 0.0, 1.0);
    let ftl = m.proj(0.0, 0.0, 1.0);

    let roof_grad = linear_grad_3(
        ntl.0,
        ntl.1,
        ftr.0,
        ftr.1,
        rgb(pal.roof_light),
        0.55,
        rgb(pal.roof_dark),
        rgb(pal.frame_dark),
    );
    p = path_quad(
        p.fill_style(roof_grad)
            .stroke_color(rgba_arr(pal.frame_stroke))
            .line_width(1.1),
        [ntl, ntr, ftr, ftl],
    )
    .fill()
    .stroke();

    // Recessed perforated radiator mesh slats across top roof
    let mesh_steps = 12usize;
    let mut mp = p
        .stroke_color(rgba_arr(pal.roof_mesh_rgba))
        .line_width(1.0)
        .begin_path();
    for i in 1..mesh_steps {
        let rx = m.body_l * (0.10 + (i as f32 / mesh_steps as f32) * 0.76);
        let (a_x, a_y) = m.proj(rx, 0.0, 0.18);
        let (b_x, b_y) = m.proj(rx, 0.0, 0.82);
        mp = mp.move_to(a_x, a_y).line_to(b_x, b_y);
    }
    p = mp.stroke();

    // Front-top I/O power indicator & slim top-front anodized rail
    let (pwr_x, pwr_y) = m.proj(m.body_l * 0.93, 0.0, 0.38);
    path_circle(
        p.fill_color(rgba_u8(pal.accent_rgb[0], pal.accent_rgb[1], pal.accent_rgb[2], 180)),
        pwr_x,
        pwr_y,
        2.2,
    )
    .fill()
    .fill_color(rgb(pal.frame_mid))
    .fill_rect(ntl.0, ntl.1, m.body_l, 4.5)
}

fn draw_chassis_front_glass_overlay(
    mut p: Painter,
    m: &ChassisMetrics,
    pal: &StagePalette,
    avg: [u8; 3],
    power_on: bool,
) -> Painter {
    let glass_h = m.case_h - m.shroud_h;
    let ntl = m.proj(0.0, 0.0, 0.0);
    let ntr = m.proj(m.body_l, 0.0, 0.0);
    let nbr = m.proj(m.body_l, glass_h, 0.0);
    let nbl = m.proj(0.0, glass_h, 0.0);
    let ftr = m.proj(m.body_l, 0.0, 1.0);
    let fbr = m.proj(m.body_l, glass_h, 1.0);

    // 1. Diagonal glass specular reflection ribbons
    let sheen = linear_grad_3(
        ntl.0 + m.body_l * 0.10,
        ntl.1,
        ntl.0 + m.body_l * 0.45,
        nbl.1,
        rgba_u8(255, 255, 255, pal.glass_sheen_alpha),
        0.45,
        rgba_u8(255, 255, 255, 4),
        rgba_u8(255, 255, 255, 0),
    );
    p = path_quad(
        p.fill_style(sheen),
        [
            (ntl.0 + 4.0, ntl.1 + 4.0),
            (ntl.0 + m.body_l * 0.34, ntl.1 + 4.0),
            (ntl.0 + m.body_l * 0.14, nbl.1 - 2.0),
            (ntl.0 + 4.0, nbl.1 - 2.0),
        ],
    )
    .fill();
    p = path_quad(
        p.fill_color(rgba_u8(255, 255, 255, pal.glass_sheen_alpha / 2)),
        [
            (ntr.0 - 36.0, ntr.1 + 4.0),
            (ntr.0 - 20.0, ntr.1 + 4.0),
            (ntr.0 - 52.0, nbr.1 - 2.0),
            (ntr.0 - 68.0, nbr.1 - 2.0),
        ],
    )
    .fill();

    // 2. Right Panoramic Front Tempered Glass Panel
    let front_glass_grad = linear_grad_3(
        ntr.0,
        ntr.1,
        fbr.0,
        fbr.1,
        rgba_u8(226, 232, 240, 22),
        0.5,
        rgba_u8(148, 163, 184, 8),
        rgba_u8(226, 232, 240, 18),
    );
    p = path_quad(
        p.fill_style(front_glass_grad)
            .stroke_color(rgba_arr(pal.frame_stroke))
            .line_width(1.1),
        [ntr, ftr, fbr, nbr],
    )
    .fill()
    .stroke();

    // 3. Pillarless 45-deg Chamfered Glass Seam Highlight
    let seam_col = if power_on && rgb_luma(avg) > 16 {
        rgba_u8(
            avg[0].saturating_add(110),
            avg[1].saturating_add(110),
            avg[2].saturating_add(110),
            125,
        )
    } else {
        rgba_arr(pal.glass_seam_rgba)
    };
    p = p
        .stroke_color(seam_col)
        .line_width(1.6)
        .begin_path()
        .move_to(ntr.0, ntr.1 + 2.0)
        .line_to(nbr.0, nbr.1 - 1.0)
        .stroke();

    // 4. Outer Main Tempered Glass Perimeter Frame & left anodized pillar bezel
    path_quad(
        p.stroke_color(rgba_u8(
            pal.frame_stroke[0],
            pal.frame_stroke[1],
            pal.frame_stroke[2],
            pal.frame_stroke[3].saturating_add(24),
        ))
        .line_width(1.3),
        [ntl, ntr, nbr, nbl],
    )
    .stroke()
    .fill_color(rgb(pal.frame_mid))
    .fill_rect(ntl.0 - 1.0, ntl.1, 4.5, m.case_h)
}

fn draw_edit_mode_grid(mut p: Painter, m: &ChassisMetrics, pal: &StagePalette) -> Painter {
    let dot_col = rgba_u8(pal.accent_rgb[0], pal.accent_rgb[1], pal.accent_rgb[2], 78);
    let cols = 7usize;
    let rows = 5usize;
    for r in 0..rows {
        let ny = 0.14 + (r as f32 / (rows - 1) as f32) * 0.72;
        for c in 0..cols {
            let nx = 0.12 + (c as f32 / (cols - 1) as f32) * 0.76;
            let (gx, gy) = m.norm_to_screen(nx, ny);
            p = p
                .fill_color(dot_col)
                .begin_path()
                .arc(gx, gy, 1.35, 0.0, TAU)
                .fill();
        }
    }
    p
}

// ===========================================================================
// 7. 3D Hardware Component Renderers (Fans, 3D RTX GPU, AIO, RAM, Strip, MB)
// ===========================================================================

fn draw_chassis_fan_assembly(
    mut p: Painter,
    m: &ChassisMetrics,
    pl: &ResolvedZonePlacement,
    zone: &ZoneConfig,
    leds: &[[u8; 3]],
    blade_angle: f32,
    active: bool,
) -> Painter {
    let total_units = pl.fan_units.len().max(1);
    let mid_chassis_y = m.oy + m.case_h * 0.44;

    // Draw subtle anodized radiator bar ONLY when horizontal fans are mounted near the top roof
    // (never floating in mid-air above bottom intake fans on the PSU shroud).
    if matches!(
        pl.render_mode,
        RenderPlacementMode::FanTop | RenderPlacementMode::FanAutoSplitTopSide
    ) {
        let top_fans: Vec<&FanUnitSpec> = pl.fan_units.iter().filter(|u| u.group == 0).collect();
        if let (Some(first), Some(last)) = (top_fans.first(), top_fans.last()) {
            if first.cy < mid_chassis_y {
                let r = first.radius;
                let (hx, hy) = transformed_fan_half_extents(MATRIX_HORIZ_DECK, r);
                let bar_x = first.cx - hx - 3.0;
                let bar_w = (last.cx + hx + 3.0) - bar_x;
                let bar_y = first.cy - hy - 6.0;
                let bar_h = 8.0;
                p = p
                    .fill_color(rgb(0x141B29))
                    .stroke_color(rgba_u8(148, 163, 184, 38))
                    .line_width(0.8)
                    .begin_path()
                    .round_rect(bounds(point(px(bar_x), px(bar_y)), size(px(bar_w), px(bar_h))), px(2.5))
                    .fill()
                    .stroke();
            }
        }
    }

    for u in &pl.fan_units {
        let fan_leds: &[[u8; 3]] = if !zone.parallel_units && total_units > 1 && leds.len() >= total_units {
            let chunk = leds.len() / total_units;
            let start = u.unit_idx * chunk;
            let end = if u.unit_idx + 1 == total_units {
                leds.len()
            } else {
                (start + chunk).min(leds.len())
            };
            &leds[start..end]
        } else {
            leds
        };

        // Subtle 25mm extruded 3D fan frame depth behind angled wall/deck fans
        let depth_shift: Option<(f32, f32)> = if u.matrix[1] < -0.05 {
            if matches!(pl.render_mode, RenderPlacementMode::FanRear) {
                Some((-3.2, 0.8))
            } else {
                Some((3.2, -0.8))
            }
        } else if u.matrix == MATRIX_HORIZ_DECK {
            let dy_s = if matches!(pl.render_mode, RenderPlacementMode::FanBottom)
                || u.cy > m.oy + m.case_h * 0.50
            {
                3.2
            } else {
                -3.2
            };
            Some((0.0, dy_s))
        } else {
            None
        };
        if let Some((sdx, sdy)) = depth_shift {
            let fs = u.radius * 1.98;
            let hf = fs * 0.5;
            p = p
                .save()
                .translate(u.cx + sdx, u.cy + sdy)
                .transform(u.matrix)
                .fill_color(rgb(0x0C111C))
                .stroke_color(rgba_u8(148, 163, 184, 28))
                .line_width(0.8)
                .begin_path()
                .round_rect(
                    bounds(point(px(-hf), px(-hf)), size(px(fs), px(fs))),
                    px(u.radius * 0.30),
                )
                .fill()
                .stroke()
                .restore();
        }

        p = p.save().translate(u.cx, u.cy).transform(u.matrix);
        p = draw_studio_fan_local(
            p,
            u.radius,
            fan_leds,
            blade_angle + (u.unit_idx as f32) * 0.44,
            active,
        );
        p = p.restore();
    }

    p
}

/// High-craft aerodynamic 7-blade ARGB fan rendered at local origin `(0, 0)` so any 3D
/// wall/ceiling/floor affine transform renders it in crisp perspective at `< 0.15 ms/fan`.
fn draw_studio_fan_local(
    mut p: Painter,
    radius: f32,
    leds: &[[u8; 3]],
    blade_angle: f32,
    active: bool,
) -> Painter {
    let avg = if active { average_rgb(leds) } else { [0, 0, 0] };
    let avg_luma = rgb_luma(avg);

    // 1. Soft optical ambient halo behind fan (pure SourceOver)
    if active && avg_luma > 8 {
        p = fill_radial_glow(p, 0.0, 0.0, radius * 0.28, radius * 1.44, avg, 66, Some((0.55, 22)));
    }

    // 2. Sculpted rounded-square anodized PC fan outer frame
    let frame_s = radius * 1.98;
    let half_f = frame_s * 0.5;
    let frame_grad = linear_grad_3(
        -half_f,
        -half_f,
        half_f,
        half_f,
        rgb(0x212B3F),
        0.5,
        rgb(0x121826),
        rgb(0x0B0F18),
    );
    p = path_rrect(
        p.fill_style(frame_grad)
            .stroke_color(rgba_u8(148, 163, 184, 48))
            .line_width(1.0),
        -half_f,
        -half_f,
        frame_s,
        frame_s,
        radius * 0.30,
    )
    .fill()
    .stroke();

    // 4 Corner mounting screw micro-dots
    let screw_d = half_f - radius * 0.17;
    let screw_r = (radius * 0.055).max(1.1);
    for &(sx, sy) in &[
        (-screw_d, -screw_d),
        (screw_d, -screw_d),
        (screw_d, screw_d),
        (-screw_d, screw_d),
    ] {
        p = path_circle(p.fill_color(rgba_u8(148, 163, 184, 52)), sx, sy, screw_r).fill();
    }

    // 3. Recessed dark circular air-tunnel cavity
    let ring_r = radius * 0.84;
    let cavity_r = ring_r - radius * 0.05;
    p = path_circle(p.fill_color(rgb(0x060910)), 0.0, 0.0, cavity_r).fill();

    // 4. 7 Swept curved polycarbonate blades catching local LED color
    let blade_count = 7usize;
    let hub_r = radius * 0.27;
    let root_r = hub_r * 0.92;
    let tip_r = (cavity_r - 1.3).max(root_r + 3.0);

    for b in 0..blade_count {
        let a = blade_angle + (b as f32 / blade_count as f32) * TAU;
        let local_frac = ((a + 0.38 + FRAC_PI_2).rem_euclid(TAU)) / TAU;
        let local_rgb = if active {
            sample_led_ring(leds, local_frac)
        } else {
            [0, 0, 0]
        };
        let local_luma = (local_rgb[0] as u16 + local_rgb[1] as u16 + local_rgb[2] as u16) / 3;

        let p0x = root_r * (a - 0.14).cos();
        let p0y = root_r * (a - 0.14).sin();
        let c1_r = root_r + (tip_r - root_r) * 0.52;
        let c1x = c1_r * (a + 0.10).cos();
        let c1y = c1_r * (a + 0.10).sin();
        let p1x = tip_r * (a + 0.38).cos();
        let p1y = tip_r * (a + 0.38).sin();
        let p2x = (tip_r * 0.95) * (a + 0.64).cos();
        let p2y = (tip_r * 0.95) * (a + 0.64).sin();
        let crx = c1_r * (a + 0.36).cos();
        let cry = c1_r * (a + 0.36).sin();
        let p3x = root_r * (a + 0.20).cos();
        let p3y = root_r * (a + 0.20).sin();

        let blade_col = if active && local_luma > 8 {
            rgba_u8(
                36 + ((local_rgb[0] as u16 * 44) / 100).min(200) as u8,
                42 + ((local_rgb[1] as u16 * 44) / 100).min(198) as u8,
                56 + ((local_rgb[2] as u16 * 44) / 100).min(185) as u8,
                205,
            )
        } else {
            rgba_u8(28, 36, 50, 210)
        };

        p = p
            .fill_color(blade_col)
            .begin_path()
            .move_to(p0x, p0y)
            .quadratic_curve_to(point(px(c1x), px(c1y)), point(px(p1x), px(p1y)))
            .line_to(p2x, p2y)
            .quadratic_curve_to(point(px(crx), px(cry)), point(px(p3x), px(p3y)))
            .close_path()
            .fill();
    }

    // 5. Continuous luminous ARGB diffuser ring (fast uniform path OR 16-segment SourceOver gradient)
    let ring_w = (radius * 0.115).clamp(2.4, 4.6);
    p = p
        .stroke_color(rgb(0x161E2E))
        .line_width(ring_w * 1.1)
        .begin_path()
        .arc(0.0, 0.0, ring_r, 0.0, TAU)
        .stroke();

    if active && !leds.is_empty() {
        if is_uniform_leds(leds) {
            let [r, g, b] = leds[0];
            if (r as u16 + g as u16 + b as u16) > 6 {
                p = p
                    .stroke_color(rgba_u8(r, g, b, 52))
                    .line_width(ring_w * 2.2)
                    .begin_path()
                    .arc(0.0, 0.0, ring_r, 0.0, TAU)
                    .stroke()
                    .stroke_color(rgba_u8(r, g, b, 242))
                    .line_width(ring_w)
                    .begin_path()
                    .arc(0.0, 0.0, ring_r, 0.0, TAU)
                    .stroke()
                    .stroke_color(rgba_u8(
                        r.saturating_add(80),
                        g.saturating_add(80),
                        b.saturating_add(80),
                        160,
                    ))
                    .line_width((ring_w * 0.34).max(1.0))
                    .begin_path()
                    .arc(0.0, 0.0, ring_r, 0.0, TAU)
                    .stroke();
            }
        } else {
            let segs = 16usize;
            let seg_sweep = TAU / segs as f32;
            let overlap = 0.06;
            p = p.line_cap(LineCap::Butt);
            for i in 0..segs {
                let frac = (i as f32 + 0.5) / segs as f32;
                let [r, g, b] = sample_led_ring(leds, frac);
                if (r as u16 + g as u16 + b as u16) <= 8 {
                    continue;
                }
                let a0 = -FRAC_PI_2 + i as f32 * seg_sweep;
                let a1 = a0 + seg_sweep + overlap;
                p = p
                    .stroke_color(rgba_u8(r, g, b, 46))
                    .line_width(ring_w * 2.15)
                    .begin_path()
                    .arc(0.0, 0.0, ring_r, a0, a1)
                    .stroke()
                    .stroke_color(rgba_u8(r, g, b, 240))
                    .line_width(ring_w)
                    .begin_path()
                    .arc(0.0, 0.0, ring_r, a0, a1)
                    .stroke();
            }
        }
    }

    // 6. Brushed center motor hub + glowing inner hub accent ring
    let hub_grad = CanvasGradient::radial(
        point(px(-hub_r * 0.25), px(-hub_r * 0.25)),
        px(1.0),
        point(px(0.0), px(0.0)),
        px(hub_r),
    )
    .add_color_stop(percentage(0.0), rgb(0x28344B))
    .add_color_stop(percentage(0.6), rgb(0x141B29))
    .add_color_stop(percentage(1.0), rgb(0x0B0F18));
    p = p
        .fill_style(hub_grad)
        .stroke_color(rgba_u8(148, 163, 184, 54))
        .line_width(0.9)
        .begin_path()
        .arc(0.0, 0.0, hub_r, 0.0, TAU)
        .fill()
        .stroke();

    let hub_accent = if active && avg_luma > 8 {
        rgba_u8(
            avg[0].saturating_add(35),
            avg[1].saturating_add(35),
            avg[2].saturating_add(35),
            215,
        )
    } else {
        rgba_u8(71, 85, 105, 110)
    };
    p = p
        .stroke_color(hub_accent)
        .line_width((radius * 0.045).clamp(1.1, 1.8))
        .begin_path()
        .arc(0.0, 0.0, hub_r * 0.60, 0.0, TAU)
        .stroke();

    p
}

fn sample_gpu_tri_colors(leds: &[[u8; 3]], active: bool) -> (bool, [u8; 3], [[u8; 3]; 3]) {
    let avg = if active { average_rgb(leds) } else { [0, 0, 0] };
    let lit = active && rgb_luma(avg) > 6;
    let cols = if lit {
        [
            sample_led_linear(leds, 0.12),
            sample_led_linear(leds, 0.50),
            sample_led_linear(leds, 0.88),
        ]
    } else {
        [[0, 0, 0]; 3]
    };
    (lit, avg, cols)
}

/// 3D extruded Horizontal RTX Graphics Card mounted in the motherboard PCIe slot.
fn draw_3d_gpu_horizontal(
    mut p: Painter,
    m: &ChassisMetrics,
    pl: &ResolvedZonePlacement,
    leds: &[[u8; 3]],
    active: bool,
    font_gpu_badge: &str,
) -> Painter {
    let card_w = (m.body_l * 0.47).clamp(148.0, 252.0);
    let side_h = (m.case_h * 0.145).clamp(27.0, 34.0);
    let dx = (m.depth_x * 0.48).clamp(24.0, 36.0);
    let dy = (m.depth_y * 0.50).clamp(9.0, 13.0);
    let (gx, gy) = (pl.cx - card_w * 0.5, pl.cy - side_h * 0.5);
    let (lit, _, [c_left, c_mid, c_right]) = sample_gpu_tri_colors(leds, active);

    // 1. Underside triple-fan shimmer glow
    if lit {
        let glow_r = card_w * 0.22;
        for (i, col) in [c_left, c_mid, c_right].into_iter().enumerate() {
            let fx = gx + card_w * (0.20 + (i as f32) * 0.30);
            p = p.save().translate(fx, gy + side_h + 6.0).scale(1.0, 0.36);
            p = fill_radial_glow(p, 0.0, 0.0, 4.0, glow_r, col, 78, Some((0.6, 24))).restore();
        }
    }

    // 2. Left brushed-steel PCIe mounting bracket flange
    p = fill_stroke_rrect(p, gx - 5.0, gy - 3.0, 6.0, side_h + 6.0, 1.8, rgb(0x2A3548), rgba_u8(148, 163, 184, 65), 0.9);

    // 3. 3D Top Backplate Parallelogram & flow-through vents
    let bp_grad = linear_grad_3(
        gx,
        gy,
        gx + card_w + dx,
        gy - dy,
        rgb(0x242F44),
        0.5,
        rgb(0x182132),
        rgb(0x111826),
    );
    p = path_quad(
        p.fill_style(bp_grad)
            .stroke_color(rgba_u8(148, 163, 184, 58))
            .line_width(1.0)
            .line_join(LineJoin::Round),
        [
            (gx, gy),
            (gx + dx, gy - dy),
            (gx + card_w + dx, gy - dy),
            (gx + card_w, gy),
        ],
    )
    .fill()
    .stroke();

    let (vent_start, vent_end, vent_n) = (gx + card_w * 0.64, gx + card_w * 0.94, 6usize);
    let mut vp = p.stroke_color(rgba_u8(10, 14, 22, 180)).line_width(2.0).begin_path();
    for v in 0..vent_n {
        let vx = vent_start + (v as f32 / (vent_n - 1) as f32) * (vent_end - vent_start);
        vp = vp.move_to(vx + dx * 0.18, gy - dy * 0.18).line_to(vx + dx * 0.82, gy - dy * 0.82);
    }
    p = vp.stroke();

    // 4. 3D Right End Heatsink Fin Stack Face
    let end_grad = linear_grad_2(gx + card_w, gy, gx + card_w + dx, gy + side_h - dy, rgb(0x1A2233), rgb(0x0C111C));
    p = path_quad(
        p.fill_style(end_grad)
            .stroke_color(rgba_u8(148, 163, 184, 48))
            .line_width(0.9),
        [
            (gx + card_w, gy),
            (gx + card_w + dx, gy - dy),
            (gx + card_w + dx, gy + side_h - dy),
            (gx + card_w, gy + side_h),
        ],
    )
    .fill()
    .stroke();

    let mut fp = p.stroke_color(rgba_u8(148, 163, 184, 32)).line_width(0.8).begin_path();
    for f in 1..4 {
        let frac = f as f32 / 4.0;
        let fx = gx + card_w + dx * frac;
        fp = fp.move_to(fx, gy - dy * frac + 3.0).line_to(fx, gy + side_h - dy * frac - 3.0);
    }
    p = fp.stroke();

    // 5. Front-Facing Sculpted Shroud Side Face & recessed lower fascia
    let side_grad = linear_grad_3(gx, gy, gx, gy + side_h, rgb(0x232E43), 0.45, rgb(0x141B29), rgb(0x0B101A));
    p = path_rrect(
        p.fill_style(side_grad)
            .stroke_color(rgba_u8(148, 163, 184, 68))
            .line_width(1.1),
        gx,
        gy,
        card_w,
        side_h,
        4.5,
    )
    .fill()
    .stroke();
    p = fill_rrect(p, gx + 6.0, gy + side_h * 0.48, card_w - 12.0, side_h * 0.36, 2.5, rgb(0x0B0F18));

    // 6. 12V-2x6 Power Connector Notch + Curved Braided Cable
    let (pwr_x, pwr_w, pwr_y) = (gx + card_w * 0.62, 18.0, gy + 1.5);
    p = fill_stroke_rrect(p, pwr_x, pwr_y, pwr_w, 8.0, 1.8, rgb(0x0D121D), rgba_u8(148, 163, 184, 58), 0.9);
    let (c_sx, c_sy) = (pwr_x + pwr_w * 0.5, pwr_y + 2.0);
    let (c_ex, c_ey) = ((gx + card_w + dx + 12.0).min(m.ox + m.body_l + m.depth_x - 14.0), gy + side_h * 0.35);
    p = p
        .stroke_color(rgb(0x161D2B))
        .line_width(4.2)
        .line_cap(LineCap::Round)
        .begin_path()
        .move_to(c_sx, c_sy)
        .quadratic_curve_to(point(px(c_sx + 16.0), px(c_sy - 12.0)), point(px(c_ex), px(c_ey)))
        .stroke()
        .stroke_color(rgba_u8(148, 163, 184, 34))
        .line_width(1.0)
        .begin_path()
        .move_to(c_sx, c_sy - 1.0)
        .quadratic_curve_to(point(px(c_sx + 16.0), px(c_sy - 13.0)), point(px(c_ex), px(c_ey - 1.0)))
        .stroke();

    // 7. Full-Length Luminous ARGB Side Lightbar
    let (bar_x, bar_w, bar_y, bar_h) = (gx + 10.0, (card_w - 20.0).max(40.0), gy + side_h * 0.28, 4.4);
    if lit {
        let halo_grad = linear_grad_3(
            bar_x, bar_y, bar_x + bar_w, bar_y,
            rgba_u8(c_left[0], c_left[1], c_left[2], 68),
            0.5,
            rgba_u8(c_mid[0], c_mid[1], c_mid[2], 82),
            rgba_u8(c_right[0], c_right[1], c_right[2], 68),
        );
        let bar_grad = linear_grad_3(
            bar_x, bar_y, bar_x + bar_w, bar_y,
            rgba_u8(c_left[0], c_left[1], c_left[2], 246),
            0.5,
            rgba_u8(c_mid[0], c_mid[1], c_mid[2], 250),
            rgba_u8(c_right[0], c_right[1], c_right[2], 246),
        );
        p = path_rrect(p.fill_style(halo_grad), bar_x - 3.5, bar_y - 3.2, bar_w + 7.0, bar_h + 6.4, 5.0).fill();
        p = path_rrect(p.fill_style(bar_grad), bar_x, bar_y, bar_w, bar_h, 2.2).fill();
        p = fill_rrect(
            p,
            bar_x + 4.0,
            bar_y + 1.3,
            (bar_w - 8.0).max(8.0),
            1.6,
            0.8,
            rgba_u8(c_mid[0].saturating_add(95), c_mid[1].saturating_add(95), c_mid[2].saturating_add(95), 195),
        );
    } else {
        p = fill_rrect(p, bar_x, bar_y, bar_w, bar_h, 2.2, rgb(0x1E2738));
    }

    // 8. Illuminated GEFORCE RTX Label & Secondary Right Accent Slash
    let logo_y = gy + side_h * 0.66;
    let logo_col = if lit {
        rgba_u8(c_left[0].saturating_add(55), c_left[1].saturating_add(55), c_left[2].saturating_add(55), 235)
    } else {
        rgba_u8(100, 116, 139, 130)
    };
    p = p
        .font(font_gpu_badge)
        .fill_color(logo_col)
        .text_align(CanvasTextAlign::Left)
        .text_baseline(CanvasTextBaseline::Middle)
        .fill_text("GEFORCE RTX", gx + 14.0, logo_y);

    let slash_w = (card_w * 0.16).clamp(18.0, 38.0);
    let slash_col = if lit {
        rgba_u8(c_right[0], c_right[1], c_right[2], 228)
    } else {
        rgb(0x222D42)
    };
    fill_rrect(p, gx + card_w - 14.0 - slash_w, logo_y - 1.8, slash_w, 3.6, 1.8, slash_col)
}

/// 3D Vertical Showcase RTX GPU Mount facing the glass window.
fn draw_3d_gpu_vertical(
    mut p: Painter,
    m: &ChassisMetrics,
    pl: &ResolvedZonePlacement,
    leds: &[[u8; 3]],
    blade_angle: f32,
    active: bool,
) -> Painter {
    let card_w = (m.body_l * 0.45).clamp(144.0, 240.0);
    let card_h = (m.case_h * 0.30).clamp(58.0, 72.0);
    let (dx, dy) = (12.0, 4.5);
    let (gx, gy) = (pl.cx - card_w * 0.5, pl.cy - card_h * 0.5);
    let (lit, avg, [c_left, c_mid, c_right]) = sample_gpu_tri_colors(leds, active);

    // 1. Soft radial ambient glow behind vertical GPU
    if lit {
        p = p.save().translate(pl.cx, pl.cy).scale(1.0, 0.55);
        p = fill_radial_glow(p, 0.0, 0.0, 10.0, card_w * 0.56, avg, 64, Some((0.60, 18))).restore();
    }

    // 2. Vertical PCIe riser bracket & thin 3D top/right extrusion faces
    p = fill_stroke_rrect(p, gx + card_w * 0.18, gy + card_h - 1.0, card_w * 0.42, 6.5, 2.0, rgb(0x161E2E), rgba_u8(148, 163, 184, 42), 0.8);
    p = path_quad(
        p.fill_color(rgb(0x1E283B))
            .stroke_color(rgba_u8(148, 163, 184, 54))
            .line_width(0.9),
        [
            (gx + 3.0, gy),
            (gx + dx + 3.0, gy - dy),
            (gx + card_w + dx, gy - dy),
            (gx + card_w, gy),
        ],
    )
    .fill()
    .stroke();
    p = path_quad(
        p.fill_color(rgb(0x121826)),
        [
            (gx + card_w, gy),
            (gx + card_w + dx, gy - dy),
            (gx + card_w + dx, gy + card_h - dy),
            (gx + card_w, gy + card_h),
        ],
    )
    .fill()
    .stroke();

    // 3. Sculpted Front Shroud Face & recessed triple-fan cavity
    let shroud_grad = linear_grad_3(gx, gy, gx + card_w, gy + card_h, rgb(0x212B3F), 0.5, rgb(0x121826), rgb(0x0B0F18));
    p = path_rrect(
        p.fill_style(shroud_grad)
            .stroke_color(rgba_u8(148, 163, 184, 62))
            .line_width(1.1),
        gx,
        gy,
        card_w,
        card_h,
        6.0,
    )
    .fill()
    .stroke();

    let (well_x, well_y, well_w, well_h) = (gx + 7.0, gy + 11.0, (card_w - 14.0).max(60.0), (card_h - 21.0).max(28.0));
    p = fill_stroke_rrect(p, well_x, well_y, well_w, well_h, 4.5, rgb(0x080C14), rgba_u8(148, 163, 184, 24), 0.8);

    // 4. 3 Rotating axial fans
    let cell_w = well_w / 3.0;
    let fan_r = (cell_w * 0.43).min(well_h * 0.46).clamp(9.0, 22.0);
    let fan_cy = well_y + well_h * 0.5;
    let hub_r = (fan_r * 0.30).max(3.0);
    let spoke_in = hub_r * 0.86;
    let spoke_out = (fan_r - 1.6).max(spoke_in + 2.0);
    let spoke_col = if lit {
        rgba_u8(52 + (avg[0] / 4), 60 + (avg[1] / 4), 76 + (avg[2] / 4), 200)
    } else {
        rgba_u8(54, 68, 88, 165)
    };
    let spoke_lw = (fan_r * 0.14).clamp(1.4, 2.5);

    for i in 0..3usize {
        let fan_cx = well_x + cell_w * (i as f32 + 0.5);
        p = path_circle(
            p.fill_color(rgb(0x05080F))
                .stroke_color(rgba_u8(148, 163, 184, 36))
                .line_width(0.8),
            fan_cx,
            fan_cy,
            fan_r,
        )
        .fill()
        .stroke();

        let a0 = blade_angle + (i as f32) * 0.55;
        let mut sp = p.stroke_color(spoke_col).line_width(spoke_lw).line_cap(LineCap::Round).begin_path();
        for s in 0..5usize {
            let a = a0 + (s as f32) * (TAU / 5.0);
            sp = sp
                .move_to(fan_cx + spoke_in * a.cos(), fan_cy + spoke_in * a.sin())
                .line_to(fan_cx + spoke_out * (a + 0.30).cos(), fan_cy + spoke_out * (a + 0.30).sin());
        }
        p = path_circle(
            sp.stroke()
                .fill_color(rgb(0x1B2436))
                .stroke_color(rgba_u8(148, 163, 184, 52))
                .line_width(0.8),
            fan_cx,
            fan_cy,
            hub_r,
        )
        .fill()
        .stroke();
    }

    // 5. Top & Bottom Luminous ARGB Edge Lightbars
    let (bar_x, bar_w, bar_h) = (gx + 10.0, (card_w - 20.0).max(24.0), 3.4);
    for &bar_y in &[gy + 3.0, gy + card_h - 6.6] {
        if lit {
            let bar_grad = linear_grad_3(
                bar_x, bar_y, bar_x + bar_w, bar_y,
                rgba_u8(c_left[0], c_left[1], c_left[2], 245),
                0.5,
                rgba_u8(c_mid[0], c_mid[1], c_mid[2], 250),
                rgba_u8(c_right[0], c_right[1], c_right[2], 245),
            );
            p = fill_rrect(p, bar_x - 2.5, bar_y - 2.0, bar_w + 5.0, bar_h + 4.0, 3.5, rgba_u8(c_mid[0], c_mid[1], c_mid[2], 56));
            p = path_rrect(p.fill_style(bar_grad), bar_x, bar_y, bar_w, bar_h, 1.7).fill();
        } else {
            p = fill_rrect(p, bar_x, bar_y, bar_w, bar_h, 1.7, rgb(0x1E2738));
        }
    }

    p
}

/// 3D Cylindrical Infinity-Mirror AIO Liquid Cooler Pump Block + Curved Braided Tubes up to Top Radiator.
fn draw_3d_aio_pump(
    mut p: Painter,
    m: &ChassisMetrics,
    pl: &ResolvedZonePlacement,
    leds: &[[u8; 3]],
    anim_time: f32,
    active: bool,
) -> Painter {
    let cx = pl.cx;
    let cy = pl.cy;
    let radius = (m.case_h * 0.145).clamp(24.0, 33.0);
    let avg = if active { average_rgb(leds) } else { [0, 0, 0] };
    let avg_luma = (avg[0] as u16 + avg[1] as u16 + avg[2] as u16) / 3;

    // 1. Curved dual braided coolant tubes arching gracefully up to the top radiator
    let tube_w = (radius * 0.20).clamp(4.8, 6.8);
    let rad_y = (m.oy + 18.0).min(cy - radius * 0.6);
    for (idx, &dy_off) in [-radius * 0.28, radius * 0.28].iter().enumerate() {
        let sx = cx + radius * 0.85;
        let sy = cy + dy_off;
        let ex = (cx + radius * 2.2 + (idx as f32) * 14.0).min(m.ox + m.body_l - 22.0);
        let ey = rad_y + 4.0;
        let ctrl_x = ex + 12.0;
        let ctrl_y = sy - (sy - ey) * 0.30;
        p = p
            .stroke_color(rgb(0x141B29))
            .line_width(tube_w)
            .line_cap(LineCap::Round)
            .begin_path()
            .move_to(sx, sy)
            .quadratic_curve_to(point(px(ctrl_x), px(ctrl_y)), point(px(ex), px(ey)))
            .stroke()
            .stroke_color(rgba_u8(148, 163, 184, 34))
            .line_width(1.1)
            .begin_path()
            .move_to(sx, sy - 1.2)
            .quadratic_curve_to(point(px(ctrl_x), px(ctrl_y - 1.2)), point(px(ex), px(ey - 1.2)))
            .stroke();
    }

    // 2. Ambient radial glow behind pump head
    if active && avg_luma > 6 {
        p = fill_radial_glow(p, cx, cy, radius * 0.2, radius * 1.50, avg, 78, Some((0.6, 24)));
    }

    // 3. 3D cylindrical extrusion collar shifted slightly back-right (+4, -2)
    p = p
        .fill_color(rgb(0x182133))
        .stroke_color(rgba_u8(148, 163, 184, 42))
        .line_width(1.0)
        .begin_path()
        .arc(cx + 4.0, cy - 2.0, radius, 0.0, TAU)
        .fill()
        .stroke();

    // Front cylindrical pump cap
    let body_grad = CanvasGradient::linear(
        point(px(cx - radius), px(cy - radius)),
        point(px(cx + radius), px(cy + radius)),
    )
    .add_color_stop(percentage(0.0), rgb(0x232E44))
    .add_color_stop(percentage(0.5), rgb(0x111725))
    .add_color_stop(percentage(1.0), rgb(0x090D16));

    p = p
        .fill_style(body_grad)
        .stroke_color(rgba_u8(148, 163, 184, 58))
        .line_width(1.2)
        .begin_path()
        .arc(cx, cy, radius, 0.0, TAU)
        .fill()
        .stroke()
        .fill_color(rgb(0x04060B))
        .begin_path()
        .arc(cx, cy, radius * 0.86, 0.0, TAU)
        .fill();

    // 4. Concentric infinity-mirror ARGB rings stepping into depth
    let depth_rings: &[(f32, f32, u8, f32)] = &[
        (0.79, 2.8, 240, 0.00),
        (0.61, 2.1, 162, 0.14),
        (0.45, 1.6, 102, 0.28),
        (0.31, 1.2, 62, 0.42),
    ];

    if active && !leds.is_empty() {
        let segs = 16usize;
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
                let a1 = a0 + seg_sweep + 0.05;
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
                .stroke_color(rgba_u8(51, 65, 85, 62))
                .line_width(lw * 0.7)
                .begin_path()
                .arc(cx, cy, radius * r_scale, 0.0, TAU)
                .stroke();
        }
    }

    // 5. Center pulsing Aura diamond glyph
    let glyph_r = radius * 0.18;
    let pulse = if active {
        0.82 + 0.18 * (anim_time * 2.2).sin()
    } else {
        0.35
    };
    let core_col = if active && avg_luma > 8 {
        rgba_u8(
            avg[0].saturating_add(60),
            avg[1].saturating_add(60),
            avg[2].saturating_add(60),
            (228.0 * pulse) as u8,
        )
    } else {
        rgba_u8(71, 85, 105, 125)
    };
    p = p
        .stroke_color(core_col)
        .line_width(1.5)
        .begin_path()
        .move_to(cx, cy - glyph_r)
        .line_to(cx + glyph_r * 0.82, cy)
        .line_to(cx, cy + glyph_r)
        .line_to(cx - glyph_r * 0.82, cy)
        .close_path()
        .stroke();

    // Glossy glass top-left lens sheen
    p = p
        .fill_color(rgba_u8(255, 255, 255, 28))
        .begin_path()
        .arc(cx, cy, radius * 0.82, -PI * 0.88, -PI * 0.15)
        .close_path()
        .fill();

    p
}

/// 4 Angled Glowing Vertical DDR5 DIMM Sticks beside the CPU socket.
fn draw_3d_ram_array(
    mut p: Painter,
    pl: &ResolvedZonePlacement,
    leds: &[[u8; 3]],
    active: bool,
) -> Painter {
    let sticks = 4usize;
    let total_w = (pl.primary_box.w - 10.0).clamp(36.0, 56.0);
    let stick_h = (pl.primary_box.h - 10.0).clamp(48.0, 68.0);
    let gap = 4.0;
    let stick_w = ((total_w - gap * (sticks - 1) as f32) / sticks as f32).clamp(6.5, 11.0);
    let start_x = pl.cx - (stick_w * sticks as f32 + gap * (sticks - 1) as f32) * 0.5;
    let top_y = pl.cy - stick_h * 0.5;

    let avg = if active { average_rgb(leds) } else { [0, 0, 0] };
    if active && rgb_luma(avg) > 8 {
        p = fill_radial_glow(p, pl.cx, pl.cy, 6.0, stick_h * 0.68, avg, 62, None);
    }

    for s in 0..sticks {
        let sx = start_x + (s as f32) * (stick_w + gap);
        p = fill_stroke_rrect(p, sx, top_y, stick_w, stick_h, 2.4, rgb(0x161E2F), rgba_u8(148, 163, 184, 48), 0.8);

        let bar_w = (stick_w * 0.50).clamp(3.0, 5.2);
        let (bx, by, bh) = (sx + (stick_w - bar_w) * 0.5, top_y + 3.0, stick_h - 6.0);
        if active && !leds.is_empty() {
            let mut grad = CanvasGradient::linear(point(px(bx), px(by)), point(px(bx), px(by + bh)));
            for step in 0..=6 {
                let u = step as f32 / 6.0;
                let [r, g, b] = sample_led_linear(leds, (u + (s as f32) * 0.08).rem_euclid(1.0));
                grad = grad.add_color_stop(percentage(u), rgba_u8(r, g, b, 245));
            }
            p = path_rrect(p.fill_style(grad), bx, by, bar_w, bh, bar_w * 0.5).fill();
        } else {
            p = fill_rrect(p, bx, by, bar_w, bh, bar_w * 0.5, rgb(0x1E2738));
        }
    }

    p
}

/// Live Motherboard VRM I/O Armor + Chipset Aura Emblem + Lower Edge Accent Glow.
fn draw_3d_motherboard_rgb(
    mut p: Painter,
    pl: &ResolvedZonePlacement,
    leds: &[[u8; 3]],
    active: bool,
) -> Painter {
    let (bx, by) = (pl.primary_box.x + 4.0, pl.primary_box.y + 4.0);
    let (bw, bh) = ((pl.primary_box.w - 8.0).max(50.0), (pl.primary_box.h - 8.0).max(50.0));
    let (lit, avg, [c0, c1, c2]) = if active && rgb_luma(average_rgb(leds)) > 6 {
        (true, average_rgb(leds), [sample_led_linear(leds, 0.15), sample_led_linear(leds, 0.50), sample_led_linear(leds, 0.85)])
    } else {
        (false, [0, 0, 0], [[36, 46, 64]; 3])
    };

    if lit {
        p = fill_radial_glow(p, pl.cx, pl.cy, 8.0, bw.max(bh) * 0.65, avg, 54, None);
    }

    let vrm_h = bh * 0.62;
    let vrm_grad = linear_grad_3(bx, by, bx, by + vrm_h, rgb_u8(c0[0], c0[1], c0[2]), 0.5, rgb_u8(c1[0], c1[1], c1[2]), rgb_u8(c2[0], c2[1], c2[2]));
    p = path_rrect(p.fill_style(vrm_grad), bx + 4.0, by + 4.0, 4.2, vrm_h, 2.1).fill();

    let bar_grad = linear_grad_3(bx + 4.0, by + bh - 6.0, bx + bw - 4.0, by + bh - 6.0, rgb_u8(c0[0], c0[1], c0[2]), 0.5, rgb_u8(c1[0], c1[1], c1[2]), rgb_u8(c2[0], c2[1], c2[2]));
    p = path_rrect(p.fill_style(bar_grad), bx + 4.0, by + bh - 7.0, bw - 8.0, 3.8, 1.9).fill();

    let (cx, cy) = (bx + bw - 14.0, by + bh - 22.0);
    path_quad(
        p.fill_color(rgb_u8(c1[0], c1[1], c1[2])),
        [(cx, cy - 6.0), (cx + 6.0, cy), (cx, cy + 6.0), (cx - 6.0, cy)],
    )
    .fill()
}

/// 3D Frosted Silicone Neon Diffuser Rail along glass bezel or PSU shroud edge.
fn draw_3d_led_strip(
    mut p: Painter,
    pl: &ResolvedZonePlacement,
    leds: &[[u8; 3]],
    active: bool,
) -> Painter {
    let strip_w = (pl.primary_box.w - 14.0).max(80.0);
    let (strip_x, cy, tube_h) = (pl.cx - strip_w * 0.5, pl.cy, 8.0);
    let tube_y = cy - tube_h * 0.5;

    if active && !leds.is_empty() {
        for i in 0..4usize {
            let frac = (i as f32 + 0.5) / 4.0;
            let col = sample_led_linear(leds, frac);
            if (col[0] as u16 + col[1] as u16 + col[2] as u16) > 10 {
                p = fill_radial_glow(p, strip_x + strip_w * frac, cy, 2.0, 28.0, col, 62, Some((0.55, 18)));
            }
        }
    }

    // Anodized diffuser rail housing
    p = fill_stroke_rrect(p, strip_x - 2.5, tube_y - 2.2, strip_w + 5.0, tube_h + 4.4, (tube_h + 4.4) * 0.5, rgb(0x111724), rgba_u8(148, 163, 184, 52), 0.9);

    if active && !leds.is_empty() {
        let mut grad = CanvasGradient::linear(point(px(strip_x), px(cy)), point(px(strip_x + strip_w), px(cy)));
        let mut core_grad = CanvasGradient::linear(point(px(strip_x), px(cy)), point(px(strip_x + strip_w), px(cy)));
        for s in 0..=12usize {
            let u = s as f32 / 12.0;
            let [r, g, b] = sample_led_linear(leds, u);
            grad = grad.add_color_stop(percentage(u), rgba_u8(r, g, b, 246));
            core_grad = core_grad.add_color_stop(
                percentage(u),
                rgba_u8(r.saturating_add(95), g.saturating_add(95), b.saturating_add(95), 195),
            );
        }
        p = path_rrect(p.fill_style(grad), strip_x, tube_y, strip_w, tube_h, tube_h * 0.5).fill();
        p = path_rrect(p.fill_style(core_grad), strip_x + 4.0, cy - 1.5, (strip_w - 8.0).max(4.0), 3.0, 1.5).fill();
    } else {
        p = fill_rrect(p, strip_x, tube_y, strip_w, tube_h, tube_h * 0.5, rgb(0x182133));
    }

    for &cap_x in &[strip_x - 2.5, strip_x + strip_w - 3.5] {
        p = fill_rrect(p, cap_x, tube_y - 1.5, 6.0, tube_h + 3.0, 2.0, rgb(0x28344A));
    }
    p
}

// ===========================================================================
// 8. Interactive Corner Selection Brackets & Floating Frosted Zone Label Pill
// ===========================================================================

#[derive(Clone, Copy)]
struct SelectionFlags {
    active: bool,
    is_selected: bool,
    is_hovered: bool,
    is_dragging: bool,
    edit_layout: bool,
}

fn draw_zone_selection_overlay(
    mut p: Painter,
    m: &ChassisMetrics,
    pl: &ResolvedZonePlacement,
    zone: &ZoneConfig,
    leds: &[[u8; 3]],
    flags: SelectionFlags,
    pal: &StagePalette,
    lang: ResolvedLang,
    font_pill: &str,
) -> Painter {
    let [ar, ag, ab] = pal.accent_rgb;
    let (stroke_col, lw, tint_alpha) = if flags.is_dragging {
        (rgba_u8(ar, ag, ab, 250), 2.0, 26u8)
    } else if flags.is_selected {
        (rgba_u8(ar, ag, ab, 228), 1.6, 14u8)
    } else if flags.is_hovered {
        (rgba_u8(226, 232, 240, 210), 1.35, 10u8)
    } else {
        (rgba_u8(ar, ag, ab, 105), 1.0, 6u8)
    };

    for b in &pl.hit_boxes {
        if tint_alpha > 0 {
            p = fill_rrect(p, b.x, b.y, b.w, b.h, 6.0, rgba_u8(ar, ag, ab, tint_alpha));
        }

        // 4-corner architectural L-brackets
        let arm = (b.w.min(b.h) * 0.24).clamp(6.0, 12.0);
        let (x0, y0, x1, y1) = (b.x, b.y, b.x + b.w, b.y + b.h);
        p = p
            .stroke_color(stroke_col)
            .line_width(lw)
            .line_cap(LineCap::Round)
            .line_join(LineJoin::Round)
            .begin_path()
            .move_to(x0, y0 + arm).line_to(x0, y0).line_to(x0 + arm, y0)
            .move_to(x1 - arm, y0).line_to(x1, y0).line_to(x1, y0 + arm)
            .move_to(x1, y1 - arm).line_to(x1, y1).line_to(x1 - arm, y1)
            .move_to(x0 + arm, y1).line_to(x0, y1).line_to(x0, y1 - arm)
            .stroke();

        if flags.edit_layout {
            let (hx, hy) = (x1 - 7.5, y0 + 7.5);
            for &(ox, oy) in &[(-2.0, -2.0), (2.0, -2.0), (-2.0, 2.0), (2.0, 2.0)] {
                p = path_circle(p.fill_color(stroke_col), hx + ox, hy + oy, 1.0).fill();
            }
        }
    }

    let label = if !zone.enabled {
        format!("{} · {}", zone.name, tr(lang, TextKey::PreviewDisabledTag))
    } else {
        zone.name.clone()
    };
    let est_char_w: f32 = label.chars().map(|c| if c.is_ascii() { 6.2 } else { 10.6 }).sum();
    let (pill_w, pill_h) = ((est_char_w + 24.0).clamp(52.0, 178.0), 19.0);
    let pb = pl.primary_box;
    let prefer_above = pb.y - pill_h - 4.0;
    let px_clamped = (pb.x + (pb.w - pill_w) * 0.5).clamp(8.0, (m.stage_w - pill_w - 8.0).max(8.0));
    let py_clamped = if prefer_above >= 8.0 { prefer_above } else { pb.y + pb.h + 4.0 }
        .clamp(8.0, (m.stage_h - pill_h - 8.0).max(8.0));

    let border_col = if flags.is_selected || flags.is_dragging {
        rgb(pal.accent_hex)
    } else {
        rgba_arr(pal.pill_border)
    };
    p = fill_stroke_rrect(p, px_clamped, py_clamped, pill_w, pill_h, pill_h * 0.5, rgba_arr(pal.pill_bg), border_col, 1.0);

    let avg = if flags.active { average_rgb(leds) } else { [0, 0, 0] };
    let dot_col = if flags.active && (avg[0] as u16 + avg[1] as u16 + avg[2] as u16) > 12 {
        rgb_u8(avg[0], avg[1], avg[2])
    } else {
        rgb(0x64748B)
    };
    path_circle(p.fill_color(dot_col), px_clamped + 9.0, py_clamped + pill_h * 0.5, 3.0)
        .fill()
        .font(font_pill)
        .fill_color(rgb(pal.pill_text))
        .text_align(CanvasTextAlign::Left)
        .text_baseline(CanvasTextBaseline::Middle)
        .fill_text(&label, px_clamped + 16.0, py_clamped + pill_h * 0.5 + 0.3)
}

// ===========================================================================
// 9. Color Sampling & Interpolation Helpers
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

// ===========================================================================
// 10. Geometry, Bounds & Hit-Testing Unit Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::config::EffectConfig;

    fn sample_real_rig_config() -> AppConfig {
        let mut cfg = AppConfig::default();
        cfg.zones = vec![
            ZoneConfig {
                id: "argb-1".to_string(),
                controller_id: "aura-usb".to_string(),
                hw_channel: 1,
                name: "ARGB 2".to_string(),
                kind: ZoneKind::CaseFan,
                enabled: true,
                device_count: 1,
                led_count: 20,
                max_leds: 120,
                parallel_units: true,
                effect: EffectConfig::default(),
                layout: None,
            },
            ZoneConfig {
                id: "argb-2".to_string(),
                controller_id: "aura-usb".to_string(),
                hw_channel: 2,
                name: "ARGB 3".to_string(),
                kind: ZoneKind::CaseFan,
                enabled: true,
                device_count: 5,
                led_count: 20,
                max_leds: 120,
                parallel_units: true,
                effect: EffectConfig::default(),
                layout: None,
            },
            ZoneConfig {
                id: "gpu-0".to_string(),
                controller_id: "nvapi".to_string(),
                hw_channel: 0,
                name: "RTX 5070 Ti".to_string(),
                kind: ZoneKind::Gpu,
                enabled: true,
                device_count: 1,
                led_count: 1,
                max_leds: 1,
                parallel_units: false,
                effect: EffectConfig::default(),
                layout: None,
            },
        ];
        cfg
    }

    #[test]
    fn norm_screen_coordinate_roundtrip_is_exact() {
        let props = ChassisProportions::default();
        let h = stage_height_for_props(props);
        let m = ChassisMetrics::compute(920.0, h, props);
        for &(nx, ny) in &[(0.08, 0.10), (0.50, 0.50), (0.92, 0.90), (0.42, 0.65)] {
            let (sx, sy) = m.norm_to_screen(nx, ny);
            let (rx, ry) = m.screen_to_norm(sx, sy);
            assert!((rx - nx).abs() < 1e-4, "nx mismatch: {nx} -> {rx}");
            assert!((ry - ny).abs() < 1e-4, "ny mismatch: {ny} -> {ry}");
        }
    }

    #[test]
    fn all_components_stay_inside_canvas_across_widths_and_mounts() {
        let mut cfg = sample_real_rig_config();
        let test_props = [
            ChassisProportions::COMPACT,
            ChassisProportions::MID_TOWER,
            ChassisProportions::WIDE_SHOWCASE,
        ];
        for &props in &test_props {
            let h = stage_height_for_props(props);
            for &w in &[420.0_f32, 720.0, 920.0, 1280.0] {
                let placements = compute_zone_placements(w, h, props, &cfg, None);
                assert_eq!(placements.len(), 3);

                let big_fan = placements.iter().find(|p| p.zone_id == "argb-2").unwrap();
                assert_eq!(big_fan.render_mode, RenderPlacementMode::FanAutoSplitTopSide);
                assert_eq!(big_fan.fan_units.len(), 5);
                assert_eq!(big_fan.hit_boxes.len(), 2);

                // Verify rear, horizontal deck, and right side-wall 120mm fans share unified physical scale
                let rear_fan = placements.iter().find(|p| p.zone_id == "argb-1").unwrap();
                let rear_r = rear_fan.fan_units[0].radius;
                let deck_r = big_fan.fan_units.iter().find(|u| u.group == 0).unwrap().radius;
                let side_r = big_fan.fan_units.iter().find(|u| u.group == 1).unwrap().radius;
                assert!(
                    (deck_r - side_r).abs() < 0.5 && (rear_r - side_r).abs() < 0.5,
                    "120mm fan radii diverged at w={w} props={props:?}: rear={rear_r} deck={deck_r} side={side_r}"
                );

                for pl in &placements {
                    for b in &pl.hit_boxes {
                        assert!(b.x >= 0.0 && b.x + b.w <= w, "X overflow at w={w}: {b:?}");
                        assert!(b.y >= 0.0 && b.y + b.h <= h, "Y overflow at h={h}: {b:?}");
                    }
                }

                let gpu = placements.iter().find(|p| p.zone_id == "gpu-0").unwrap();
                let hit = hit_test_placements(&placements, gpu.cx, gpu.cy);
                assert_eq!(hit.map(|p| p.zone_id.as_str()), Some("gpu-0"));
                assert!(hit_test_placements(&placements, 4.0, 4.0).is_none());

                let m = ChassisMetrics::compute(w, h, props);
                assert_eq!(
                    hit_test_resize_edge(&m, m.ox, m.oy + m.case_h * 0.5),
                    Some(ResizeEdge::Left)
                );
                assert_eq!(
                    hit_test_resize_edge(&m, m.ox + m.body_l + m.depth_x, m.oy + m.case_h * 0.5),
                    Some(ResizeEdge::Right)
                );
                assert_eq!(
                    hit_test_resize_edge(&m, m.ox + m.body_l * 0.5, m.oy + m.case_h),
                    Some(ResizeEdge::Bottom)
                );
            }
        }

        let props = ChassisProportions::MID_TOWER;
        let h = stage_height_for_props(props);
        for &mount in ChassisMount::FAN_MOUNTS {
            cfg.zones[1].layout = Some(ChassisSlotLayout::clamped(0.5, 0.5, mount));
            cfg.zones[2].layout = Some(ChassisSlotLayout::clamped(0.45, 0.62, ChassisMount::GpuVertical));
            let placements = compute_zone_placements(860.0, h, props, &cfg, None);
            for pl in &placements {
                for b in &pl.hit_boxes {
                    assert!(b.x >= 0.0 && b.x + b.w <= 860.0, "mount {mount:?} X overflow: {b:?}");
                    assert!(b.y >= 0.0 && b.y + b.h <= h, "mount {mount:?} Y overflow: {b:?}");
                }
            }
        }
    }
}
