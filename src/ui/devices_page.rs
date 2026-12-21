//! Devices, Live Cooling Telemetry & Clean Lighting Zone Management page.
//!
//! Displays:
//! 1. Multi-vendor GPU Telemetry Card (NVIDIA NVML Temp/Load/Power/VRAM/Per-Fan RPM & %,
//!    Zero-RPM stop detection, AMD ADL/DXGI, Intel DXGI) with adaptive Light & Dark styling.
//! 2. Motherboard & Case Fan RPM Card (pure user-mode HWiNFO64 Shared Memory +
//!    LibreHardwareMonitor/OpenHardwareMonitor WMI by default, plus optional opt-in
//!    signed PawnIO hardware sensor support when enabled in Settings).
//! 3. System Processor (with live CPU package/Tctl temperature when available) & Memory Cards.
//! 4. Connected Lighting Controllers & clean two-layer Zone Cards:
//!    - Primary face: hardware icon, live RGB status dot, friendly name, human status subtitle,
//!      direct Zone Lighting switch, and "Tune Lights ->" Studio shortcut.
//!    - Collapsed-by-default "Hardware Calibration" accordion for renaming, zone kind,
//!      LED count, and visual unit count adjustments.

use nsh_base::{button, input, switch};
use nsh_core::prelude::*;

use crate::engine::config::{EffectMode, ZoneConfig, ZoneKind};
use crate::engine::ControllerStatus;
use crate::i18n::{self, ResolvedLang, TextKey, tr};
use crate::store;
use crate::telemetry::{
    GpuFanTelemetry, GpuTelemetry, MotherboardFanTelemetry, PawnIoInstallStage, PawnIoState,
};
use crate::ui::controls::{
    action_button, card, labeled_slider, refresh_devices_button, section_title,
};
use crate::ui::icons::{
    self, ICON_ARROW_RIGHT, ICON_CHEVRON_DOWN, ICON_CHEVRON_UP, ICON_CPU, ICON_DEVICES, ICON_FAN,
    ICON_GAUGE, ICON_GPU, ICON_INFO, ICON_MEMORY, ICON_REFRESH, ICON_SETTINGS, ICON_THERMOMETER,
    ICON_ZAP, svg_icon_adaptive, svg_icon_adaptive_reactive,
};
use crate::ui::theme;

pub fn devices_page() -> impl IntoElement {
    view()
        .w_full()
        .max_w(px(1160.0))
        .gap_6()
        .child(page_header())
        .child(telemetry_section())
        .child(controller_and_zones_section())
}

fn page_header() -> impl IntoElement {
    view()
        .flex_row()
        .items_center()
        .justify_between()
        .gap_4()
        .child(
            view()
                .gap_1()
                .child(
                    text(move || tr(store::lang(), TextKey::DevicesTitle))
                        .text_xl()
                        .font_weight(FontWeight::BOLD)
                        .text_color(theme::text_primary()),
                )
                .child(
                    text(move || tr(store::lang(), TextKey::DevicesSubtitle))
                        .text_xs()
                        .text_color(theme::text_secondary()),
                ),
        )
        .child(refresh_devices_button())
}

// ---------------------------------------------------------------------------
// Section 1 — Live Cooling & Fan Speeds Dashboard
// ---------------------------------------------------------------------------

fn telemetry_section() -> impl IntoElement {
    view()
        .gap_3p5()
        .child(section_title(move || {
            tr(store::lang(), TextKey::SectionTelemetry)
        }))
        .child(
            when(
                || store::state().with(|s| s.telemetry.get().gpu.is_some()),
                gpu_telemetry_card,
            )
            .otherwise(no_gpu_card),
        )
        .child(motherboard_fans_card())
        .child(cpu_memory_card())
}

fn gpu_telemetry_card() -> impl IntoElement {
    let gpu_sig = computed(|| store::state().with(|s| s.telemetry.get().gpu.unwrap_or_default()));
    let fans_sig = computed(move || gpu_sig.get().fans);

    card()
        .gap_4()
        .child(
            // Header row: GPU model name + driver subtitle + vendor badge
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .gap_3()
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_3()
                        .min_w(px(0.0))
                        .flex_1()
                        .child(
                            view()
                                .size(px(36.0))
                                .flex_shrink_0()
                                .rounded(px(9.0))
                                .bg(theme::accent_cyan_dim())
                                .border_1()
                                .border_color(theme::border_default())
                                .items_center()
                                .justify_center()
                                .child(svg_icon_adaptive(ICON_GPU, 18.0, theme::accent_cyan())),
                        )
                        .child(
                            view()
                                .min_w(px(0.0))
                                .flex_1()
                                .gap_0p5()
                                .child(
                                    text(move || {
                                        let g = gpu_sig.get();
                                        if g.name.is_empty() {
                                            "GPU".to_string()
                                        } else {
                                            g.name
                                        }
                                    })
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .truncate()
                                    .text_color(theme::text_primary()),
                                )
                                .child(
                                    text(move || {
                                        let drv = gpu_sig.get().driver_version;
                                        if drv.is_empty() {
                                            "DXGI / User-Mode Telemetry".to_string()
                                        } else {
                                            format!("Driver {drv}")
                                        }
                                    })
                                    .text_xs()
                                    .tabular_nums()
                                    .text_color(theme::text_muted()),
                                ),
                        ),
                )
                .child(gpu_vendor_badge(gpu_sig)),
        )
        .child(
            // Responsive SaaS KPI metric grid (4 cols desktop -> 2x2 compact)
            view()
                .w_full()
                .grid()
                .grid_cols(move || {
                    if store::content_w() < 640.0 {
                        2u16
                    } else {
                        4u16
                    }
                })
                .gap_3()
                .child(gpu_temp_tile(gpu_sig))
                .child(gpu_load_tile(gpu_sig))
                .child(gpu_power_tile(gpu_sig))
                .child(gpu_vram_tile(gpu_sig)),
        )
        .child(
            // Per-Fan Live RPM & Duty % section
            view()
                .pt_3()
                .border_t_1()
                .border_color(theme::border_subtle())
                .gap_2p5()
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
                                .child(svg_icon_adaptive(ICON_FAN, 13.0, theme::accent_cyan()))
                                .child(
                                    text(move || tr(store::lang(), TextKey::TelemetryGpuFans))
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(theme::text_secondary()),
                                ),
                        )
                        .child(
                            text(move || {
                                let count = fans_sig.get().len();
                                if count > 0 {
                                    i18n::fan_count_fmt(store::lang(), count as u8)
                                } else {
                                    "--".to_string()
                                }
                            })
                            .text_xs()
                            .tabular_nums()
                            .text_color(theme::text_muted()),
                        ),
                )
                .child(
                    when(
                        move || !fans_sig.get().is_empty(),
                        move || {
                            view().gap_2p5().child(each(
                                move || fans_sig.get(),
                                |fan| fan.index,
                                |fan_sig, _| gpu_fan_row(fan_sig),
                            ))
                        },
                    )
                    .otherwise(|| {
                        view()
                            .px_3()
                            .py_2()
                            .rounded(px(8.0))
                            .bg(theme::bg_surface())
                            .border_1()
                            .border_color(theme::border_subtle())
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .child(
                                view()
                                    .flex_row()
                                    .items_center()
                                    .gap_2()
                                    .child(svg_icon_adaptive(ICON_FAN, 14.0, theme::text_muted()))
                                    .child(
                                        text(move || fan_prefix(store::lang(), 0))
                                            .text_xs()
                                            .text_color(theme::text_muted()),
                                    ),
                            )
                            .child(
                                text("-- RPM  ·  --%")
                                    .text_xs()
                                    .tabular_nums()
                                    .text_color(theme::text_muted()),
                            )
                    }),
                ),
        )
}

