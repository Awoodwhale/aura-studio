//! Background lighting engine thread, HAL controller orchestration, and split live snapshots.
//!
//! - Uses 0% CPU when Static / Off (blocks on Condvar until config changes or system wakes).
//! - Streams smooth 30 FPS Direct frames when animated, applying perceptual Gamma 2.2 ONLY
//!   to physical hardware frames (never to sRGB UI previews).
//! - Separates low-frequency `DeviceStatusSnapshot` from 30 FPS `LiveFrameSnapshot` so UI
//!   components never trigger unnecessary Direct3D/DXGI `Present1()` calls while idle or collapsed.
//! - Coordinates `TelemetryService` (1 Hz GPU/CPU/RAM) and `AudioPeakMeter` (WASAPI peak).

pub mod asus_guard;
pub mod autostart;
pub mod config;
pub mod effects;

use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant};

use crate::engine::config::{AppConfig, EffectMode, Preset, ZoneConfig};
use crate::engine::effects::{RenderContext, apply_gamma_22, render_effect};
use crate::hal::{DeviceDiagnostics, RgbController, discover_controller_with_notice};
use crate::telemetry::{AudioPeakMeter, TelemetryService};

const TARGET_FPS: u64 = 30;
const FRAME_INTERVAL: Duration = Duration::from_millis(1000 / TARGET_FPS);
const HARDWARE_PAD_MAX: usize = 120;
const TEMP_EMA_TAU_SECS: f32 = 0.6;

/// Low-frequency controller & connection status snapshot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceStatusSnapshot {
    pub connected: bool,
    pub is_virtual: bool,
    pub display_name: String,
    pub vendor: String,
    pub diagnostics: DeviceDiagnostics,
    pub last_error: Option<String>,
    pub zones_count: usize,
}

impl Default for DeviceStatusSnapshot {
    fn default() -> Self {
        Self {
            connected: false,
            is_virtual: true,
            display_name: "Virtual Studio PC".to_string(),
            vendor: "Aura Studio".to_string(),
            diagnostics: DeviceDiagnostics::default(),
            last_error: None,
            zones_count: 0,
        }
    }
}

/// High-frequency (up to 30 FPS) sRGB LED frame snapshot consumed ONLY when the live preview
/// is expanded and visible in Lighting Studio.
#[derive(Debug, Clone, PartialEq)]
pub struct LiveFrameSnapshot {
    pub frame_seq: u64,
    pub anim_time: f32,
    pub zone_leds: Vec<Vec<[u8; 3]>>,
    pub audio_peak: f32,
}

impl Default for LiveFrameSnapshot {
    fn default() -> Self {
        Self {
            frame_seq: 0,
            anim_time: 0.0,
            zone_leds: Vec::new(),
            audio_peak: 0.0,
        }
    }
}

struct EngineState {
    config: AppConfig,
    ui_visible: bool,
    dirty: bool,
    reconnect_requested: bool,
    shutdown: bool,
    /// When true, pads the next physical HID write to wipe trailing higher-index LEDs.
    pad_next_frame: bool,
    /// Pending debounced disk save timestamp (flushed asynchronously on worker thread so UI drags never stall).
    save_dirty_since: Option<Instant>,
}

pub struct AuraEngine {
    state: Mutex<EngineState>,
    wake_cv: Condvar,
    status_snapshot: Mutex<DeviceStatusSnapshot>,
    frame_snapshot: Mutex<LiveFrameSnapshot>,
}

static GLOBAL_ENGINE: OnceLock<Arc<AuraEngine>> = OnceLock::new();

fn build_status_snapshot(
    ctrl: &dyn RgbController,
    demo_mode: bool,
    notice: Option<String>,
) -> DeviceStatusSnapshot {
    let topo = ctrl.topology();
    let connected = if topo.is_virtual {
        demo_mode
    } else {
        ctrl.is_connected()
    };
    DeviceStatusSnapshot {
        connected,
        is_virtual: topo.is_virtual,
        display_name: topo.display_name.clone(),
        vendor: topo.vendor.clone(),
        diagnostics: topo.diagnostics.clone(),
        last_error: if demo_mode { None } else { notice },
        zones_count: topo.zones.len(),
    }
}

