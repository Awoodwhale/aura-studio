//! Devices, Live Cooling Telemetry & Universal Zone Topology Editor page.
//!
//! Displays:
//! 1. Multi-vendor GPU Telemetry Card (NVIDIA NVML full Temp/Load/Power/VRAM/Per-Fan RPM & %,
//!    AMD ADL/DXGI, Intel DXGI) with thermal color coding and sleek gradient progress bars.
//! 2. System Processor & Memory Card (`cpu_name`, thread count badge, live CPU % and RAM GiB).
//! 3. Clean informational strip explaining passive 1-to-3 PWM fan splitter tachometer physics
//!    and Aura Studio's zero-Ring-0 kernel driver commitment.
//! 4. Connected Lighting Controller header + universal dynamic Zone Topology Editor
//!    (rename, enable output, `ZoneKind` selector with vector icons, LED count & unit count).

use nsh_base::{button, input};
use nsh_core::prelude::*;

use crate::engine::config::{ZoneConfig, ZoneKind};
use crate::engine::{ControllerStatus, DeviceStatusSnapshot};
use crate::i18n::{self, ResolvedLang, TextKey, tr};
use crate::store;
use crate::telemetry::{GpuFanTelemetry, GpuTelemetry};
use crate::ui::controls::{
    action_button, card, labeled_slider, section_title, status_badge, styled_switch,
};
use crate::ui::icons::{
    self, ICON_CPU, ICON_DEVICES, ICON_FAN, ICON_GAUGE, ICON_GPU, ICON_INFO, ICON_MEMORY,
    ICON_THERMOMETER, ICON_ZAP, svg_icon, svg_icon_reactive,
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
                        .text_color(rgb(theme::TEXT_PRIMARY)),
                )
                .child(
                    text(move || tr(store::lang(), TextKey::DevicesSubtitle))
                        .text_xs()
                        .text_color(rgb(theme::TEXT_SECONDARY)),
                ),
        )
        .child(action_button(
            move || tr(store::lang(), TextKey::BtnReconnect),
            false,
            || store::reconnect_hardware(),
        ))
}

// ---------------------------------------------------------------------------
// Section 1 — Live Cooling & System Telemetry (SaaS Metrics Dashboard)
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
        .child(cpu_memory_card())
        .child(pwm_splitter_info_strip())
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
                                .bg(rgb(theme::ACCENT_CYAN_DIM))
                                .border_1()
                                .border_color(rgb(theme::BORDER_DEFAULT))
                                .items_center()
                                .justify_center()
                                .child(svg_icon(ICON_GAUGE, 18.0, theme::ACCENT_CYAN)),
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
                                    .text_color(rgb(theme::TEXT_PRIMARY)),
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
                                    .text_color(rgb(theme::TEXT_MUTED)),
                                ),
                        ),
                )
                .child(gpu_vendor_badge(gpu_sig)),
        )
        .child(
            // 4-column SaaS KPI metric grid
            view()
                .flex_row()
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
                .border_color(rgb(theme::BORDER_SUBTLE))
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
                                .child(svg_icon(ICON_FAN, 13.0, theme::ACCENT_CYAN))
                                .child(
                                    text(move || tr(store::lang(), TextKey::TelemetryGpuFans))
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(theme::TEXT_SECONDARY)),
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
                            .text_color(rgb(theme::TEXT_MUTED)),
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
                            .bg(rgb(theme::BG_SURFACE))
                            .border_1()
                            .border_color(rgb(theme::BORDER_SUBTLE))
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .child(
                                view()
                                    .flex_row()
                                    .items_center()
                                    .gap_2()
                                    .child(svg_icon(ICON_FAN, 14.0, theme::TEXT_MUTED))
                                    .child(
                                        text(move || fan_prefix(store::lang(), 0))
                                            .text_xs()
                                            .text_color(rgb(theme::TEXT_MUTED)),
                                    ),
                            )
                            .child(
                                text("-- RPM  ·  --%")
                                    .text_xs()
                                    .tabular_nums()
                                    .text_color(rgb(theme::TEXT_MUTED)),
                            )
                    }),
                ),
        )
}