fn gpu_vendor_badge(gpu_sig: Memo<GpuTelemetry>) -> impl IntoElement {
    view()
        .px_2p5()
        .py_0p5()
        .rounded_full()
        .border_1()
        .border_color(move || vendor_badge_colors(&gpu_sig.get().vendor).0)
        .bg(move || vendor_badge_colors(&gpu_sig.get().vendor).1)
        .child(
            text(move || {
                let v = gpu_sig.get().vendor;
                if v.is_empty() {
                    "GPU".to_string()
                } else {
                    v
                }
            })
            .text_xs()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(move || vendor_badge_colors(&gpu_sig.get().vendor).0),
        )
}

fn gpu_temp_tile(gpu_sig: Memo<GpuTelemetry>) -> impl IntoElement {
    metric_tile_shell()
        .child(
            view()
                .flex_row()
                .items_center()
                .gap_1p5()
                .child(svg_icon_adaptive_reactive(
                    ICON_THERMOMETER,
                    13.0,
                    move || thermal_color_adaptive(gpu_sig.get().temp_c.map(|t| t as f32)),
                ))
                .child(
                    text(move || tr(store::lang(), TextKey::TelemetryGpuTemp))
                        .text_xs()
                        .text_color(theme::text_muted()),
                ),
        )
        .child(
            text(move || match gpu_sig.get().temp_c {
                Some(t) => format!("{t}°C"),
                None => "--".to_string(),
            })
            .text_lg()
            .font_weight(FontWeight::BOLD)
            .tabular_nums()
            .text_color(move || thermal_color_adaptive(gpu_sig.get().temp_c.map(|t| t as f32))),
        )
        .child(
            view()
                .w_full()
                .h(px(4.0))
                .rounded_full()
                .bg(theme::bg_track())
                .overflow_hidden()
                .child(
                    view()
                        .h_full()
                        .rounded_full()
                        .bg(move || thermal_color_adaptive(gpu_sig.get().temp_c.map(|t| t as f32)))
                        .style_with(move |s| {
                            let frac = gpu_sig
                                .get()
                                .temp_c
                                .map(|t| (t as f32 / 100.0).clamp(0.0, 1.0))
                                .unwrap_or(0.0);
                            s.w(relative(frac))
                        }),
                ),
        )
}

fn gpu_load_tile(gpu_sig: Memo<GpuTelemetry>) -> impl IntoElement {
    metric_tile_shell()
        .child(
            view()
                .flex_row()
                .items_center()
                .gap_1p5()
                .child(svg_icon_adaptive(ICON_GAUGE, 13.0, theme::accent_cyan()))
                .child(
                    text(move || tr(store::lang(), TextKey::TelemetryGpuLoad))
                        .text_xs()
                        .text_color(theme::text_muted()),
                ),
        )
        .child(
            text(move || match gpu_sig.get().util_gpu_pct {
                Some(u) => format!("{u}%"),
                None => "--".to_string(),
            })
            .text_lg()
            .font_weight(FontWeight::BOLD)
            .tabular_nums()
            .text_color(theme::text_primary()),
        )
        .child(gradient_progress_bar(
            move || {
                gpu_sig
                    .get()
                    .util_gpu_pct
                    .map(|u| u as f32 / 100.0)
                    .unwrap_or(0.0)
            },
            4.0,
            theme::accent_cyan(),
            theme::accent_violet(),
        ))
}

fn gpu_power_tile(gpu_sig: Memo<GpuTelemetry>) -> impl IntoElement {
    metric_tile_shell()
        .child(
            view()
                .flex_row()
                .items_center()
                .gap_1p5()
                .child(svg_icon_adaptive(ICON_ZAP, 13.0, theme::accent_amber()))
                .child(
                    text(move || tr(store::lang(), TextKey::TelemetryGpuPower))
                        .text_xs()
                        .text_color(theme::text_muted()),
                ),
        )
        .child(
            view()
                .flex_row()
                .items_baseline()
                .gap_1()
                .child(
                    text(move || match gpu_sig.get().power_w {
                        Some(w) => format!("{w:.0} W"),
                        None => "--".to_string(),
                    })
                    .text_lg()
                    .font_weight(FontWeight::BOLD)
                    .tabular_nums()
                    .text_color(theme::text_primary()),
                )
                .child(
                    text(move || match gpu_sig.get().power_limit_w {
                        Some(lim) if lim > 1.0 => format!("/ {lim:.0} W"),
                        _ => String::new(),
                    })
                    .text_xs()
                    .tabular_nums()
                    .text_color(theme::text_muted()),
                ),
        )
        .child(gradient_progress_bar(
            move || {
                let g = gpu_sig.get();
                match (g.power_w, g.power_limit_w) {
                    (Some(w), Some(lim)) if lim > 1.0 => w / lim,
                    (Some(w), None) => w / 350.0,
                    _ => 0.0,
                }
            },
            4.0,
            theme::accent_amber(),
            theme::accent_pink(),
        ))
}

fn gpu_vram_tile(gpu_sig: Memo<GpuTelemetry>) -> impl IntoElement {
    metric_tile_shell()
        .child(
            view()
                .flex_row()
                .items_center()
                .gap_1p5()
                .child(svg_icon_adaptive(ICON_MEMORY, 13.0, theme::accent_violet()))
                .child(
                    text(move || tr(store::lang(), TextKey::TelemetryVram))
                        .text_xs()
                        .text_color(theme::text_muted()),
                ),
        )
        .child(
            text(move || {
                let g = gpu_sig.get();
                match (g.vram_used_mb, g.vram_total_mb) {
                    (Some(used), Some(total)) if total > 0 => {
                        format!(
                            "{:.1} / {:.1} GiB",
                            used as f64 / 1024.0,
                            total as f64 / 1024.0
                        )
                    }
                    (None, Some(total)) if total > 0 => {
                        format!("{:.1} GiB", total as f64 / 1024.0)
                    }
                    (Some(used), None) => format!("{:.1} GiB", used as f64 / 1024.0),
                    _ => "--".to_string(),
                }
            })
            .text_sm()
            .font_weight(FontWeight::BOLD)
            .tabular_nums()
            .text_color(theme::text_primary()),
        )
        .child(gradient_progress_bar(
            move || {
                let g = gpu_sig.get();
                match (g.vram_used_mb, g.vram_total_mb) {
                    (Some(used), Some(total)) if total > 0 => used as f32 / total as f32,
                    _ => 0.0,
                }
            },
            4.0,
            theme::accent_violet(),
            theme::accent_cyan(),
        ))
}