impl AuraEngine {
    pub fn global() -> Arc<Self> {
        GLOBAL_ENGINE
            .get_or_init(|| {
                let mut initial_cfg = AppConfig::load();
                let (initial_ctrl, initial_notice) =
                    discover_controller_with_notice(initial_cfg.demo_mode);
                initial_cfg.reconcile_with_topology(initial_ctrl.topology());

                let initial_status =
                    build_status_snapshot(initial_ctrl.as_ref(), initial_cfg.demo_mode, initial_notice);
                let initial_zone_leds: Vec<Vec<[u8; 3]>> = initial_cfg
                    .zones
                    .iter()
                    .map(|z| vec![[0u8; 3]; (z.led_count as usize).max(1)])
                    .collect();

                let start_minimized =
                    std::env::args().any(|a| a.eq_ignore_ascii_case("--minimized"));
                let ui_visible = !start_minimized;

                let telemetry = TelemetryService::global();
                telemetry.set_active_polling(ui_visible || initial_cfg.uses_temperature_sync());

                let engine = Arc::new(Self {
                    state: Mutex::new(EngineState {
                        config: initial_cfg,
                        ui_visible,
                        dirty: true,
                        reconnect_requested: false,
                        shutdown: false,
                        pad_next_frame: true,
                        save_dirty_since: None,
                    }),
                    wake_cv: Condvar::new(),
                    status_snapshot: Mutex::new(initial_status),
                    frame_snapshot: Mutex::new(LiveFrameSnapshot {
                        frame_seq: 0,
                        anim_time: 0.0,
                        zone_leds: initial_zone_leds,
                        audio_peak: 0.0,
                    }),
                });
                Self::spawn_worker(Arc::clone(&engine), initial_ctrl);
                engine
            })
            .clone()
    }

    pub fn config(&self) -> AppConfig {
        self.state.lock().unwrap().config.clone()
    }

    /// Read the low-frequency hardware/controller status snapshot.
    pub fn status_snapshot(&self) -> DeviceStatusSnapshot {
        self.status_snapshot.lock().unwrap().clone()
    }

    /// Alias for [`status_snapshot`] kept for seamless compatibility with `tray_win32`.
    pub fn snapshot(&self) -> DeviceStatusSnapshot {
        self.status_snapshot()
    }

    /// Read the latest 30 FPS sRGB LED frame snapshot for the Live Preview canvas.
    pub fn frame_snapshot(&self) -> LiveFrameSnapshot {
        self.frame_snapshot.lock().unwrap().clone()
    }

    fn sync_telemetry_polling(ui_visible: bool, cfg: &AppConfig) {
        let active = ui_visible || cfg.uses_temperature_sync();
        TelemetryService::global().set_active_polling(active);
    }

    pub fn update_config<F: FnOnce(&mut AppConfig)>(&self, f: F) -> AppConfig {
        let (updated, ui_visible) = {
            let mut st = self.state.lock().unwrap();
            let old_led_sig: Vec<(String, u16, bool)> = st
                .config
                .zones
                .iter()
                .map(|z| (z.id.clone(), z.led_count, z.enabled))
                .collect();
            let old_demo = st.config.demo_mode;

            f(&mut st.config);

            let new_led_sig: Vec<(String, u16, bool)> = st
                .config
                .zones
                .iter()
                .map(|z| (z.id.clone(), z.led_count, z.enabled))
                .collect();

            if new_led_sig != old_led_sig || !st.config.master_power {
                st.pad_next_frame = true;
            }
            if st.config.demo_mode != old_demo {
                st.reconnect_requested = true;
                st.pad_next_frame = true;
            }
            st.dirty = true;
            st.save_dirty_since = Some(Instant::now());
            (st.config.clone(), st.ui_visible)
        };
        Self::sync_telemetry_polling(ui_visible, &updated);
        self.wake_cv.notify_all();
        updated
    }

    pub fn set_demo_mode(&self, enabled: bool) -> AppConfig {
        let updated = {
            let mut st = self.state.lock().unwrap();
            if st.config.demo_mode != enabled {
                st.config.demo_mode = enabled;
                st.reconnect_requested = true;
                st.pad_next_frame = true;
                st.dirty = true;
                st.save_dirty_since = Some(Instant::now());
            }
            st.config.clone()
        };
        self.wake_cv.notify_all();
        updated
    }