fn gpu_vendor_badge(gpu_sig: Memo<GpuTelemetry>) -> impl IntoElement {
    view()
        .px_2p5()
        .py_1()
        .rounded_full()
        .border_1()
        .border_color(move || {
            let (fg, _) = vendor_badge_colors(&gpu_sig.get().vendor);
            rgb(fg)
        })
        .bg(move || {
            let (_, bg) = vendor_badge_colors(&gpu_sig.get().vendor);
            rgb(bg)
        })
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
            .text_color(move || {
                let (fg, _) = vendor_badge_colors(&gpu_sig.get().vendor);
                rgb(fg)
            }),
        )
}

fn gpu_temp_tile(gpu_sig: Memo<GpuTelemetry>) -> impl IntoElement {
    metric_tile_shell()
        .child(
            view()
                .flex_row()
                .items_center()
                .gap_1p5()
                .child(svg_icon_reactive(ICON_THERMOMETER, 13.0, move || {
                    rgb(thermal_color_hex(gpu_sig.get().temp_c))
                }))
                .child(
                    text(move || tr(store::lang(), TextKey::TelemetryGpuTemp))
                        .text_xs()
                        .text_color(rgb(theme::TEXT_MUTED)),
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
            .text_color(move || rgb(thermal_color_hex(gpu_sig.get().temp_c))),
        )
        .child(
            view()
                .w_full()
                .h(px(4.0))
                .rounded_full()
                .bg(rgb(theme::BG_TRACK))
                .overflow_hidden()
                .child(
                    view()
                        .h_full()
                        .rounded_full()
                        .bg(move || rgb(thermal_color_hex(gpu_sig.get().temp_c)))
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
                .child(svg_icon(ICON_GAUGE, 13.0, theme::ACCENT_CYAN))
                .child(
                    text(move || tr(store::lang(), TextKey::TelemetryGpuLoad))
                        .text_xs()
                        .text_color(rgb(theme::TEXT_MUTED)),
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
            .text_color(rgb(theme::TEXT_PRIMARY)),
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
            theme::ACCENT_CYAN,
            theme::ACCENT_VIOLET,
        ))
}

fn gpu_power_tile(gpu_sig: Memo<GpuTelemetry>) -> impl IntoElement {
    metric_tile_shell()
        .child(
            view()
                .flex_row()
                .items_center()
                .gap_1p5()
                .child(svg_icon(ICON_ZAP, 13.0, theme::ACCENT_AMBER))
                .child(
                    text(move || tr(store::lang(), TextKey::TelemetryGpuPower))
                        .text_xs()
                        .text_color(rgb(theme::TEXT_MUTED)),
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
                    .text_color(rgb(theme::TEXT_PRIMARY)),
                )
                .child(
                    text(move || match gpu_sig.get().power_limit_w {
                        Some(lim) if lim > 1.0 => format!("/ {lim:.0} W"),
                        _ => String::new(),
                    })
                    .text_xs()
                    .tabular_nums()
                    .text_color(rgb(theme::TEXT_MUTED)),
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
            theme::ACCENT_AMBER,
            theme::ACCENT_PINK,
        ))
}

fn gpu_vram_tile(gpu_sig: Memo<GpuTelemetry>) -> impl IntoElement {
    metric_tile_shell()
        .child(
            view()
                .flex_row()
                .items_center()
                .gap_1p5()
                .child(svg_icon(ICON_MEMORY, 13.0, theme::ACCENT_VIOLET))
                .child(
                    text(move || tr(store::lang(), TextKey::TelemetryVram))
                        .text_xs()
                        .text_color(rgb(theme::TEXT_MUTED)),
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
            .text_color(rgb(theme::TEXT_PRIMARY)),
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
            theme::ACCENT_VIOLET,
            theme::ACCENT_CYAN,
        ))
}

fn gpu_fan_row(fan_sig: ReadSignal<GpuFanTelemetry>) -> impl IntoElement {
    view()
        .px_3()
        .py_2p5()
        .rounded(px(9.0))
        .bg(rgb(theme::BG_SURFACE))
        .border_1()
        .border_color(rgb(theme::BORDER_SUBTLE))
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
                        .child(svg_icon(ICON_FAN, 15.0, theme::ACCENT_CYAN))
                        .child(
                            text(move || fan_prefix(store::lang(), fan_sig.get().index))
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(rgb(theme::TEXT_PRIMARY)),
                        ),
                )
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .child(
                            text(move || match fan_sig.get().rpm {
                                Some(rpm) => format!("{rpm} RPM"),
                                None => "-- RPM".to_string(),
                            })
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .tabular_nums()
                            .text_color(rgb(theme::TEXT_PRIMARY)),
                        )
                        .child(status_badge(
                            move || match fan_sig.get().duty_pct {
                                Some(pct) => format!("{pct}%"),
                                None => "--".to_string(),
                            },
                            theme::ACCENT_CYAN,
                            theme::ACCENT_CYAN_DIM,
                        )),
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
            theme::ACCENT_CYAN,
            theme::ACCENT_VIOLET,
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
                    .bg(rgb(theme::BG_SURFACE))
                    .border_1()
                    .border_color(rgb(theme::BORDER_SUBTLE))
                    .items_center()
                    .justify_center()
                    .child(svg_icon(ICON_INFO, 16.0, theme::TEXT_MUTED)),
            )
            .child(
                text(move || tr(store::lang(), TextKey::TelemetryNoGpu))
                    .text_xs()
                    .text_color(rgb(theme::TEXT_SECONDARY)),
            ),
    )
}