fn gpu_fan_row(fan_sig: ReadSignal<GpuFanTelemetry>) -> impl IntoElement {
    let is_zero_rpm = move || {
        let f = fan_sig.get();
        f.duty_pct == Some(0) && f.rpm == Some(0)
    };

    view()
        .px_3()
        .py_2p5()
        .rounded(px(9.0))
        .bg(theme::bg_surface())
        .border_1()
        .border_color(theme::border_subtle())
        .gap_2()
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .gap_3()
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .child(svg_icon_adaptive_reactive(ICON_FAN, 15.0, move || {
                            if is_zero_rpm() {
                                theme::text_muted()
                            } else {
                                theme::accent_cyan()
                            }
                        }))
                        .child(
                            text(move || fan_prefix(store::lang(), fan_sig.get().index))
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(theme::text_primary()),
                        ),
                )
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .child(
                            text(move || {
                                let f = fan_sig.get();
                                if f.duty_pct == Some(0) && f.rpm == Some(0) {
                                    tr(store::lang(), TextKey::TelemetryFanZeroRpm).to_string()
                                } else {
                                    match f.rpm {
                                        Some(rpm) => format!("{rpm} RPM"),
                                        None => "-- RPM".to_string(),
                                    }
                                }
                            })
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .tabular_nums()
                            .text_color(move || {
                                if is_zero_rpm() {
                                    theme::text_secondary()
                                } else {
                                    theme::text_primary()
                                }
                            }),
                        )
                        .child(
                            view()
                                .px_2()
                                .py_0p5()
                                .rounded_full()
                                .border_1()
                                .border_color(move || {
                                    if is_zero_rpm() {
                                        theme::border_default()
                                    } else {
                                        theme::accent_cyan()
                                    }
                                })
                                .bg(move || {
                                    if is_zero_rpm() {
                                        theme::bg_elevated()
                                    } else {
                                        theme::accent_cyan_dim()
                                    }
                                })
                                .child(
                                    text(move || match fan_sig.get().duty_pct {
                                        Some(pct) => format!("{pct}%"),
                                        None => "--".to_string(),
                                    })
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .tabular_nums()
                                    .text_color(move || {
                                        if is_zero_rpm() {
                                            theme::text_muted()
                                        } else {
                                            theme::accent_cyan()
                                        }
                                    }),
                                ),
                        ),
                ),
        )
        .child(gradient_progress_bar(
            move || {
                fan_sig
                    .get()
                    .duty_pct
                    .map(|p| p as f32 / 100.0)
                    .unwrap_or(0.0)
            },
            6.0,
            theme::accent_cyan(),
            theme::accent_violet(),
        ))
}

fn no_gpu_card() -> impl IntoElement {
    card().child(
        view()
            .flex_row()
            .items_center()
            .gap_3()
            .child(
                view()
                    .size(px(32.0))
                    .flex_shrink_0()
                    .rounded(px(8.0))
                    .bg(theme::bg_surface())
                    .border_1()
                    .border_color(theme::border_subtle())
                    .items_center()
                    .justify_center()
                    .child(svg_icon_adaptive(ICON_INFO, 16.0, theme::text_muted())),
            )
            .child(
                text(move || tr(store::lang(), TextKey::TelemetryNoGpu))
                    .text_xs()
                    .text_color(theme::text_secondary()),
            ),
    )
}

// ---------------------------------------------------------------------------
// Motherboard & Case Fan RPM Card (HWiNFO64 / LHM WMI + Opt-In PawnIO)
// ---------------------------------------------------------------------------