    pub fn set_gamma_correction(&self, enabled: bool) -> AppConfig {
        self.update_config(|cfg| {
            cfg.gamma_correction = enabled;
        })
    }

    pub fn set_preview_collapsed(&self, collapsed: bool) -> AppConfig {
        self.update_config(|cfg| {
            cfg.preview_collapsed = collapsed;
        })
    }

    pub fn update_zone<F: FnOnce(&mut ZoneConfig)>(&self, zone_id: &str, f: F) -> AppConfig {
        self.update_config(|cfg| {
            if let Some(zone) = cfg.zones.iter_mut().find(|z| z.id == zone_id) {
                f(zone);
                zone.device_count = zone.device_count.min(8);
                zone.led_count = zone.led_count.clamp(1, zone.max_leds.max(1));
            }
        })
    }

    /// Inform the engine whether the main UI window is visible so background telemetry
    /// automatically pauses at 0% CPU when hidden to tray (unless `TemperatureSync` is active).
    pub fn set_ui_visible(&self, visible: bool) {
        let cfg = {
            let mut st = self.state.lock().unwrap();
            st.ui_visible = visible;
            st.config.clone()
        };
        Self::sync_telemetry_polling(visible, &cfg);
    }

    pub fn apply_preset(&self, preset_id: &str) -> AppConfig {
        self.update_config(|cfg| {
            if let Some(p) = cfg.presets.iter().find(|p| p.id == preset_id).cloned() {
                cfg.master_power = p.global_effect.mode != EffectMode::Off;
                cfg.sync_all = p.sync_all;
                cfg.global_effect = p.global_effect.clone();
                if p.sync_all {
                    for z in &mut cfg.zones {
                        z.effect = p.global_effect.clone();
                    }
                } else {
                    for z in &mut cfg.zones {
                        if let Some((_, eff)) = p.zone_effects.iter().find(|(id, _)| id == &z.id) {
                            z.effect = eff.clone();
                        } else {
                            z.effect = p.global_effect.clone();
                        }
                    }
                }
                cfg.active_preset_id = Some(p.id);
            }
        })
    }

    pub fn save_custom_preset(&self, name: String, vibe_tags: Vec<String>) -> AppConfig {
        let trimmed = name.trim();
        let label = if trimmed.is_empty() {
            "Custom Preset".to_string()
        } else {
            trimmed.to_string()
        };
        let mut tags: Vec<String> = vibe_tags
            .into_iter()
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty())
            .collect();
        if !tags.iter().any(|t| t.eq_ignore_ascii_case("Custom")) {
            tags.push("Custom".to_string());
        }