fn cpu_memory_card() -> impl IntoElement {
    let telem_sig = computed(|| store::state().with(|s| s.telemetry.get()));

    view()
        .flex_row()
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
                                .child(svg_icon(ICON_CPU, 15.0, theme::ACCENT_VIOLET))
                                .child(
                                    text(move || tr(store::lang(), TextKey::TelemetryCpu))
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(theme::TEXT_SECONDARY)),
                                ),
                        )
                        .child(status_badge(
                            move || cpu_cores_label(store::lang(), telem_sig.get().cpu_cores),
                            theme::ACCENT_VIOLET,
                            theme::ACCENT_VIOLET_DIM,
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
                    .text_color(rgb(theme::TEXT_PRIMARY)),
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
                                        .text_color(rgb(theme::TEXT_MUTED)),
                                )
                                .child(
                                    text(move || {
                                        format!("{:.0}%", telem_sig.get().cpu_usage_pct.clamp(0.0, 100.0))
                                    })
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .tabular_nums()
                                    .text_color(rgb(theme::TEXT_PRIMARY)),
                                ),
                        )
                        .child(gradient_progress_bar(
                            move || telem_sig.get().cpu_usage_pct / 100.0,
                            6.0,
                            theme::ACCENT_VIOLET,
                            theme::ACCENT_PINK,
                        )),
                ),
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
                                .child(svg_icon(ICON_MEMORY, 15.0, theme::ACCENT_EMERALD))
                                .child(
                                    text(move || tr(store::lang(), TextKey::TelemetryMemory))
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(theme::TEXT_SECONDARY)),
                                ),
                        )
                        .child(status_badge(
                            move || format!("{}%", telem_sig.get().ram_load_pct),
                            theme::ACCENT_EMERALD,
                            theme::ACCENT_EMERALD_DIM,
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
                    .text_color(rgb(theme::TEXT_PRIMARY)),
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
                                        .text_color(rgb(theme::TEXT_MUTED)),
                                )
                                .child(
                                    text(move || format!("{}%", telem_sig.get().ram_load_pct))
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .tabular_nums()
                                        .text_color(rgb(theme::TEXT_PRIMARY)),
                                ),
                        )
                        .child(gradient_progress_bar(
                            move || telem_sig.get().ram_load_pct as f32 / 100.0,
                            6.0,
                            theme::ACCENT_EMERALD,
                            theme::ACCENT_CYAN,
                        )),
                ),
        )
}

fn pwm_splitter_info_strip() -> impl IntoElement {
    view()
        .rounded(px(12.0))
        .bg(rgb(theme::BG_SURFACE))
        .border_1()
        .border_color(rgb(theme::BORDER_SUBTLE))
        .px_4()
        .py_3()
        .flex_row()
        .items_start()
        .gap_3()
        .child(
            view()
                .size(px(28.0))
                .flex_shrink_0()
                .rounded(px(7.0))
                .bg(rgb(theme::ACCENT_CYAN_DIM))
                .items_center()
                .justify_center()
                .child(svg_icon(ICON_INFO, 15.0, theme::ACCENT_CYAN)),
        )
        .child(
            view()
                .flex_1()
                .min_w(px(0.0))
                .gap_1()
                .child(
                    text(move || tr(store::lang(), TextKey::TelemetryPwmNoteTitle))
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(theme::TEXT_PRIMARY)),
                )
                .child(
                    text(move || tr(store::lang(), TextKey::TelemetryPwmNoteBody))
                        .text_xs()
                        .text_color(rgb(theme::TEXT_SECONDARY)),
                ),
        )
}