fn motherboard_fans_card() -> impl IntoElement {
    let fans_sig = computed(|| store::state().with(|s| s.telemetry.get().motherboard_fans));
    let source_sig = computed(|| store::state().with(|s| s.telemetry.get().fan_sensor_source));
    let pawnio_state_sig = computed(|| store::state().with(|s| s.telemetry.get().pawnio_state));
    let stage_sig = computed(store::pawnio_install_stage);

    let is_busy = move || stage_sig.get().is_busy();
    let is_failed = move || matches!(stage_sig.get(), PawnIoInstallStage::Failed(_));
    let can_auto_install = move || {
        store::pawnio_enabled()
            && !is_busy()
            && (matches!(
                pawnio_state_sig.get(),
                PawnIoState::DriverNotInstalled | PawnIoState::ModulesMissing
            ) || is_failed())
    };

    card()
        .gap_3p5()
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .gap_3()
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_2p5()
                        .min_w(px(0.0))
                        .flex_1()
                        .child(
                            view()
                                .size(px(32.0))
                                .flex_shrink_0()
                                .rounded(px(8.0))
                                .bg(theme::accent_emerald_dim())
                                .border_1()
                                .border_color(theme::border_default())
                                .items_center()
                                .justify_center()
                                .child(svg_icon_adaptive(ICON_FAN, 16.0, theme::accent_emerald())),
                        )
                        .child(
                            text(move || tr(store::lang(), TextKey::TelemetryMbFans))
                                .text_sm()
                                .font_weight(FontWeight::SEMIBOLD)
                                .truncate()
                                .text_color(theme::text_primary()),
                        ),
                )
                .child(when(
                    move || !fans_sig.get().is_empty() && source_sig.get().is_some(),
                    move || {
                        view()
                            .flex_row()
                            .items_center()
                            .gap_2()
                            .flex_shrink_0()
                            .child(adaptive_pill(
                                move || {
                                    let src = source_sig.get().unwrap_or_default();
                                    format!(
                                        "{}: {src}",
                                        tr(store::lang(), TextKey::TelemetrySensorSource)
                                    )
                                },
                                theme::accent_emerald(),
                                theme::accent_emerald_dim(),
                                theme::border_default(),
                            ))
                            .child(
                                text(move || {
                                    i18n::fan_count_fmt(store::lang(), fans_sig.get().len() as u8)
                                })
                                .text_xs()
                                .tabular_nums()
                                .text_color(theme::text_muted()),
                            )
                    },
                )),
        )
        .child(
            when(
                move || !fans_sig.get().is_empty(),
                move || {
                    view()
                        .w_full()
                        .gap_2p5()
                        .child(
                            view()
                                .w_full()
                                .grid()
                                .grid_cols(move || {
                                    if store::content_w() < 620.0 {
                                        1u16
                                    } else {
                                        2u16
                                    }
                                })
                                .gap_2p5()
                                .child(each(
                                    move || fans_sig.get(),
                                    |f| f.name.clone(),
                                    |fan_sig, _| mb_fan_tile(fan_sig),
                                )),
                        )
                        .child(when(
                            move || {
                                is_busy()
                                    || (store::pawnio_enabled()
                                        && (matches!(
                                            pawnio_state_sig.get(),
                                            PawnIoState::DriverNotInstalled
                                                | PawnIoState::ModulesMissing
                                                | PawnIoState::Error(_)
                                        ) || is_failed()))
                            },
                            move || {
                                view()
                                    .w_full()
                                    .flex_row()
                                    .flex_wrap()
                                    .items_center()
                                    .justify_between()
                                    .gap_2()
                                    .child(
                                        when(is_busy, move || {
                                            view()
                                                .flex_row()
                                                .items_center()
                                                .gap_1p5()
                                                .child(
                                                    view()
                                                        .size(px(13.0))
                                                        .items_center()
                                                        .justify_center()
                                                        .child(svg_icon_adaptive(
                                                            ICON_REFRESH,
                                                            12.0,
                                                            theme::accent_cyan(),
                                                        ))
                                                        .animate_spin(),
                                                )
                                                .child(
                                                    text(move || {
                                                        i18n::pawnio_stage_label(
                                                            store::lang(),
                                                            &stage_sig.get(),
                                                        )
                                                    })
                                                    .text_xs()
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(theme::accent_cyan()),
                                                )
                                        })
                                        .otherwise(move || {
                                            view().flex_1().min_w(px(0.0)).child(
                                                text(move || {
                                                    let lang = store::lang();
                                                    match stage_sig.get() {
                                                        PawnIoInstallStage::Failed(err) => err,
                                                        _ => match pawnio_state_sig.get() {
                                                            PawnIoState::DriverNotInstalled => tr(
                                                                lang,
                                                                TextKey::TelemetryPawnIoDriverMissingHint,
                                                            )
                                                            .to_string(),
                                                            PawnIoState::ModulesMissing => tr(
                                                                lang,
                                                                TextKey::TelemetryPawnIoModulesMissingHint,
                                                            )
                                                            .to_string(),
                                                            PawnIoState::Error(_) => tr(
                                                                lang,
                                                                TextKey::TelemetryPawnIoErrorHint,
                                                            )
                                                            .to_string(),
                                                            _ => String::new(),
                                                        },
                                                    }
                                                })
                                                .text_xs()
                                                .text_color(theme::text_muted()),
                                            )
                                        }),
                                    )
                                    .child(when(can_auto_install, move || {
                                        view().flex_shrink_0().child(action_button(
                                            move || {
                                                let key = if is_failed() {
                                                    TextKey::BtnRetryInstall
                                                } else {
                                                    TextKey::BtnInstallPawnIo
                                                };
                                                tr(store::lang(), key)
                                            },
                                            true,
                                            || store::install_pawnio_async(),
                                        ))
                                    }))
                            },
                        ))
                },
            )
            .otherwise(move || {
                let is_pawnio_warn = move || {
                    !is_busy()
                        && store::pawnio_enabled()
                        && (matches!(
                            pawnio_state_sig.get(),
                            PawnIoState::DriverNotInstalled
                                | PawnIoState::ModulesMissing
                                | PawnIoState::Error(_)
                        ) || is_failed())
                };

                view()
                    .px_3p5()
                    .py_3()
                    .rounded(px(10.0))
                    .bg(move || {
                        if is_busy() {
                            theme::accent_cyan_dim()
                        } else if is_pawnio_warn() {
                            theme::accent_warn_dim()
                        } else {
                            theme::bg_surface()
                        }
                    })
                    .border_1()
                    .border_color(move || {
                        if is_busy() {
                            theme::accent_cyan()
                        } else if is_pawnio_warn() {
                            theme::accent_amber()
                        } else {
                            theme::border_subtle()
                        }
                    })
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .child(
                        view()
                            .flex_row()
                            .items_start()
                            .gap_3()
                            .flex_1()
                            .min_w(px(220.0))
                            .child(
                                view()
                                    .size(px(28.0))
                                    .flex_shrink_0()
                                    .rounded(px(7.0))
                                    .bg(move || {
                                        if is_busy() {
                                            theme::accent_cyan_dim()
                                        } else if is_pawnio_warn() {
                                            theme::accent_warn_dim()
                                        } else {
                                            theme::accent_cyan_dim()
                                        }
                                    })
                                    .items_center()
                                    .justify_center()
                                    .child(
                                        when(is_busy, || {
                                            view()
                                                .size(px(15.0))
                                                .items_center()
                                                .justify_center()
                                                .child(svg_icon_adaptive(
                                                    ICON_REFRESH,
                                                    15.0,
                                                    theme::accent_cyan(),
                                                ))
                                                .animate_spin()
                                        })
                                        .otherwise(move || {
                                            svg_icon_adaptive_reactive(ICON_INFO, 15.0, move || {
                                                if is_pawnio_warn() {
                                                    theme::accent_amber()
                                                } else {
                                                    theme::accent_cyan()
                                                }
                                            })
                                        }),
                                    ),
                            )
                            .child(
                                view()
                                    .flex_1()
                                    .min_w(px(0.0))
                                    .gap_1()
                                    .child(
                                        text(move || {
                                            let lang = store::lang();
                                            let st = stage_sig.get();
                                            if st.is_busy() {
                                                format!(
                                                    "PawnIO · {}",
                                                    i18n::pawnio_stage_label(lang, &st)
                                                )
                                            } else if matches!(st, PawnIoInstallStage::Failed(_)) {
                                                format!(
                                                    "PawnIO · {}",
                                                    tr(lang, TextKey::ToastPawnIoInstallFailed)
                                                )
                                            } else if store::pawnio_enabled() {
                                                match pawnio_state_sig.get() {
                                                    PawnIoState::DriverNotInstalled => format!(
                                                        "PawnIO · {}",
                                                        tr(lang, TextKey::PawnIoStatusDriverMissing)
                                                    ),
                                                    PawnIoState::ModulesMissing => format!(
                                                        "PawnIO · {}",
                                                        tr(
                                                            lang,
                                                            TextKey::PawnIoStatusModulesMissing
                                                        )
                                                    ),
                                                    PawnIoState::Error(_) => format!(
                                                        "PawnIO · {}",
                                                        tr(lang, TextKey::PawnIoStatusError)
                                                    ),
                                                    _ => tr(
                                                        lang,
                                                        TextKey::TelemetryMbFansMissingTitle,
                                                    )
                                                    .to_string(),
                                                }
                                            } else {
                                                tr(lang, TextKey::TelemetryMbFansMissingTitle)
                                                    .to_string()
                                            }
                                        })
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(theme::text_primary()),
                                    )
                                    .child(
                                        text(move || {
                                            let lang = store::lang();
                                            match stage_sig.get() {
                                                st if st.is_busy() => {
                                                    tr(lang, TextKey::DescPawnIo).to_string()
                                                }
                                                PawnIoInstallStage::Failed(err) => err,
                                                _ if store::pawnio_enabled() => {
                                                    match pawnio_state_sig.get() {
                                                        PawnIoState::DriverNotInstalled => tr(
                                                            lang,
                                                            TextKey::TelemetryPawnIoDriverMissingHint,
                                                        )
                                                        .to_string(),
                                                        PawnIoState::ModulesMissing => tr(
                                                            lang,
                                                            TextKey::TelemetryPawnIoModulesMissingHint,
                                                        )
                                                        .to_string(),
                                                        PawnIoState::Error(_) => tr(
                                                            lang,
                                                            TextKey::TelemetryPawnIoErrorHint,
                                                        )
                                                        .to_string(),
                                                        _ => tr(
                                                            lang,
                                                            TextKey::TelemetryMbFansMissingBody,
                                                        )
                                                        .to_string(),
                                                    }
                                                }
                                                _ => tr(lang, TextKey::TelemetryMbFansMissingBody)
                                                    .to_string(),
                                            }
                                        })
                                        .text_xs()
                                        .text_color(theme::text_secondary()),
                                    ),
                            ),
                    )
                    .child(when(can_auto_install, move || {
                        view().flex_shrink_0().child(action_button(
                            move || {
                                let key = if is_failed() {
                                    TextKey::BtnRetryInstall
                                } else {
                                    TextKey::BtnInstallPawnIo
                                };
                                tr(store::lang(), key)
                            },
                            true,
                            || store::install_pawnio_async(),
                        ))
                    }))
            }),
        )
}

fn mb_fan_tile(fan_sig: ReadSignal<MotherboardFanTelemetry>) -> impl IntoElement {
    let is_stopped = move || fan_sig.get().rpm == 0;

    view()
        .px_3()
        .py_2p5()
        .rounded(px(9.0))
        .bg(theme::bg_surface())
        .border_1()
        .border_color(theme::border_subtle())
        .gap_2()
        .child(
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
                        .flex_1()
                        .min_w(px(0.0))
                        .child(svg_icon_adaptive_reactive(ICON_FAN, 14.0, move || {
                            if is_stopped() {
                                theme::text_muted()
                            } else {
                                theme::accent_emerald()
                            }
                        }))
                        .child(
                            text(move || fan_sig.get().name)
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .truncate()
                                .text_color(theme::text_primary()),
                        ),
                )
                .child(
                    text(move || {
                        let rpm = fan_sig.get().rpm;
                        if rpm == 0 {
                            tr(store::lang(), TextKey::TelemetryFanZeroRpm).to_string()
                        } else {
                            format!("{rpm} RPM")
                        }
                    })
                    .text_xs()
                    .font_weight(FontWeight::BOLD)
                    .tabular_nums()
                    .flex_shrink_0()
                    .text_color(move || {
                        if is_stopped() {
                            theme::text_muted()
                        } else {
                            theme::text_primary()
                        }
                    }),
                ),
        )
        .child(gradient_progress_bar(
            move || {
                let f = fan_sig.get();
                let is_pump = f.name.to_ascii_lowercase().contains("pump")
                    || f.name.to_ascii_lowercase().contains("aio");
                let max_rpm = if is_pump { 3600.0 } else { 2400.0 };
                (f.rpm as f32 / max_rpm).clamp(0.0, 1.0)
            },
            5.0,
            theme::accent_emerald(),
            theme::accent_cyan(),
        ))
}

