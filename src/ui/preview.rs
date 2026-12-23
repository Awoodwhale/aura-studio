//! Interactive pure-Rust 3D Orbit Dual-Chamber Panoramic PC Chassis Visualizer.
//!
//! Architecture & Performance Guarantees:
//! - True 3D software projection + studio 3-point Lambertian shading (`preview_3d.rs`) rendered
//!   natively on Direct2D via NSH `Painter` — ZERO WebView2, ZERO extra dependencies.
//! - Strictly `SourceOver` vector polygons, arcs, ellipses, and gradients ONLY — ZERO
//!   `Composite::Lighter` and ZERO `.shadow()` inside `canvas()`, maintaining `< 1.5 ms/frame` at 30 FPS.
//! - Automatic dual-theme showcase: Pure Snow-White Panoramic Build in Light Mode and Obsidian
//!   Black Build in Dark Mode.
//! - Full 360-degree yaw & `-37..+60 deg` pitch Three.js-style drag orbit, optional auto-orbit
//!   turntable (0% idle CPU/GPU when off or collapsed), exact back-to-front depth sorting,
//!   3D polygon hit-testing, Edit Layout drag-to-reposition, mount orientation pills, and resize grips.

use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::sync::Arc;
use std::time::Duration;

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
    self, ICON_CHEVRON_DOWN, ICON_CHEVRON_UP, ICON_CUBE, ICON_LINK, ICON_MOVE, ICON_ORBIT,
    ICON_REFRESH, ICON_ROTATE_CCW,
};
use crate::ui::preview_3d::{
    ChassisMaterials, DEFAULT_PITCH, DEFAULT_YAW, FOOT_HEIGHT, MAX_PITCH, MIN_PITCH, OrbitCamera,
    Vec3, chassis_half_extents, enhance_led_for_theme, is_default_camera_view,
    is_near_default_camera_view, materials_for, point_in_polygon, quad_bounds, shade_rgb,
    shade_rgb_alpha, shade_rgb_u8, shroud_deck_y,
};
use crate::ui::theme::{self, rgb_u8, rgba_u8};

const BASE_STAGE_H: f32 = 324.0;
const BASE_BODY_L: f32 = 445.0;
const RIBBON_H: f32 = 12.0;
const FAN_LOCAL_R: f32 = 28.0;
const GPU_BADGE_LOCAL_R: f32 = 26.0;
const AIO_LOCAL_R: f32 = 30.0;
const ORBIT_DRAG_THRESHOLD_PX: f32 = 4.0;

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

#[derive(Debug, Clone, Copy, PartialEq)]
struct OrbitDragState {
    start_x: f32,
    start_y: f32,
    start_yaw: f32,
    start_pitch: f32,
    is_orbiting: bool,
}