        self.update_config(|cfg| {
            let id = format!(
                "custom-{}",
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_millis())
                    .unwrap_or(0)
            );
            let zone_effects: Vec<(String, config::EffectConfig)> = cfg
                .zones
                .iter()
                .map(|z| (z.id.clone(), z.effect.clone()))
                .collect();
            let preset = Preset {
                id: id.clone(),
                name: label,
                vibe_tags: tags,
                sync_all: cfg.sync_all,
                global_effect: cfg.global_effect.clone(),
                zone_effects,
                channel_effects: Vec::new(),
            };
            cfg.presets.push(preset);
            cfg.active_preset_id = Some(id);
        })
    }

    pub fn delete_preset(&self, preset_id: &str) -> AppConfig {
        self.update_config(|cfg| {
            cfg.presets.retain(|p| p.id != preset_id);
            if cfg.active_preset_id.as_deref() == Some(preset_id) {
                cfg.active_preset_id = None;
            }
        })
    }

    pub fn toggle_power(&self) -> AppConfig {
        self.update_config(|cfg| {
            cfg.master_power = !cfg.master_power;
        })
    }

    pub fn request_reconnect(&self) {
        {
            let mut st = self.state.lock().unwrap();
            st.reconnect_requested = true;
            st.dirty = true;
            st.pad_next_frame = true;
        }
        self.wake_cv.notify_all();
    }

    pub fn shutdown(&self) {
        let pending_cfg = {
            let mut st = self.state.lock().unwrap();
            st.shutdown = true;
            if st.save_dirty_since.take().is_some() {
                Some(st.config.clone())
            } else {
                None
            }
        };
        if let Some(cfg) = pending_cfg {
            let _ = cfg.save();
        }
        self.wake_cv.notify_all();
        TelemetryService::global().shutdown();
    }

    fn spawn_worker(engine: Arc<Self>, initial_controller: Box<dyn RgbController>) {
        thread::Builder::new()
            .name("aura-hid-engine".to_string())
            .spawn(move || {
                let start = Instant::now();
                let mut last_frame_tick = Instant::now();
                let mut controller: Box<dyn RgbController> = initial_controller;
                let mut last_reconnect_try = Instant::now();
                let mut audio_meter = AudioPeakMeter::new();
                let mut ema_temp_c: Option<f32> = None;

                loop {
                    let (mut cfg, reconnect, pad_frame, shutdown, flush_save) = {
                        let mut st = engine.state.lock().unwrap();
                        if st.shutdown {
                            break;
                        }
                        let hw_ready = !controller.topology().is_virtual && controller.is_connected();
                        let idle_can_sleep_forever = hw_ready || st.config.demo_mode;
                        let save_ready = st
                            .save_dirty_since
                            .is_some_and(|t| t.elapsed() >= Duration::from_millis(300));
                        if !st.dirty
                            && !st.reconnect_requested
                            && !st.config.needs_animation()
                            && !save_ready
                        {
                            if let Some(since) = st.save_dirty_since {
                                let wait_for = Duration::from_millis(300)
                                    .saturating_sub(since.elapsed())
                                    .max(Duration::from_millis(20));
                                let (guard, _) = engine.wake_cv.wait_timeout(st, wait_for).unwrap();
                                st = guard;
                            } else if idle_can_sleep_forever {
                                st = engine.wake_cv.wait(st).unwrap();
                            } else {
                                let (guard, _) = engine
                                    .wake_cv
                                    .wait_timeout(st, Duration::from_secs(3))
                                    .unwrap();
                                st = guard;
                            }
                            if st.shutdown {
                                break;
                            }
                        }
                        let reconnect = st.reconnect_requested;
                        let pad = st.pad_next_frame;
                        let do_save = st
                            .save_dirty_since
                            .is_some_and(|t| t.elapsed() >= Duration::from_millis(300));
                        if do_save {
                            st.save_dirty_since = None;
                        }
                        st.dirty = false;
                        st.reconnect_requested = false;
                        st.pad_next_frame = false;
                        (st.config.clone(), reconnect, pad, st.shutdown, do_save)
                    };

                    if shutdown {
                        break;
                    }
                    if flush_save {
                        let _ = cfg.save();
                    }

                    // Re-discover hardware controller if requested, if demo_mode changed, or
                    // periodically when physical hardware is absent and demo_mode is off.
                    let needs_hw_retry = !cfg.demo_mode
                        && (controller.topology().is_virtual || !controller.is_connected())
                        && last_reconnect_try.elapsed() >= Duration::from_secs(3);

                    if reconnect || needs_hw_retry {
                        last_reconnect_try = Instant::now();
                        let (new_ctrl, notice) = discover_controller_with_notice(cfg.demo_mode);
                        let new_status =
                            build_status_snapshot(new_ctrl.as_ref(), cfg.demo_mode, notice);
                        let topo_changed = new_ctrl.topology().controller_id
                            != controller.topology().controller_id
                            || new_ctrl.topology().zones != controller.topology().zones;

                        controller = new_ctrl;

                        if topo_changed {
                            let mut st = engine.state.lock().unwrap();
                            st.config.reconcile_with_topology(controller.topology());
                            cfg = st.config.clone();
                            let _ = cfg.save();
                        }

                        {
                            let mut status = engine.status_snapshot.lock().unwrap();
                            *status = new_status;
                        }
                    }

                    let now = Instant::now();
                    let dt_secs = now
                        .saturating_duration_since(last_frame_tick)
                        .as_secs_f32()
                        .clamp(0.001, 0.5);
                    last_frame_tick = now;

                    let time_s = start.elapsed().as_secs_f64();

                    // Sample reactive inputs ONLY when needed
                    let uses_temp = cfg.uses_temperature_sync();
                    let uses_audio = cfg.uses_audio_reactive();

                    let (temp_c, cpu_load_pct) = if uses_temp {
                        let telem = TelemetryService::global().snapshot();
                        if let Some(raw_t) = telem.gpu.as_ref().and_then(|g| g.temp_c) {
                            let raw_f = raw_t as f32;
                            let alpha = (1.0 - (-dt_secs / TEMP_EMA_TAU_SECS).exp()).clamp(0.0, 1.0);
                            ema_temp_c = Some(match ema_temp_c {
                                Some(prev) => prev + (raw_f - prev) * alpha,
                                None => raw_f,
                            });
                        } else {
                            ema_temp_c = None;
                        }
                        (ema_temp_c, telem.cpu_usage_pct)
                    } else {
                        ema_temp_c = None;
                        (None, 0.0)
                    };

                    let audio_peak = if uses_audio {
                        let peak = audio_meter.sample_smoothed(dt_secs);
                        TelemetryService::global().set_audio_peak(peak);
                        peak
                    } else {
                        audio_meter.reset();
                        TelemetryService::global().set_audio_peak(0.0);
                        0.0
                    };

                    let mut preview_zones: Vec<Vec<[u8; 3]>> = Vec::with_capacity(cfg.zones.len());
                    let mut write_failed = false;
                    let is_virtual = controller.topology().is_virtual;

                    for (z_idx, zone_cfg) in cfg.zones.iter().enumerate() {
                        let led_count = (zone_cfg.led_count as usize).clamp(1, zone_cfg.max_leds.max(1) as usize);
                        let eff = cfg.effective_effect(z_idx);
                        let ctx = RenderContext {
                            time_s,
                            zone_index: z_idx,
                            temp_c,
                            cpu_load_pct,
                            audio_peak,
                        };
                        // sRGB frame for live UI preview (NO gamma correction)
                        let srgb_frame = render_effect(&eff, led_count, &ctx);

                        if is_virtual {
                            let _ = controller.set_zone_frame(z_idx, &srgb_frame);
                        } else if controller.is_connected() {
                            // Apply perceptual Gamma 2.2 ONLY on hardware output
                            let hw_pixels = if cfg.gamma_correction {
                                apply_gamma_22(&srgb_frame)
                            } else {
                                srgb_frame.clone()
                            };

                            let res = if pad_frame || !zone_cfg.enabled || !cfg.master_power {
                                let pad_len = (zone_cfg.max_leds as usize)
                                    .min(HARDWARE_PAD_MAX)
                                    .max(hw_pixels.len());
                                let mut padded = vec![[0u8; 3]; pad_len];
                                if zone_cfg.enabled && cfg.master_power {
                                    let copy_n = hw_pixels.len().min(pad_len);
                                    padded[..copy_n].copy_from_slice(&hw_pixels[..copy_n]);
                                }
                                controller.set_zone_frame(z_idx, &padded)
                            } else {
                                controller.set_zone_frame(z_idx, &hw_pixels)
                            };

                            if let Err(err) = res {
                                write_failed = true;
                                let mut status = engine.status_snapshot.lock().unwrap();
                                status.connected = false;
                                status.last_error = Some(format!("HID I/O error (reconnecting): {err}"));
                            }
                        }

                        preview_zones.push(srgb_frame);
                    }

                    if !write_failed && !is_virtual && controller.is_connected() {
                        if let Err(err) = controller.commit_frame() {
                            write_failed = true;
                            let mut status = engine.status_snapshot.lock().unwrap();
                            status.connected = false;
                            status.last_error = Some(format!("HID commit error: {err}"));
                        }
                    }

                    if write_failed {
                        last_reconnect_try = Instant::now() - Duration::from_secs(1);
                    }

                    {
                        let mut frame = engine.frame_snapshot.lock().unwrap();
                        frame.zone_leds = preview_zones;
                        frame.frame_seq = frame.frame_seq.wrapping_add(1);
                        frame.anim_time = time_s as f32;
                        frame.audio_peak = audio_peak;
                    }

                    if cfg.needs_animation() {
                        let st = engine.state.lock().unwrap();
                        if !st.dirty && !st.shutdown && !st.reconnect_requested {
                            let _ = engine.wake_cv.wait_timeout(st, FRAME_INTERVAL);
                        }
                    }
                }
            })
            .expect("spawn aura-hid-engine thread");
    }
}