// ---------------------------------------------------------------------------
// CPU (with Live Temp when available) & Memory Cards
// ---------------------------------------------------------------------------

fn cpu_memory_card() -> impl IntoElement {
    let telem_sig = computed(|| store::state().with(|s| s.telemetry.get()));

    view()
        .w_full()
        .grid()
        .grid_cols(move || {
            if store::content_w() < 680.0 {
                1u16
            } else {
                2u16
            }
        })
        .gap_4()
        .child(
            // System CPU Card
            card()
                .flex_1()
                .min_w(px(0.0))
                .gap_3()
                .child(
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
                                .child(svg_icon_adaptive(ICON_CPU, 15.0, theme::accent_violet()))
                                .child(
                                    text(move || tr(store::lang(), TextKey::TelemetryCpu))
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(theme::text_secondary()),
                                ),
                        )
                        .child(adaptive_pill(
                            move || cpu_cores_label(store::lang(), telem_sig.get().cpu_cores),
                            theme::accent_violet(),
                            theme::accent_violet_dim(),
                            theme::border_default(),
                        )),
                )
                .child(
                    text(move || {
                        let name = telem_sig.get().cpu_name;
                        if name.is_empty() {
                            tr(store::lang(), TextKey::TelemetryCpu).to_string()
                        } else {
                            name
                        }
                    })
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .truncate()
                    .text_color(theme::text_primary()),
                )
                .child(
                    view()
                        .gap_1p5()
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .child(
                                    text(move || tr(store::lang(), TextKey::TelemetryCpuLoad))
                                        .text_xs()
                                        .text_color(theme::text_muted()),
                                )
                                .child(
                                    text(move || {
                                        format!(
                                            "{:.0}%",
                                            telem_sig.get().cpu_usage_pct.clamp(0.0, 100.0)
                                        )
                                    })
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .tabular_nums()
                                    .text_color(theme::text_primary()),
                                ),
                        )
                        .child(gradient_progress_bar(
                            move || telem_sig.get().cpu_usage_pct / 100.0,
                            6.0,
                            theme::accent_violet(),
                            theme::accent_pink(),
                        )),
                )
                .child(when(
                    move || telem_sig.get().cpu_temp_c.is_some(),
                    move || {
                        view()
                            .px_2p5()
                            .py_2()
                            .rounded(px(8.0))
                            .bg(theme::bg_surface())
                            .border_1()
                            .border_color(theme::border_subtle())
                            .gap_1p5()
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
                                            .child(svg_icon_adaptive_reactive(
                                                ICON_THERMOMETER,
                                                13.0,
                                                move || {
                                                    thermal_color_adaptive(
                                                        telem_sig.get().cpu_temp_c,
                                                    )
                                                },
                                            ))
                                            .child(
                                                text(move || {
                                                    tr(store::lang(), TextKey::TelemetryCpuTemp)
                                                })
                                                .text_xs()
                                                .text_color(theme::text_muted()),
                                            ),
                                    )
                                    .child(
                                        text(move || match telem_sig.get().cpu_temp_c {
                                            Some(t) => format!("{t:.0}°C"),
                                            None => "--".to_string(),
                                        })
                                        .text_xs()
                                        .font_weight(FontWeight::BOLD)
                                        .tabular_nums()
                                        .text_color(move || {
                                            thermal_color_adaptive(telem_sig.get().cpu_temp_c)
                                        }),
                                    ),
                            )
                            .child(
                                view()
                                    .w_full()
                                    .h(px(4.0))
                                    .rounded_full()
                                    .bg(theme::bg_track())
                                    .overflow_hidden()
                                    .child(
                                        view()
                                            .h_full()
                                            .rounded_full()
                                            .bg(move || {
                                                thermal_color_adaptive(telem_sig.get().cpu_temp_c)
                                            })
                                            .style_with(move |s| {
                                                let frac = telem_sig
                                                    .get()
                                                    .cpu_temp_c
                                                    .map(|t| (t / 100.0).clamp(0.0, 1.0))
                                                    .unwrap_or(0.0);
                                                s.w(relative(frac))
                                            }),
                                    ),
                            )
                    },
                )),
        )
        .child(
            // System Memory Card
            card()
                .flex_1()
                .min_w(px(0.0))
                .gap_3()
                .child(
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
                                .child(svg_icon_adaptive(
                                    ICON_MEMORY,
                                    15.0,
                                    theme::accent_emerald(),
                                ))
                                .child(
                                    text(move || tr(store::lang(), TextKey::TelemetryMemory))
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(theme::text_secondary()),
                                ),
                        )
                        .child(adaptive_pill(
                            move || format!("{}%", telem_sig.get().ram_load_pct),
                            theme::accent_emerald(),
                            theme::accent_emerald_dim(),
                            theme::border_default(),
                        )),
                )
                .child(
                    text(move || {
                        let t = telem_sig.get();
                        if t.ram_total_mb > 0 {
                            format!(
                                "{:.1} / {:.1} GiB",
                                t.ram_used_mb as f64 / 1024.0,
                                t.ram_total_mb as f64 / 1024.0
                            )
                        } else {
                            "--".to_string()
                        }
                    })
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .tabular_nums()
                    .text_color(theme::text_primary()),
                )
                .child(
                    view()
                        .gap_1p5()
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .child(
                                    text(move || tr(store::lang(), TextKey::TelemetryMemory))
                                        .text_xs()
                                        .text_color(theme::text_muted()),
                                )
                                .child(
                                    text(move || format!("{}%", telem_sig.get().ram_load_pct))
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .tabular_nums()
                                        .text_color(theme::text_primary()),
                                ),
                        )
                        .child(gradient_progress_bar(
                            move || telem_sig.get().ram_load_pct as f32 / 100.0,
                            6.0,
                            theme::accent_emerald(),
                            theme::accent_cyan(),
                        )),
                ),
        )
}

// ---------------------------------------------------------------------------
// Section 2 — Connected Lighting Controllers & Clean Zone Cards
// ---------------------------------------------------------------------------

fn zone_belongs_to_controller(
    zone: &ZoneConfig,
    ctrl_id: &str,
    ctrl_idx: usize,
    all_controllers: &[ControllerStatus],
) -> bool {
    if !ctrl_id.is_empty() && zone.controller_id == ctrl_id {
        return true;
    }
    if ctrl_idx == 0 {
        if zone.controller_id.is_empty() {
            return true;
        }
        if !all_controllers
            .iter()
            .any(|c| !c.controller_id.is_empty() && c.controller_id == zone.controller_id)
        {
            return true;
        }
    }
    false
}

fn controller_and_zones_section() -> impl IntoElement {
    let status_sig = computed(|| store::state().with(|s| s.status.get()));
    let controllers_sig = computed(move || {
        status_sig
            .get()
            .effective_controllers()
            .into_iter()
            .enumerate()
            .collect::<Vec<(usize, ControllerStatus)>>()
    });

    view()
        .gap_4()
        .child(section_title(move || {
            tr(store::lang(), TextKey::SectionController)
        }))
        .child(
            view().gap_5().child(each(
                move || controllers_sig.get(),
                |(idx, c)| format!("{idx}:{}", c.controller_id),
                move |entry_sig, _| controller_group_view(entry_sig, status_sig),
            )),
        )
}