// ---------------------------------------------------------------------------
// Section 2 — Connected Lighting Controllers & Universal Zone Topology Editor
// ---------------------------------------------------------------------------

fn effective_controllers(st: &DeviceStatusSnapshot) -> Vec<ControllerStatus> {
    if !st.controllers.is_empty() {
        st.controllers.clone()
    } else {
        vec![ControllerStatus {
            controller_id: String::new(),
            display_name: st.display_name.clone(),
            vendor: st.vendor.clone(),
            connected: st.connected,
            is_virtual: st.is_virtual,
            diagnostics: st.diagnostics.clone(),
            last_error: st.last_error.clone(),
            zones_count: st.zones_count,
        }]
    }
}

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
        effective_controllers(&status_sig.get())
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
    status_sig: Memo<DeviceStatusSnapshot>,
) -> impl IntoElement {
    let matching_zones_sig = computed(move || {
        let (idx, ctrl) = entry_sig.get();
        let all_ctrls = effective_controllers(&status_sig.get());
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
                view().gap_3().child(each(
                    move || matching_zones_sig.get(),
                    |z| z.id.clone(),
                    |zone_sig, _| zone_topology_card(zone_sig),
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
                                        rgb(theme::ACCENT_VIOLET_DIM)
                                    } else if st.connected {
                                        rgb(theme::ACCENT_EMERALD_DIM)
                                    } else {
                                        rgb(theme::ACCENT_WARN_DIM)
                                    }
                                })
                                .border_1()
                                .border_color(rgb(theme::BORDER_DEFAULT))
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
                                        theme::ACCENT_VIOLET
                                    } else if st.connected {
                                        theme::ACCENT_EMERALD
                                    } else {
                                        theme::ACCENT_AMBER
                                    };
                                    svg_icon(icon, 18.0, color)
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
                                        .text_color(rgb(theme::TEXT_PRIMARY)),
                                )
                                .child(
                                    view()
                                        .flex_row()
                                        .items_center()
                                        .gap_2()
                                        .child(status_badge(
                                            move || entry_sig.get().1.vendor,
                                            theme::TEXT_SECONDARY,
                                            theme::BG_ELEVATED,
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
                                            .text_color(rgb(theme::TEXT_MUTED)),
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
                                    status_badge(
                                        move || {
                                            tr(store::lang(), TextKey::BadgeVirtualDemo).to_string()
                                        },
                                        theme::ACCENT_VIOLET,
                                        theme::ACCENT_VIOLET_DIM,
                                    )
                                },
                            )
                            .otherwise(move || {
                                when(
                                    move || entry_sig.get().1.connected,
                                    || {
                                        status_badge(
                                            move || {
                                                tr(store::lang(), TextKey::StatusReady).to_string()
                                            },
                                            theme::ACCENT_EMERALD,
                                            theme::ACCENT_EMERALD_DIM,
                                        )
                                    },
                                )
                                .otherwise(|| {
                                    status_badge(
                                        move || {
                                            tr(store::lang(), TextKey::StatusDisconnected)
                                                .to_string()
                                        },
                                        theme::ACCENT_AMBER,
                                        theme::ACCENT_WARN_DIM,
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
                    .bg(rgb(theme::ACCENT_WARN_DIM))
                    .border_1()
                    .border_color(rgb(theme::ACCENT_AMBER))
                    .child(
                        text(move || entry_sig.get().1.last_error.unwrap_or_default())
                            .text_xs()
                            .text_color(rgb(theme::TEXT_SECONDARY)),
                    )
            },
        ))
}

fn zone_topology_card(zone_sig: ReadSignal<ZoneConfig>) -> impl IntoElement {
    let initial = zone_sig.get_untracked();
    let zone_id_name = initial.id.clone();
    let zone_id_enable = initial.id.clone();
    let zone_id_kind = initial.id.clone();
    let zone_id_led = initial.id.clone();
    let zone_id_dev = initial.id.clone();
    let max_leds = initial.max_leds.min(120).max(1);
    let zone_id_tag = initial.id.clone();

    card()
        .gap_3p5()
        .child(
            // Top row: Zone icon + editable Zone Name input + Enable switch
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
                        .flex_1()
                        .min_w(px(0.0))
                        .child(
                            view()
                                .size(px(32.0))
                                .flex_shrink_0()
                                .rounded(px(8.0))
                                .bg(rgb(theme::BG_SURFACE))
                                .border_1()
                                .border_color(rgb(theme::BORDER_DEFAULT))
                                .items_center()
                                .justify_center()
                                .child(dynamic(move || {
                                    let kind = zone_sig.get().kind;
                                    let enabled = zone_sig.get().enabled;
                                    let icon = icons::icon_for_zone_kind(zone_kind_id(kind));
                                    let color = if enabled {
                                        theme::ACCENT_CYAN
                                    } else {
                                        theme::TEXT_MUTED
                                    };
                                    svg_icon(icon, 16.0, color)
                                })),
                        )
                        .child(
                            view()
                                .flex_1()
                                .min_w(px(0.0))
                                .gap_1()
                                .child(
                                    view()
                                        .flex_row()
                                        .items_center()
                                        .gap_2()
                                        .child(
                                            text(move || tr(store::lang(), TextKey::LabelZoneName))
                                                .text_xs()
                                                .text_color(rgb(theme::TEXT_MUTED)),
                                        )
                                        .child(
                                            text(zone_id_tag)
                                                .text_xs()
                                                .tabular_nums()
                                                .text_color(rgb(theme::TEXT_MUTED)),
                                        ),
                                )
                                .child(
                                    input()
                                        .value(move || zone_sig.get().name)
                                        .on_change(move |next: &str| {
                                            store::update_zone(&zone_id_name, |z| {
                                                z.name = next.to_owned();
                                            });
                                        })
                                        .placeholder(move || {
                                            tr(store::lang(), TextKey::LabelZoneName).to_string()
                                        })
                                        .placeholder_color(|| Hsla::from(rgb(theme::TEXT_MUTED)))
                                        .caret_color(|| Hsla::from(rgb(theme::ACCENT_CYAN)))
                                        .w_full()
                                        .max_w(px(320.0))
                                        .h(px(30.0))
                                        .px_2p5()
                                        .text_xs()
                                        .text_color(rgb(theme::TEXT_PRIMARY))
                                        .bg(rgb(theme::BG_SURFACE))
                                        .rounded(px(7.0))
                                        .border_1()
                                        .border_color(rgb(theme::BORDER_DEFAULT)),
                                ),
                        ),
                )
                .child(
                    view().w(px(210.0)).flex_shrink_0().child(styled_switch(
                        move || tr(store::lang(), TextKey::SwitchZoneEnabled),
                        move || zone_sig.get().enabled,
                        move |enabled| {
                            store::update_zone(&zone_id_enable, |z| {
                                z.enabled = enabled;
                            });
                        },
                    )),
                ),
        )
        .child(
            // Middle row: Zone Type (`ZoneKind`) selector pills with Lucide vector icons
            view()
                .gap_1p5()
                .child(
                    text(move || tr(store::lang(), TextKey::LabelZoneKind))
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(theme::TEXT_SECONDARY)),
                )
                .child(
                    view()
                        .flex_row()
                        .flex_wrap()
                        .gap_1p5()
                        .children(ZoneKind::ALL.iter().copied().map(move |kind| {
                            let id = zone_id_kind.clone();
                            let kind_str = zone_kind_id(kind);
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
                                        rgb(theme::ACCENT_CYAN)
                                    } else {
                                        rgb(theme::BORDER_SUBTLE)
                                    }
                                })
                                .bg(move || {
                                    if is_active() {
                                        rgb(theme::ACCENT_CYAN_DIM)
                                    } else {
                                        rgb(theme::BG_SURFACE)
                                    }
                                })
                                .hover(|s| s.bg(rgb(theme::BG_HOVER)))
                                .flex_row()
                                .items_center()
                                .gap_1p5()
                                .child(svg_icon_reactive(icon_svg, 13.0, move || {
                                    if is_active() {
                                        rgb(theme::ACCENT_CYAN)
                                    } else {
                                        rgb(theme::TEXT_MUTED)
                                    }
                                }))
                                .child(
                                    text(move || i18n::zone_kind_label(store::lang(), kind_str))
                                        .text_xs()
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(move || {
                                            if is_active() {
                                                rgb(theme::ACCENT_CYAN)
                                            } else {
                                                rgb(theme::TEXT_SECONDARY)
                                            }
                                        }),
                                )
                        })),
                ),
        )
        .child(when(
            move || {
                let z = zone_sig.get();
                !(z.kind == ZoneKind::Gpu && z.max_leds <= 1)
            },
            move || {
                let zid_led = zone_id_led.clone();
                let zid_dev = zone_id_dev.clone();
                // Bottom row: LED Count live calibration & Visual Device/Fan Count sliders
                view()
                    .flex_row()
                    .gap_5()
                    .pt_1()
                    .child(
                        view().flex_1().min_w(px(0.0)).child(if max_leds > 1 {
                            labeled_slider(
                                move || tr(store::lang(), TextKey::LabelLedCount),
                                move || i18n::led_count_fmt(store::lang(), zone_sig.get().led_count),
                                1.0,
                                max_leds as f64,
                                1.0,
                                theme::ACCENT_CYAN,
                                move || zone_sig.get().led_count as f64,
                                move |val| {
                                    let count = val.round().clamp(1.0, max_leds as f64) as u16;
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
                                        .text_color(rgb(theme::TEXT_SECONDARY)),
                                )
                                .child(
                                    text(move || {
                                        i18n::led_count_fmt(store::lang(), zone_sig.get().led_count)
                                    })
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .tabular_nums()
                                    .text_color(rgb(theme::TEXT_PRIMARY)),
                                )
                                .into_element()
                        }),
                    )
                    .child(view().flex_1().min_w(px(0.0)).child(labeled_slider(
                        move || tr(store::lang(), TextKey::LabelDeviceCount),
                        move || i18n::fan_count_fmt(store::lang(), zone_sig.get().device_count),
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
                    )))
            },
        ))
}