#[derive(Clone, Copy)]
struct PreviewInteraction {
    stage_w: Signal<f32>,
    yaw: Signal<f32>,
    pitch: Signal<f32>,
    auto_orbit: Signal<bool>,
    orbit_drag: Signal<Option<OrbitDragState>>,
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
        yaw: signal(DEFAULT_YAW),
        pitch: signal(DEFAULT_PITCH),
        auto_orbit: signal(false),
        orbit_drag: signal(None),
        hovered_zone: signal(None),
        dragging_zone: signal(None),
        drag_offset: signal((0.0, 0.0)),
        live_drag_pos: signal(None),
        hovered_edge: signal(None),
        resizing_edge: signal(None),
        live_props: signal(None),
    };

    // Clear active component drag state cleanly if layout-edit mode is exited externally,
    // and gently bring camera back to the glass front if Edit Layout is entered from behind.
    effect(move || {
        if !store::preview_edit_layout() {
            if ix.dragging_zone.get_untracked().is_some() {
                ix.dragging_zone.set(None);
            }
            if ix.live_drag_pos.get_untracked().is_some() {
                ix.live_drag_pos.set(None);
            }
        } else if ix.yaw.get_untracked().cos() < 0.15 {
            ix.auto_orbit.set(false);
            ix.yaw.set(DEFAULT_YAW);
            ix.pitch.set(DEFAULT_PITCH);
        }
    });

    // Smooth 30 FPS turntable auto-orbit ONLY when enabled, expanded, and on Studio page (0% idle overhead)
    effect(move || {
        let spinning = ix.auto_orbit.get()
            && !store::preview_collapsed()
            && store::page() == store::AppPage::Studio;
        if spinning {
            let handle = set_interval(Duration::from_millis(33), move || {
                if ix.orbit_drag.get_untracked().is_none()
                    && ix.resizing_edge.get_untracked().is_none()
                    && ix.dragging_zone.get_untracked().is_none()
                {
                    let next = (ix.yaw.get_untracked() - 0.0115).rem_euclid(TAU);
                    ix.yaw.set(next);
                }
            });
            cleanup(move || handle.cancel());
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
                    .child(interactive_chassis_stage(ix))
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
                        .font_weight(FontWeight::MEDIUM)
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
                                .font_weight(FontWeight::MEDIUM)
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
            // Right: Size pills + Reset Layout (when editing) + Edit Layout toggle + Expand/Collapse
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
// 2. Interactive 3D Stage (Canvas + Orbit / Click / Drag + Floating Camera HUD)
// ===========================================================================

fn interactive_chassis_stage(ix: PreviewInteraction) -> impl IntoElement {
    view()
        .relative()
        .w_full()
        .child(interactive_chassis_canvas(ix))
        .child(camera_controls_hud(ix))
}

/// Floating frosted 3D camera controls HUD docked cleanly in the bottom-right corner of the stage.
fn camera_controls_hud(ix: PreviewInteraction) -> impl IntoElement {
    let is_actively_orbiting = move || {
        ix.auto_orbit.get() || ix.orbit_drag.get().is_some_and(|d| d.is_orbiting)
    };
    let is_rotated_away = move || !is_default_camera_view(ix.yaw.get(), ix.pitch.get());

    let orbit_pal = TogglePalette {
        active_bg: theme::accent_cyan_dim(),
        active_border: theme::accent_cyan(),
        active_hover: theme::accent_cyan_hover(),
        inactive_bg: theme::bg_card(),
        inactive_border: theme::border_default(),
    };

    view()
        .absolute()
        .bottom(px(10.0))
        .right(px(12.0))
        .z_index(10)
        .flex_row()
        .items_center()
        .gap_1p5()
        .child(when(is_actively_orbiting, move || {
            view()
                .h(px(26.0))
                .px_2p5()
                .rounded_full()
                .bg(theme::bg_card())
                .border_1()
                .border_color(theme::border_default())
                .items_center()
                .justify_center()
                .child(
                    text(move || {
                        let yaw_deg = ix.yaw.get().to_degrees().rem_euclid(360.0).round() as i32 % 360;
                        let pitch_deg = ix.pitch.get().to_degrees().round() as i32;
                        format!("{yaw_deg}° · {pitch_deg}°")
                    })
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .tabular_nums()
                    .text_color(theme::text_secondary()),
                )
        }))
        .child(when(is_rotated_away, move || {
            button()
                .on_press(move || {
                    ix.auto_orbit.set(false);
                    ix.yaw.set(DEFAULT_YAW);
                    ix.pitch.set(DEFAULT_PITCH);
                })
                .cursor_pointer()
                .h(px(26.0))
                .px_2p5()
                .rounded_full()
                .bg(theme::bg_card())
                .border_1()
                .border_color(theme::border_default())
                .hover(|s| s.bg(theme::bg_hover()).border_color(theme::border_strong()))
                .active(|s| s.opacity(0.8))
                .flex_row()
                .items_center()
                .gap_1p5()
                .child(icons::svg_icon_adaptive(
                    ICON_ROTATE_CCW,
                    12.0,
                    theme::text_secondary(),
                ))
                .child(
                    text(move || tr(store::lang(), TextKey::BtnResetView))
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme::text_primary()),
                )
        }))
        .child(
            toggle_button(
                26.0,
                999.0,
                orbit_pal,
                move || ix.auto_orbit.get(),
                move || {
                    let next = !ix.auto_orbit.get_untracked();
                    ix.auto_orbit.set(next);
                },
            )
            .px_2p5()
            .active(|s| s.opacity(0.82))
            .gap_1p5()
            .child(icons::svg_icon_adaptive_reactive(
                ICON_ORBIT,
                12.5,
                move || {
                    if ix.auto_orbit.get() {
                        theme::accent_cyan()
                    } else {
                        theme::text_secondary()
                    }
                },
            ))
            .child(
                text(move || {
                    let lang = store::lang();
                    if ix.auto_orbit.get() {
                        tr(lang, TextKey::BtnStopOrbit)
                    } else {
                        tr(lang, TextKey::BtnAutoOrbit)
                    }
                })
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(move || {
                    if ix.auto_orbit.get() {
                        theme::accent_cyan()
                    } else {
                        theme::text_primary()
                    }
                }),
            ),
        )
}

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
        let yaw = ix.yaw.get();
        let pitch = ix.pitch.get();
        let (frame, tgt) = store::state().with(|s| (s.frame.get(), s.target.get()));
        let hover_id = ix.hovered_zone.get();
        let drag_id = ix.dragging_zone.get();
        let drag_override = ix.live_drag_pos.get();
        let font_empty = store::canvas_font_spec(500, 12.0);
        let font_pill = store::canvas_font_spec(500, 10.5);
        let font_gpu_badge = store::canvas_font_spec(700, 9.0);
        let ctx = StageRenderCtx {
            w,
            h,
            props,
            yaw,
            pitch,
            lang: store::lang(),
            is_dark: nsh_core::prelude::dark(),
            edit_layout: store::preview_edit_layout(),
            cfg: &cfg,
            frame: &frame,
            target: &tgt,
            hovered_id: hover_id.as_deref(),
            dragging_id: drag_id.as_deref(),
            live_drag: drag_override
                .as_ref()
                .map(|(id, x, y)| (id.as_str(), *x, *y)),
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
        if ix.dragging_zone.get().is_some() || ix.orbit_drag.get().is_some_and(|d| d.is_orbiting) {
            Cursor::Grabbing
        } else if ix.hovered_zone.get().is_some() {
            if store::preview_edit_layout() {
                Cursor::Grab
            } else {
                Cursor::Pointer
            }
        } else {
            Cursor::Grab
        }
    })
    .on_layout(track_width(ix.stage_w, 120.0))
    .on_press_down(move |ev: &PressEvent| {
        let (mx, my) = (ev.position.x.0, ev.position.y.0);
        let w = ix.stage_w.get_untracked().max(420.0);
        let cfg = effective_config_untracked();
        let props = ix
            .live_props
            .get_untracked()
            .unwrap_or(cfg.chassis_proportions);
        let h = stage_height_for_props(props);
        let yaw = ix.yaw.get_untracked();
        let pitch = ix.pitch.get_untracked();
        let cam = OrbitCamera::fit(w, h, chassis_half_extents(props), yaw, pitch);
        let edit_mode = store::state().with(|s| s.preview_edit_layout.get_untracked());

        // Priority 1: Direct chassis edge / corner drag-to-resize (in edit mode or near default view)
        if edit_mode || is_near_default_camera_view(yaw, pitch) {
            if let Some(edge) = hit_test_resize_edge(&cam, mx, my) {
                ix.auto_orbit.set(false);
                ix.resizing_edge.set(Some((edge, mx, my, props)));
                ix.live_props.set(Some(props));
                ix.dragging_zone.set(None);
                ix.live_drag_pos.set(None);
                ix.orbit_drag.set(None);
                return;
            }
        }

        // Priority 2: In Edit Layout mode, hitting a component starts dragging it immediately
        if edit_mode {
            let placements = compute_zone_placements_3d(&cam, &cfg, None);
            if let Some(hit) = hit_test_placements_3d(&cam, &placements, mx, my) {
                ix.auto_orbit.set(false);
                store::set_target(EditTarget::Zone(hit.zone_id.clone()));
                ix.dragging_zone.set(Some(hit.zone_id.clone()));
                ix.drag_offset.set((mx - hit.cx, my - hit.cy));
                ix.live_drag_pos
                    .set(Some((hit.zone_id.clone(), hit.nx, hit.ny)));
                ix.orbit_drag.set(None);
                return;
            }
        }

        // Priority 3: Start potential 3D camera orbit (or short-click component selection on mouse up)
        ix.orbit_drag.set(Some(OrbitDragState {
            start_x: mx,
            start_y: my,
            start_yaw: yaw,
            start_pitch: pitch,
            is_orbiting: false,
        }));
    })
    .on_mouse_move(move |ev: &MouseEvent| {
        let (mx, my) = (ev.position.x.0, ev.position.y.0);
        let w = ix.stage_w.get_untracked().max(420.0);

        // 1. Active chassis resize drag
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
                ix.live_props
                    .set(Some(ChassisProportions::clamped(next_w, next_h)));
                return;
            }
            commit_active_resize();
        }

        // 2. Active 3D camera orbit drag
        if let Some(mut drag) = ix.orbit_drag.get_untracked() {
            if ev.pressed_button.is_some() {
                let (dx, dy) = (mx - drag.start_x, my - drag.start_y);
                let moved = (dx * dx + dy * dy).sqrt();
                if !drag.is_orbiting && moved >= ORBIT_DRAG_THRESHOLD_PX {
                    drag.is_orbiting = true;
                    ix.orbit_drag.set(Some(drag));
                    if ix.auto_orbit.get_untracked() {
                        ix.auto_orbit.set(false);
                    }
                    if ix.hovered_zone.get_untracked().is_some() {
                        ix.hovered_zone.set(None);
                    }
                    if ix.hovered_edge.get_untracked().is_some() {
                        ix.hovered_edge.set(None);
                    }
                }
                if drag.is_orbiting {
                    let next_yaw = (drag.start_yaw - dx * 0.0085).rem_euclid(TAU);
                    let next_pitch = (drag.start_pitch + dy * 0.0068).clamp(MIN_PITCH, MAX_PITCH);
                    ix.yaw.set(next_yaw);
                    ix.pitch.set(next_pitch);
                }
                return;
            } else {
                ix.orbit_drag.set(None);
            }
        }

        let cfg = effective_config_untracked();
        let props = ix
            .live_props
            .get_untracked()
            .unwrap_or(cfg.chassis_proportions);
        let h = stage_height_for_props(props);
        let yaw = ix.yaw.get_untracked();
        let pitch = ix.pitch.get_untracked();
        let cam = OrbitCamera::fit(w, h, chassis_half_extents(props), yaw, pitch);
        let edit_mode = store::state().with(|s| s.preview_edit_layout.get_untracked());

        // 3. Active component drag-to-reposition in Edit Layout mode
        if let Some(drag_id) = ix.dragging_zone.get_untracked() {
            if ev.pressed_button.is_some() && edit_mode {
                let (off_x, off_y) = ix.drag_offset.get_untracked();
                let (nx, ny) = cam.screen_to_norm(mx - off_x, my - off_y);
                ix.live_drag_pos.set(Some((drag_id, nx, ny)));
                return;
            }
            commit_active_drag();
        }

        // 4. Idle hover hit-testing (resize edges first near default angle / edit mode, then 3D components)
        let next_edge = if edit_mode || is_near_default_camera_view(yaw, pitch) {
            hit_test_resize_edge(&cam, mx, my)
        } else {
            None
        };
        if ix.hovered_edge.get_untracked() != next_edge {
            ix.hovered_edge.set(next_edge);
        }
        if next_edge.is_some() {
            if ix.hovered_zone.get_untracked().is_some() {
                ix.hovered_zone.set(None);
            }
            return;
        }

        let placements = compute_zone_placements_3d(&cam, &cfg, None);
        let next_hover = hit_test_placements_3d(&cam, &placements, mx, my)
            .map(|p| p.zone_id.clone());
        if ix.hovered_zone.get_untracked() != next_hover {
            ix.hovered_zone.set(next_hover);
        }
    })
    .on_mouse_up(move |ev: &MouseEvent| {
        if let Some(drag) = ix.orbit_drag.get_untracked() {
            ix.orbit_drag.set(None);
            if !drag.is_orbiting {
                // Short click (< 4 px movement): perform exact 3D hit-test to select component or Global
                let (mx, my) = (ev.position.x.0, ev.position.y.0);
                let w = ix.stage_w.get_untracked().max(420.0);
                let cfg = effective_config_untracked();
                let props = ix
                    .live_props
                    .get_untracked()
                    .unwrap_or(cfg.chassis_proportions);
                let h = stage_height_for_props(props);
                let cam = OrbitCamera::fit(
                    w,
                    h,
                    chassis_half_extents(props),
                    ix.yaw.get_untracked(),
                    ix.pitch.get_untracked(),
                );
                let placements = compute_zone_placements_3d(&cam, &cfg, None);
                if let Some(hit) = hit_test_placements_3d(&cam, &placements, mx, my) {
                    store::set_target(EditTarget::Zone(hit.zone_id.clone()));
                } else {
                    store::set_target(EditTarget::Global);
                }
            }
        }
        commit_active_drag();
    })
    .on_mouse_leave(move |_: &MouseEvent| {
        ix.orbit_drag.set(None);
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

/// Exact screen-space anchor positions for the 4 chassis resize grips derived from the 3D camera.
fn chassis_resize_grip_points(cam: &OrbitCamera) -> [(ResizeEdge, (f32, f32)); 4] {
    let h = cam.half_extents;
    let left_pt = cam.project_xy(Vec3::new(-h.x, 0.0, h.z));
    let right_pt = cam.project_xy(Vec3::new(h.x, 0.0, -h.z));
    let bot_pt = cam.project_xy(Vec3::new(0.0, -h.y, h.z));
    let br_pt = cam.project_xy(Vec3::new(h.x, -h.y, -h.z * 0.45));
    [
        (ResizeEdge::BottomRight, br_pt),
        (ResizeEdge::Left, left_pt),
        (ResizeEdge::Right, right_pt),
        (ResizeEdge::Bottom, bot_pt),
    ]
}

fn hit_test_resize_edge(cam: &OrbitCamera, mx: f32, my: f32) -> Option<ResizeEdge> {
    let h = cam.half_extents;
    let grips = chassis_resize_grip_points(cam);
    let br = grips[0].1;
    if (mx - br.0).abs() <= 16.0 && (my - br.1).abs() <= 16.0 {
        return Some(ResizeEdge::BottomRight);
    }

    let left_top = cam.project_xy(Vec3::new(-h.x, h.y, h.z));
    let left_bot = cam.project_xy(Vec3::new(-h.x, -h.y, h.z));
    let left_mid = grips[1].1;
    if (mx - left_mid.0).abs() <= 13.0
        && my >= left_top.1.min(left_bot.1) + 6.0
        && my <= left_top.1.max(left_bot.1) - 6.0
    {
        return Some(ResizeEdge::Left);
    }

    let right_top = cam.project_xy(Vec3::new(h.x, h.y, -h.z));
    let right_bot = cam.project_xy(Vec3::new(h.x, -h.y, -h.z));
    let right_mid = grips[2].1;
    if (mx - right_mid.0).abs() <= 13.0
        && my >= right_top.1.min(right_bot.1) + 6.0
        && my <= right_top.1.max(right_bot.1) - 6.0
    {
        return Some(ResizeEdge::Right);
    }

    let bot_l = cam.project_xy(Vec3::new(-h.x, -h.y, h.z));
    let bot_r = cam.project_xy(Vec3::new(h.x, -h.y, h.z));
    let bot_mid = grips[3].1;
    if (my - bot_mid.1).abs() <= 12.0
        && mx >= bot_l.0.min(bot_r.0) + 16.0
        && mx <= bot_l.0.max(bot_r.0) - 16.0
    {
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
// 3. Slim Contextual Footer Strip (Orbit / Click Hint + Mount Pills)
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
            // Left: Contextual orbit/click or drag instruction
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
                                    return mount_selector_pills(
                                        zone.id.clone(),
                                        zone.name.clone(),
                                        zone.kind,
                                        mount_list,
                                    )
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
            .font_weight(FontWeight::MEDIUM)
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
                .font_weight(FontWeight::MEDIUM)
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

/// Applies a new `ChassisMount` to a zone, snapping cleanly onto the matching 3D chassis rail.
fn apply_zone_mount(zone_id: &str, mount: ChassisMount) {
    let cfg = effective_config_untracked();
    let existing = cfg.zones.iter().find(|z| z.id == zone_id);
    let (nx, ny) = match mount {
        ChassisMount::Rear => (0.09, 0.42),
        ChassisMount::Top => (0.48, 0.14),
        ChassisMount::Side => (0.78, 0.49),
        ChassisMount::Bottom => (0.48, 0.88),
        ChassisMount::Front => (0.91, 0.48),
        ChassisMount::GpuHorizontal => existing
            .and_then(|z| z.layout.map(|l| (l.x, l.y)))
            .unwrap_or((0.41, 0.56)),
        ChassisMount::GpuVertical => existing
            .and_then(|z| z.layout.map(|l| (l.x, l.y)))
            .unwrap_or((0.44, 0.60)),
        ChassisMount::Auto => existing
            .map(|z| smart_default_layout_for_zone(&cfg, &z.id))
            .unwrap_or((0.48, 0.48)),
    };
    store::set_zone_layout(zone_id, ChassisSlotLayout::clamped(nx, ny, mount));
}

// ===========================================================================
// 4. Shared 3D Component Placement & Exact 3D Hit-Testing Engine
// ===========================================================================

#[derive(Debug, Clone, Copy)]
struct RectF {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

impl RectF {
    fn from_bounds(min_x: f32, min_y: f32, max_x: f32, max_y: f32) -> Self {
        Self {
            x: min_x,
            y: min_y,
            w: (max_x - min_x).max(4.0),
            h: (max_y - min_y).max(4.0),
        }
    }

    fn from_center(cx: f32, cy: f32, half_w: f32, half_h: f32) -> Self {
        Self {
            x: cx - half_w,
            y: cy - half_h,
            w: (half_w * 2.0).max(4.0),
            h: (half_h * 2.0).max(4.0),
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
        Self::from_bounds(min_x, min_y, max_x, max_y)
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
        Self::from_bounds(x0, y0, x1, y1)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RenderPlacementMode {
    FanRear,
    FanTop,
    FanSide,
    FanBottom,
    FanFront,
    /// Coordinated 3-bottom-deck + N-right-side panoramic bank for 4..8 fan zones in Auto mode.
    FanAutoSplitTopSide,
    GpuHorizontal,
    GpuVertical,
    AioPump,
    LedStrip,
    Motherboard,
    Ram,
}

#[derive(Debug, Clone)]
struct FanUnit3D {
    center: Vec3,
    u_axis: Vec3,
    v_axis: Vec3,
    normal: Vec3,
    world_r: f32,
    depth: f32,
    unit_idx: usize,
    group: u8,
    screen_quad: [(f32, f32); 4],
    screen_box: RectF,
}

#[derive(Debug, Clone)]
struct ResolvedZone3D {
    zone_index: usize,
    zone_id: String,
    nx: f32,
    ny: f32,
    render_mode: RenderPlacementMode,
    /// Primary 3D anchor in world space.
    world_center: Vec3,
    /// Half-extents `(hx, hy, hz)` for box-like components (GPU, RAM, LED strip, Motherboard).
    world_half: Vec3,
    /// Projected screen anchor `(cx, cy)`.
    cx: f32,
    cy: f32,
    /// Representative camera-space depth (smaller = closer to viewer).
    depth: f32,
    primary_box: RectF,
    hit_boxes: Vec<RectF>,
    /// Exact projected 3D polygons used for rotation-accurate pointer hit-testing.
    hit_polys: Vec<[(f32, f32); 4]>,
    fan_units: Vec<FanUnit3D>,
}

/// Unified physical 120mm fan world radius (~0.195) shared across rear, bottom-deck, top-radiator,
/// and right front-wall fans so every 120mm fan maintains identical physical proportions.
#[inline]
fn standard_world_fan_radius(half: Vec3) -> f32 {
    let deck_y = shroud_deck_y(half);
    let usable_h = (half.y - deck_y - 0.10).max(0.55);
    0.195_f32
        .min((half.x * 1.84) / 6.35)
        .min(usable_h / 4.35)
        .min(half.z * 0.86)
        .clamp(0.145, 0.205)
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
                    _ => ((0.78, 0.49), RenderPlacementMode::FanSide),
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

/// Project all 8 corners of a 3D AABB centered at `center` with half-extents `half` and return
/// both the tight clamped screen `RectF` and the front-facing projected face quads for hit-testing.
fn project_box_hit_geometry(
    cam: &OrbitCamera,
    center: Vec3,
    half: Vec3,
) -> (RectF, Vec<[(f32, f32); 4]>) {
    let mut pts = Vec::with_capacity(8);
    for &sx in &[-half.x, half.x] {
        for &sy in &[-half.y, half.y] {
            for &sz in &[-half.z, half.z] {
                pts.push(cam.project_xy(center.add(Vec3::new(sx, sy, sz))));
            }
        }
    }
    let (min_x, min_y, max_x, max_y) = quad_bounds(&pts);
    let rect = RectF::from_bounds(min_x, min_y, max_x, max_y)
        .expand(3.0)
        .clamp_within(cam.stage_w, cam.stage_h, 4.0);

    let mut polys = Vec::with_capacity(3);
    let faces = [
        (
            Vec3::new(0.0, 0.0, half.z),
            Vec3::Z,
            [
                Vec3::new(-half.x, half.y, half.z),
                Vec3::new(half.x, half.y, half.z),
                Vec3::new(half.x, -half.y, half.z),
                Vec3::new(-half.x, -half.y, half.z),
            ],
        ),
        (
            Vec3::new(0.0, 0.0, -half.z),
            Vec3::NEG_Z,
            [
                Vec3::new(half.x, half.y, -half.z),
                Vec3::new(-half.x, half.y, -half.z),
                Vec3::new(-half.x, -half.y, -half.z),
                Vec3::new(half.x, -half.y, -half.z),
            ],
        ),
        (
            Vec3::new(0.0, half.y, 0.0),
            Vec3::Y,
            [
                Vec3::new(-half.x, half.y, -half.z),
                Vec3::new(half.x, half.y, -half.z),
                Vec3::new(half.x, half.y, half.z),
                Vec3::new(-half.x, half.y, half.z),
            ],
        ),
        (
            Vec3::new(0.0, -half.y, 0.0),
            Vec3::NEG_Y,
            [
                Vec3::new(-half.x, -half.y, half.z),
                Vec3::new(half.x, -half.y, half.z),
                Vec3::new(half.x, -half.y, -half.z),
                Vec3::new(-half.x, -half.y, -half.z),
            ],
        ),
        (
            Vec3::new(half.x, 0.0, 0.0),
            Vec3::X,
            [
                Vec3::new(half.x, half.y, half.z),
                Vec3::new(half.x, half.y, -half.z),
                Vec3::new(half.x, -half.y, -half.z),
                Vec3::new(half.x, -half.y, half.z),
            ],
        ),
        (
            Vec3::new(-half.x, 0.0, 0.0),
            Vec3::NEG_X,
            [
                Vec3::new(-half.x, half.y, -half.z),
                Vec3::new(-half.x, half.y, half.z),
                Vec3::new(-half.x, -half.y, half.z),
                Vec3::new(-half.x, -half.y, -half.z),
            ],
        ),
    ];
    for (offset, normal, local_q) in faces {
        if cam.face_facing(center.add(offset), normal) > -0.02 {
            polys.push(cam.project_quad([
                center.add(local_q[0]),
                center.add(local_q[1]),
                center.add(local_q[2]),
                center.add(local_q[3]),
            ]));
        }
    }
    (rect, polys)
}

fn build_fan_unit_3d(
    cam: &OrbitCamera,
    center: Vec3,
    u_axis: Vec3,
    v_axis: Vec3,
    normal: Vec3,
    world_r: f32,
    unit_idx: usize,
    group: u8,
) -> FanUnit3D {
    let corners_3d = [
        center.sub(u_axis.scale(world_r)).sub(v_axis.scale(world_r)),
        center.add(u_axis.scale(world_r)).sub(v_axis.scale(world_r)),
        center.add(u_axis.scale(world_r)).add(v_axis.scale(world_r)),
        center.sub(u_axis.scale(world_r)).add(v_axis.scale(world_r)),
    ];
    let screen_quad = cam.project_quad(corners_3d);
    let (min_x, min_y, max_x, max_y) = quad_bounds(&screen_quad);
    let screen_box = RectF::from_bounds(min_x, min_y, max_x, max_y)
        .clamp_within(cam.stage_w, cam.stage_h, 4.0);
    let depth = cam.project(center).depth;
    FanUnit3D {
        center,
        u_axis,
        v_axis,
        normal,
        world_r,
        depth,
        unit_idx,
        group,
        screen_quad,
        screen_box,
    }
}

fn compute_fan_group_3d(
    cam: &OrbitCamera,
    mode: RenderPlacementMode,
    count: usize,
    (nx, ny): (f32, f32),
    (def_nx, def_ny): (f32, f32),
) -> (Vec<FanUnit3D>, RectF, Vec<RectF>, Vec<[(f32, f32); 4]>) {
    let half = cam.half_extents;
    let deck_y = shroud_deck_y(half);
    let std_r = standard_world_fan_radius(half);
    let anchor = cam.norm_to_world(nx, ny, 0.0);
    let def_anchor = cam.norm_to_world(def_nx, def_ny, 0.0);
    let drag_delta = anchor.sub(def_anchor);

    let mut units = Vec::with_capacity(count);
    let y_bot_min = deck_y + 0.042;
    let y_top_max = half.y - 0.058;
    let usable_h = (y_top_max - y_bot_min).max(0.42);
    let usable_w = (half.x * 1.82).max(0.60);

    match mode {
        RenderPlacementMode::FanAutoSplitTopSide => {
            // Default flagship panoramic layout: 3 bottom deck intake fans + 2 right front-wall fans!
            let deck_n = if count <= 4 { 2 } else { 3 };
            let side_n = count.saturating_sub(deck_n).max(1);

            let deck_r = std_r.min((usable_w / (deck_n as f32 * 2.08)).max(0.11));
            let deck_pitch = (deck_r * 2.08).min(
                (usable_w - 2.0 * deck_r).max(deck_r * 1.5)
                    / deck_n.saturating_sub(1).max(1) as f32,
            );
            let deck_span = deck_pitch * (deck_n.saturating_sub(1) as f32);
            let deck_mid_x = (drag_delta.x).clamp(
                -half.x + deck_r + 0.06 + deck_span * 0.5,
                (half.x - deck_r - 0.09 - deck_span * 0.5)
                    .max(-half.x + deck_r + 0.06 + deck_span * 0.5),
            );
            let deck_y_pos = (y_bot_min + drag_delta.y).clamp(y_bot_min, y_top_max);
            let normal_deck = if deck_y_pos > (deck_y + half.y) * 0.5 {
                Vec3::NEG_Y
            } else {
                Vec3::Y
            };
            let v_deck = if normal_deck.y > 0.0 {
                Vec3::NEG_Z
            } else {
                Vec3::Z
            };

            for i in 0..deck_n {
                let fx = deck_mid_x - deck_span * 0.5 + (i as f32) * deck_pitch;
                units.push(build_fan_unit_3d(
                    cam,
                    Vec3::new(fx, deck_y_pos, 0.0),
                    Vec3::X,
                    v_deck,
                    normal_deck,
                    deck_r,
                    i,
                    0,
                ));
            }

            // Right panoramic front-wall vertical fans (flush inside x = +hx)
            let side_r = std_r.min((usable_h / (side_n as f32 * 2.12)).max(0.11));
            let side_pitch = (side_r * 2.10).min(
                (usable_h - 2.0 * side_r).max(side_r * 1.5)
                    / side_n.saturating_sub(1).max(1) as f32,
            );
            let side_span = side_pitch * (side_n.saturating_sub(1) as f32);
            let side_mid_y = ((y_bot_min + y_top_max) * 0.5 + 0.02).clamp(
                y_bot_min + side_r + side_span * 0.5,
                (y_top_max - side_r - side_span * 0.5).max(y_bot_min + side_r + side_span * 0.5),
            );
            let wall_x = half.x - 0.044;

            for j in 0..side_n {
                let fy = side_mid_y + side_span * 0.5 - (j as f32) * side_pitch;
                units.push(build_fan_unit_3d(
                    cam,
                    Vec3::new(wall_x, fy, 0.0),
                    Vec3::NEG_Z,
                    Vec3::NEG_Y,
                    Vec3::NEG_X,
                    side_r,
                    deck_n + j,
                    1,
                ));
            }
        }
        RenderPlacementMode::FanTop | RenderPlacementMode::FanBottom => {
            let r = std_r.min((usable_w / (count as f32 * 2.06)).max(0.105));
            let pitch = (r * 2.06).min(
                (usable_w - 2.0 * r).max(r * 1.35) / count.saturating_sub(1).max(1) as f32,
            );
            let span = pitch * (count.saturating_sub(1) as f32);
            let mid_x = anchor.x.clamp(
                -half.x + r + 0.06 + span * 0.5,
                (half.x - r - 0.06 - span * 0.5).max(-half.x + r + 0.06 + span * 0.5),
            );
            let fy = if matches!(mode, RenderPlacementMode::FanBottom) && ny > 0.78 {
                y_bot_min
            } else if matches!(mode, RenderPlacementMode::FanTop) && ny < 0.22 {
                y_top_max
            } else {
                anchor.y.clamp(y_bot_min, y_top_max)
            };
            let is_top = matches!(mode, RenderPlacementMode::FanTop) || fy > (deck_y + half.y) * 0.5;
            let (normal, v_ax) = if is_top {
                (Vec3::NEG_Y, Vec3::Z)
            } else {
                (Vec3::Y, Vec3::NEG_Z)
            };
            for i in 0..count {
                let fx = mid_x - span * 0.5 + (i as f32) * pitch;
                units.push(build_fan_unit_3d(
                    cam,
                    Vec3::new(fx, fy, 0.0),
                    Vec3::X,
                    v_ax,
                    normal,
                    r,
                    i,
                    0,
                ));
            }
        }
        RenderPlacementMode::FanRear | RenderPlacementMode::FanFront => {
            let is_rear = matches!(mode, RenderPlacementMode::FanRear);
            let rows = count.min(3);
            let cols = count.div_ceil(rows);
            let max_r_y = usable_h / (rows as f32 * 2.12);
            let max_r_z = (half.z * 1.76) / (cols as f32 * 2.10);
            let r = std_r.min(max_r_y).min(max_r_z).clamp(0.105, 0.205);
            let pitch_y = (r * 2.08).min(
                (usable_h - 2.0 * r).max(r * 1.35) / rows.saturating_sub(1).max(1) as f32,
            );
            let pitch_z = r * 2.04;
            let span_y = pitch_y * (rows.saturating_sub(1) as f32);
            let span_z = pitch_z * (cols.saturating_sub(1) as f32);

            let fx = if is_rear && nx < 0.18 {
                -half.x + 0.044
            } else if !is_rear && nx > 0.82 {
                half.x - 0.044
            } else {
                anchor.x.clamp(-half.x + 0.044, half.x - 0.044)
            };
            let mid_y = anchor.y.clamp(
                y_bot_min + r + span_y * 0.5,
                (y_top_max - r - span_y * 0.5).max(y_bot_min + r + span_y * 0.5),
            );
            let (u_ax, normal) = if is_rear {
                (Vec3::Z, Vec3::X)
            } else {
                (Vec3::NEG_Z, Vec3::NEG_X)
            };

            for i in 0..count {
                let col = i / rows;
                let row = i % rows;
                let fy = mid_y + span_y * 0.5 - (row as f32) * pitch_y;
                let fz = -span_z * 0.5 + (col as f32) * pitch_z;
                units.push(build_fan_unit_3d(
                    cam,
                    Vec3::new(fx, fy, fz),
                    u_ax,
                    Vec3::NEG_Y,
                    normal,
                    r,
                    i,
                    0,
                ));
            }
        }
        RenderPlacementMode::FanSide => {
            let (cols, rows) = match count {
                1..=3 => (1usize, count),
                4 => (2, 2),
                5..=6 => (2, 3),
                _ => (2, 4),
            };
            let r = std_r
                .min(usable_h / (rows as f32 * 2.15))
                .min((usable_w * 0.45) / (cols as f32 * 2.15))
                .clamp(0.105, 0.205);
            let pitch = r * 2.10;
            let span_x = pitch * (cols.saturating_sub(1) as f32);
            let span_y = pitch * (rows.saturating_sub(1) as f32);
            let mid_x = anchor.x.clamp(
                -half.x + r + 0.06 + span_x * 0.5,
                (half.x - r - 0.06 - span_x * 0.5).max(-half.x + r + 0.06 + span_x * 0.5),
            );
            let mid_y = anchor.y.clamp(
                y_bot_min + r + span_y * 0.5,
                (y_top_max - r - span_y * 0.5).max(y_bot_min + r + span_y * 0.5),
            );
            let wall_z = -half.z + 0.056;
            for i in 0..count {
                let col = i % cols;
                let row = i / cols;
                let row_items = if row + 1 == rows && count % cols != 0 {
                    count % cols
                } else {
                    cols
                };
                let row_span = pitch * (row_items.saturating_sub(1) as f32);
                let fx = mid_x - row_span * 0.5 + (col as f32) * pitch;
                let fy = mid_y + span_y * 0.5 - (row as f32) * pitch;
                units.push(build_fan_unit_3d(
                    cam,
                    Vec3::new(fx, fy, wall_z),
                    Vec3::X,
                    Vec3::NEG_Y,
                    Vec3::Z,
                    r,
                    i,
                    0,
                ));
            }
        }
        _ => {}
    }

    // Build tight per-group screen bounding boxes so split bottom+side fans never steal GPU clicks
    let mut group0: Option<RectF> = None;
    let mut group1: Option<RectF> = None;
    let mut polys = Vec::with_capacity(units.len());
    for u in &units {
        polys.push(u.screen_quad);
        if u.group == 0 {
            group0 = Some(match group0 {
                Some(acc) => acc.union(u.screen_box),
                None => u.screen_box,
            });
        } else {
            group1 = Some(match group1 {
                Some(acc) => acc.union(u.screen_box),
                None => u.screen_box,
            });
        }
    }

    let mut hit_boxes = Vec::with_capacity(2);
    if let Some(g0) = group0 {
        hit_boxes.push(g0.expand(3.0).clamp_within(cam.stage_w, cam.stage_h, 4.0));
    }
    if let Some(g1) = group1 {
        hit_boxes.push(g1.expand(3.0).clamp_within(cam.stage_w, cam.stage_h, 4.0));
    }
    let anchor_2d = cam.project_xy(anchor);
    let primary_box = hit_boxes
        .first()
        .copied()
        .unwrap_or_else(|| RectF::from_center(anchor_2d.0, anchor_2d.1, 20.0, 20.0));

    (units, primary_box, hit_boxes, polys)
}

/// Shared 3D placement & hit-box solver used identically by both the 3D renderer and hit-testing!
fn compute_zone_placements_3d(
    cam: &OrbitCamera,
    cfg: &AppConfig,
    live_drag: Option<(&str, f32, f32)>,
) -> Vec<ResolvedZone3D> {
    let half = cam.half_extents;
    let deck_y = shroud_deck_y(half);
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

        let raw_w = cam.norm_to_world(nx, ny, 0.0);

        let (world_center, world_half, depth, primary_box, hit_boxes, hit_polys, fan_units) =
            match render_mode {
                RenderPlacementMode::FanAutoSplitTopSide
                | RenderPlacementMode::FanTop
                | RenderPlacementMode::FanBottom
                | RenderPlacementMode::FanRear
                | RenderPlacementMode::FanFront
                | RenderPlacementMode::FanSide => {
                    let count = zone.device_count.clamp(1, 8) as usize;
                    let (units, pbox, hboxes, polys) =
                        compute_fan_group_3d(cam, render_mode, count, (nx, ny), (def_nx, def_ny));
                    let avg_c = if units.is_empty() {
                        raw_w
                    } else {
                        let sum = units
                            .iter()
                            .fold(Vec3::ZERO, |acc, u| acc.add(u.center));
                        sum.scale(1.0 / units.len() as f32)
                    };
                    let min_depth = units
                        .iter()
                        .map(|u| u.depth)
                        .fold(f32::INFINITY, f32::min);
                    let d = if min_depth.is_finite() {
                        min_depth
                    } else {
                        cam.project(avg_c).depth
                    };
                    (avg_c, Vec3::ZERO, d, pbox, hboxes, polys, units)
                }
                RenderPlacementMode::GpuHorizontal => {
                    let g_hx = (half.x * 0.44).clamp(0.32, 0.56);
                    let g_hy = (half.y * 0.135).clamp(0.088, 0.118);
                    let g_hz = (half.z * 0.48).clamp(0.19, 0.26);
                    let cx = raw_w
                        .x
                        .clamp(-half.x + g_hx + 0.09, (half.x - g_hx - 0.12).max(-half.x + g_hx + 0.09));
                    let cy = raw_w
                        .y
                        .clamp(deck_y + g_hy + 0.08, (half.y - g_hy - 0.09).max(deck_y + g_hy + 0.08));
                    let cz = (-half.z + 0.07 + g_hz).min(half.z - g_hz - 0.07);
                    let c = Vec3::new(cx, cy, cz);
                    let gh = Vec3::new(g_hx, g_hy, g_hz);
                    let (rect, polys) = project_box_hit_geometry(cam, c, gh);
                    let d = cam.project(c).depth;
                    (c, gh, d, rect, vec![rect], polys, Vec::new())
                }
                RenderPlacementMode::GpuVertical => {
                    let g_hx = (half.x * 0.42).clamp(0.30, 0.54);
                    let g_hy = (half.y * 0.25).clamp(0.15, 0.22);
                    let g_hz = 0.068;
                    let cx = raw_w
                        .x
                        .clamp(-half.x + g_hx + 0.09, (half.x - g_hx - 0.12).max(-half.x + g_hx + 0.09));
                    let cy = raw_w
                        .y
                        .clamp(deck_y + g_hy + 0.06, (half.y - g_hy - 0.09).max(deck_y + g_hy + 0.06));
                    let cz = 0.09_f32.min(half.z - g_hz - 0.08);
                    let c = Vec3::new(cx, cy, cz);
                    let gh = Vec3::new(g_hx, g_hy, g_hz);
                    let (rect, polys) = project_box_hit_geometry(cam, c, gh);
                    let d = cam.project(c).depth;
                    (c, gh, d, rect, vec![rect], polys, Vec::new())
                }
                RenderPlacementMode::AioPump => {
                    let r = (half.y * 0.185).clamp(0.12, 0.16);
                    let cx = raw_w
                        .x
                        .clamp(-half.x + r + 0.10, (half.x - r - 0.12).max(-half.x + r + 0.10));
                    let cy = raw_w
                        .y
                        .clamp(deck_y + r + 0.09, (half.y - r - 0.09).max(deck_y + r + 0.09));
                    let cz = -half.z + 0.14;
                    let c = Vec3::new(cx, cy, cz);
                    let gh = Vec3::new(r, r, 0.06);
                    let (rect, polys) = project_box_hit_geometry(cam, c, gh);
                    let d = cam.project(c).depth;
                    (c, gh, d, rect, vec![rect], polys, Vec::new())
                }
                RenderPlacementMode::Ram => {
                    let r_hx = (half.x * 0.105).clamp(0.085, 0.125);
                    let r_hy = (half.y * 0.25).clamp(0.15, 0.21);
                    let r_hz = 0.055;
                    let cx = raw_w
                        .x
                        .clamp(-half.x + r_hx + 0.08, (half.x - r_hx - 0.08).max(-half.x + r_hx + 0.08));
                    let cy = raw_w
                        .y
                        .clamp(deck_y + r_hy + 0.08, (half.y - r_hy - 0.08).max(deck_y + r_hy + 0.08));
                    let cz = -half.z + 0.09;
                    let c = Vec3::new(cx, cy, cz);
                    let gh = Vec3::new(r_hx, r_hy, r_hz);
                    let (rect, polys) = project_box_hit_geometry(cam, c, gh);
                    let d = cam.project(c).depth;
                    (c, gh, d, rect, vec![rect], polys, Vec::new())
                }
                RenderPlacementMode::Motherboard => {
                    let m_hx = (half.x * 0.28).clamp(0.22, 0.36);
                    let m_hy = (half.y * 0.42).clamp(0.26, 0.38);
                    let m_hz = 0.025;
                    let cx = raw_w
                        .x
                        .clamp(-half.x + m_hx + 0.08, (half.x - m_hx - 0.10).max(-half.x + m_hx + 0.08));
                    let cy = raw_w
                        .y
                        .clamp(deck_y + m_hy + 0.05, (half.y - m_hy - 0.06).max(deck_y + m_hy + 0.05));
                    let cz = -half.z + 0.032;
                    let c = Vec3::new(cx, cy, cz);
                    let gh = Vec3::new(m_hx, m_hy, m_hz);
                    let (rect, polys) = project_box_hit_geometry(cam, c, gh);
                    let d = cam.project(c).depth;
                    (c, gh, d, rect, vec![rect], polys, Vec::new())
                }
                RenderPlacementMode::LedStrip => {
                    let s_hx = (half.x * 0.62).clamp(0.38, 0.80);
                    let s_hy = 0.032;
                    let s_hz = 0.032;
                    let cx = raw_w
                        .x
                        .clamp(-half.x + s_hx + 0.06, (half.x - s_hx - 0.06).max(-half.x + s_hx + 0.06));
                    let cy = raw_w
                        .y
                        .clamp(deck_y + 0.038, (half.y - 0.055).max(deck_y + 0.038));
                    let cz = half.z - 0.06;
                    let c = Vec3::new(cx, cy, cz);
                    let gh = Vec3::new(s_hx, s_hy, s_hz);
                    let (rect, polys) = project_box_hit_geometry(cam, c, gh);
                    let d = cam.project(c).depth;
                    (c, gh, d, rect, vec![rect], polys, Vec::new())
                }
            };

        let proj_c = cam.project(world_center);
        placements.push(ResolvedZone3D {
            zone_index: z_idx,
            zone_id: zone.id.clone(),
            nx,
            ny,
            render_mode,
            world_center,
            world_half,
            cx: proj_c.x,
            cy: proj_c.y,
            depth,
            primary_box,
            hit_boxes,
            hit_polys,
            fan_units,
        });
    }

    // Back-to-front painter's order by true 3D depth (largest depth first; hit-test checks frontmost first)
    placements.sort_by(|a, b| {
        b.depth
            .total_cmp(&a.depth)
            .then_with(|| a.zone_index.cmp(&b.zone_index))
    });
    placements
}

/// Checks if screen point `(mx, my)` lands on a front-facing opaque exterior steel wall
/// (`z = -hz` back panel or `x = -hx` rear I/O panel), which physically occludes interior hardware.
fn is_occluded_by_opaque_exterior_wall(cam: &OrbitCamera, mx: f32, my: f32) -> bool {
    let h = cam.half_extents;
    let deck_y = shroud_deck_y(h);
    // Exterior back steel wall (`z = -hz`)
    if cam.face_facing(Vec3::new(0.0, 0.0, -h.z), Vec3::NEG_Z) > 0.04 {
        let q = cam.project_quad([
            Vec3::new(h.x, h.y, -h.z),
            Vec3::new(-h.x, h.y, -h.z),
            Vec3::new(-h.x, -h.y, -h.z),
            Vec3::new(h.x, -h.y, -h.z),
        ]);
        if point_in_polygon(mx, my, &q) {
            return true;
        }
    }
    // Exterior left rear I/O steel wall (`x = -hx`)
    if cam.face_facing(Vec3::new(-h.x, 0.0, 0.0), Vec3::NEG_X) > 0.04 {
        let q = cam.project_quad([
            Vec3::new(-h.x, h.y, -h.z),
            Vec3::new(-h.x, h.y, h.z),
            Vec3::new(-h.x, -h.y, h.z),
            Vec3::new(-h.x, -h.y, -h.z),
        ]);
        if point_in_polygon(mx, my, &q) {
            return true;
        }
    }
    // Exterior lower shroud steel faces (`y ∈ [-hy, deck_y]`) on front/right when looking from below
    if cam.eye.y < deck_y - 0.04 {
        if cam.face_facing(Vec3::new(0.0, (-h.y + deck_y) * 0.5, h.z), Vec3::Z) > 0.04 {
            let q = cam.project_quad([
                Vec3::new(-h.x, deck_y, h.z),
                Vec3::new(h.x, deck_y, h.z),
                Vec3::new(h.x, -h.y, h.z),
                Vec3::new(-h.x, -h.y, h.z),
            ]);
            if point_in_polygon(mx, my, &q) {
                return true;
            }
        }
    }
    false
}

/// Exact front-to-back 3D polygon hit-test (respecting opaque steel wall occlusion at any orbit angle).
fn hit_test_placements_3d<'a>(
    cam: &OrbitCamera,
    placements: &'a [ResolvedZone3D],
    mx: f32,
    my: f32,
) -> Option<&'a ResolvedZone3D> {
    if is_occluded_by_opaque_exterior_wall(cam, mx, my) {
        return None;
    }

    // Pass 1: Exact 3D projected polygon hit-test in ascending depth (frontmost component wins!)
    let mut best_poly: Option<(f32, &'a ResolvedZone3D)> = None;
    for pl in placements {
        if !pl.fan_units.is_empty() {
            for u in &pl.fan_units {
                if point_in_polygon(mx, my, &u.screen_quad) {
                    if best_poly.map_or(true, |(d, _)| u.depth < d) {
                        best_poly = Some((u.depth, pl));
                    }
                }
            }
        } else if pl.hit_polys.iter().any(|poly| point_in_polygon(mx, my, poly)) {
            if best_poly.map_or(true, |(d, _)| pl.depth < d) {
                best_poly = Some((pl.depth, pl));
            }
        }
    }
    if let Some((_, hit)) = best_poly {
        return Some(hit);
    }

    // Pass 2: Generous fallback to clamped projected bounding boxes (helps narrow edge-on fans/strips)
    placements
        .iter()
        .rev()
        .find(|p| p.hit_boxes.iter().any(|b| b.contains(mx, my)))
}

// ===========================================================================
// 5. Drawing Primitives & Master 3D PC Chassis Stage Renderer (SourceOver Only)
// ===========================================================================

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

#[inline]
fn fill_stroke_quad_3d(
    p: Painter,
    cam: &OrbitCamera,
    pts: [Vec3; 4],
    fill: Rgba,
    stroke: Option<(Rgba, f32)>,
) -> Painter {
    let q = cam.project_quad(pts);
    let p = path_quad(p.fill_color(fill), q).fill();
    if let Some((sc, lw)) = stroke {
        path_quad(p.stroke_color(sc).line_width(lw).line_join(LineJoin::Round), q).stroke()
    } else {
        p
    }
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

/// Draw a shaded 3D axis-aligned box with automatic back-face culling and Lambertian lighting.
fn draw_shaded_box_3d(
    mut p: Painter,
    cam: &OrbitCamera,
    center: Vec3,
    half: Vec3,
    base_hex: u32,
    stroke: Rgba,
    lw: f32,
    is_dark: bool,
) -> Painter {
    let faces = [
        (
            Vec3::new(0.0, half.y, 0.0),
            Vec3::Y,
            [
                Vec3::new(-half.x, half.y, -half.z),
                Vec3::new(half.x, half.y, -half.z),
                Vec3::new(half.x, half.y, half.z),
                Vec3::new(-half.x, half.y, half.z),
            ],
        ),
        (
            Vec3::new(0.0, -half.y, 0.0),
            Vec3::NEG_Y,
            [
                Vec3::new(-half.x, -half.y, half.z),
                Vec3::new(half.x, -half.y, half.z),
                Vec3::new(half.x, -half.y, -half.z),
                Vec3::new(-half.x, -half.y, -half.z),
            ],
        ),
        (
            Vec3::new(0.0, 0.0, half.z),
            Vec3::Z,
            [
                Vec3::new(-half.x, half.y, half.z),
                Vec3::new(half.x, half.y, half.z),
                Vec3::new(half.x, -half.y, half.z),
                Vec3::new(-half.x, -half.y, half.z),
            ],
        ),
        (
            Vec3::new(0.0, 0.0, -half.z),
            Vec3::NEG_Z,
            [
                Vec3::new(half.x, half.y, -half.z),
                Vec3::new(-half.x, half.y, -half.z),
                Vec3::new(-half.x, -half.y, -half.z),
                Vec3::new(half.x, -half.y, -half.z),
            ],
        ),
        (
            Vec3::new(half.x, 0.0, 0.0),
            Vec3::X,
            [
                Vec3::new(half.x, half.y, half.z),
                Vec3::new(half.x, half.y, -half.z),
                Vec3::new(half.x, -half.y, -half.z),
                Vec3::new(half.x, -half.y, half.z),
            ],
        ),
        (
            Vec3::new(-half.x, 0.0, 0.0),
            Vec3::NEG_X,
            [
                Vec3::new(-half.x, half.y, -half.z),
                Vec3::new(-half.x, half.y, half.z),
                Vec3::new(-half.x, -half.y, half.z),
                Vec3::new(-half.x, -half.y, -half.z),
            ],
        ),
    ];

    for (offset, normal, local_q) in faces {
        if cam.face_facing(center.add(offset), normal) > 0.0 {
            let fill = shade_rgb(base_hex, normal, is_dark);
            p = fill_stroke_quad_3d(
                p,
                cam,
                [
                    center.add(local_q[0]),
                    center.add(local_q[1]),
                    center.add(local_q[2]),
                    center.add(local_q[3]),
                ],
                fill,
                Some((stroke, lw)),
            );
        }
    }
    p
}

struct StageRenderCtx<'a> {
    w: f32,
    h: f32,
    props: ChassisProportions,
    yaw: f32,
    pitch: f32,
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

enum SceneRenderItem {
    FanUnit {
        pl_idx: usize,
        unit_idx: usize,
        depth: f32,
    },
    TopRadiatorBar {
        center: Vec3,
        half: Vec3,
        depth: f32,
    },
    GpuHorizontal {
        pl_idx: usize,
        depth: f32,
    },
    GpuVertical {
        pl_idx: usize,
        depth: f32,
    },
    AioPump {
        pl_idx: usize,
        depth: f32,
    },
    RamStick {
        pl_idx: usize,
        stick_idx: usize,
        center: Vec3,
        half: Vec3,
        depth: f32,
    },
    MotherboardRgb {
        pl_idx: usize,
        depth: f32,
    },
    LedStrip {
        pl_idx: usize,
        depth: f32,
    },
}

impl SceneRenderItem {
    #[inline]
    fn depth(&self) -> f32 {
        match *self {
            Self::FanUnit { depth, .. }
            | Self::TopRadiatorBar { depth, .. }
            | Self::GpuHorizontal { depth, .. }
            | Self::GpuVertical { depth, .. }
            | Self::AioPump { depth, .. }
            | Self::RamStick { depth, .. }
            | Self::MotherboardRgb { depth, .. }
            | Self::LedStrip { depth, .. } => depth,
        }
    }
}

fn draw_3d_chassis_stage(ctx: &StageRenderCtx<'_>) -> Painter {
    let mut p = Painter::new();
    let mat = materials_for(ctx.is_dark);
    let half = chassis_half_extents(ctx.props);
    let cam = OrbitCamera::fit(ctx.w, ctx.h, half, ctx.yaw, ctx.pitch);
    let master_avg = if ctx.cfg.master_power {
        overall_average_rgb(ctx.cfg, ctx.frame)
    } else {
        [0, 0, 0]
    };

    // PASS 0: Studio Cyclorama Backdrop, Rotating 3D Perspective Turntable & Floor RGB Reflection Pool
    p = draw_studio_backdrop_and_turntable(p, &cam, &mat, master_avg, ctx.cfg.master_power);

    // PASS 1: Extruded 3D Feet (when viewed from above/side) + Back-Facing Structural & Inner Glass Walls
    let looking_from_below = cam.eye.y < -half.y;
    if !looking_from_below {
        p = draw_chassis_feet_3d(p, &cam, &mat);
    }
    p = draw_chassis_back_facing_walls(p, &cam, &mat, master_avg, ctx.cfg.master_power);

    // PASS 2: PSU Shroud Top Deck + Optional Edit-Mode 3D Grid
    p = draw_psu_shroud_top_deck(p, &cam, &mat, master_avg, ctx.cfg.master_power);
    if ctx.edit_layout {
        p = draw_edit_mode_grid_3d(p, &cam, &mat);
    }

    if ctx.cfg.zones.is_empty() {
        p = draw_chassis_front_facing_shell(
            p,
            &cam,
            &mat,
            master_avg,
            false,
            looking_from_below,
        );
        return p
            .font(ctx.font_empty)
            .fill_color(rgb(theme::palette_for(ctx.is_dark).text_muted))
            .text_align(CanvasTextAlign::Center)
            .text_baseline(CanvasTextBaseline::Middle)
            .fill_text(
                tr(ctx.lang, TextKey::StatusDisconnected),
                cam.center_x,
                cam.center_y,
            );
    }

    // PASS 3: True Depth-Sorted 3D Interior Hardware Components
    let placements = compute_zone_placements_3d(&cam, ctx.cfg, ctx.live_drag);
    let blade_angle = if ctx.cfg.master_power {
        ctx.frame.anim_time * 1.35
    } else {
        0.0
    };
    let empty_leds: &[[u8; 3]] = &[];

    let mut items = Vec::with_capacity(placements.len() * 4);
    for (pl_idx, pl) in placements.iter().enumerate() {
        match pl.render_mode {
            RenderPlacementMode::FanAutoSplitTopSide
            | RenderPlacementMode::FanTop
            | RenderPlacementMode::FanBottom
            | RenderPlacementMode::FanRear
            | RenderPlacementMode::FanFront
            | RenderPlacementMode::FanSide => {
                // Top radiator mounting rail if horizontal fans are mounted near the ceiling
                let deck_mid_y = (shroud_deck_y(half) + half.y) * 0.5;
                let top_group: Vec<&FanUnit3D> =
                    pl.fan_units.iter().filter(|u| u.group == 0 && u.center.y > deck_mid_y && u.normal.y.abs() > 0.5).collect();
                if let (Some(first), Some(last)) = (top_group.first(), top_group.last()) {
                    let min_x = first.center.x.min(last.center.x) - first.world_r - 0.02;
                    let max_x = first.center.x.max(last.center.x) + first.world_r + 0.02;
                    let bar_c = Vec3::new((min_x + max_x) * 0.5, first.center.y + 0.036, 0.0);
                    let bar_h = Vec3::new((max_x - min_x) * 0.5, 0.016, first.world_r * 0.94);
                    items.push(SceneRenderItem::TopRadiatorBar {
                        center: bar_c,
                        half: bar_h,
                        depth: cam.project(bar_c).depth,
                    });
                }

                for (u_idx, u) in pl.fan_units.iter().enumerate() {
                    items.push(SceneRenderItem::FanUnit {
                        pl_idx,
                        unit_idx: u_idx,
                        depth: u.depth,
                    });
                }
            }
            RenderPlacementMode::GpuHorizontal => {
                items.push(SceneRenderItem::GpuHorizontal {
                    pl_idx,
                    depth: pl.depth,
                });
            }
            RenderPlacementMode::GpuVertical => {
                items.push(SceneRenderItem::GpuVertical {
                    pl_idx,
                    depth: pl.depth,
                });
            }
            RenderPlacementMode::AioPump => {
                items.push(SceneRenderItem::AioPump {
                    pl_idx,
                    depth: pl.depth,
                });
            }
            RenderPlacementMode::Ram => {
                let sticks = 4usize;
                let total_w = pl.world_half.x * 2.0;
                let stick_hx = (total_w / (sticks as f32 * 2.8)).clamp(0.014, 0.024);
                let span = (total_w - stick_hx * 2.0).max(stick_hx * 4.0);
                for s in 0..sticks {
                    let frac = s as f32 / (sticks - 1) as f32;
                    let sx = pl.world_center.x - span * 0.5 + frac * span;
                    let sc = Vec3::new(sx, pl.world_center.y, pl.world_center.z);
                    let sh = Vec3::new(stick_hx, pl.world_half.y, pl.world_half.z);
                    items.push(SceneRenderItem::RamStick {
                        pl_idx,
                        stick_idx: s,
                        center: sc,
                        half: sh,
                        depth: cam.project(sc).depth,
                    });
                }
            }
            RenderPlacementMode::Motherboard => {
                items.push(SceneRenderItem::MotherboardRgb {
                    pl_idx,
                    depth: pl.depth,
                });
            }
            RenderPlacementMode::LedStrip => {
                items.push(SceneRenderItem::LedStrip {
                    pl_idx,
                    depth: pl.depth,
                });
            }
        }
    }

    // Painter's algorithm: farthest depth drawn first, closest drawn last!
    items.sort_by(|a, b| b.depth().total_cmp(&a.depth()));

    for item in &items {
        match *item {
            SceneRenderItem::TopRadiatorBar { center, half: bh, .. } => {
                p = draw_shaded_box_3d(
                    p,
                    &cam,
                    center,
                    bh,
                    mat.radiator_bar,
                    rgba_arr(mat.interior_stroke),
                    0.8,
                    mat.is_dark,
                );
            }
            SceneRenderItem::FanUnit {
                pl_idx, unit_idx, ..
            } => {
                let pl = &placements[pl_idx];
                let zone = &ctx.cfg.zones[pl.zone_index];
                let active = ctx.cfg.master_power && zone.enabled;
                let leds = ctx
                    .frame
                    .zone_leds
                    .get(pl.zone_index)
                    .map(Vec::as_slice)
                    .unwrap_or(empty_leds);
                let total_units = pl.fan_units.len().max(1);
                let u = &pl.fan_units[unit_idx];
                let fan_leds = slice_unit_leds(leds, zone.parallel_units, total_units, u.unit_idx);
                p = draw_3d_fan_unit(
                    p,
                    &cam,
                    &mat,
                    u,
                    fan_leds,
                    blade_angle + (u.unit_idx as f32) * 0.44,
                    active,
                );
            }
            SceneRenderItem::GpuHorizontal { pl_idx, .. } => {
                let pl = &placements[pl_idx];
                let zone = &ctx.cfg.zones[pl.zone_index];
                let active = ctx.cfg.master_power && zone.enabled;
                let leds = ctx
                    .frame
                    .zone_leds
                    .get(pl.zone_index)
                    .map(Vec::as_slice)
                    .unwrap_or(empty_leds);
                p = draw_3d_gpu_horizontal(
                    p,
                    &cam,
                    &mat,
                    pl,
                    leds,
                    blade_angle,
                    active,
                    ctx.font_gpu_badge,
                );
            }
            SceneRenderItem::GpuVertical { pl_idx, .. } => {
                let pl = &placements[pl_idx];
                let zone = &ctx.cfg.zones[pl.zone_index];
                let active = ctx.cfg.master_power && zone.enabled;
                let leds = ctx
                    .frame
                    .zone_leds
                    .get(pl.zone_index)
                    .map(Vec::as_slice)
                    .unwrap_or(empty_leds);
                p = draw_3d_gpu_vertical(p, &cam, &mat, pl, leds, blade_angle, active);
            }
            SceneRenderItem::AioPump { pl_idx, .. } => {
                let pl = &placements[pl_idx];
                let zone = &ctx.cfg.zones[pl.zone_index];
                let active = ctx.cfg.master_power && zone.enabled;
                let leds = ctx
                    .frame
                    .zone_leds
                    .get(pl.zone_index)
                    .map(Vec::as_slice)
                    .unwrap_or(empty_leds);
                p = draw_3d_aio_pump(p, &cam, &mat, pl, leds, ctx.frame.anim_time, active);
            }
            SceneRenderItem::RamStick {
                pl_idx,
                stick_idx,
                center,
                half: sh,
                ..
            } => {
                let pl = &placements[pl_idx];
                let zone = &ctx.cfg.zones[pl.zone_index];
                let active = ctx.cfg.master_power && zone.enabled;
                let leds = ctx
                    .frame
                    .zone_leds
                    .get(pl.zone_index)
                    .map(Vec::as_slice)
                    .unwrap_or(empty_leds);
                p = draw_3d_ram_stick(p, &cam, &mat, center, sh, stick_idx, leds, active);
            }
            SceneRenderItem::MotherboardRgb { pl_idx, .. } => {
                let pl = &placements[pl_idx];
                let zone = &ctx.cfg.zones[pl.zone_index];
                let active = ctx.cfg.master_power && zone.enabled;
                let leds = ctx
                    .frame
                    .zone_leds
                    .get(pl.zone_index)
                    .map(Vec::as_slice)
                    .unwrap_or(empty_leds);
                p = draw_3d_motherboard_rgb(p, &cam, &mat, pl, leds, active);
            }
            SceneRenderItem::LedStrip { pl_idx, .. } => {
                let pl = &placements[pl_idx];
                let zone = &ctx.cfg.zones[pl.zone_index];
                let active = ctx.cfg.master_power && zone.enabled;
                let leds = ctx
                    .frame
                    .zone_leds
                    .get(pl.zone_index)
                    .map(Vec::as_slice)
                    .unwrap_or(empty_leds);
                p = draw_3d_led_strip(p, &cam, &mat, pl, leds, active);
            }
        }
    }

    // PASS 4: Front-Facing Outer Chassis Shell (Shroud Fascia, Opaque Back/Rear Exterior Panels,
    // Perforated Top Radiator Roof, Panoramic Tempered Glass + Pillarless Seam, Underside Feet)
    p = draw_chassis_front_facing_shell(
        p,
        &cam,
        &mat,
        master_avg,
        ctx.cfg.master_power,
        looking_from_below,
    );

    // PASS 5: Interactive Corner Selection Brackets & Floating Zone Pills
    let show_interior_overlays =
        cam.face_facing(Vec3::new(0.0, 0.0, half.z), Vec3::Z) > -0.15
            || cam.face_facing(Vec3::new(half.x, 0.0, 0.0), Vec3::X) > -0.15;
    if show_interior_overlays {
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
                    &cam,
                    pl,
                    zone,
                    leds,
                    flags,
                    &mat,
                    ctx.lang,
                    ctx.font_pill,
                );
            }
        }
    }

    // PASS 6: Interactive Edge/Corner Resize Grips (when near default view, editing, or actively resizing)
    if ctx.edit_layout
        || ctx.resizing_edge.is_some()
        || is_near_default_camera_view(ctx.yaw, ctx.pitch)
    {
        p = draw_chassis_resize_handles(
            p,
            &cam,
            &mat,
            ctx.props,
            ctx.edit_layout,
            (ctx.hovered_edge, ctx.resizing_edge),
            ctx.font_pill,
        );
    }

    p
}

// ===========================================================================
// 6. Studio Cyclorama Backdrop, Rotating Turntable & Structural 3D Chassis
// ===========================================================================

fn draw_studio_backdrop_and_turntable(
    mut p: Painter,
    cam: &OrbitCamera,
    mat: &ChassisMaterials,
    master_avg: [u8; 3],
    power_on: bool,
) -> Painter {
    let w = cam.stage_w;
    let h = cam.stage_h;
    let half = cam.half_extents;

    // 1. Photography studio radial cyclorama
    let bg_grad = CanvasGradient::radial(
        point(px(w * 0.5), px(h * 0.36)),
        px(24.0),
        point(px(w * 0.5), px(h * 0.48)),
        px(w.max(h) * 0.74),
    )
    .add_color_stop(percentage(0.0), rgb(mat.bg_center))
    .add_color_stop(percentage(0.62), rgb(mat.bg_mid))
    .add_color_stop(percentage(1.0), rgb(mat.bg_edge));
    p = p.fill_style(bg_grad).fill_rect(0.0, 0.0, w, h);

    // 2. Studio floor horizon plane
    let floor_world_y = -half.y - FOOT_HEIGHT - 0.012;
    let floor_proj = cam.project(Vec3::new(0.0, floor_world_y, 0.0));
    let horizon_y = (floor_proj.y - 26.0).clamp(h * 0.52, h - 28.0);
    let floor_grad = linear_grad_2(
        0.0,
        horizon_y,
        0.0,
        h,
        rgb(mat.floor_top),
        rgb(mat.floor_bot),
    );
    p = p
        .fill_style(floor_grad)
        .fill_rect(0.0, horizon_y, w, (h - horizon_y).max(1.0))
        .fill_color(rgba_arr(mat.horizon_rgba))
        .fill_rect(0.0, horizon_y, w, 1.0);

    // 3. Rotating 3D Perspective Studio Turntable Plinth Disc (only when floor is visible)
    if cam.pitch > -0.45 {
        let table_r = (half.x * half.x + half.z * half.z).sqrt() * 1.08;
        let segs = 36usize;
        let mut ring_pts = [(0.0_f32, 0.0_f32); 36];
        for (i, slot) in ring_pts.iter_mut().enumerate() {
            let a = (i as f32 / segs as f32) * TAU;
            *slot = cam.project_xy(Vec3::new(table_r * a.cos(), floor_world_y, table_r * a.sin()));
        }

        let mut tp = p
            .fill_color(rgba_arr(mat.turntable_fill_rgba))
            .stroke_color(rgba_arr(mat.turntable_ring_rgba))
            .line_width(1.1)
            .begin_path()
            .move_to(ring_pts[0].0, ring_pts[0].1);
        for &(x, y) in &ring_pts[1..] {
            tp = tp.line_to(x, y);
        }
        p = tp.close_path().fill().stroke();

        // Subtle rotating 30-degree world-locked turntable tick marks
        let mut ticks = p
            .stroke_color(rgba_arr(mat.turntable_tick_rgba))
            .line_width(1.0)
            .begin_path();
        for t in 0..12usize {
            let a = (t as f32 / 12.0) * TAU;
            let p0 = cam.project_xy(Vec3::new(
                table_r * 0.92 * a.cos(),
                floor_world_y,
                table_r * 0.92 * a.sin(),
            ));
            let p1 = cam.project_xy(Vec3::new(
                table_r * a.cos(),
                floor_world_y,
                table_r * a.sin(),
            ));
            ticks = ticks.move_to(p0.0, p0.1).line_to(p1.0, p1.1);
        }
        p = ticks.stroke();
    }

    // 4. Soft grounded studio contact shadow & live RGB floor reflection pool (SourceOver only)
    let foot_corners = [
        cam.project_xy(Vec3::new(-half.x, floor_world_y, -half.z)),
        cam.project_xy(Vec3::new(half.x, floor_world_y, -half.z)),
        cam.project_xy(Vec3::new(half.x, floor_world_y, half.z)),
        cam.project_xy(Vec3::new(-half.x, floor_world_y, half.z)),
    ];
    let (smin_x, smin_y, smax_x, smax_y) = quad_bounds(&foot_corners);
    let shadow_cx = (smin_x + smax_x) * 0.5;
    let shadow_cy = (smin_y + smax_y) * 0.5;
    let shadow_rx = ((smax_x - smin_x) * 0.56).max(40.0);
    let shadow_ry = ((smax_y - smin_y) * 0.52).clamp(10.0, shadow_rx * 0.65);

    p = p
        .save()
        .translate(shadow_cx, shadow_cy)
        .scale(1.0, shadow_ry / shadow_rx);
    p = fill_radial_glow(
        p,
        0.0,
        0.0,
        shadow_rx * 0.14,
        shadow_rx,
        [2, 6, 15],
        mat.floor_shadow_alpha,
        Some((0.62, mat.floor_shadow_alpha / 3)),
    )
    .restore();

    if power_on && rgb_luma(master_avg) > 8 {
        let bounce_col = enhance_led_for_theme(master_avg, mat.is_dark);
        let bounce_rx = shadow_rx * 1.18;
        let bounce_ry = (shadow_ry * 1.25).clamp(14.0, bounce_rx * 0.72);
        p = p
            .save()
            .translate(shadow_cx, shadow_cy + 2.0)
            .scale(1.0, bounce_ry / bounce_rx);
        p = fill_radial_glow(
            p,
            0.0,
            0.0,
            10.0,
            bounce_rx,
            bounce_col,
            mat.floor_rgb_bounce_alpha,
            Some((0.58, mat.floor_rgb_bounce_alpha / 3)),
        )
        .restore();
    }

    p
}

fn draw_chassis_feet_3d(mut p: Painter, cam: &OrbitCamera, mat: &ChassisMaterials) -> Painter {
    let h = cam.half_extents;
    let foot_hx = 0.105;
    let foot_hy = FOOT_HEIGHT * 0.5;
    let foot_hz = 0.085;
    let fy = -h.y - foot_hy;
    let fx_off = (h.x - 0.16).max(0.20);
    let fz_off = (h.z - 0.10).max(0.14);

    let mut feet = [
        Vec3::new(-fx_off, fy, -fz_off),
        Vec3::new(fx_off, fy, -fz_off),
        Vec3::new(fx_off, fy, fz_off),
        Vec3::new(-fx_off, fy, fz_off),
    ];
    feet.sort_by(|a, b| cam.project(*b).depth.total_cmp(&cam.project(*a).depth));

    for fc in feet {
        p = draw_shaded_box_3d(
            p,
            cam,
            fc,
            Vec3::new(foot_hx, foot_hy, foot_hz),
            mat.case_feet,
            rgba_arr(mat.frame_stroke),
            0.9,
            mat.is_dark,
        );
    }
    p
}

/// PASS 1: Draw all back-facing chassis walls (strictly behind interior hardware).
fn draw_chassis_back_facing_walls(
    mut p: Painter,
    cam: &OrbitCamera,
    mat: &ChassisMaterials,
    avg: [u8; 3],
    power_on: bool,
) -> Painter {
    let h = cam.half_extents;
    let deck_y = shroud_deck_y(h);

    // 1. Interior Back Motherboard Wall (`z = -hz`) when viewed from `+Z` front side
    if cam.face_facing(Vec3::new(0.0, 0.0, -h.z), Vec3::NEG_Z) <= 0.0 {
        let back_pts = [
            Vec3::new(-h.x, h.y, -h.z),
            Vec3::new(h.x, h.y, -h.z),
            Vec3::new(h.x, deck_y, -h.z),
            Vec3::new(-h.x, deck_y, -h.z),
        ];
        let back_q = cam.project_quad(back_pts);
        let top_c = shade_rgb(mat.case_interior, Vec3::Z, mat.is_dark);
        let bot_c = shade_rgb(mat.case_interior_deep, Vec3::Z, mat.is_dark);
        let back_grad = linear_grad_2(back_q[0].0, back_q[0].1, back_q[2].0, back_q[2].1, top_c, bot_c);
        p = path_quad(
            p.fill_style(back_grad)
                .stroke_color(rgba_arr(mat.interior_stroke))
                .line_width(0.9),
            back_q,
        )
        .fill()
        .stroke();

        // Dual-chamber vertical cable-routing grommet trough + 3 silicone cable grommets
        let gx0 = h.x * 0.36;
        let gx1 = h.x * 0.50;
        let gy_top = h.y - 0.12;
        let gy_bot = deck_y + 0.10;
        p = fill_stroke_quad_3d(
            p,
            cam,
            [
                Vec3::new(gx0, gy_top, -h.z + 0.004),
                Vec3::new(gx1, gy_top, -h.z + 0.004),
                Vec3::new(gx1, gy_bot, -h.z + 0.004),
                Vec3::new(gx0, gy_bot, -h.z + 0.004),
            ],
            shade_rgb(mat.grommet_trough, Vec3::Z, mat.is_dark),
            None,
        );
        let grom_h = (gy_top - gy_bot) * 0.21;
        for g in 0..3 {
            let cy = gy_top - (gy_top - gy_bot) * (0.18 + g as f32 * 0.32);
            p = fill_stroke_quad_3d(
                p,
                cam,
                [
                    Vec3::new(gx0 + 0.018, cy + grom_h * 0.5, -h.z + 0.007),
                    Vec3::new(gx1 - 0.018, cy + grom_h * 0.5, -h.z + 0.007),
                    Vec3::new(gx1 - 0.018, cy - grom_h * 0.5, -h.z + 0.007),
                    Vec3::new(gx0 + 0.018, cy - grom_h * 0.5, -h.z + 0.007),
                ],
                shade_rgb(mat.grommet_fill, Vec3::Z, mat.is_dark),
                Some((rgba_arr(mat.interior_stroke), 0.7)),
            );
        }

        // 3D ATX Motherboard Backdrop mounted flush on the interior back wall
        p = draw_motherboard_backdrop_3d(p, cam, mat);

        // Soft interior ambient RGB light wash cast onto chamber back wall
        if power_on && rgb_luma(avg) > 8 {
            let wash_c = cam.project_xy(Vec3::new(-h.x * 0.06, (deck_y + h.y) * 0.5, -h.z + 0.01));
            let wash_r = (cam.project_xy(Vec3::new(h.x, 0.0, -h.z)).0
                - cam.project_xy(Vec3::new(-h.x, 0.0, -h.z)).0)
                .abs()
                .max(60.0)
                * 0.52;
            let col = enhance_led_for_theme(avg, mat.is_dark);
            let a_in = if mat.is_dark { 46 } else { 32 };
            let wash = CanvasGradient::radial(
                point(px(wash_c.0), px(wash_c.1)),
                px(12.0),
                point(px(wash_c.0), px(wash_c.1)),
                px(wash_r),
            )
            .add_color_stop(percentage(0.0), rgba_u8(col[0], col[1], col[2], a_in))
            .add_color_stop(percentage(0.55), rgba_u8(col[0], col[1], col[2], a_in / 3))
            .add_color_stop(percentage(1.0), rgba_u8(col[0], col[1], col[2], 0));
            p = path_quad(p.fill_style(wash), back_q).fill();
        }
    }

    // 2. Interior Left Rear Wall (`x = -hx`) when viewed from `+X` side
    if cam.face_facing(Vec3::new(-h.x, 0.0, 0.0), Vec3::NEG_X) <= 0.0 {
        let rear_pts = [
            Vec3::new(-h.x, h.y, h.z),
            Vec3::new(-h.x, h.y, -h.z),
            Vec3::new(-h.x, deck_y, -h.z),
            Vec3::new(-h.x, deck_y, h.z),
        ];
        let rear_q = cam.project_quad(rear_pts);
        let fill_near = shade_rgb(mat.case_interior, Vec3::X, mat.is_dark);
        let fill_far = shade_rgb(mat.case_interior_deep, Vec3::X, mat.is_dark);
        let rear_grad = linear_grad_2(
            rear_q[0].0,
            rear_q[0].1,
            rear_q[1].0,
            rear_q[1].1,
            fill_near,
            fill_far,
        );
        p = path_quad(
            p.fill_style(rear_grad)
                .stroke_color(rgba_arr(mat.interior_stroke))
                .line_width(0.9),
            rear_q,
        )
        .fill()
        .stroke();

        // 5 PCIe horizontal slot bracket louvers on lower interior rear wall
        let mut lp = p
            .stroke_color(rgba_arr(mat.interior_stroke))
            .line_width(1.7)
            .begin_path();
        for slot in 0..5 {
            let sy = deck_y + 0.09 + (slot as f32) * 0.075;
            if sy < h.y - 0.25 {
                let p0 = cam.project_xy(Vec3::new(-h.x + 0.004, sy, h.z * 0.58));
                let p1 = cam.project_xy(Vec3::new(-h.x + 0.004, sy, -h.z * 0.62));
                lp = lp.move_to(p0.0, p0.1).line_to(p1.0, p1.1);
            }
        }
        p = lp.stroke();
    }

    // 3. Underside of Top Roof (`y = +hy`) when looking upward from below (`eye.y <= +hy`)
    if cam.face_facing(Vec3::new(0.0, h.y, 0.0), Vec3::Y) <= 0.0 {
        let ceil_pts = [
            Vec3::new(-h.x, h.y, h.z),
            Vec3::new(h.x, h.y, h.z),
            Vec3::new(h.x, h.y, -h.z),
            Vec3::new(-h.x, h.y, -h.z),
        ];
        p = fill_stroke_quad_3d(
            p,
            cam,
            ceil_pts,
            shade_rgb(mat.case_interior_deep, Vec3::NEG_Y, mat.is_dark),
            Some((rgba_arr(mat.interior_stroke), 0.9)),
        );
        let mut mp = p
            .stroke_color(rgba_arr(mat.mesh_slot_rgba))
            .line_width(1.2)
            .begin_path();
        for i in 1..11 {
            let rx = -h.x * 0.76 + (i as f32 / 11.0) * (h.x * 1.48);
            let a = cam.project_xy(Vec3::new(rx, h.y - 0.004, -h.z * 0.66));
            let b = cam.project_xy(Vec3::new(rx, h.y - 0.004, h.z * 0.66));
            mp = mp.move_to(a.0, a.1).line_to(b.0, b.1);
        }
        p = mp.stroke();
    }

    // 4. Back-facing panoramic glass panels (seen from the interior side when orbiting e.g. front-left)
    if cam.face_facing(Vec3::new(h.x, (deck_y + h.y) * 0.5, 0.0), Vec3::X) <= 0.0 {
        let gq = cam.project_quad([
            Vec3::new(h.x, h.y, h.z),
            Vec3::new(h.x, h.y, -h.z),
            Vec3::new(h.x, deck_y, -h.z),
            Vec3::new(h.x, deck_y, h.z),
        ]);
        p = path_quad(
            p.fill_color(rgba_u8(
                mat.glass_tint[0],
                mat.glass_tint[1],
                mat.glass_tint[2],
                mat.glass_tint[3] / 2,
            ))
            .stroke_color(rgba_arr(mat.interior_stroke))
            .line_width(0.9),
            gq,
        )
        .fill()
        .stroke();
    }
    if cam.face_facing(Vec3::new(0.0, (deck_y + h.y) * 0.5, h.z), Vec3::Z) <= 0.0 {
        let gq = cam.project_quad([
            Vec3::new(-h.x, h.y, h.z),
            Vec3::new(h.x, h.y, h.z),
            Vec3::new(h.x, deck_y, h.z),
            Vec3::new(-h.x, deck_y, h.z),
        ]);
        p = path_quad(
            p.fill_color(rgba_u8(
                mat.glass_tint[0],
                mat.glass_tint[1],
                mat.glass_tint[2],
                mat.glass_tint[3] / 2,
            ))
            .stroke_color(rgba_arr(mat.interior_stroke))
            .line_width(0.9),
            gq,
        )
        .fill()
        .stroke();
    }

    p
}

fn draw_motherboard_backdrop_3d(
    mut p: Painter,
    cam: &OrbitCamera,
    mat: &ChassisMaterials,
) -> Painter {
    let h = cam.half_extents;
    let deck_y = shroud_deck_y(h);
    let mb_x0 = -h.x + 0.08;
    let mb_x1 = h.x * 0.30;
    let mb_y1 = h.y - 0.14;
    let mb_y0 = deck_y + 0.14;
    let mb_w = (mb_x1 - mb_x0).max(0.42);
    let mb_h = (mb_y1 - mb_y0).max(0.50);
    let z0 = -h.z + 0.015;
    let z1 = -h.z + 0.022;
    let stroke = rgba_arr(mat.interior_stroke);

    let quad_z = |x0: f32, y0: f32, x1: f32, y1: f32, z: f32| {
        [
            Vec3::new(x0, y1, z),
            Vec3::new(x1, y1, z),
            Vec3::new(x1, y0, z),
            Vec3::new(x0, y0, z),
        ]
    };

    // Matte ATX PCB Plate
    p = fill_stroke_quad_3d(
        p,
        cam,
        quad_z(mb_x0, mb_y0, mb_x1, mb_y1, z0),
        shade_rgb(mat.mb_pcb, Vec3::Z, mat.is_dark),
        Some((stroke, 0.9)),
    );

    // Left I/O VRM Armor & Top VRM Heatsink
    let vrm_w = mb_w * 0.17;
    p = fill_stroke_quad_3d(
        p,
        cam,
        quad_z(
            mb_x0 + 0.03,
            mb_y1 - mb_h * 0.56,
            mb_x0 + 0.03 + vrm_w,
            mb_y1 - 0.04,
            z1,
        ),
        shade_rgb(mat.mb_vrm, Vec3::Z, mat.is_dark),
        Some((stroke, 0.75)),
    );
    p = fill_stroke_quad_3d(
        p,
        cam,
        quad_z(
            mb_x0 + 0.06 + vrm_w,
            mb_y1 - 0.11,
            mb_x0 + 0.06 + vrm_w + mb_w * 0.36,
            mb_y1 - 0.04,
            z1,
        ),
        shade_rgb(mat.mb_vrm, Vec3::Z, mat.is_dark),
        Some((stroke, 0.75)),
    );

    // CPU Socket Retention Bracket
    let sock_s = (mb_h * 0.27).clamp(0.16, 0.24);
    let sx0 = mb_x0 + mb_w * 0.30;
    let sy1 = mb_y1 - mb_h * 0.18;
    p = fill_stroke_quad_3d(
        p,
        cam,
        quad_z(sx0, sy1 - sock_s, sx0 + sock_s, sy1, z1),
        shade_rgb(mat.mb_socket, Vec3::Z, mat.is_dark),
        Some((stroke, 0.75)),
    );

    // 4 Vertical DDR5 DIMM Slots
    for s in 0..4 {
        let dx0 = sx0 + sock_s + 0.065 + (s as f32) * 0.038;
        p = fill_stroke_quad_3d(
            p,
            cam,
            quad_z(
                dx0,
                sy1 - sock_s * 1.15,
                dx0 + 0.022,
                sy1 + sock_s * 0.14,
                z1,
            ),
            shade_rgb(mat.mb_dimm_slot, Vec3::Z, mat.is_dark),
            Some((stroke, 0.55)),
        );
    }

    // Armored Steel PCIe x16 Slot
    let pcie_y = mb_y0 + mb_h * 0.30;
    p = fill_stroke_quad_3d(
        p,
        cam,
        quad_z(
            mb_x0 + mb_w * 0.11,
            pcie_y - 0.016,
            mb_x0 + mb_w * 0.58,
            pcie_y + 0.016,
            z1,
        ),
        shade_rgb(mat.mb_pcie, Vec3::Z, mat.is_dark),
        Some((stroke, 0.75)),
    );

    // Lower-Right Chipset Armor Heatsink
    let (chip_w, chip_h) = (mb_w * 0.25, mb_h * 0.22);
    fill_stroke_quad_3d(
        p,
        cam,
        quad_z(
            mb_x1 - chip_w - 0.04,
            mb_y0 + 0.04,
            mb_x1 - 0.04,
            mb_y0 + 0.04 + chip_h,
            z1,
        ),
        shade_rgb(mat.mb_chipset, Vec3::Z, mat.is_dark),
        Some((stroke, 0.75)),
    )
}

fn draw_psu_shroud_top_deck(
    mut p: Painter,
    cam: &OrbitCamera,
    mat: &ChassisMaterials,
    avg: [u8; 3],
    power_on: bool,
) -> Painter {
    let h = cam.half_extents;
    let deck_y = shroud_deck_y(h);
    if cam.face_facing(Vec3::new(0.0, deck_y, 0.0), Vec3::Y) <= 0.0 {
        return p;
    }

    let deck_pts = [
        Vec3::new(-h.x, deck_y, h.z),
        Vec3::new(h.x, deck_y, h.z),
        Vec3::new(h.x, deck_y, -h.z),
        Vec3::new(-h.x, deck_y, -h.z),
    ];
    let deck_q = cam.project_quad(deck_pts);
    let c_front = shade_rgb(mat.shroud_top, Vec3::Y, mat.is_dark);
    let c_back = shade_rgb(mat.case_interior_deep, Vec3::Y, mat.is_dark);
    let deck_grad = linear_grad_2(
        deck_q[0].0,
        deck_q[0].1,
        deck_q[3].0,
        deck_q[3].1,
        c_front,
        c_back,
    );
    p = path_quad(
        p.fill_style(deck_grad)
            .stroke_color(rgba_arr(mat.interior_stroke))
            .line_width(0.9),
        deck_q,
    )
    .fill()
    .stroke();

    // Subtle PSU deck ambient RGB top light wash
    if power_on && rgb_luma(avg) > 8 {
        let col = enhance_led_for_theme(avg, mat.is_dark);
        let a_peak = if mat.is_dark { 42 } else { 32 };
        let wash = linear_grad_3(
            deck_q[0].0,
            deck_q[0].1,
            deck_q[1].0,
            deck_q[1].1,
            rgba_u8(col[0], col[1], col[2], a_peak / 4),
            0.48,
            rgba_u8(col[0], col[1], col[2], a_peak),
            rgba_u8(col[0], col[1], col[2], a_peak / 3),
        );
        p = path_quad(p.fill_style(wash), deck_q).fill();
    }

    p
}

/// PASS 4: Draw all front-facing outer faces of the convex PC chassis box (mutually non-overlapping).
fn draw_chassis_front_facing_shell(
    mut p: Painter,
    cam: &OrbitCamera,
    mat: &ChassisMaterials,
    avg: [u8; 3],
    power_on: bool,
    looking_from_below: bool,
) -> Painter {
    let h = cam.half_extents;
    let deck_y = shroud_deck_y(h);
    let stroke = rgba_arr(mat.frame_stroke);
    let lit = power_on && rgb_luma(avg) > 8;
    let avg_vis = enhance_led_for_theme(avg, mat.is_dark);

    // 1. Bottom Case Underside Plate (`y = -hy`) when looking from underneath (`pitch < 0`)
    if cam.face_facing(Vec3::new(0.0, -h.y, 0.0), Vec3::NEG_Y) > 0.0 {
        p = fill_stroke_quad_3d(
            p,
            cam,
            [
                Vec3::new(-h.x, -h.y, h.z),
                Vec3::new(h.x, -h.y, h.z),
                Vec3::new(h.x, -h.y, -h.z),
                Vec3::new(-h.x, -h.y, -h.z),
            ],
            shade_rgb(mat.case_exterior, Vec3::NEG_Y, mat.is_dark),
            Some((stroke, 1.0)),
        );
        // Removable bottom dust-filter mesh outline
        p = fill_stroke_quad_3d(
            p,
            cam,
            [
                Vec3::new(-h.x * 0.76, -h.y - 0.003, h.z * 0.64),
                Vec3::new(h.x * 0.76, -h.y - 0.003, h.z * 0.64),
                Vec3::new(h.x * 0.76, -h.y - 0.003, -h.z * 0.64),
                Vec3::new(-h.x * 0.76, -h.y - 0.003, -h.z * 0.64),
            ],
            rgba_arr(mat.mesh_slot_rgba),
            Some((rgba_arr(mat.mesh_rim_rgba), 0.8)),
        );
        if looking_from_below {
            p = draw_chassis_feet_3d(p, cam, mat);
        }
    }

    // 2. PSU Shroud Outer Vertical Fascia Band (`y ∈ [-hy, deck_y]`)
    let shroud_mid_y = (-h.y + deck_y) * 0.5;
    if cam.face_facing(Vec3::new(0.0, shroud_mid_y, h.z), Vec3::Z) > 0.0 {
        p = fill_stroke_quad_3d(
            p,
            cam,
            [
                Vec3::new(-h.x, deck_y, h.z),
                Vec3::new(h.x, deck_y, h.z),
                Vec3::new(h.x, -h.y, h.z),
                Vec3::new(-h.x, -h.y, h.z),
            ],
            shade_rgb(mat.shroud_side, Vec3::Z, mat.is_dark),
            Some((stroke, 1.0)),
        );
        // Subtle front shroud lip ARGB accent strip
        let strip_col = if lit {
            rgba_u8(avg_vis[0], avg_vis[1], avg_vis[2], 165)
        } else {
            rgba_arr(mat.interior_stroke)
        };
        let s0 = cam.project_xy(Vec3::new(-h.x * 0.88, deck_y - 0.015, h.z + 0.003));
        let s1 = cam.project_xy(Vec3::new(h.x * 0.88, deck_y - 0.015, h.z + 0.003));
        p = p
            .stroke_color(strip_col)
            .line_width(2.0)
            .line_cap(LineCap::Round)
            .begin_path()
            .move_to(s0.0, s0.1)
            .line_to(s1.0, s1.1)
            .stroke();
    }
    if cam.face_facing(Vec3::new(h.x, shroud_mid_y, 0.0), Vec3::X) > 0.0 {
        p = fill_stroke_quad_3d(
            p,
            cam,
            [
                Vec3::new(h.x, deck_y, h.z),
                Vec3::new(h.x, deck_y, -h.z),
                Vec3::new(h.x, -h.y, -h.z),
                Vec3::new(h.x, -h.y, h.z),
            ],
            shade_rgb(mat.shroud_side, Vec3::X, mat.is_dark),
            Some((stroke, 1.0)),
        );
    }

    // 3. Opaque Exterior Back Dual-Chamber Steel Wall (`z = -hz`) when orbited behind the tower
    if cam.face_facing(Vec3::new(0.0, 0.0, -h.z), Vec3::NEG_Z) > 0.0 {
        p = fill_stroke_quad_3d(
            p,
            cam,
            [
                Vec3::new(h.x, h.y, -h.z),
                Vec3::new(-h.x, h.y, -h.z),
                Vec3::new(-h.x, -h.y, -h.z),
                Vec3::new(h.x, -h.y, -h.z),
            ],
            shade_rgb(mat.case_exterior, Vec3::NEG_Z, mat.is_dark),
            Some((stroke, 1.1)),
        );
        // Dual-chamber vertical perforated mesh intake panel (`x ∈ [0.16*hx .. 0.82*hx]`)
        let vx0 = h.x * 0.18;
        let vx1 = h.x * 0.82;
        let vy0 = -h.y + 0.14;
        let vy1 = h.y - 0.14;
        p = fill_stroke_quad_3d(
            p,
            cam,
            [
                Vec3::new(vx1, vy1, -h.z - 0.004),
                Vec3::new(vx0, vy1, -h.z - 0.004),
                Vec3::new(vx0, vy0, -h.z - 0.004),
                Vec3::new(vx1, vy0, -h.z - 0.004),
            ],
            rgba_arr(mat.mesh_slot_rgba),
            Some((rgba_arr(mat.mesh_rim_rgba), 0.9)),
        );
        // Crisp horizontal airflow vent slats across rear dual-chamber mesh
        let mut mp = p
            .stroke_color(shade_rgb_alpha(mat.case_exterior, Vec3::NEG_Z, mat.is_dark, 180))
            .line_width(1.1)
            .begin_path();
        for s in 1..14 {
            let fy = vy0 + (s as f32 / 14.0) * (vy1 - vy0);
            let a = cam.project_xy(Vec3::new(vx0 + 0.02, fy, -h.z - 0.006));
            let b = cam.project_xy(Vec3::new(vx1 - 0.02, fy, -h.z - 0.006));
            mp = mp.move_to(a.0, a.1).line_to(b.0, b.1);
        }
        p = mp.stroke();

        // Subtle live RGB bleed through the dual-chamber rear intake vent
        if lit {
            p = fill_stroke_quad_3d(
                p,
                cam,
                [
                    Vec3::new(vx1 - 0.02, vy1 - 0.02, -h.z - 0.005),
                    Vec3::new(vx0 + 0.02, vy1 - 0.02, -h.z - 0.005),
                    Vec3::new(vx0 + 0.02, vy0 + 0.02, -h.z - 0.005),
                    Vec3::new(vx1 - 0.02, vy0 + 0.02, -h.z - 0.005),
                ],
                rgba_u8(avg_vis[0], avg_vis[1], avg_vis[2], if mat.is_dark { 34 } else { 24 }),
                None,
            );
        }

        // Architectural vertical seam & brushed aluminum emblem plate on solid rear panel half
        let seam_a = cam.project_xy(Vec3::new(h.x * 0.04, h.y - 0.04, -h.z - 0.004));
        let seam_b = cam.project_xy(Vec3::new(h.x * 0.04, -h.y + 0.04, -h.z - 0.004));
        p = p
            .stroke_color(rgba_arr(mat.frame_stroke))
            .line_width(1.0)
            .begin_path()
            .move_to(seam_a.0, seam_a.1)
            .line_to(seam_b.0, seam_b.1)
            .stroke();
        p = fill_stroke_quad_3d(
            p,
            cam,
            [
                Vec3::new(-h.x * 0.30, 0.08, -h.z - 0.005),
                Vec3::new(-h.x * 0.62, 0.08, -h.z - 0.005),
                Vec3::new(-h.x * 0.62, -0.04, -h.z - 0.005),
                Vec3::new(-h.x * 0.30, -0.04, -h.z - 0.005),
            ],
            shade_rgb(mat.shroud_top, Vec3::NEG_Z, mat.is_dark),
            Some((rgba_arr(mat.frame_stroke), 0.9)),
        );
    }

    // 4. Opaque Exterior Left Rear I/O Panel (`x = -hx`) when orbited to the `-X` rear side
    if cam.face_facing(Vec3::new(-h.x, 0.0, 0.0), Vec3::NEG_X) > 0.0 {
        p = fill_stroke_quad_3d(
            p,
            cam,
            [
                Vec3::new(-h.x, h.y, -h.z),
                Vec3::new(-h.x, h.y, h.z),
                Vec3::new(-h.x, -h.y, h.z),
                Vec3::new(-h.x, -h.y, -h.z),
            ],
            shade_rgb(mat.case_exterior, Vec3::NEG_X, mat.is_dark),
            Some((stroke, 1.1)),
        );

        // Recessed Motherboard Rear I/O Shield Cutout
        let io_z0 = -h.z + 0.08;
        let io_z1 = -h.z + 0.25;
        let io_y1 = h.y - 0.14;
        let io_y0 = (deck_y + h.y) * 0.44;
        p = fill_stroke_quad_3d(
            p,
            cam,
            [
                Vec3::new(-h.x - 0.004, io_y1, io_z0),
                Vec3::new(-h.x - 0.004, io_y1, io_z1),
                Vec3::new(-h.x - 0.004, io_y0, io_z1),
                Vec3::new(-h.x - 0.004, io_y0, io_z0),
            ],
            rgb(mat.io_port_dark),
            Some((rgba_arr(mat.frame_stroke), 0.8)),
        );
        // Micro USB / DisplayPort / Audio port blocks on I/O shield
        for idx in 0..4 {
            let py = io_y1 - 0.05 - idx as f32 * ((io_y1 - io_y0 - 0.10) / 3.5);
            let a = cam.project_xy(Vec3::new(-h.x - 0.007, py, io_z0 + 0.03));
            let b = cam.project_xy(Vec3::new(-h.x - 0.007, py, io_z1 - 0.03));
            p = p
                .stroke_color(rgba_arr(mat.mesh_rim_rgba))
                .line_width(1.6)
                .begin_path()
                .move_to(a.0, a.1)
                .line_to(b.0, b.1)
                .stroke();
        }

        // Rear 120mm Exhaust Fan Mesh Grille (with subtle glowing live RGB bleed from rear fan!)
        let fan_z0 = -h.z + 0.30;
        let fan_z1 = h.z - 0.10;
        let fan_y1 = h.y - 0.13;
        let fan_y0 = (deck_y + h.y) * 0.44;
        p = fill_stroke_quad_3d(
            p,
            cam,
            [
                Vec3::new(-h.x - 0.004, fan_y1, fan_z0),
                Vec3::new(-h.x - 0.004, fan_y1, fan_z1),
                Vec3::new(-h.x - 0.004, fan_y0, fan_z1),
                Vec3::new(-h.x - 0.004, fan_y0, fan_z0),
            ],
            rgba_arr(mat.mesh_slot_rgba),
            Some((rgba_arr(mat.mesh_rim_rgba), 0.85)),
        );
        if lit {
            p = fill_stroke_quad_3d(
                p,
                cam,
                [
                    Vec3::new(-h.x - 0.005, fan_y1 - 0.02, fan_z0 + 0.02),
                    Vec3::new(-h.x - 0.005, fan_y1 - 0.02, fan_z1 - 0.02),
                    Vec3::new(-h.x - 0.005, fan_y0 + 0.02, fan_z1 - 0.02),
                    Vec3::new(-h.x - 0.005, fan_y0 + 0.02, fan_z0 + 0.02),
                ],
                rgba_u8(avg_vis[0], avg_vis[1], avg_vis[2], if mat.is_dark { 52 } else { 38 }),
                None,
            );
        }
        let mut gp = p
            .stroke_color(shade_rgb_alpha(mat.case_exterior, Vec3::NEG_X, mat.is_dark, 185))
            .line_width(1.0)
            .begin_path();
        for s in 1..8 {
            let fy = fan_y0 + (s as f32 / 8.0) * (fan_y1 - fan_y0);
            let a = cam.project_xy(Vec3::new(-h.x - 0.006, fy, fan_z0 + 0.01));
            let b = cam.project_xy(Vec3::new(-h.x - 0.006, fy, fan_z1 - 0.01));
            gp = gp.move_to(a.0, a.1).line_to(b.0, b.1);
        }
        p = gp.stroke();

        // 5 Horizontal PCIe Expansion Brackets
        for slot in 0..5 {
            let sy = deck_y + 0.07 + (slot as f32) * 0.072;
            if sy < fan_y0 - 0.04 {
                p = fill_stroke_quad_3d(
                    p,
                    cam,
                    [
                        Vec3::new(-h.x - 0.004, sy + 0.022, -h.z + 0.14),
                        Vec3::new(-h.x - 0.004, sy + 0.022, h.z - 0.14),
                        Vec3::new(-h.x - 0.004, sy - 0.022, h.z - 0.14),
                        Vec3::new(-h.x - 0.004, sy - 0.022, -h.z + 0.14),
                    ],
                    shade_rgb(mat.gpu_bracket, Vec3::NEG_X, mat.is_dark),
                    Some((rgba_arr(mat.interior_stroke), 0.65)),
                );
            }
        }

        // Bottom PSU Rear Exhaust Cutout & AC Power Inlet
        let psu_y1 = deck_y - 0.025;
        let psu_y0 = -h.y + 0.025;
        if psu_y1 > psu_y0 + 0.04 {
            p = fill_stroke_quad_3d(
                p,
                cam,
                [
                    Vec3::new(-h.x - 0.004, psu_y1, -h.z + 0.12),
                    Vec3::new(-h.x - 0.004, psu_y1, h.z - 0.12),
                    Vec3::new(-h.x - 0.004, psu_y0, h.z - 0.12),
                    Vec3::new(-h.x - 0.004, psu_y0, -h.z + 0.12),
                ],
                rgb(mat.io_port_dark),
                Some((rgba_arr(mat.frame_stroke), 0.8)),
            );
        }
    }

    // 5. Top Radiator Roof (`y = +hy`) with beveled outer frame & semi-open perforated radiator mesh
    if cam.face_facing(Vec3::new(0.0, h.y, 0.0), Vec3::Y) > 0.0 {
        let rx0 = -h.x * 0.78;
        let rx1 = h.x * 0.74;
        let rz0 = -h.z * 0.66;
        let rz1 = h.z * 0.66;
        let roof_fill = shade_rgb(mat.case_roof, Vec3::Y, mat.is_dark);

        // 4 solid perimeter frame strips around the semi-open perforated radiator cutout
        let roof_strips = [
            // Near front-glass rail
            [
                Vec3::new(-h.x, h.y, h.z),
                Vec3::new(h.x, h.y, h.z),
                Vec3::new(h.x, h.y, rz1),
                Vec3::new(-h.x, h.y, rz1),
            ],
            // Far back-wall rail
            [
                Vec3::new(-h.x, h.y, rz0),
                Vec3::new(h.x, h.y, rz0),
                Vec3::new(h.x, h.y, -h.z),
                Vec3::new(-h.x, h.y, -h.z),
            ],
            // Left rear border
            [
                Vec3::new(-h.x, h.y, rz1),
                Vec3::new(rx0, h.y, rz1),
                Vec3::new(rx0, h.y, rz0),
                Vec3::new(-h.x, h.y, rz0),
            ],
            // Right front I/O panel border
            [
                Vec3::new(rx1, h.y, rz1),
                Vec3::new(h.x, h.y, rz1),
                Vec3::new(h.x, h.y, rz0),
                Vec3::new(rx1, h.y, rz0),
            ],
        ];
        for strip in roof_strips {
            p = fill_stroke_quad_3d(p, cam, strip, roof_fill, None);
        }

        // Semi-translucent recessed radiator mesh cutout so interior light shows through from above!
        let mesh_fill = if mat.is_dark {
            rgba_u8(12, 17, 28, 138)
        } else {
            rgba_u8(203, 213, 225, 118)
        };
        p = fill_stroke_quad_3d(
            p,
            cam,
            [
                Vec3::new(rx0, h.y, rz1),
                Vec3::new(rx1, h.y, rz1),
                Vec3::new(rx1, h.y, rz0),
                Vec3::new(rx0, h.y, rz0),
            ],
            mesh_fill,
            Some((rgba_arr(mat.mesh_rim_rgba), 0.9)),
        );
        if lit {
            p = fill_stroke_quad_3d(
                p,
                cam,
                [
                    Vec3::new(rx0 + 0.02, h.y, rz1 - 0.02),
                    Vec3::new(rx1 - 0.02, h.y, rz1 - 0.02),
                    Vec3::new(rx1 - 0.02, h.y, rz0 + 0.02),
                    Vec3::new(rx0 + 0.02, h.y, rz0 + 0.02),
                ],
                rgba_u8(avg_vis[0], avg_vis[1], avg_vis[2], if mat.is_dark { 28 } else { 22 }),
                None,
            );
        }
        let mut mp = p
            .stroke_color(rgba_arr(mat.mesh_slot_rgba))
            .line_width(1.0)
            .begin_path();
        for i in 1..12 {
            let fx = rx0 + (i as f32 / 12.0) * (rx1 - rx0);
            let a = cam.project_xy(Vec3::new(fx, h.y + 0.002, rz0 + 0.02));
            let b = cam.project_xy(Vec3::new(fx, h.y + 0.002, rz1 - 0.02));
            mp = mp.move_to(a.0, a.1).line_to(b.0, b.1);
        }
        p = mp.stroke();

        // Outer roof hairline bevel stroke
        let roof_outer = cam.project_quad([
            Vec3::new(-h.x, h.y, h.z),
            Vec3::new(h.x, h.y, h.z),
            Vec3::new(h.x, h.y, -h.z),
            Vec3::new(-h.x, h.y, -h.z),
        ]);
        p = path_quad(
            p.stroke_color(stroke)
                .line_width(1.15)
                .line_join(LineJoin::Round),
            roof_outer,
        )
        .stroke();

        // Top-front glowing Power Button LED + slim USB-C I/O micro dots
        let pwr = cam.project_xy(Vec3::new(h.x * 0.87, h.y + 0.004, h.z * 0.36));
        let pwr_col = if lit {
            rgba_u8(avg_vis[0], avg_vis[1], avg_vis[2], 230)
        } else {
            rgba_u8(mat.accent_rgb[0], mat.accent_rgb[1], mat.accent_rgb[2], 190)
        };
        p = path_circle(p.fill_color(pwr_col), pwr.0, pwr.1, 2.3).fill();
        let usb = cam.project_xy(Vec3::new(h.x * 0.87, h.y + 0.004, h.z * 0.05));
        p = path_circle(p.fill_color(rgba_arr(mat.frame_stroke)), usb.0, usb.1, 1.4).fill();
    }

    // 6. Panoramic Tempered Glass Panels (`z = +hz` Main Side Glass & `x = +hx` Right Front Glass)
    let front_glass_vis = cam.face_facing(Vec3::new(0.0, (deck_y + h.y) * 0.5, h.z), Vec3::Z) > 0.0;
    let right_glass_vis = cam.face_facing(Vec3::new(h.x, (deck_y + h.y) * 0.5, 0.0), Vec3::X) > 0.0;

    if front_glass_vis {
        let gq = cam.project_quad([
            Vec3::new(-h.x, h.y, h.z),
            Vec3::new(h.x, h.y, h.z),
            Vec3::new(h.x, deck_y, h.z),
            Vec3::new(-h.x, deck_y, h.z),
        ]);
        p = path_quad(p.fill_color(rgba_arr(mat.glass_tint)), gq).fill();

        // Crisp diagonal glass specular reflection ribbons projected in true 3D
        let sheen1 = cam.project_quad([
            Vec3::new(-h.x * 0.96, h.y - 0.02, h.z + 0.002),
            Vec3::new(-h.x * 0.32, h.y - 0.02, h.z + 0.002),
            Vec3::new(-h.x * 0.68, deck_y + 0.02, h.z + 0.002),
            Vec3::new(-h.x * 0.96, deck_y + 0.02, h.z + 0.002),
        ]);
        let sheen_grad = linear_grad_3(
            sheen1[0].0,
            sheen1[0].1,
            sheen1[1].0,
            sheen1[2].1,
            rgba_u8(255, 255, 255, mat.glass_sheen_alpha),
            0.48,
            rgba_u8(255, 255, 255, mat.glass_sheen_alpha / 4),
            rgba_u8(255, 255, 255, 0),
        );
        p = path_quad(p.fill_style(sheen_grad), sheen1).fill();

        let sheen2 = cam.project_quad([
            Vec3::new(h.x * 0.72, h.y - 0.02, h.z + 0.002),
            Vec3::new(h.x * 0.84, h.y - 0.02, h.z + 0.002),
            Vec3::new(h.x * 0.56, deck_y + 0.02, h.z + 0.002),
            Vec3::new(h.x * 0.44, deck_y + 0.02, h.z + 0.002),
        ]);
        p = path_quad(
            p.fill_color(rgba_u8(255, 255, 255, mat.glass_sheen_alpha / 2)),
            sheen2,
        )
        .fill();

        // Main tempered glass perimeter frame & left slim chassis bezel pillar
        p = path_quad(
            p.stroke_color(rgba_arr(mat.glass_bezel_stroke))
                .line_width(1.25)
                .line_join(LineJoin::Round),
            gq,
        )
        .stroke();

        let pillar_q = cam.project_quad([
            Vec3::new(-h.x, h.y, h.z + 0.003),
            Vec3::new(-h.x + 0.028, h.y, h.z + 0.003),
            Vec3::new(-h.x + 0.028, -h.y, h.z + 0.003),
            Vec3::new(-h.x, -h.y, h.z + 0.003),
        ]);
        p = path_quad(
            p.fill_color(shade_rgb(mat.case_exterior, Vec3::Z, mat.is_dark)),
            pillar_q,
        )
        .fill();
    }

    if right_glass_vis {
        let rq = cam.project_quad([
            Vec3::new(h.x, h.y, h.z),
            Vec3::new(h.x, h.y, -h.z),
            Vec3::new(h.x, deck_y, -h.z),
            Vec3::new(h.x, deck_y, h.z),
        ]);
        let r_grad = linear_grad_3(
            rq[0].0,
            rq[0].1,
            rq[2].0,
            rq[2].1,
            rgba_u8(255, 255, 255, mat.glass_sheen_alpha / 2 + 8),
            0.50,
            rgba_arr(mat.glass_tint),
            rgba_u8(255, 255, 255, mat.glass_sheen_alpha / 3 + 6),
        );
        p = path_quad(
            p.fill_style(r_grad)
                .stroke_color(rgba_arr(mat.glass_bezel_stroke))
                .line_width(1.15)
                .line_join(LineJoin::Round),
            rq,
        )
        .fill()
        .stroke();

        // Diagonal specular highlight ribbon on front panoramic glass
        let r_sheen = cam.project_quad([
            Vec3::new(h.x + 0.002, h.y - 0.02, h.z * 0.72),
            Vec3::new(h.x + 0.002, h.y - 0.02, h.z * 0.25),
            Vec3::new(h.x + 0.002, deck_y + 0.02, -h.z * 0.28),
            Vec3::new(h.x + 0.002, deck_y + 0.02, h.z * 0.16),
        ]);
        p = path_quad(
            p.fill_color(rgba_u8(255, 255, 255, mat.glass_sheen_alpha / 2)),
            r_sheen,
        )
        .fill();
    }

    // 7. Pillarless 45-deg Chamfered Crystal Glass Seam at (x = +hx, z = +hz)
    if front_glass_vis || right_glass_vis {
        let seam_col = if lit {
            rgba_u8(
                avg_vis[0].saturating_add(95),
                avg_vis[1].saturating_add(95),
                avg_vis[2].saturating_add(95),
                if mat.is_dark { 145 } else { 185 },
            )
        } else {
            rgba_arr(mat.glass_seam_rgba)
        };
        let top_seam = cam.project_xy(Vec3::new(h.x, h.y - 0.01, h.z));
        let bot_seam = cam.project_xy(Vec3::new(h.x, deck_y + 0.01, h.z));
        p = p
            .stroke_color(seam_col)
            .line_width(1.7)
            .begin_path()
            .move_to(top_seam.0, top_seam.1)
            .line_to(bot_seam.0, bot_seam.1)
            .stroke();
    }

    p
}

fn draw_edit_mode_grid_3d(mut p: Painter, cam: &OrbitCamera, mat: &ChassisMaterials) -> Painter {
    let dot_col = rgba_u8(mat.accent_rgb[0], mat.accent_rgb[1], mat.accent_rgb[2], 82);
    let cols = 7usize;
    let rows = 5usize;
    for r in 0..rows {
        let ny = 0.14 + (r as f32 / (rows - 1) as f32) * 0.72;
        for c in 0..cols {
            let nx = 0.12 + (c as f32 / (cols - 1) as f32) * 0.76;
            let (gx, gy) = cam.norm_to_screen(nx, ny);
            p = path_circle(p.fill_color(dot_col), gx, gy, 1.4).fill();
        }
    }
    p
}

// ===========================================================================
// 7. 3D Hardware Component Renderers (Fans, 6-Face GPU, AIO, DDR5, MB, Strip)
// ===========================================================================

fn slice_unit_leds(
    leds: &[[u8; 3]],
    parallel_units: bool,
    total_units: usize,
    unit_idx: usize,
) -> &[[u8; 3]] {
    if !parallel_units && total_units > 1 && leds.len() >= total_units {
        let chunk = leds.len() / total_units;
        let start = unit_idx * chunk;
        let end = if unit_idx + 1 == total_units {
            leds.len()
        } else {
            (start + chunk).min(leds.len())
        };
        &leds[start..end]
    } else {
        leds
    }
}

/// Renders one 3D 120mm ARGB fan with authentic 25mm depth collar, double-sided front/rear
/// viewing (with rear stator struts on the exhaust side), and clean side-profile box when edge-on.
fn draw_3d_fan_unit(
    mut p: Painter,
    cam: &OrbitCamera,
    mat: &ChassisMaterials,
    u: &FanUnit3D,
    leds: &[[u8; 3]],
    blade_angle: f32,
    active: bool,
) -> Painter {
    let half_t = 0.026_f32; // 25mm physical fan thickness (2 * 0.026 = 0.052 world units)
    let facing = cam.face_facing(u.center, u.normal);
    let avg = if active { average_rgb(leds) } else { [0, 0, 0] };
    let avg_vis = enhance_led_for_theme(avg, mat.is_dark);
    let lit = active && rgb_luma(avg) > 8;

    // Edge-on view: draw solid 25mm 3D extruded fan side housing + luminous ARGB side accent slit!
    if facing.abs() < 0.085 {
        let side_n = if facing >= 0.0 {
            u.normal
        } else {
            u.normal.neg()
        };
        let corners_a = [
            u.center.sub(u.u_axis.scale(u.world_r)).sub(u.v_axis.scale(u.world_r)),
            u.center.add(u.u_axis.scale(u.world_r)).sub(u.v_axis.scale(u.world_r)),
            u.center.add(u.u_axis.scale(u.world_r)).add(u.v_axis.scale(u.world_r)),
            u.center.sub(u.u_axis.scale(u.world_r)).add(u.v_axis.scale(u.world_r)),
        ];
        let off = side_n.scale(half_t);
        let edges = [
            (corners_a[0], corners_a[1], u.v_axis.neg()),
            (corners_a[1], corners_a[2], u.u_axis),
            (corners_a[2], corners_a[3], u.v_axis),
            (corners_a[3], corners_a[0], u.u_axis.neg()),
        ];
        for (a, b, en) in edges {
            let ec = a.lerp(b, 0.5);
            if cam.face_facing(ec, en) > 0.0 {
                p = fill_stroke_quad_3d(
                    p,
                    cam,
                    [a.sub(off), b.sub(off), b.add(off), a.add(off)],
                    shade_rgb(mat.fan_frame_mid, en, mat.is_dark),
                    Some((rgba_arr(mat.frame_stroke), 0.85)),
                );
                // Side-mirror ARGB edge diffuser strip (UNI FAN aesthetic!)
                if lit {
                    let s0 = cam.project_xy(a.lerp(b, 0.14));
                    let s1 = cam.project_xy(a.lerp(b, 0.86));
                    p = p
                        .stroke_color(rgba_u8(avg_vis[0], avg_vis[1], avg_vis[2], 235))
                        .line_width(2.2)
                        .line_cap(LineCap::Round)
                        .begin_path()
                        .move_to(s0.0, s0.1)
                        .line_to(s1.0, s1.1)
                        .stroke();
                }
            }
        }
        return p;
    }

    let is_back_side = facing < 0.0;
    let face_n = if is_back_side {
        u.normal.neg()
    } else {
        u.normal
    };
    let back_c = u.center.sub(face_n.scale(half_t));
    let front_c = u.center.add(face_n.scale(half_t));

    // 1. Extruded 25mm 3D Depth Collar behind the visible fan face
    let (mut back_mat, bsx, bsy, _) =
        cam.project_plane_affine(back_c, u.u_axis, u.v_axis, FAN_LOCAL_R, u.world_r);
    if back_mat[0] * back_mat[3] - back_mat[1] * back_mat[2] < 0.0 {
        back_mat[0] = -back_mat[0];
        back_mat[1] = -back_mat[1];
    }
    let frame_s = FAN_LOCAL_R * 1.98;
    let half_f = frame_s * 0.5;
    let collar_fill = shade_rgb(mat.fan_depth_collar, face_n, mat.is_dark);
    p = path_rrect(
        p.save()
            .translate(bsx, bsy)
            .transform(back_mat)
            .fill_color(collar_fill)
            .stroke_color(rgba_arr(mat.frame_stroke))
            .line_width(0.9),
        -half_f,
        -half_f,
        frame_s,
        frame_s,
        FAN_LOCAL_R * 0.30,
    )
    .fill()
    .stroke()
    .restore();

    // Draw visible side-wall strips of the 25mm fan housing when viewed at an angle
    if facing.abs() < 0.90 {
        let r = u.world_r * 0.96;
        let corners = [
            u.u_axis.scale(-r).add(u.v_axis.scale(-r)),
            u.u_axis.scale(r).add(u.v_axis.scale(-r)),
            u.u_axis.scale(r).add(u.v_axis.scale(r)),
            u.u_axis.scale(-r).add(u.v_axis.scale(r)),
        ];
        let side_edges = [
            (corners[0], corners[1], u.v_axis.neg()),
            (corners[1], corners[2], u.u_axis),
            (corners[2], corners[3], u.v_axis),
            (corners[3], corners[0], u.u_axis.neg()),
        ];
        for (a, b, en) in side_edges {
            let mid = u.center.add(a.lerp(b, 0.5));
            if cam.face_facing(mid, en) > 0.04 {
                p = fill_stroke_quad_3d(
                    p,
                    cam,
                    [
                        back_c.add(a),
                        back_c.add(b),
                        front_c.add(b),
                        front_c.add(a),
                    ],
                    shade_rgb(mat.fan_frame_mid, en, mat.is_dark),
                    Some((rgba_arr(mat.interior_stroke), 0.7)),
                );
            }
        }
    }

    // 2. Primary Viewer-Facing 120mm Fan Face via exact 2D Jacobian Affine Transform
    let (mut front_mat, fsx, fsy, _) =
        cam.project_plane_affine(front_c, u.u_axis, u.v_axis, FAN_LOCAL_R, u.world_r);
    let flipped = front_mat[0] * front_mat[3] - front_mat[1] * front_mat[2] < 0.0;
    if flipped {
        front_mat[0] = -front_mat[0];
        front_mat[1] = -front_mat[1];
    }

    // Subtle directional Lambertian modulation on the fan frame face
    let frame_top = shade_rgb(mat.fan_frame_top, face_n, mat.is_dark);
    let frame_mid = shade_rgb(mat.fan_frame_mid, face_n, mat.is_dark);
    let frame_bot = shade_rgb(mat.fan_frame_bot, face_n, mat.is_dark);

    p = p.save().translate(fsx, fsy).transform(front_mat);
    p = draw_studio_fan_local(
        p,
        mat,
        FAN_LOCAL_R,
        leds,
        if is_back_side { -blade_angle } else { blade_angle },
        active,
        is_back_side,
        (frame_top, frame_mid, frame_bot),
    );
    p.restore()
}

/// High-craft aerodynamic 7-blade ARGB fan rendered at local origin `(0, 0)` inside any 3D plane.
/// Supports both Snow-White Light Mode (milky frosted blades + high-contrast diffuser groove) and
/// Obsidian Dark Mode, plus double-sided rear stator struts when orbiting behind the fan.
#[allow(clippy::too_many_arguments)]
fn draw_studio_fan_local(
    mut p: Painter,
    mat: &ChassisMaterials,
    radius: f32,
    leds: &[[u8; 3]],
    blade_angle: f32,
    active: bool,
    is_back_side: bool,
    (frame_top, frame_mid, frame_bot): (Rgba, Rgba, Rgba),
) -> Painter {
    let avg = if active { average_rgb(leds) } else { [0, 0, 0] };
    let avg_vis = enhance_led_for_theme(avg, mat.is_dark);
    let avg_luma = rgb_luma(avg);

    // 1. Soft optical ambient halo behind fan (pure SourceOver)
    if active && avg_luma > 8 {
        let halo_a = if mat.is_dark { 64 } else { 52 };
        p = fill_radial_glow(
            p,
            0.0,
            0.0,
            radius * 0.28,
            radius * 1.42,
            avg_vis,
            halo_a,
            Some((0.55, halo_a / 3)),
        );
    }

    // 2. Sculpted rounded-square PC fan outer frame (Snow White in Light Mode / Obsidian in Dark)
    let frame_s = radius * 1.98;
    let half_f = frame_s * 0.5;
    let frame_grad = linear_grad_3(
        -half_f, -half_f, half_f, half_f, frame_top, 0.50, frame_mid, frame_bot,
    );
    p = path_rrect(
        p.fill_style(frame_grad)
            .stroke_color(rgba_arr(mat.fan_ring_outer_stroke))
            .line_width(1.05),
        -half_f,
        -half_f,
        frame_s,
        frame_s,
        radius * 0.30,
    )
    .fill()
    .stroke();

    // 4 Corner mounting screw / anti-vibration pad dots
    let screw_d = half_f - radius * 0.17;
    let screw_r = (radius * 0.056).max(1.2);
    for &(sx, sy) in &[
        (-screw_d, -screw_d),
        (screw_d, -screw_d),
        (screw_d, screw_d),
        (-screw_d, screw_d),
    ] {
        p = path_circle(p.fill_color(rgba_arr(mat.fan_screw_rgba)), sx, sy, screw_r).fill();
    }

    // 3. Recessed circular air-tunnel cavity
    let ring_r = radius * 0.84;
    let cavity_r = ring_r - radius * 0.05;
    p = path_circle(p.fill_color(rgb(mat.fan_cavity)), 0.0, 0.0, cavity_r).fill();

    // 4. 7 Swept curved aerodynamic blades catching local LED color
    let blade_count = 7usize;
    let hub_r = radius * 0.27;
    let root_r = hub_r * 0.92;
    let tip_r = (cavity_r - 1.3).max(root_r + 3.0);

    for b in 0..blade_count {
        let a = blade_angle + (b as f32 / blade_count as f32) * TAU;
        let local_frac = ((a + 0.38 + FRAC_PI_2).rem_euclid(TAU)) / TAU;
        let local_rgb = if active {
            enhance_led_for_theme(sample_led_ring(leds, local_frac), mat.is_dark)
        } else {
            [0, 0, 0]
        };
        let local_luma = rgb_luma(local_rgb);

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
            if mat.is_dark {
                rgba_u8(
                    36 + ((local_rgb[0] as u16 * 44) / 100).min(200) as u8,
                    42 + ((local_rgb[1] as u16 * 44) / 100).min(198) as u8,
                    56 + ((local_rgb[2] as u16 * 44) / 100).min(185) as u8,
                    208,
                )
            } else {
                // Frosted milky-white translucent blades catching vibrant live RGB tint!
                rgba_u8(
                    ((240u16 * 56 + local_rgb[0] as u16 * 44) / 100) as u8,
                    ((245u16 * 56 + local_rgb[1] as u16 * 44) / 100) as u8,
                    ((252u16 * 56 + local_rgb[2] as u16 * 44) / 100) as u8,
                    232,
                )
            }
        } else {
            rgba_arr(mat.fan_blade_off)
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

        if !mat.is_dark {
            p = p
                .stroke_color(rgba_u8(100, 116, 139, 54))
                .line_width(0.65)
                .begin_path()
                .move_to(p0x, p0y)
                .quadratic_curve_to(point(px(c1x), px(c1y)), point(px(p1x), px(p1y)))
                .stroke();
        }
    }

    // 5. Rear exhaust stator cross-struts when viewing the back side of a fan
    if is_back_side {
        let mut sp = p
            .stroke_color(rgb(mat.fan_strut))
            .line_width((radius * 0.085).clamp(1.8, 3.0))
            .line_cap(LineCap::Round)
            .begin_path();
        for s in 0..4usize {
            let a = (s as f32) * FRAC_PI_2 + 0.45;
            let mid_r = (hub_r + cavity_r) * 0.52;
            sp = sp
                .move_to(hub_r * 0.85 * a.cos(), hub_r * 0.85 * a.sin())
                .quadratic_curve_to(
                    point(px(mid_r * (a + 0.22).cos()), px(mid_r * (a + 0.22).sin())),
                    point(px(cavity_r * (a + 0.14).cos()), px(cavity_r * (a + 0.14).sin())),
                );
        }
        p = sp.stroke();
    }

    // 6. High-Contrast Luminous ARGB Diffuser Ring (with slate outer channel in Light Mode!)
    let ring_w = (radius * 0.118).clamp(2.5, 4.6);
    if !mat.is_dark {
        // Subtle cool-slate diffuser bezel groove so cyan/yellow/pastel/white rings pop crisply on Snow White
        p = p
            .stroke_color(rgba_u8(100, 116, 139, 128))
            .line_width(ring_w * 1.38)
            .begin_path()
            .arc(0.0, 0.0, ring_r, 0.0, TAU)
            .stroke();
    }
    p = p
        .stroke_color(rgb(mat.fan_ring_track))
        .line_width(ring_w * 1.08)
        .begin_path()
        .arc(0.0, 0.0, ring_r, 0.0, TAU)
        .stroke();

    if active && !leds.is_empty() {
        if is_uniform_leds(leds) {
            let [r, g, b] = enhance_led_for_theme(leds[0], mat.is_dark);
            if (r as u16 + g as u16 + b as u16) > 6 {
                p = p
                    .stroke_color(rgba_u8(r, g, b, if mat.is_dark { 52 } else { 64 }))
                    .line_width(ring_w * 2.15)
                    .begin_path()
                    .arc(0.0, 0.0, ring_r, 0.0, TAU)
                    .stroke()
                    .stroke_color(rgba_u8(r, g, b, 246))
                    .line_width(ring_w)
                    .begin_path()
                    .arc(0.0, 0.0, ring_r, 0.0, TAU)
                    .stroke()
                    .stroke_color(rgba_u8(
                        r.saturating_add(75),
                        g.saturating_add(75),
                        b.saturating_add(75),
                        if mat.is_dark { 165 } else { 135 },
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
                let raw = sample_led_ring(leds, frac);
                if (raw[0] as u16 + raw[1] as u16 + raw[2] as u16) <= 8 {
                    continue;
                }
                let [r, g, b] = enhance_led_for_theme(raw, mat.is_dark);
                let a0 = -FRAC_PI_2 + i as f32 * seg_sweep;
                let a1 = a0 + seg_sweep + overlap;
                p = p
                    .stroke_color(rgba_u8(r, g, b, if mat.is_dark { 46 } else { 58 }))
                    .line_width(ring_w * 2.1)
                    .begin_path()
                    .arc(0.0, 0.0, ring_r, a0, a1)
                    .stroke()
                    .stroke_color(rgba_u8(r, g, b, 244))
                    .line_width(ring_w)
                    .begin_path()
                    .arc(0.0, 0.0, ring_r, a0, a1)
                    .stroke();
            }
        }
    }

    // 7. Brushed center motor hub + glowing inner hub accent ring
    let hub_grad = CanvasGradient::radial(
        point(px(-hub_r * 0.25), px(-hub_r * 0.25)),
        px(1.0),
        point(px(0.0), px(0.0)),
        px(hub_r),
    )
    .add_color_stop(percentage(0.0), rgb(mat.fan_hub_hi))
    .add_color_stop(percentage(0.6), rgb(mat.fan_hub_mid))
    .add_color_stop(percentage(1.0), rgb(mat.fan_hub_lo));
    p = p
        .fill_style(hub_grad)
        .stroke_color(rgba_arr(mat.fan_ring_outer_stroke))
        .line_width(0.95)
        .begin_path()
        .arc(0.0, 0.0, hub_r, 0.0, TAU)
        .fill()
        .stroke();

    let hub_accent = if active && avg_luma > 8 {
        rgba_u8(
            avg_vis[0].saturating_add(24),
            avg_vis[1].saturating_add(24),
            avg_vis[2].saturating_add(24),
            225,
        )
    } else {
        rgba_arr(mat.fan_screw_rgba)
    };
    p.stroke_color(hub_accent)
        .line_width((radius * 0.048).clamp(1.1, 1.8))
        .begin_path()
        .arc(0.0, 0.0, hub_r * 0.60, 0.0, TAU)
        .stroke()
}

fn sample_gpu_tri_colors(
    leds: &[[u8; 3]],
    active: bool,
    is_dark: bool,
) -> (bool, [u8; 3], [[u8; 3]; 3]) {
    let avg = if active { average_rgb(leds) } else { [0, 0, 0] };
    let lit = active && rgb_luma(avg) > 6;
    let cols = if lit {
        [
            enhance_led_for_theme(sample_led_linear(leds, 0.12), is_dark),
            enhance_led_for_theme(sample_led_linear(leds, 0.50), is_dark),
            enhance_led_for_theme(sample_led_linear(leds, 0.88), is_dark),
        ]
    } else {
        [[0, 0, 0]; 3]
    };
    (lit, enhance_led_for_theme(avg, is_dark), cols)
}

/// Draw a single compact spinning GPU axial fan on an arbitrary 3D plane (used on Horizontal GPU
/// `-Y` underside and Vertical GPU `+Z` showcase shroud!).
#[allow(clippy::too_many_arguments)]
fn draw_3d_gpu_axial_fan(
    mut p: Painter,
    cam: &OrbitCamera,
    mat: &ChassisMaterials,
    center: Vec3,
    u_axis: Vec3,
    v_axis: Vec3,
    world_r: f32,
    blade_angle: f32,
    avg_vis: [u8; 3],
    lit: bool,
) -> Painter {
    let local_r = 20.0_f32;
    let (mut m, sx, sy, _) = cam.project_plane_affine(center, u_axis, v_axis, local_r, world_r);
    if m[0] * m[3] - m[1] * m[2] < 0.0 {
        m[0] = -m[0];
        m[1] = -m[1];
    }

    p = p.save().translate(sx, sy).transform(m);
    p = path_circle(
        p.fill_color(rgb(mat.gpu_fan_well))
            .stroke_color(rgba_arr(mat.frame_stroke))
            .line_width(0.85),
        0.0,
        0.0,
        local_r,
    )
    .fill()
    .stroke();

    let hub_r = local_r * 0.30;
    let spoke_in = hub_r * 0.88;
    let spoke_out = local_r - 1.8;
    let spoke_col = if lit {
        if mat.is_dark {
            rgba_u8(
                52 + (avg_vis[0] / 3),
                60 + (avg_vis[1] / 3),
                76 + (avg_vis[2] / 3),
                210,
            )
        } else {
            rgba_u8(
                ((242u16 * 65 + avg_vis[0] as u16 * 35) / 100) as u8,
                ((247u16 * 65 + avg_vis[1] as u16 * 35) / 100) as u8,
                ((252u16 * 65 + avg_vis[2] as u16 * 35) / 100) as u8,
                235,
            )
        }
    } else {
        rgba_arr(mat.gpu_fan_spoke_off)
    };

    let mut sp = p
        .stroke_color(spoke_col)
        .line_width(2.2)
        .line_cap(LineCap::Round)
        .begin_path();
    for s in 0..5usize {
        let a = blade_angle + (s as f32) * (TAU / 5.0);
        sp = sp
            .move_to(spoke_in * a.cos(), spoke_in * a.sin())
            .line_to(spoke_out * (a + 0.32).cos(), spoke_out * (a + 0.32).sin());
    }
    p = path_circle(
        sp.stroke()
            .fill_color(rgb(mat.fan_hub_mid))
            .stroke_color(rgba_arr(mat.frame_stroke))
            .line_width(0.85),
        0.0,
        0.0,
        hub_r,
    )
    .fill()
    .stroke()
    .restore();
    p
}

/// Full 6-Face 3D Solid Prism Horizontal RTX GPU (Aero/Strix White in Light Mode, Obsidian in Dark).
/// Features `+Y` backplate with flow-through vents, `-Y` underside with 3 spinning axial fans,
/// `+Z` sculpted fascia with ARGB lightbar & affine-projected `GEFORCE RTX` badge + 3D 12V-2x6 cable,
/// `+X` fin stack, `-X` steel PCIe bracket, and `-Z` PCB edge.
#[allow(clippy::too_many_arguments)]
fn draw_3d_gpu_horizontal(
    mut p: Painter,
    cam: &OrbitCamera,
    mat: &ChassisMaterials,
    pl: &ResolvedZone3D,
    leds: &[[u8; 3]],
    blade_angle: f32,
    active: bool,
    font_gpu_badge: &str,
) -> Painter {
    let c = pl.world_center;
    let gh = pl.world_half;
    let stroke = rgba_arr(mat.frame_stroke);
    let (lit, avg_vis, [c_left, c_mid, c_right]) = sample_gpu_tri_colors(leds, active, mat.is_dark);

    // Subtle underside triple-fan shimmer glow below the card when lit
    if lit {
        for (i, col) in [c_left, c_mid, c_right].into_iter().enumerate() {
            let fx = c.x + gh.x * (-0.58 + (i as f32) * 0.58);
            let gp = cam.project(Vec3::new(fx, c.y - gh.y - 0.04, c.z));
            let glow_r = (gh.x * 0.45 * gp.scale).clamp(16.0, 52.0);
            p = p.save().translate(gp.x, gp.y).scale(1.0, 0.38);
            p = fill_radial_glow(
                p,
                0.0,
                0.0,
                3.0,
                glow_r,
                col,
                if mat.is_dark { 72 } else { 52 },
                Some((0.58, 22)),
            )
            .restore();
        }
    }

    // 1. `-Z` Back PCIe Edge Face
    if cam.face_facing(c.add(Vec3::new(0.0, 0.0, -gh.z)), Vec3::NEG_Z) > 0.0 {
        p = fill_stroke_quad_3d(
            p,
            cam,
            [
                c.add(Vec3::new(gh.x, gh.y, -gh.z)),
                c.add(Vec3::new(-gh.x, gh.y, -gh.z)),
                c.add(Vec3::new(-gh.x, -gh.y, -gh.z)),
                c.add(Vec3::new(gh.x, -gh.y, -gh.z)),
            ],
            shade_rgb(mat.gpu_underside, Vec3::NEG_Z, mat.is_dark),
            Some((stroke, 0.9)),
        );
    }

    // 2. `-X` Left Steel PCIe I/O Mounting Bracket
    if cam.face_facing(c.add(Vec3::new(-gh.x, 0.0, 0.0)), Vec3::NEG_X) > 0.0 {
        p = fill_stroke_quad_3d(
            p,
            cam,
            [
                c.add(Vec3::new(-gh.x, gh.y * 1.12, -gh.z)),
                c.add(Vec3::new(-gh.x, gh.y * 1.12, gh.z)),
                c.add(Vec3::new(-gh.x, -gh.y * 1.12, gh.z)),
                c.add(Vec3::new(-gh.x, -gh.y * 1.12, -gh.z)),
            ],
            shade_rgb(mat.gpu_bracket, Vec3::NEG_X, mat.is_dark),
            Some((stroke, 0.95)),
        );
    }

    // 3. `+X` Right End Heatsink Fin Stack Face
    if cam.face_facing(c.add(Vec3::new(gh.x, 0.0, 0.0)), Vec3::X) > 0.0 {
        p = fill_stroke_quad_3d(
            p,
            cam,
            [
                c.add(Vec3::new(gh.x, gh.y, gh.z)),
                c.add(Vec3::new(gh.x, gh.y, -gh.z)),
                c.add(Vec3::new(gh.x, -gh.y, -gh.z)),
                c.add(Vec3::new(gh.x, -gh.y, gh.z)),
            ],
            shade_rgb(mat.gpu_heatsink, Vec3::X, mat.is_dark),
            Some((stroke, 0.9)),
        );
        let mut fp = p
            .stroke_color(rgba_arr(mat.gpu_fin_rgba))
            .line_width(0.95)
            .begin_path();
        for f in 1..5 {
            let fz = -gh.z + (f as f32 / 5.0) * (gh.z * 2.0);
            let a = cam.project_xy(c.add(Vec3::new(gh.x + 0.002, gh.y * 0.78, fz)));
            let b = cam.project_xy(c.add(Vec3::new(gh.x + 0.002, -gh.y * 0.78, fz)));
            fp = fp.move_to(a.0, a.1).line_to(b.0, b.1);
        }
        p = fp.stroke();
    }

    // 4. `+Y` Top Backplate with Flow-Through Cooling Vents
    if cam.face_facing(c.add(Vec3::new(0.0, gh.y, 0.0)), Vec3::Y) > 0.0 {
        p = fill_stroke_quad_3d(
            p,
            cam,
            [
                c.add(Vec3::new(-gh.x, gh.y, -gh.z)),
                c.add(Vec3::new(gh.x, gh.y, -gh.z)),
                c.add(Vec3::new(gh.x, gh.y, gh.z)),
                c.add(Vec3::new(-gh.x, gh.y, gh.z)),
            ],
            shade_rgb(mat.gpu_backplate, Vec3::Y, mat.is_dark),
            Some((stroke, 0.95)),
        );
        // Right-side flow-through vent slots
        let mut vp = p
            .stroke_color(rgba_arr(mat.gpu_vent_rgba))
            .line_width(2.0)
            .begin_path();
        for v in 0..6usize {
            let vx = c.x + gh.x * (0.28 + (v as f32 / 5.0) * 0.60);
            let a = cam.project_xy(Vec3::new(vx, c.y + gh.y + 0.002, c.z - gh.z * 0.66));
            let b = cam.project_xy(Vec3::new(vx, c.y + gh.y + 0.002, c.z + gh.z * 0.66));
            vp = vp.move_to(a.0, a.1).line_to(b.0, b.1);
        }
        p = vp.stroke();
    }

    // 5. `-Y` Underside Shroud with 3 REAL Spinning Axial Cooling Fans (visible when tilting pitch below!)
    if cam.face_facing(c.add(Vec3::new(0.0, -gh.y, 0.0)), Vec3::NEG_Y) > 0.0 {
        p = fill_stroke_quad_3d(
            p,
            cam,
            [
                c.add(Vec3::new(-gh.x, -gh.y, gh.z)),
                c.add(Vec3::new(gh.x, -gh.y, gh.z)),
                c.add(Vec3::new(gh.x, -gh.y, -gh.z)),
                c.add(Vec3::new(-gh.x, -gh.y, -gh.z)),
            ],
            shade_rgb(mat.gpu_underside, Vec3::NEG_Y, mat.is_dark),
            Some((stroke, 0.95)),
        );
        let fan_r = (gh.z * 0.78).min(gh.x * 0.28);
        for i in 0..3usize {
            let fx = c.x + gh.x * (-0.60 + (i as f32) * 0.60);
            p = draw_3d_gpu_axial_fan(
                p,
                cam,
                mat,
                Vec3::new(fx, c.y - gh.y - 0.003, c.z),
                Vec3::X,
                Vec3::Z,
                fan_r,
                blade_angle + (i as f32) * 0.52,
                avg_vis,
                lit,
            );
        }
    }

    // 6. `+Z` Front-Facing Sculpted Shroud Fascia + ARGB Lightbar + Affine `GEFORCE RTX` Badge
    let front_facing = cam.face_facing(c.add(Vec3::new(0.0, 0.0, gh.z)), Vec3::Z);
    if front_facing > 0.0 {
        let fz = c.z + gh.z;
        let front_q = cam.project_quad([
            Vec3::new(c.x - gh.x, c.y + gh.y, fz),
            Vec3::new(c.x + gh.x, c.y + gh.y, fz),
            Vec3::new(c.x + gh.x, c.y - gh.y, fz),
            Vec3::new(c.x - gh.x, c.y - gh.y, fz),
        ]);
        let top_col = shade_rgb(mat.gpu_shroud, Vec3::Z, mat.is_dark);
        let bot_col = shade_rgb(mat.gpu_underside, Vec3::Z, mat.is_dark);
        let side_grad = linear_grad_2(
            front_q[0].0,
            front_q[0].1,
            front_q[3].0,
            front_q[3].1,
            top_col,
            bot_col,
        );
        p = path_quad(
            p.fill_style(side_grad)
                .stroke_color(stroke)
                .line_width(1.1)
                .line_join(LineJoin::Round),
            front_q,
        )
        .fill()
        .stroke();

        // Recessed lower fascia channel
        p = fill_stroke_quad_3d(
            p,
            cam,
            [
                Vec3::new(c.x - gh.x * 0.94, c.y - gh.y * 0.02, fz + 0.002),
                Vec3::new(c.x + gh.x * 0.94, c.y - gh.y * 0.02, fz + 0.002),
                Vec3::new(c.x + gh.x * 0.94, c.y - gh.y * 0.78, fz + 0.002),
                Vec3::new(c.x - gh.x * 0.94, c.y - gh.y * 0.78, fz + 0.002),
            ],
            shade_rgb(mat.gpu_recess, Vec3::Z, mat.is_dark),
            None,
        );

        // Full-Length Luminous ARGB Side Lightbar
        let bx0 = c.x - gh.x * 0.90;
        let bx1 = c.x + gh.x * 0.90;
        let by_hi = c.y + gh.y * 0.56;
        let by_lo = c.y + gh.y * 0.24;
        let bar_q = cam.project_quad([
            Vec3::new(bx0, by_hi, fz + 0.004),
            Vec3::new(bx1, by_hi, fz + 0.004),
            Vec3::new(bx1, by_lo, fz + 0.004),
            Vec3::new(bx0, by_lo, fz + 0.004),
        ]);
        if lit {
            let halo_q = cam.project_quad([
                Vec3::new(bx0 - 0.02, by_hi + 0.022, fz + 0.003),
                Vec3::new(bx1 + 0.02, by_hi + 0.022, fz + 0.003),
                Vec3::new(bx1 + 0.02, by_lo - 0.022, fz + 0.003),
                Vec3::new(bx0 - 0.02, by_lo - 0.022, fz + 0.003),
            ]);
            let halo_grad = linear_grad_3(
                halo_q[0].0,
                halo_q[0].1,
                halo_q[1].0,
                halo_q[1].1,
                rgba_u8(c_left[0], c_left[1], c_left[2], 66),
                0.5,
                rgba_u8(c_mid[0], c_mid[1], c_mid[2], 82),
                rgba_u8(c_right[0], c_right[1], c_right[2], 66),
            );
            let bar_grad = linear_grad_3(
                bar_q[0].0,
                bar_q[0].1,
                bar_q[1].0,
                bar_q[1].1,
                rgba_u8(c_left[0], c_left[1], c_left[2], 248),
                0.5,
                rgba_u8(c_mid[0], c_mid[1], c_mid[2], 252),
                rgba_u8(c_right[0], c_right[1], c_right[2], 248),
            );
            p = path_quad(p.fill_style(halo_grad), halo_q).fill();
            p = path_quad(p.fill_style(bar_grad), bar_q).fill();
        } else {
            p = path_quad(p.fill_color(rgb(mat.gpu_off_bar)), bar_q).fill();
        }

        // Affine-Projected Illuminated `GEFORCE RTX` Badge (conforms seamlessly to 3D perspective!)
        if front_facing > 0.16 {
            let badge_c = Vec3::new(c.x - gh.x * 0.36, c.y - gh.y * 0.40, fz + 0.005);
            let (badge_mat, bsx, bsy, _) = cam.project_plane_affine(
                badge_c,
                Vec3::X,
                Vec3::NEG_Y,
                GPU_BADGE_LOCAL_R,
                gh.x * 0.48,
            );
            let badge_col = if lit {
                if mat.is_dark {
                    rgba_u8(
                        c_left[0].saturating_add(58),
                        c_left[1].saturating_add(58),
                        c_left[2].saturating_add(58),
                        240,
                    )
                } else {
                    // Rich high-contrast illuminated badge color on Snow-White shroud
                    rgba_u8(
                        ((c_left[0] as u16 * 72) / 100) as u8,
                        ((c_left[1] as u16 * 72) / 100) as u8,
                        ((c_left[2] as u16 * 72) / 100) as u8,
                        245,
                    )
                }
            } else {
                rgba_arr(mat.gpu_badge_off)
            };
            p = p
                .save()
                .translate(bsx, bsy)
                .transform(badge_mat)
                .font(font_gpu_badge)
                .fill_color(badge_col)
                .text_align(CanvasTextAlign::Center)
                .text_baseline(CanvasTextBaseline::Middle)
                .fill_text("GEFORCE RTX", 0.0, 0.0)
                .restore();
        }

        // Secondary right accent slash
        let slash_col = if lit {
            rgba_u8(c_right[0], c_right[1], c_right[2], 235)
        } else {
            rgb(mat.gpu_off_bar)
        };
        p = fill_stroke_quad_3d(
            p,
            cam,
            [
                Vec3::new(c.x + gh.x * 0.52, c.y - gh.y * 0.28, fz + 0.004),
                Vec3::new(c.x + gh.x * 0.86, c.y - gh.y * 0.28, fz + 0.004),
                Vec3::new(c.x + gh.x * 0.86, c.y - gh.y * 0.50, fz + 0.004),
                Vec3::new(c.x + gh.x * 0.52, c.y - gh.y * 0.50, fz + 0.004),
            ],
            slash_col,
            None,
        );

        // 12V-2x6 Power Connector Notch
        let px0 = c.x + gh.x * 0.22;
        let px1 = c.x + gh.x * 0.42;
        p = fill_stroke_quad_3d(
            p,
            cam,
            [
                Vec3::new(px0, c.y + gh.y * 0.94, fz + 0.004),
                Vec3::new(px1, c.y + gh.y * 0.94, fz + 0.004),
                Vec3::new(px1, c.y + gh.y * 0.52, fz + 0.004),
                Vec3::new(px0, c.y + gh.y * 0.52, fz + 0.004),
            ],
            rgb(mat.io_port_dark),
            Some((stroke, 0.8)),
        );
    }

    // 7. 3D Curved Braided 12V-2x6 Power Cable routing cleanly to the dual-chamber grommet
    let p0 = Vec3::new(c.x + gh.x * 0.32, c.y + gh.y * 0.72, c.z + gh.z + 0.008);
    let p1 = Vec3::new(
        (c.x + gh.x * 0.78).min(cam.half_extents.x * 0.55),
        c.y + gh.y * 1.45,
        c.z + gh.z * 0.65,
    );
    let p2 = Vec3::new(
        (cam.half_extents.x * 0.43).max(c.x + gh.x * 0.65),
        c.y + gh.y * 0.20,
        -cam.half_extents.z + 0.03,
    );
    draw_3d_quadratic_cable(
        p,
        cam,
        p0,
        p1,
        p2,
        4.0,
        shade_rgb(mat.gpu_cable, Vec3::Z, mat.is_dark),
        rgba_arr(mat.gpu_cable_hi),
    )
}

/// 3D Vertical Showcase RTX GPU Mount facing the main tempered glass window.
fn draw_3d_gpu_vertical(
    mut p: Painter,
    cam: &OrbitCamera,
    mat: &ChassisMaterials,
    pl: &ResolvedZone3D,
    leds: &[[u8; 3]],
    blade_angle: f32,
    active: bool,
) -> Painter {
    let c = pl.world_center;
    let gh = pl.world_half;
    let stroke = rgba_arr(mat.frame_stroke);
    let (lit, avg_vis, [c_left, c_mid, c_right]) = sample_gpu_tri_colors(leds, active, mat.is_dark);

    // Soft ambient radial glow behind vertical GPU
    if lit {
        let gp = cam.project(c);
        let glow_r = (gh.x * 1.18 * gp.scale).clamp(32.0, 120.0);
        p = p.save().translate(gp.x, gp.y).scale(1.0, 0.56);
        p = fill_radial_glow(
            p,
            0.0,
            0.0,
            8.0,
            glow_r,
            avg_vis,
            if mat.is_dark { 62 } else { 48 },
            Some((0.58, 18)),
        )
        .restore();
    }

    // 3D Vertical PCIe Riser Foot resting beneath the card
    p = draw_shaded_box_3d(
        p,
        cam,
        Vec3::new(c.x - gh.x * 0.14, c.y - gh.y - 0.025, c.z),
        Vec3::new(gh.x * 0.42, 0.024, gh.z * 0.90),
        mat.gpu_bracket,
        stroke,
        0.8,
        mat.is_dark,
    );

    // Base 6-face solid card body
    p = draw_shaded_box_3d(p, cam, c, gh, mat.gpu_shroud, stroke, 1.0, mat.is_dark);

    // `+Z` Front Showcase Shroud with 3 Spinning Axial Fans & Top/Bottom ARGB Lightbars
    if cam.face_facing(c.add(Vec3::new(0.0, 0.0, gh.z)), Vec3::Z) > 0.0 {
        let fz = c.z + gh.z + 0.003;
        p = fill_stroke_quad_3d(
            p,
            cam,
            [
                Vec3::new(c.x - gh.x * 0.92, c.y + gh.y * 0.66, fz),
                Vec3::new(c.x + gh.x * 0.92, c.y + gh.y * 0.66, fz),
                Vec3::new(c.x + gh.x * 0.92, c.y - gh.y * 0.66, fz),
                Vec3::new(c.x - gh.x * 0.92, c.y - gh.y * 0.66, fz),
            ],
            shade_rgb(mat.gpu_recess, Vec3::Z, mat.is_dark),
            Some((rgba_arr(mat.interior_stroke), 0.75)),
        );

        let fan_r = (gh.x * 0.27).min(gh.y * 0.56);
        for i in 0..3usize {
            let fx = c.x + gh.x * (-0.58 + (i as f32) * 0.58);
            p = draw_3d_gpu_axial_fan(
                p,
                cam,
                mat,
                Vec3::new(fx, c.y, fz + 0.002),
                Vec3::X,
                Vec3::NEG_Y,
                fan_r,
                blade_angle + (i as f32) * 0.55,
                avg_vis,
                lit,
            );
        }

        // Top & Bottom Luminous ARGB Edge Lightbars
        for &y_off in &[gh.y * 0.82, -gh.y * 0.82] {
            let bq = cam.project_quad([
                Vec3::new(c.x - gh.x * 0.88, c.y + y_off + 0.014, fz + 0.003),
                Vec3::new(c.x + gh.x * 0.88, c.y + y_off + 0.014, fz + 0.003),
                Vec3::new(c.x + gh.x * 0.88, c.y + y_off - 0.014, fz + 0.003),
                Vec3::new(c.x - gh.x * 0.88, c.y + y_off - 0.014, fz + 0.003),
            ]);
            if lit {
                let bg = linear_grad_3(
                    bq[0].0,
                    bq[0].1,
                    bq[1].0,
                    bq[1].1,
                    rgba_u8(c_left[0], c_left[1], c_left[2], 246),
                    0.5,
                    rgba_u8(c_mid[0], c_mid[1], c_mid[2], 252),
                    rgba_u8(c_right[0], c_right[1], c_right[2], 246),
                );
                p = path_quad(p.fill_style(bg), bq).fill();
            } else {
                p = path_quad(p.fill_color(rgb(mat.gpu_off_bar)), bq).fill();
            }
        }
    }

    // `-Z` Rear Backplate Vents (visible when viewing behind vertical GPU)
    if cam.face_facing(c.add(Vec3::new(0.0, 0.0, -gh.z)), Vec3::NEG_Z) > 0.0 {
        let bz = c.z - gh.z - 0.003;
        let mut vp = p
            .stroke_color(rgba_arr(mat.gpu_vent_rgba))
            .line_width(1.8)
            .begin_path();
        for v in 0..6 {
            let vx = c.x + gh.x * (0.25 + (v as f32 / 5.0) * 0.62);
            let a = cam.project_xy(Vec3::new(vx, c.y + gh.y * 0.62, bz));
            let b = cam.project_xy(Vec3::new(vx, c.y - gh.y * 0.62, bz));
            vp = vp.move_to(a.0, a.1).line_to(b.0, b.1);
        }
        p = vp.stroke();
    }

    p
}

/// Draw a smooth 3D quadratic braided cable/tube sampled along 10 world-space segments.
#[allow(clippy::too_many_arguments)]
fn draw_3d_quadratic_cable(
    mut p: Painter,
    cam: &OrbitCamera,
    p0: Vec3,
    p1: Vec3,
    p2: Vec3,
    width: f32,
    base_col: Rgba,
    hi_col: Rgba,
) -> Painter {
    let steps = 10usize;
    let mut pts = [(0.0_f32, 0.0_f32); 11];
    for (i, slot) in pts.iter_mut().enumerate() {
        let t = i as f32 / steps as f32;
        let omt = 1.0 - t;
        let wpt = p0
            .scale(omt * omt)
            .add(p1.scale(2.0 * omt * t))
            .add(p2.scale(t * t));
        *slot = cam.project_xy(wpt);
    }

    let mut path = p
        .stroke_color(base_col)
        .line_width(width)
        .line_cap(LineCap::Round)
        .line_join(LineJoin::Round)
        .begin_path()
        .move_to(pts[0].0, pts[0].1);
    for &(x, y) in &pts[1..] {
        path = path.line_to(x, y);
    }
    p = path.stroke();

    let mut hi = p
        .stroke_color(hi_col)
        .line_width(1.1)
        .line_cap(LineCap::Round)
        .begin_path()
        .move_to(pts[0].0, pts[0].1 - 1.0);
    for &(x, y) in &pts[1..] {
        hi = hi.line_to(x, y - 1.0);
    }
    hi.stroke()
}

/// 3D Cylindrical Infinity-Mirror AIO Liquid Cooler Pump Block + 3D Curved Braided Tubes.
fn draw_3d_aio_pump(
    mut p: Painter,
    cam: &OrbitCamera,
    mat: &ChassisMaterials,
    pl: &ResolvedZone3D,
    leds: &[[u8; 3]],
    anim_time: f32,
    active: bool,
) -> Painter {
    let c = pl.world_center;
    let world_r = pl.world_half.x;
    let half_h = cam.half_extents;
    let avg = if active { average_rgb(leds) } else { [0, 0, 0] };
    let avg_vis = enhance_led_for_theme(avg, mat.is_dark);
    let avg_luma = rgb_luma(avg);

    // 1. Dual 3D Curved Braided Coolant Tubes arching gracefully from pump head to top radiator
    let tube_base = shade_rgb(mat.aio_tube, Vec3::Z, mat.is_dark);
    let tube_hi = rgba_arr(mat.aio_tube_hi);
    for (idx, &dy_off) in [-world_r * 0.30, world_r * 0.30].iter().enumerate() {
        let t0 = Vec3::new(c.x + world_r * 0.82, c.y + dy_off, c.z);
        let end_x = (c.x + world_r * 2.4 + (idx as f32) * 0.08).min(half_h.x - 0.14);
        let end_y = (half_h.y - 0.08).max(c.y + world_r * 0.8);
        let t1 = Vec3::new(end_x + 0.09, c.y + (end_y - c.y) * 0.34, c.z + 0.14);
        let t2 = Vec3::new(end_x, end_y, 0.0);
        p = draw_3d_quadratic_cable(p, cam, t0, t1, t2, 5.4, tube_base, tube_hi);
    }

    // 2. Ambient radial glow behind pump head
    if active && avg_luma > 6 {
        let pc = cam.project(c);
        let gr = (world_r * 1.65 * pc.scale).clamp(24.0, 62.0);
        p = fill_radial_glow(
            p,
            pc.x,
            pc.y,
            gr * 0.16,
            gr,
            avg_vis,
            if mat.is_dark { 78 } else { 58 },
            Some((0.58, 22)),
        );
    }

    // 3. 3D Extruded Cylindrical Pump Housing (back collar -> front cap)
    let back_c = Vec3::new(c.x, c.y, c.z - 0.055);
    let front_c = Vec3::new(c.x, c.y, c.z + 0.045);

    let (mut bmat, bsx, bsy, _) =
        cam.project_plane_affine(back_c, Vec3::X, Vec3::NEG_Y, AIO_LOCAL_R, world_r);
    if bmat[0] * bmat[3] - bmat[1] * bmat[2] < 0.0 {
        bmat[0] = -bmat[0];
        bmat[1] = -bmat[1];
    }
    p = path_circle(
        p.save()
            .translate(bsx, bsy)
            .transform(bmat)
            .fill_color(shade_rgb(mat.aio_collar, Vec3::X, mat.is_dark))
            .stroke_color(rgba_arr(mat.frame_stroke))
            .line_width(1.0),
        0.0,
        0.0,
        AIO_LOCAL_R,
    )
    .fill()
    .stroke()
    .restore();

    let (mut fmat, fsx, fsy, _) =
        cam.project_plane_affine(front_c, Vec3::X, Vec3::NEG_Y, AIO_LOCAL_R, world_r);
    if fmat[0] * fmat[3] - fmat[1] * fmat[2] < 0.0 {
        fmat[0] = -fmat[0];
        fmat[1] = -fmat[1];
    }

    let cap_hi = shade_rgb(mat.aio_cap_hi, Vec3::Z, mat.is_dark);
    let cap_lo = shade_rgb(mat.aio_cap_lo, Vec3::Z, mat.is_dark);
    let cap_grad = linear_grad_2(-AIO_LOCAL_R, -AIO_LOCAL_R, AIO_LOCAL_R, AIO_LOCAL_R, cap_hi, cap_lo);

    p = p
        .save()
        .translate(fsx, fsy)
        .transform(fmat)
        .fill_style(cap_grad)
        .stroke_color(rgba_arr(mat.frame_stroke))
        .line_width(1.2)
        .begin_path()
        .arc(0.0, 0.0, AIO_LOCAL_R, 0.0, TAU)
        .fill()
        .stroke()
        .fill_color(rgb(mat.aio_mirror_well))
        .begin_path()
        .arc(0.0, 0.0, AIO_LOCAL_R * 0.84, 0.0, TAU)
        .fill();

    // 4. Concentric Infinity-Mirror ARGB Rings stepping into depth
    let depth_rings: &[(f32, f32, u8, f32)] = &[
        (0.77, 2.8, 242, 0.00),
        (0.59, 2.1, 168, 0.14),
        (0.43, 1.6, 108, 0.28),
        (0.29, 1.2, 66, 0.42),
    ];

    if active && !leds.is_empty() {
        let segs = 16usize;
        let seg_sweep = TAU / segs as f32;
        for &(r_scale, lw, alpha, phase_shift) in depth_rings {
            let rr = AIO_LOCAL_R * r_scale;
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
                    .arc(0.0, 0.0, rr, a0, a1)
                    .stroke();
            }
        }
    } else {
        for &(r_scale, lw, _, _) in depth_rings {
            p = p
                .stroke_color(rgba_u8(100, 116, 139, 68))
                .line_width(lw * 0.7)
                .begin_path()
                .arc(0.0, 0.0, AIO_LOCAL_R * r_scale, 0.0, TAU)
                .stroke();
        }
    }

    // 5. Center Pulsing Aura Diamond Glyph + Glass Lens Sheen
    let glyph_r = AIO_LOCAL_R * 0.18;
    let pulse = if active {
        0.82 + 0.18 * (anim_time * 2.2).sin()
    } else {
        0.35
    };
    let core_col = if active && avg_luma > 8 {
        rgba_u8(
            avg[0].saturating_add(65),
            avg[1].saturating_add(65),
            avg[2].saturating_add(65),
            (232.0 * pulse) as u8,
        )
    } else {
        rgba_u8(100, 116, 139, 135)
    };
    p.stroke_color(core_col)
        .line_width(1.5)
        .begin_path()
        .move_to(0.0, -glyph_r)
        .line_to(glyph_r * 0.82, 0.0)
        .line_to(0.0, glyph_r)
        .line_to(-glyph_r * 0.82, 0.0)
        .close_path()
        .stroke()
        .fill_color(rgba_u8(255, 255, 255, 32))
        .begin_path()
        .arc(0.0, 0.0, AIO_LOCAL_R * 0.80, -PI * 0.88, -PI * 0.15)
        .close_path()
        .fill()
        .restore()
}

/// Individual 3D Extruded DDR5 RAM Stick (white heatspreader in Light Mode, gunmetal in Dark Mode)
/// with glowing vertical ARGB diffuser spine on `+Z` and `+Y`.
#[allow(clippy::too_many_arguments)]
fn draw_3d_ram_stick(
    mut p: Painter,
    cam: &OrbitCamera,
    mat: &ChassisMaterials,
    center: Vec3,
    half: Vec3,
    stick_idx: usize,
    leds: &[[u8; 3]],
    active: bool,
) -> Painter {
    let stroke = rgba_arr(mat.frame_stroke);
    p = draw_shaded_box_3d(p, cam, center, half, mat.ram_body, stroke, 0.8, mat.is_dark);

    // Front `+Z` luminous ARGB light diffuser bar
    if cam.face_facing(center.add(Vec3::new(0.0, 0.0, half.z)), Vec3::Z) > 0.0 {
        let bx = half.x * 0.56;
        let by = half.y * 0.90;
        let fz = center.z + half.z + 0.002;
        let bar_q = cam.project_quad([
            Vec3::new(center.x - bx, center.y + by, fz),
            Vec3::new(center.x + bx, center.y + by, fz),
            Vec3::new(center.x + bx, center.y - by, fz),
            Vec3::new(center.x - bx, center.y - by, fz),
        ]);
        if active && !leds.is_empty() {
            let mut grad = CanvasGradient::linear(
                point(px(bar_q[0].0), px(bar_q[0].1)),
                point(px(bar_q[3].0), px(bar_q[3].1)),
            );
            for step in 0..=5 {
                let u = step as f32 / 5.0;
                let raw = sample_led_linear(leds, (u + (stick_idx as f32) * 0.09).rem_euclid(1.0));
                let [r, g, b] = enhance_led_for_theme(raw, mat.is_dark);
                grad = grad.add_color_stop(percentage(u), rgba_u8(r, g, b, 248));
            }
            p = path_quad(p.fill_style(grad), bar_q).fill();
        } else {
            p = path_quad(p.fill_color(rgb(mat.ram_off_bar)), bar_q).fill();
        }
    }

    p
}

/// Live 3D Motherboard VRM I/O Armor Lightbar + Chipset Aura Emblem + Lower Edge Accent.
fn draw_3d_motherboard_rgb(
    mut p: Painter,
    cam: &OrbitCamera,
    mat: &ChassisMaterials,
    pl: &ResolvedZone3D,
    leds: &[[u8; 3]],
    active: bool,
) -> Painter {
    let c = pl.world_center;
    let mh = pl.world_half;
    if cam.face_facing(c, Vec3::Z) <= 0.0 {
        return p;
    }

    let raw_avg = if active { average_rgb(leds) } else { [0, 0, 0] };
    let lit = active && rgb_luma(raw_avg) > 6;
    let [c0, c1, c2] = if lit {
        [
            enhance_led_for_theme(sample_led_linear(leds, 0.15), mat.is_dark),
            enhance_led_for_theme(sample_led_linear(leds, 0.50), mat.is_dark),
            enhance_led_for_theme(sample_led_linear(leds, 0.85), mat.is_dark),
        ]
    } else {
        let off = shade_rgb_u8(mat.ram_off_bar, Vec3::Z, mat.is_dark);
        [off; 3]
    };

    if lit {
        let pc = cam.project(c);
        let avg_vis = enhance_led_for_theme(raw_avg, mat.is_dark);
        let gr = (mh.x.max(mh.y) * 1.45 * pc.scale).clamp(28.0, 110.0);
        p = fill_radial_glow(
            p,
            pc.x,
            pc.y,
            8.0,
            gr,
            avg_vis,
            if mat.is_dark { 50 } else { 38 },
            None,
        );
    }

    let z = c.z + 0.004;
    // Left VRM vertical ARGB accent strip
    let vrm_q = cam.project_quad([
        Vec3::new(c.x - mh.x * 0.86, c.y + mh.y * 0.86, z),
        Vec3::new(c.x - mh.x * 0.78, c.y + mh.y * 0.86, z),
        Vec3::new(c.x - mh.x * 0.78, c.y - mh.y * 0.25, z),
        Vec3::new(c.x - mh.x * 0.86, c.y - mh.y * 0.25, z),
    ]);
    let vrm_g = linear_grad_3(
        vrm_q[0].0,
        vrm_q[0].1,
        vrm_q[3].0,
        vrm_q[3].1,
        rgb_u8(c0[0], c0[1], c0[2]),
        0.5,
        rgb_u8(c1[0], c1[1], c1[2]),
        rgb_u8(c2[0], c2[1], c2[2]),
    );
    p = path_quad(p.fill_style(vrm_g), vrm_q).fill();

    // Lower board edge horizontal ARGB bar
    let bot_q = cam.project_quad([
        Vec3::new(c.x - mh.x * 0.84, c.y - mh.y * 0.78, z),
        Vec3::new(c.x + mh.x * 0.84, c.y - mh.y * 0.78, z),
        Vec3::new(c.x + mh.x * 0.84, c.y - mh.y * 0.86, z),
        Vec3::new(c.x - mh.x * 0.84, c.y - mh.y * 0.86, z),
    ]);
    let bot_g = linear_grad_3(
        bot_q[0].0,
        bot_q[0].1,
        bot_q[1].0,
        bot_q[1].1,
        rgb_u8(c0[0], c0[1], c0[2]),
        0.5,
        rgb_u8(c1[0], c1[1], c1[2]),
        rgb_u8(c2[0], c2[1], c2[2]),
    );
    p = path_quad(p.fill_style(bot_g), bot_q).fill();

    // Lower-right Chipset Aura diamond emblem
    let d_cx = c.x + mh.x * 0.62;
    let d_cy = c.y - mh.y * 0.44;
    let dr = 0.042;
    fill_stroke_quad_3d(
        p,
        cam,
        [
            Vec3::new(d_cx, d_cy + dr, z + 0.002),
            Vec3::new(d_cx + dr, d_cy, z + 0.002),
            Vec3::new(d_cx, d_cy - dr, z + 0.002),
            Vec3::new(d_cx - dr, d_cy, z + 0.002),
        ],
        rgb_u8(c1[0], c1[1], c1[2]),
        None,
    )
}

/// 3D Frosted Silicone Neon Diffuser Rail along glass bezel or PSU shroud edge.
fn draw_3d_led_strip(
    mut p: Painter,
    cam: &OrbitCamera,
    mat: &ChassisMaterials,
    pl: &ResolvedZone3D,
    leds: &[[u8; 3]],
    active: bool,
) -> Painter {
    let c = pl.world_center;
    let sh = pl.world_half;
    let stroke = rgba_arr(mat.frame_stroke);

    // 4 ambient glow pools along the strip in 3D space
    if active && !leds.is_empty() {
        for i in 0..4usize {
            let frac = (i as f32 + 0.5) / 4.0;
            let raw = sample_led_linear(leds, frac);
            if rgb_luma(raw) > 10 {
                let col = enhance_led_for_theme(raw, mat.is_dark);
                let pt = cam.project(Vec3::new(
                    c.x - sh.x + frac * (sh.x * 2.0),
                    c.y,
                    c.z,
                ));
                p = fill_radial_glow(
                    p,
                    pt.x,
                    pt.y,
                    2.0,
                    26.0,
                    col,
                    if mat.is_dark { 62 } else { 46 },
                    Some((0.55, 18)),
                );
            }
        }
    }

    // 3D Aluminum/Silver Rail Housing + End Caps
    p = draw_shaded_box_3d(p, cam, c, sh, mat.strip_housing, stroke, 0.85, mat.is_dark);
    for &sign in &[-1.0_f32, 1.0] {
        p = draw_shaded_box_3d(
            p,
            cam,
            Vec3::new(c.x + sign * (sh.x - 0.015), c.y, c.z),
            Vec3::new(0.022, sh.y * 1.12, sh.z * 1.12),
            mat.strip_cap,
            stroke,
            0.75,
            mat.is_dark,
        );
    }

    // Glowing Silicone Diffuser Face on `+Z` and `+Y`
    let draw_diffuser = |p: Painter, pts: [Vec3; 4]| -> Painter {
        let q = cam.project_quad(pts);
        if active && !leds.is_empty() {
            let mut grad = CanvasGradient::linear(
                point(px(q[0].0), px(q[0].1)),
                point(px(q[1].0), px(q[1].1)),
            );
            for s in 0..=10usize {
                let u = s as f32 / 10.0;
                let [r, g, b] = enhance_led_for_theme(sample_led_linear(leds, u), mat.is_dark);
                grad = grad.add_color_stop(percentage(u), rgba_u8(r, g, b, 248));
            }
            path_quad(p.fill_style(grad), q).fill()
        } else {
            path_quad(p.fill_color(rgb(mat.strip_off)), q).fill()
        }
    };

    if cam.face_facing(c.add(Vec3::new(0.0, 0.0, sh.z)), Vec3::Z) > 0.0 {
        let fz = c.z + sh.z + 0.002;
        p = draw_diffuser(
            p,
            [
                Vec3::new(c.x - sh.x * 0.94, c.y + sh.y * 0.65, fz),
                Vec3::new(c.x + sh.x * 0.94, c.y + sh.y * 0.65, fz),
                Vec3::new(c.x + sh.x * 0.94, c.y - sh.y * 0.65, fz),
                Vec3::new(c.x - sh.x * 0.94, c.y - sh.y * 0.65, fz),
            ],
        );
    }
    if cam.face_facing(c.add(Vec3::new(0.0, sh.y, 0.0)), Vec3::Y) > 0.0 {
        let ty = c.y + sh.y + 0.002;
        p = draw_diffuser(
            p,
            [
                Vec3::new(c.x - sh.x * 0.94, ty, c.z - sh.z * 0.65),
                Vec3::new(c.x + sh.x * 0.94, ty, c.z - sh.z * 0.65),
                Vec3::new(c.x + sh.x * 0.94, ty, c.z + sh.z * 0.65),
                Vec3::new(c.x - sh.x * 0.94, ty, c.z + sh.z * 0.65),
            ],
        );
    }

    p
}

// ===========================================================================
// 8. Interactive Selection Overlays, Floating Zone Pills & Resize Handles
// ===========================================================================

#[derive(Clone, Copy)]
struct SelectionFlags {
    active: bool,
    is_selected: bool,
    is_hovered: bool,
    is_dragging: bool,
    edit_layout: bool,
}

#[allow(clippy::too_many_arguments)]
fn draw_zone_selection_overlay(
    mut p: Painter,
    cam: &OrbitCamera,
    pl: &ResolvedZone3D,
    zone: &ZoneConfig,
    leds: &[[u8; 3]],
    flags: SelectionFlags,
    mat: &ChassisMaterials,
    lang: ResolvedLang,
    font_pill: &str,
) -> Painter {
    let [ar, ag, ab] = mat.accent_rgb;
    let (stroke_col, lw, tint_alpha) = if flags.is_dragging {
        (rgba_u8(ar, ag, ab, 250), 2.0, 26u8)
    } else if flags.is_selected {
        (rgba_u8(ar, ag, ab, 228), 1.6, 14u8)
    } else if flags.is_hovered {
        if mat.is_dark {
            (rgba_u8(226, 232, 240, 215), 1.35, 10u8)
        } else {
            (rgba_u8(15, 23, 42, 185), 1.35, 12u8)
        }
    } else {
        (rgba_u8(ar, ag, ab, 108), 1.0, 6u8)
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
            .move_to(x0, y0 + arm)
            .line_to(x0, y0)
            .line_to(x0 + arm, y0)
            .move_to(x1 - arm, y0)
            .line_to(x1, y0)
            .line_to(x1, y0 + arm)
            .move_to(x1, y1 - arm)
            .line_to(x1, y1)
            .line_to(x1 - arm, y1)
            .move_to(x0 + arm, y1)
            .line_to(x0, y1)
            .line_to(x0, y1 - arm)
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
    let est_char_w: f32 = label
        .chars()
        .map(|c| if c.is_ascii() { 6.2 } else { 10.6 })
        .sum();
    let (pill_w, pill_h) = ((est_char_w + 24.0).clamp(52.0, 178.0), 19.0);
    let pb = pl.primary_box;
    let prefer_above = pb.y - pill_h - 4.0;
    let px_clamped =
        (pb.x + (pb.w - pill_w) * 0.5).clamp(8.0, (cam.stage_w - pill_w - 8.0).max(8.0));
    let py_clamped = if prefer_above >= 8.0 {
        prefer_above
    } else {
        pb.y + pb.h + 4.0
    }
    .clamp(8.0, (cam.stage_h - pill_h - 8.0).max(8.0));

    let border_col = if flags.is_selected || flags.is_dragging {
        rgb(mat.accent_hex)
    } else {
        rgba_arr(mat.pill_border)
    };
    p = fill_stroke_rrect(
        p,
        px_clamped,
        py_clamped,
        pill_w,
        pill_h,
        pill_h * 0.5,
        rgba_arr(mat.pill_bg),
        border_col,
        1.0,
    );

    let avg = if flags.active { average_rgb(leds) } else { [0, 0, 0] };
    let dot_col = if flags.active && rgb_luma(avg) > 12 {
        let c = enhance_led_for_theme(avg, mat.is_dark);
        rgb_u8(c[0], c[1], c[2])
    } else {
        rgb(0x64748B)
    };
    path_circle(
        p.fill_color(dot_col),
        px_clamped + 9.0,
        py_clamped + pill_h * 0.5,
        3.0,
    )
    .fill()
    .font(font_pill)
    .fill_color(rgb(mat.pill_text))
    .text_align(CanvasTextAlign::Left)
    .text_baseline(CanvasTextBaseline::Middle)
    .fill_text(&label, px_clamped + 16.0, py_clamped + pill_h * 0.5 + 0.3)
}

fn draw_chassis_resize_handles(
    mut p: Painter,
    cam: &OrbitCamera,
    mat: &ChassisMaterials,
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

    let [ar, ag, ab] = mat.accent_rgb;
    let grips = chassis_resize_grip_points(cam);
    let draw_edge_pill = |p: Painter, cx: f32, cy: f32, pw: f32, ph: f32, highlight: bool| {
        let fill = if highlight {
            rgba_u8(ar, ag, ab, 225)
        } else {
            rgba_u8(mat.pill_bg[0], mat.pill_bg[1], mat.pill_bg[2], 205)
        };
        let stroke = if highlight {
            rgba_u8(255, 255, 255, 215)
        } else {
            rgba_u8(ar, ag, ab, 145)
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

    for (edge, (gx, gy)) in grips {
        if !show_all && active_edge != Some(edge) {
            continue;
        }
        let hi = active_edge == Some(edge);
        match edge {
            ResizeEdge::Left | ResizeEdge::Right => {
                let (pw, ph) = if hi { (7.0, 42.0) } else { (5.0, 32.0) };
                p = draw_edge_pill(p, gx, gy, pw, ph, hi);
            }
            ResizeEdge::Bottom => {
                let (pw, ph) = if hi { (46.0, 6.5) } else { (34.0, 5.0) };
                p = draw_edge_pill(p, gx, gy, pw, ph, hi);
            }
            ResizeEdge::BottomRight => {
                let r = if hi { 7.5 } else { 5.5 };
                p = path_circle(
                    p.fill_color(if hi {
                        rgba_u8(ar, ag, ab, 235)
                    } else {
                        rgba_u8(mat.pill_bg[0], mat.pill_bg[1], mat.pill_bg[2], 215)
                    })
                    .stroke_color(if hi {
                        rgba_u8(255, 255, 255, 220)
                    } else {
                        rgba_u8(ar, ag, ab, 165)
                    })
                    .line_width(1.3),
                    gx,
                    gy,
                    r,
                )
                .fill()
                .stroke();
            }
        }
    }

    if resizing_edge.is_some() {
        let label = format!(
            "{}% × {}%",
            (props.width * 100.0).round() as u32,
            (props.height * 100.0).round() as u32
        );
        let (pill_w, pill_h) = (96.0, 20.0);
        let top_c = cam.project_xy(Vec3::new(0.0, cam.half_extents.y, 0.0));
        let px_x = (top_c.0 - pill_w * 0.5).clamp(8.0, cam.stage_w - pill_w - 8.0);
        let px_y = (top_c.1 - pill_h - 8.0).max(6.0);
        p = fill_stroke_rrect(
            p,
            px_x,
            px_y,
            pill_w,
            pill_h,
            10.0,
            rgba_u8(mat.pill_bg[0], mat.pill_bg[1], mat.pill_bg[2], 242),
            rgba_u8(ar, ag, ab, 210),
            1.1,
        )
        .font(font_pill)
        .fill_color(rgb(mat.accent_hex))
        .text_align(CanvasTextAlign::Center)
        .text_baseline(CanvasTextBaseline::Middle)
        .fill_text(&label, px_x + pill_w * 0.5, px_y + pill_h * 0.5);
    }

    p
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
// 10. 3D Geometry, Orbit Framing, Dual-Theme & Hit-Testing Unit Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::config::EffectConfig;
    use crate::ui::preview_3d::rgb_luminance;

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
        let cam = OrbitCamera::fit(
            920.0,
            h,
            chassis_half_extents(props),
            DEFAULT_YAW,
            DEFAULT_PITCH,
        );
        for &(nx, ny) in &[(0.08, 0.10), (0.50, 0.50), (0.92, 0.90), (0.42, 0.65)] {
            let (sx, sy) = cam.norm_to_screen(nx, ny);
            let (rx, ry) = cam.screen_to_norm(sx, sy);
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
            let half = chassis_half_extents(props);
            for &w in &[420.0_f32, 720.0, 920.0, 1280.0] {
                let cam = OrbitCamera::fit(w, h, half, DEFAULT_YAW, DEFAULT_PITCH);
                let placements = compute_zone_placements_3d(&cam, &cfg, None);
                assert_eq!(placements.len(), 3);

                let big_fan = placements.iter().find(|p| p.zone_id == "argb-2").unwrap();
                assert_eq!(
                    big_fan.render_mode,
                    RenderPlacementMode::FanAutoSplitTopSide
                );
                assert_eq!(big_fan.fan_units.len(), 5);
                assert_eq!(big_fan.hit_boxes.len(), 2);

                // Verify rear, horizontal deck, and right side-wall 120mm fans share identical physical 3D radius
                let rear_fan = placements.iter().find(|p| p.zone_id == "argb-1").unwrap();
                let rear_r = rear_fan.fan_units[0].world_r;
                let deck_r = big_fan
                    .fan_units
                    .iter()
                    .find(|u| u.group == 0)
                    .unwrap()
                    .world_r;
                let side_r = big_fan
                    .fan_units
                    .iter()
                    .find(|u| u.group == 1)
                    .unwrap()
                    .world_r;
                assert!(
                    (deck_r - side_r).abs() < 0.005 && (rear_r - side_r).abs() < 0.005,
                    "120mm 3D world radii diverged at w={w} props={props:?}: rear={rear_r} deck={deck_r} side={side_r}"
                );

                for pl in &placements {
                    for b in &pl.hit_boxes {
                        assert!(b.x >= 0.0 && b.x + b.w <= w, "X overflow at w={w}: {b:?}");
                        assert!(b.y >= 0.0 && b.y + b.h <= h, "Y overflow at h={h}: {b:?}");
                    }
                }

                let gpu = placements.iter().find(|p| p.zone_id == "gpu-0").unwrap();
                let hit = hit_test_placements_3d(&cam, &placements, gpu.cx, gpu.cy);
                assert_eq!(hit.map(|p| p.zone_id.as_str()), Some("gpu-0"));
                assert!(hit_test_placements_3d(&cam, &placements, 4.0, 4.0).is_none());

                let grips = chassis_resize_grip_points(&cam);
                assert_eq!(
                    hit_test_resize_edge(&cam, grips[1].1.0, grips[1].1.1),
                    Some(ResizeEdge::Left)
                );
                assert_eq!(
                    hit_test_resize_edge(&cam, grips[2].1.0, grips[2].1.1),
                    Some(ResizeEdge::Right)
                );
                assert_eq!(
                    hit_test_resize_edge(&cam, grips[3].1.0, grips[3].1.1),
                    Some(ResizeEdge::Bottom)
                );
            }
        }

        let props = ChassisProportions::MID_TOWER;
        let h = stage_height_for_props(props);
        let cam = OrbitCamera::fit(
            860.0,
            h,
            chassis_half_extents(props),
            DEFAULT_YAW,
            DEFAULT_PITCH,
        );
        for &mount in ChassisMount::FAN_MOUNTS {
            cfg.zones[1].layout = Some(ChassisSlotLayout::clamped(0.5, 0.5, mount));
            cfg.zones[2].layout =
                Some(ChassisSlotLayout::clamped(0.45, 0.62, ChassisMount::GpuVertical));
            let placements = compute_zone_placements_3d(&cam, &cfg, None);
            for pl in &placements {
                for b in &pl.hit_boxes {
                    assert!(
                        b.x >= 0.0 && b.x + b.w <= 860.0,
                        "mount {mount:?} X overflow: {b:?}"
                    );
                    assert!(
                        b.y >= 0.0 && b.y + b.h <= h,
                        "mount {mount:?} Y overflow: {b:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn orbit_360_yaw_and_pitch_keeps_all_components_valid_and_hittable() {
        let cfg = sample_real_rig_config();
        let props = ChassisProportions::MID_TOWER;
        let h = stage_height_for_props(props);
        let half = chassis_half_extents(props);

        for yaw_deg in (0..360).step_by(30) {
            let yaw = (yaw_deg as f32).to_radians();
            for &pitch in &[MIN_PITCH, -0.20, DEFAULT_PITCH, 0.65, MAX_PITCH] {
                let cam = OrbitCamera::fit(860.0, h, half, yaw, pitch);
                let placements = compute_zone_placements_3d(&cam, &cfg, None);
                assert_eq!(placements.len(), 3);
                for pl in &placements {
                    assert!(pl.cx.is_finite() && pl.cy.is_finite() && pl.depth > 0.2);
                    for b in &pl.hit_boxes {
                        assert!(b.x >= 0.0 && b.x + b.w <= 860.0, "yaw={yaw_deg} pitch={pitch}: {b:?}");
                        assert!(b.y >= 0.0 && b.y + b.h <= h, "yaw={yaw_deg} pitch={pitch}: {b:?}");
                    }
                }
            }
        }

        // Front-3/4 view cleanly hits GPU; straight-behind 180-deg view occludes behind steel back panel
        let cam_front = OrbitCamera::fit(860.0, h, half, DEFAULT_YAW, DEFAULT_PITCH);
        let pl_front = compute_zone_placements_3d(&cam_front, &cfg, None);
        let gpu_front = pl_front.iter().find(|p| p.zone_id == "gpu-0").unwrap();
        assert_eq!(
            hit_test_placements_3d(&cam_front, &pl_front, gpu_front.cx, gpu_front.cy)
                .map(|p| p.zone_id.as_str()),
            Some("gpu-0")
        );

        let cam_back = OrbitCamera::fit(860.0, h, half, PI, 0.15);
        let pl_back = compute_zone_placements_3d(&cam_back, &cfg, None);
        let gpu_back = pl_back.iter().find(|p| p.zone_id == "gpu-0").unwrap();
        assert!(
            hit_test_placements_3d(&cam_back, &pl_back, gpu_back.cx, gpu_back.cy).is_none(),
            "rear steel dual-chamber panel should occlude clicks from 180-deg behind"
        );
    }

    #[test]
    fn light_mode_produces_snow_white_chassis_and_both_themes_render_cleanly() {
        let light = materials_for(false);
        let dark = materials_for(true);
        assert!(rgb_luminance(light.case_exterior) > 0xE0);
        assert!(rgb_luminance(light.fan_frame_top) > 0xE0);
        assert!(rgb_luminance(light.gpu_shroud) > 0xE0);
        assert!(rgb_luminance(dark.case_exterior) < 0x30);
        assert!(rgb_luminance(dark.fan_frame_top) < 0x30);
        assert!(rgb_luminance(dark.gpu_shroud) < 0x30);

        // Exercise the complete 3D rendering pipeline across Light & Dark themes and multiple angles
        let mut cfg = sample_real_rig_config();
        cfg.zones.push(ZoneConfig {
            id: "aio-0".to_string(),
            controller_id: "aura-usb".to_string(),
            hw_channel: 3,
            name: "AIO Pump".to_string(),
            kind: ZoneKind::AioPump,
            enabled: true,
            device_count: 1,
            led_count: 16,
            max_leds: 60,
            parallel_units: true,
            effect: EffectConfig::default(),
            layout: None,
        });
        cfg.zones.push(ZoneConfig {
            id: "ram-0".to_string(),
            controller_id: "aura-usb".to_string(),
            hw_channel: 4,
            name: "DDR5".to_string(),
            kind: ZoneKind::Ram,
            enabled: true,
            device_count: 4,
            led_count: 8,
            max_leds: 32,
            parallel_units: true,
            effect: EffectConfig::default(),
            layout: None,
        });
        cfg.zones.push(ZoneConfig {
            id: "mb-0".to_string(),
            controller_id: "aura-usb".to_string(),
            hw_channel: 5,
            name: "Motherboard".to_string(),
            kind: ZoneKind::Motherboard,
            enabled: true,
            device_count: 1,
            led_count: 12,
            max_leds: 32,
            parallel_units: true,
            effect: EffectConfig::default(),
            layout: None,
        });
        cfg.zones.push(ZoneConfig {
            id: "strip-0".to_string(),
            controller_id: "aura-usb".to_string(),
            hw_channel: 6,
            name: "Neon Strip".to_string(),
            kind: ZoneKind::LedStrip,
            enabled: true,
            device_count: 1,
            led_count: 24,
            max_leds: 60,
            parallel_units: true,
            effect: EffectConfig::default(),
            layout: None,
        });

        let frame = LiveFrameSnapshot {
            frame_seq: 42,
            anim_time: 1.5,
            zone_leds: cfg
                .zones
                .iter()
                .map(|z| vec![[0, 229, 255]; z.led_count as usize])
                .collect(),
            audio_peak: 0.25,
        };
        let props = ChassisProportions::MID_TOWER;
        let h = stage_height_for_props(props);

        for &is_dark in &[false, true] {
            for &(yaw, pitch) in &[
                (DEFAULT_YAW, DEFAULT_PITCH),
                (DEFAULT_YAW, -0.45),
                (PI * 0.85, 0.30),
                (-0.75, 0.70),
            ] {
                let ctx = StageRenderCtx {
                    w: 920.0,
                    h,
                    props,
                    yaw,
                    pitch,
                    lang: ResolvedLang::EnUs,
                    is_dark,
                    edit_layout: false,
                    cfg: &cfg,
                    frame: &frame,
                    target: &EditTarget::Zone("gpu-0".to_string()),
                    hovered_id: Some("argb-2"),
                    dragging_id: None,
                    live_drag: None,
                    hovered_edge: None,
                    resizing_edge: None,
                    font_empty: "500 12px sans-serif",
                    font_pill: "500 10.5px sans-serif",
                    font_gpu_badge: "700 9px sans-serif",
                };
                let _painter = draw_3d_chassis_stage(&ctx);
            }
        }
    }
}