fn controller_group_view(
    entry_sig: ReadSignal<(usize, ControllerStatus)>,
    status_sig: Memo<crate::engine::DeviceStatusSnapshot>,
) -> impl IntoElement {
    let matching_zones_sig = computed(move || {
        let (idx, ctrl) = entry_sig.get();
        let all_ctrls = status_sig.get().effective_controllers();
        store::state()
            .with(|s| s.config.get().zones)
            .into_iter()
            .filter(|z| zone_belongs_to_controller(z, &ctrl.controller_id, idx, &all_ctrls))
            .collect::<Vec<ZoneConfig>>()
    });

    view()
        .gap_3()
        .child(controller_header_card(entry_sig, matching_zones_sig))
        .child(when(
            move || !matching_zones_sig.get().is_empty(),
            move || {
                view().gap_2p5().child(each(
                    move || matching_zones_sig.get(),
                    |z| z.id.clone(),
                    |zone_sig, _| zone_card(zone_sig),
                ))
            },
        ))
}

fn controller_header_card(
    entry_sig: ReadSignal<(usize, ControllerStatus)>,
    matching_zones_sig: Memo<Vec<ZoneConfig>>,
) -> impl IntoElement {
    card()
        .gap_3()
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .gap_3()
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_3()
                        .min_w(px(0.0))
                        .flex_1()
                        .child(
                            view()
                                .size(px(38.0))
                                .flex_shrink_0()
                                .rounded(px(10.0))
                                .bg(move || {
                                    let (_, st) = entry_sig.get();
                                    if st.is_virtual {
                                        theme::accent_violet_dim()
                                    } else if st.connected {
                                        theme::accent_emerald_dim()
                                    } else {
                                        theme::accent_warn_dim()
                                    }
                                })
                                .border_1()
                                .border_color(theme::border_default())
                                .items_center()
                                .justify_center()
                                .child(dynamic(move || {
                                    let (_, st) = entry_sig.get();
                                    let zones = matching_zones_sig.get();
                                    let is_gpu_ctrl = !zones.is_empty()
                                        && zones.iter().all(|z| z.kind == ZoneKind::Gpu);
                                    let icon = if is_gpu_ctrl {
                                        ICON_GPU
                                    } else {
                                        ICON_DEVICES
                                    };
                                    let color = if st.is_virtual {
                                        theme::accent_violet()
                                    } else if st.connected {
                                        theme::accent_emerald()
                                    } else {
                                        theme::accent_amber()
                                    };
                                    svg_icon_adaptive(icon, 18.0, color)
                                })),
                        )
                        .child(
                            view()
                                .min_w(px(0.0))
                                .flex_1()
                                .gap_1()
                                .child(
                                    text(move || entry_sig.get().1.display_name)
                                        .text_sm()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .truncate()
                                        .text_color(theme::text_primary()),
                                )
                                .child(
                                    view()
                                        .flex_row()
                                        .items_center()
                                        .gap_2()
                                        .child(adaptive_pill(
                                            move || entry_sig.get().1.vendor,
                                            theme::text_secondary(),
                                            theme::bg_elevated(),
                                            theme::border_subtle(),
                                        ))
                                        .child(
                                            text(move || {
                                                let lang = store::lang();
                                                let zones = matching_zones_sig.get();
                                                let active_zones =
                                                    zones.iter().filter(|z| z.enabled).count();
                                                let total_leds: usize = zones
                                                    .iter()
                                                    .filter(|z| z.enabled)
                                                    .map(|z| z.led_count as usize)
                                                    .sum();
                                                i18n::zone_summary_fmt(
                                                    lang,
                                                    active_zones,
                                                    total_leds,
                                                )
                                            })
                                            .text_xs()
                                            .tabular_nums()
                                            .text_color(theme::text_muted()),
                                        ),
                                ),
                        ),
                )
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .flex_shrink_0()
                        .child(
                            when(
                                move || entry_sig.get().1.is_virtual,
                                || {
                                    adaptive_pill(
                                        move || {
                                            tr(store::lang(), TextKey::BadgeVirtualDemo).to_string()
                                        },
                                        theme::accent_violet(),
                                        theme::accent_violet_dim(),
                                        theme::accent_violet(),
                                    )
                                },
                            )
                            .otherwise(move || {
                                when(
                                    move || entry_sig.get().1.connected,
                                    || {
                                        adaptive_pill(
                                            move || {
                                                tr(store::lang(), TextKey::StatusReady).to_string()
                                            },
                                            theme::accent_emerald(),
                                            theme::accent_emerald_dim(),
                                            theme::accent_emerald(),
                                        )
                                    },
                                )
                                .otherwise(|| {
                                    adaptive_pill(
                                        move || {
                                            tr(store::lang(), TextKey::StatusDisconnected)
                                                .to_string()
                                        },
                                        theme::accent_amber(),
                                        theme::accent_warn_dim(),
                                        theme::accent_amber(),
                                    )
                                })
                            }),
                        ),
                ),
        )
        .child(when(
            move || {
                let (_, st) = entry_sig.get();
                !st.connected && !st.is_virtual && st.last_error.is_some()
            },
            move || {
                view()
                    .px_3()
                    .py_2()
                    .rounded(px(8.0))
                    .bg(theme::accent_warn_dim())
                    .border_1()
                    .border_color(theme::accent_amber())
                    .child(
                        text(move || entry_sig.get().1.last_error.unwrap_or_default())
                            .text_xs()
                            .text_color(theme::text_secondary()),
                    )
            },
        ))
}