// ---------------------------------------------------------------------------
// Shared visual helpers
// ---------------------------------------------------------------------------

fn metric_tile_shell() -> View {
    view()
        .flex_1()
        .min_w(px(0.0))
        .p_3()
        .rounded(px(10.0))
        .bg(rgb(theme::BG_SURFACE))
        .border_1()
        .border_color(rgb(theme::BORDER_SUBTLE))
        .gap_2()
}

fn gradient_progress_bar(
    frac_fn: impl Fn() -> f32 + 'static,
    height_pt: f32,
    from_hex: u32,
    to_hex: u32,
) -> impl IntoElement {
    view()
        .w_full()
        .h(px(height_pt))
        .rounded_full()
        .bg(rgb(theme::BG_TRACK))
        .overflow_hidden()
        .child(
            view()
                .h_full()
                .rounded_full()
                .bg_linear_to_r()
                .gradient_from(rgb(from_hex))
                .gradient_to(rgb(to_hex))
                .style_with(move |s| s.w(relative(frac_fn().clamp(0.0, 1.0)))),
        )
}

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

fn thermal_color_hex(temp_c: Option<u32>) -> u32 {
    match temp_c {
        Some(t) if t > 75 => theme::ACCENT_DANGER,
        Some(t) if t >= 55 => theme::ACCENT_AMBER,
        Some(_) => theme::ACCENT_CYAN,
        None => theme::TEXT_MUTED,
    }
}

fn vendor_badge_colors(vendor: &str) -> (u32, u32) {
    if vendor.eq_ignore_ascii_case("nvidia") {
        (theme::ACCENT_EMERALD, theme::ACCENT_EMERALD_DIM)
    } else if vendor.eq_ignore_ascii_case("amd") {
        (theme::ACCENT_DANGER, theme::ACCENT_DANGER_DIM)
    } else if vendor.eq_ignore_ascii_case("intel") {
        (theme::ACCENT_CYAN, theme::ACCENT_CYAN_DIM)
    } else {
        (theme::TEXT_SECONDARY, theme::BG_ELEVATED)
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