fn zone_card(zone_sig: ReadSignal<ZoneConfig>) -> impl IntoElement {
    let initial = zone_sig.get_untracked();
    let zone_id_enable = initial.id.clone();
    let zone_id_tune = initial.id.clone();
    let zone_id_calib = initial.id.clone();
    let calib_open = signal(false);

    let zone_status_sig = computed(move || {
        let z = zone_sig.get();
        let cfg = store::state().with(|s| s.config.get());
        let eff = if cfg.sync_all {
            cfg.global_effect
        } else {
            z.effect.clone()
        };
        let active = cfg.master_power && z.enabled && eff.mode != EffectMode::Off;
        (active, eff.mode, eff.primary)
    });

    card()
        .gap_3()
        .child(
            // Layer 1: Primary Clean Card Face
            view()
                .flex_row()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap_3()
                .child(
                    // Left: Zone icon + Live RGB dot + Friendly name + Human status subtitle
                    view()
                        .flex_row()
                        .items_center()
                        .gap_3()
                        .flex_1()
                        .min_w(px(0.0))
                        .child(
                            view()
                                .size(px(36.0))
                                .flex_shrink_0()
                                .rounded(px(9.0))
                                .bg(move || {
                                    if zone_status_sig.get().0 {
                                        theme::accent_cyan_dim()
                                    } else {
                                        theme::bg_surface()
                                    }
                                })
                                .border_1()
                                .border_color(move || {
                                    if zone_status_sig.get().0 {
                                        theme::border_default()
                                    } else {
                                        theme::border_subtle()
                                    }
                                })
                                .items_center()
                                .justify_center()
                                .child(dynamic(move || {
                                    let kind = zone_sig.get().kind;
                                    let active = zone_status_sig.get().0;
                                    let icon = icons::icon_for_zone_kind(kind.id());
                                    let color = if active {
                                        theme::accent_cyan()
                                    } else {
                                        theme::text_muted()
                                    };
                                    svg_icon_adaptive(icon, 17.0, color)
                                })),
                        )
                        .child(
                            view()
                                .flex_1()
                                .min_w(px(0.0))
                                .gap_0p5()
                                .child(
                                    view()
                                        .flex_row()
                                        .items_center()
                                        .gap_2()
                                        .child(
                                            // Live RGB glow indicator dot
                                            view()
                                                .size(px(8.0))
                                                .flex_shrink_0()
                                                .rounded_full()
                                                .bg(move || {
                                                    let (active, _, color) = zone_status_sig.get();
                                                    if active {
                                                        theme::solid(theme::rgb_u8(
                                                            color.r, color.g, color.b,
                                                        ))
                                                    } else {
                                                        theme::bg_track()
                                                    }
                                                }),
                                        )
                                        .child(
                                            text(move || {
                                                let z = zone_sig.get();
                                                if z.name.trim().is_empty() {
                                                    z.id
                                                } else {
                                                    z.name
                                                }
                                            })
                                            .text_sm()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .truncate()
                                            .text_color(theme::text_primary()),
                                        ),
                                )
                                .child(
                                    // Human-readable zone status subtitle (e.g. "Active · Aurora Silk" or "Off")
                                    text(move || {
                                        let lang = store::lang();
                                        let (active, mode, _) = zone_status_sig.get();
                                        if active {
                                            format!(
                                                "{} · {}",
                                                tr(lang, TextKey::ZoneStatusOn),
                                                i18n::effect_mode_label(lang, mode)
                                            )
                                        } else {
                                            tr(lang, TextKey::ZoneStatusOff).to_string()
                                        }
                                    })
                                    .text_xs()
                                    .text_color(move || {
                                        if zone_status_sig.get().0 {
                                            theme::text_secondary()
                                        } else {
                                            theme::text_muted()
                                        }
                                    }),
                                ),
                        ),
                )
                .child(
                    // Right: Intuitive Zone Lighting Switch + Direct "Tune Lights ->" button
                    view()
                        .flex_row()
                        .items_center()
                        .gap_3()
                        .flex_shrink_0()
                        .child(compact_zone_switch(
                            move || tr(store::lang(), TextKey::SwitchZoneEnabled),
                            move || zone_sig.get().enabled,
                            move |enabled| {
                                store::update_zone(&zone_id_enable, |z| {
                                    z.enabled = enabled;
                                });
                            },
                        ))
                        .child(
                            button()
                                .on_press(move || {
                                    store::open_studio_for_zone(zone_id_tune.clone());
                                })
                                .cursor_pointer()
                                .px_3()
                                .py_1p5()
                                .rounded(px(8.0))
                                .bg(theme::accent_cyan_dim())
                                .border_1()
                                .border_color(theme::accent_cyan())
                                .hover(|s| {
                                    s.bg(theme::accent_cyan_hover())
                                        .border_color(theme::accent_cyan_bright())
                                })
                                .active(|s| s.opacity(0.78))
                                .flex_row()
                                .items_center()
                                .gap_1p5()
                                .child(
                                    text(move || tr(store::lang(), TextKey::BtnTuneZone))
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(theme::accent_cyan()),
                                )
                                .child(svg_icon_adaptive(
                                    ICON_ARROW_RIGHT,
                                    13.0,
                                    theme::accent_cyan(),
                                )),
                        ),
                ),
        )
        .child(when(
            // Layer 2: Collapsed-by-Default "Hardware Calibration" Accordion (customizable zones)
            move || {
                let z = zone_sig.get();
                !(z.kind == ZoneKind::Gpu && z.max_leds <= 1)
            },
            move || zone_calibration_accordion(zone_sig, zone_id_calib.clone(), calib_open),
        ))
}

fn compact_zone_switch(
    label: impl Fn() -> &'static str + 'static,
    value: impl Fn() -> bool + 'static,
    on_change: impl Fn(bool) + 'static,
) -> impl IntoElement {
    switch()
        .checked(value)
        .on_change(move |v: &bool| on_change(*v))
        .cursor_pointer()
        .flex_row_reverse()
        .items_center()
        .gap_2()
        .track_style(|s| {
            s.w(px(36.0))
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
                .checked(|c| c.translate_x(px(16.0)))
        })
        .child(
            text(label)
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(theme::text_secondary()),
        )
}

fn zone_calibration_accordion(
    zone_sig: ReadSignal<ZoneConfig>,
    zone_id: String,
    calib_open: Signal<bool>,
) -> impl IntoElement {
    let zone_id_name = zone_id.clone();
    let zone_id_kind = zone_id.clone();
    let zone_id_led = zone_id.clone();
    let zone_id_dev = zone_id.clone();
    let zone_id_tag = zone_id;
    let max_leds = zone_sig.get_untracked().max_leds.min(120).max(1);

    view()
        .pt_2p5()
        .border_t_1()
        .border_color(theme::border_subtle())
        .gap_2p5()
        .child(
            button()
                .on_press(move || {
                    let cur = calib_open.get_untracked();
                    calib_open.set(!cur);
                })
                .w_full()
                .cursor_pointer()
                .px_2()
                .py_1()
                .rounded(px(7.0))
                .bg(theme::transparent())
                .hover(|s| s.bg(theme::bg_hover()))
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_1p5()
                        .child(svg_icon_adaptive(
                            ICON_SETTINGS,
                            12.0,
                            theme::text_muted(),
                        ))
                        .child(
                            text(move || tr(store::lang(), TextKey::BtnAdvancedCalib))
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(theme::text_muted()),
                        ),
                )
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .child(
                            text(move || {
                                let lang = store::lang();
                                let z = zone_sig.get();
                                format!(
                                    "{} · {}",
                                    i18n::zone_kind_label(lang, z.kind.id()),
                                    i18n::led_count_fmt(lang, z.led_count)
                                )
                            })
                            .text_xs()
                            .tabular_nums()
                            .text_color(theme::text_muted()),
                        )
                        .child(
                            when(
                                move || calib_open.get(),
                                || svg_icon_adaptive(ICON_CHEVRON_UP, 14.0, theme::text_muted()),
                            )
                            .otherwise(|| {
                                svg_icon_adaptive(ICON_CHEVRON_DOWN, 14.0, theme::text_muted())
                            }),
                        ),
                ),
        )
        .child(when(
            move || calib_open.get(),
            move || {
                let zid_name = zone_id_name.clone();
                let zid_kind = zone_id_kind.clone();
                let zid_led = zone_id_led.clone();
                let zid_dev = zone_id_dev.clone();
                let ztag = zone_id_tag.clone();

                view()
                    .p_3p5()
                    .rounded(px(10.0))
                    .bg(theme::bg_surface())
                    .border_1()
                    .border_color(theme::border_subtle())
                    .gap_3p5()
                    .child(
                        // Plain 1-sentence calibration guide
                        view()
                            .flex_row()
                            .items_start()
                            .gap_2()
                            .child(svg_icon_adaptive(ICON_INFO, 14.0, theme::accent_cyan()))
                            .child(
                                text(move || tr(store::lang(), TextKey::HintAdvancedCalib))
                                    .flex_1()
                                    .text_xs()
                                    .text_color(theme::text_secondary()),
                            ),
                    )
                    .child(
                        // Rename input row
                        view()
                            .gap_1p5()
                            .child(
                                view()
                                    .flex_row()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        text(move || tr(store::lang(), TextKey::LabelZoneName))
                                            .text_xs()
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(theme::text_secondary()),
                                    )
                                    .child(
                                        text(ztag)
                                            .text_xs()
                                            .tabular_nums()
                                            .text_color(theme::text_muted()),
                                    ),
                            )
                            .child(
                                input()
                                    .value(move || zone_sig.get().name)
                                    .on_change(move |next: &str| {
                                        store::update_zone(&zid_name, |z| {
                                            z.name = next.to_owned();
                                        });
                                    })
                                    .placeholder(move || {
                                        tr(store::lang(), TextKey::LabelZoneName).to_string()
                                    })
                                    .placeholder_color(|| {
                                        Hsla::from(rgb(theme::current_palette().text_muted))
                                    })
                                    .caret_color(|| {
                                        Hsla::from(rgb(theme::current_palette().accent_cyan))
                                    })
                                    .w_full()
                                    .max_w(px(340.0))
                                    .h(px(30.0))
                                    .px_2p5()
                                    .text_xs()
                                    .text_color(theme::text_primary())
                                    .bg(theme::bg_card())
                                    .rounded(px(7.0))
                                    .border_1()
                                    .border_color(theme::border_default()),
                            ),
                    )
                    .child(
                        // Zone Kind selector pills
                        view()
                            .gap_1p5()
                            .child(
                                text(move || tr(store::lang(), TextKey::LabelZoneKind))
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(theme::text_secondary()),
                            )
                            .child(
                                view()
                                    .flex_row()
                                    .flex_wrap()
                                    .gap_1p5()
                                    .children(ZoneKind::ALL.iter().copied().map(move |kind| {
                                        let id = zid_kind.clone();
                                        let kind_str = kind.id();
                                        let icon_svg = icons::icon_for_zone_kind(kind_str);
                                        let is_active = move || zone_sig.get().kind == kind;

                                        button()
                                            .on_press(move || {
                                                store::update_zone(&id, |z| {
                                                    z.kind = kind;
                                                });
                                            })
                                            .cursor_pointer()
                                            .px_2p5()
                                            .py_1p5()
                                            .rounded(px(7.0))
                                            .border_1()
                                            .border_color(move || {
                                                if is_active() {
                                                    theme::accent_cyan()
                                                } else {
                                                    theme::border_subtle()
                                                }
                                            })
                                            .bg(move || {
                                                if is_active() {
                                                    theme::accent_cyan_dim()
                                                } else {
                                                    theme::bg_card()
                                                }
                                            })
                                            .hover(|s| s.bg(theme::bg_hover()))
                                            .flex_row()
                                            .items_center()
                                            .gap_1p5()
                                            .child(svg_icon_adaptive_reactive(
                                                icon_svg,
                                                13.0,
                                                move || {
                                                    if is_active() {
                                                        theme::accent_cyan()
                                                    } else {
                                                        theme::text_muted()
                                                    }
                                                },
                                            ))
                                            .child(
                                                text(move || {
                                                    i18n::zone_kind_label(store::lang(), kind_str)
                                                })
                                                .text_xs()
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(move || {
                                                    if is_active() {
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
                        // LED Count & Visual Unit/Fan Count calibration sliders
                        view()
                            .flex_row()
                            .gap_5()
                            .child(
                                view().flex_1().min_w(px(0.0)).child(if max_leds > 1 {
                                    labeled_slider(
                                        move || tr(store::lang(), TextKey::LabelLedCount),
                                        move || {
                                            i18n::led_count_fmt(
                                                store::lang(),
                                                zone_sig.get().led_count,
                                            )
                                        },
                                        1.0,
                                        max_leds as f64,
                                        1.0,
                                        theme::ACCENT_CYAN,
                                        move || zone_sig.get().led_count as f64,
                                        move |val| {
                                            let count =
                                                val.round().clamp(1.0, max_leds as f64) as u16;
                                            store::update_zone(&zid_led, |z| {
                                                z.led_count = count;
                                            });
                                        },
                                    )
                                    .into_element()
                                } else {
                                    view()
                                        .flex_row()
                                        .items_center()
                                        .justify_between()
                                        .py_2()
                                        .child(
                                            text(move || tr(store::lang(), TextKey::LabelLedCount))
                                                .text_xs()
                                                .text_color(theme::text_secondary()),
                                        )
                                        .child(
                                            text(move || {
                                                i18n::led_count_fmt(
                                                    store::lang(),
                                                    zone_sig.get().led_count,
                                                )
                                            })
                                            .text_xs()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .tabular_nums()
                                            .text_color(theme::text_primary()),
                                        )
                                        .into_element()
                                }),
                            )
                            .child(view().flex_1().min_w(px(0.0)).child(labeled_slider(
                                move || tr(store::lang(), TextKey::LabelDeviceCount),
                                move || {
                                    i18n::fan_count_fmt(store::lang(), zone_sig.get().device_count)
                                },
                                0.0,
                                8.0,
                                1.0,
                                theme::ACCENT_VIOLET,
                                move || zone_sig.get().device_count as f64,
                                move |val| {
                                    let count = val.round().clamp(0.0, 8.0) as u8;
                                    store::update_zone(&zid_dev, |z| {
                                        z.device_count = count;
                                    });
                                },
                            ))),
                    )
            },
        ))
}

// ---------------------------------------------------------------------------
// Shared Adaptive Visual Helpers
// ---------------------------------------------------------------------------

fn metric_tile_shell() -> View {
    view()
        .flex_1()
        .min_w(px(0.0))
        .p_3()
        .rounded(px(10.0))
        .bg(theme::bg_surface())
        .border_1()
        .border_color(theme::border_subtle())
        .gap_2()
}

fn adaptive_pill(
    label: impl Fn() -> String + 'static,
    fg: AdaptiveColor,
    bg: AdaptiveColor,
    border: AdaptiveColor,
) -> impl IntoElement {
    view()
        .px_2p5()
        .py_0p5()
        .rounded_full()
        .bg(bg)
        .border_1()
        .border_color(border)
        .items_center()
        .justify_center()
        .child(
            text(label)
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(fg),
        )
}

fn gradient_progress_bar(
    frac_fn: impl Fn() -> f32 + 'static,
    height_pt: f32,
    from: AdaptiveColor,
    to: AdaptiveColor,
) -> impl IntoElement {
    view()
        .w_full()
        .h(px(height_pt))
        .rounded_full()
        .bg(theme::bg_track())
        .overflow_hidden()
        .child(
            view()
                .h_full()
                .rounded_full()
                .bg_linear_to_r()
                .gradient_from(from)
                .gradient_to(to)
                .style_with(move |s| s.w(relative(frac_fn().clamp(0.0, 1.0)))),
        )
}

fn thermal_color_adaptive(temp_c: Option<f32>) -> AdaptiveColor {
    match temp_c {
        Some(t) if t > 75.0 => theme::accent_danger(),
        Some(t) if t >= 55.0 => theme::accent_amber(),
        Some(_) => theme::accent_cyan(),
        None => theme::text_muted(),
    }
}

fn vendor_badge_colors(vendor: &str) -> (AdaptiveColor, AdaptiveColor) {
    if vendor.eq_ignore_ascii_case("nvidia") {
        (theme::accent_emerald(), theme::accent_emerald_dim())
    } else if vendor.eq_ignore_ascii_case("amd") {
        (theme::accent_danger(), theme::accent_danger_dim())
    } else if vendor.eq_ignore_ascii_case("intel") {
        (theme::accent_cyan(), theme::accent_cyan_dim())
    } else {
        (theme::text_secondary(), theme::bg_elevated())
    }
}

fn fan_prefix(lang: ResolvedLang, index: u32) -> String {
    match lang {
        ResolvedLang::ZhCn => format!("风扇 #{}", index + 1),
        ResolvedLang::EnUs => format!("Fan {}", index + 1),
        ResolvedLang::ZhTw => format!("風扇 #{}", index + 1),
        ResolvedLang::JaJp => format!("ファン #{}", index + 1),
    }
}

fn cpu_cores_label(lang: ResolvedLang, cores: u32) -> String {
    if cores == 0 {
        return "--".to_string();
    }
    match lang {
        ResolvedLang::ZhCn => format!("{cores} 线程"),
        ResolvedLang::EnUs => format!("{cores} Threads"),
        ResolvedLang::ZhTw => format!("{cores} 執行緒"),
        ResolvedLang::JaJp => format!("{cores} スレッド"),
    }
}
