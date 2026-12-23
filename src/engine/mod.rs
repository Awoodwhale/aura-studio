//! Background lighting engine thread, multi-controller HAL orchestration, and split live snapshots.
//!
//! - Uses 0% CPU when Static / Off (blocks on Condvar until config changes or system wakes).
//! - Streams smooth 30 FPS Direct frames when animated, applying perceptual Gamma 2.2 ONLY
//!   to physical hardware frames (never to sRGB UI previews).
//! - Orchestrates multiple heterogeneous controllers simultaneously (e.g. ASUS Aura USB
//!   motherboard + native NVIDIA NVAPI I2C GPU RGB) with per-zone dirty-frame deduplication
//!   and per-controller error isolation.
//! - Separates low-frequency `DeviceStatusSnapshot` from 30 FPS `LiveFrameSnapshot` so UI
//!   components never trigger unnecessary Direct3D/DXGI `Present1()` calls while idle or collapsed.
//! - Coordinates `TelemetryService` (1 Hz GPU/CPU/RAM) and `AudioPeakMeter` (WASAPI peak).

pub mod asus_guard;
pub mod autostart;
pub mod config;
pub mod effects;
pub mod presets_catalog;

use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant};

use crate::engine::config::{AppConfig, EffectMode, Preset, ZoneConfig};
use crate::engine::effects::{RenderContext, apply_gamma_22, render_effect};
use crate::hal::{
    DeviceDiagnostics, DeviceTopology, RgbController, ZoneCapability, ZoneDescriptor,
    discover_all_controllers,
};
use crate::telemetry::{AudioPeakMeter, TelemetryService};

const TARGET_FPS: u64 = 30;
const FRAME_INTERVAL: Duration = Duration::from_millis(1000 / TARGET_FPS);
const HARDWARE_PAD_MAX: usize = 120;
const TEMP_EMA_TAU_SECS: f32 = 0.6;
const SAVE_DEBOUNCE: Duration = Duration::from_millis(300);

/// Per-controller connection, topology, and diagnostics status.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ControllerStatus {
    pub controller_id: String,
    pub display_name: String,
    pub vendor: String,
    pub connected: bool,
    pub is_virtual: bool,
    pub diagnostics: DeviceDiagnostics,
    pub last_error: Option<String>,
    pub zones_count: usize,
}

/// Low-frequency controller & connection status snapshot (aggregate + per-controller breakdown).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceStatusSnapshot {
    pub connected: bool,
    pub is_virtual: bool,
    pub display_name: String,
    pub vendor: String,
    pub diagnostics: DeviceDiagnostics,
    pub last_error: Option<String>,
    pub zones_count: usize,
    pub controllers: Vec<ControllerStatus>,
}

impl DeviceStatusSnapshot {
    /// Returns the explicit controller list, or synthesizes a single-controller entry from the
    /// aggregate fields when `controllers` is empty.
    pub fn effective_controllers(&self) -> Vec<ControllerStatus> {
        if !self.controllers.is_empty() {
            self.controllers.clone()
        } else {
            vec![ControllerStatus {
                controller_id: String::new(),
                display_name: self.display_name.clone(),
                vendor: self.vendor.clone(),
                connected: self.connected,
                is_virtual: self.is_virtual,
                diagnostics: self.diagnostics.clone(),
                last_error: self.last_error.clone(),
                zones_count: self.zones_count,
            }]
        }
    }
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
            controllers: Vec::new(),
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

struct ManagedController {
    driver: Box<dyn RgbController>,
    last_error: Option<String>,
    last_sent_frames: Vec<Vec<[u8; 3]>>,
}

impl ManagedController {
    fn new(driver: Box<dyn RgbController>) -> Self {
        let zones_len = driver.topology().zones.len();
        Self {
            driver,
            last_error: None,
            last_sent_frames: vec![Vec::new(); zones_len],
        }
    }
}

struct EngineState {
    config: AppConfig,
    ui_visible: bool,
    dirty: bool,
    reconnect_requested: bool,
    shutdown: bool,
    /// When true, pads the next physical Addressable HID write to wipe trailing higher-index LEDs.
    pad_next_frame: bool,
    /// Pending debounced disk save timestamp (flushed asynchronously on worker thread so UI drags never stall).
    save_dirty_since: Option<Instant>,
}

/// Sanitize a user-supplied custom preset name (strips control characters, clamps length, trims).
fn sanitize_custom_preset_name(raw: &str) -> String {
    let clean: String = raw
        .trim()
        .chars()
        .filter(|c| !c.is_control())
        .take(MAX_CUSTOM_PRESET_NAME_LEN)
        .collect();
    clean.trim().to_string()
}

/// Apply an effect strictly to `ZoneKind::Gpu` zones without disturbing case fans.
fn apply_gpu_only_effect(cfg: &mut AppConfig, preset_id: String, gpu_eff: config::EffectConfig) {
    // Snapshot current synced global effect into all zones before entering per-zone mode
    // so case fans keep their exact current lighting untouched.
    if cfg.sync_all {
        let snapshot = cfg.global_effect.clone();
        for z in &mut cfg.zones {
            z.effect = snapshot.clone();
        }
        cfg.sync_all = false;
    }
    for z in &mut cfg.zones {
        if z.kind == crate::hal::ZoneKind::Gpu {
            z.effect = gpu_eff.clone();
            if gpu_eff.mode != EffectMode::Off {
                z.enabled = true;
                cfg.master_power = true;
            }
        }
    }
    cfg.active_gpu_preset_id = Some(preset_id.clone());
    cfg.last_gpu_preset_id = Some(preset_id);
}

/// Maximum character length allowed for custom preset names.
pub const MAX_CUSTOM_PRESET_NAME_LEN: usize = 48;

/// Outcome of renaming a user-created custom preset via [`AuraEngine::rename_preset`].
#[derive(Debug, Clone)]
pub enum RenamePresetOutcome {
    /// Preset was renamed and scheduled for debounced disk persistence.
    Renamed { config: AppConfig, name: String },
    /// Trimmed name matched the current name; no state change or disk write needed.
    Unchanged,
    /// Provided name was empty or contained only whitespace/control characters.
    EmptyName,
    /// Preset ID was not found or belongs to a read-only built-in preset.
    NotEditable,
}

pub struct AuraEngine {
    state: Mutex<EngineState>,
    wake_cv: Condvar,
    status_snapshot: Mutex<DeviceStatusSnapshot>,
    frame_snapshot: Mutex<LiveFrameSnapshot>,
}

static GLOBAL_ENGINE: OnceLock<Arc<AuraEngine>> = OnceLock::new();

fn build_status_snapshot(
    controllers: &[ManagedController],
    demo_mode: bool,
    notices: &[String],
) -> DeviceStatusSnapshot {
    let mut ctrl_statuses = Vec::with_capacity(controllers.len());
    for mc in controllers {
        let topo = mc.driver.topology();
        let connected = if topo.is_virtual {
            demo_mode
        } else {
            mc.driver.is_connected()
        };
        ctrl_statuses.push(ControllerStatus {
            controller_id: topo.controller_id.clone(),
            display_name: topo.display_name.clone(),
            vendor: topo.vendor.clone(),
            connected,
            is_virtual: topo.is_virtual,
            diagnostics: topo.diagnostics.clone(),
            last_error: if demo_mode {
                None
            } else {
                mc.last_error.clone()
            },
            zones_count: topo.zones.len(),
        });
    }

    let primary = ctrl_statuses
        .iter()
        .find(|c| !c.is_virtual)
        .or_else(|| ctrl_statuses.first());

    let connected = ctrl_statuses.iter().any(|c| c.connected);
    let is_virtual = ctrl_statuses.is_empty() || ctrl_statuses.iter().all(|c| c.is_virtual);
    let zones_count: usize = ctrl_statuses.iter().map(|c| c.zones_count).sum();
    let last_error = if demo_mode {
        None
    } else {
        ctrl_statuses
            .iter()
            .find_map(|c| c.last_error.clone())
            .or_else(|| {
                if is_virtual {
                    notices.first().cloned()
                } else {
                    None
                }
            })
    };

    DeviceStatusSnapshot {
        connected,
        is_virtual,
        display_name: primary
            .map(|c| c.display_name.clone())
            .unwrap_or_else(|| "Virtual Studio PC".to_string()),
        vendor: primary
            .map(|c| c.vendor.clone())
            .unwrap_or_else(|| "Aura Studio".to_string()),
        diagnostics: primary.map(|c| c.diagnostics.clone()).unwrap_or_default(),
        last_error,
        zones_count,
        controllers: ctrl_statuses,
    }
}

fn build_zone_routes(
    zones: &[ZoneConfig],
    controllers: &[ManagedController],
) -> Vec<Option<(usize, usize)>> {
    let mut routes = Vec::with_capacity(zones.len());
    for zone_cfg in zones {
        // 1. Prefer exact (controller_id, zone.id) match when controller_id is populated.
        let mut matched = None;
        if !zone_cfg.controller_id.is_empty() {
            for (c_idx, mc) in controllers.iter().enumerate() {
                let topo = mc.driver.topology();
                if topo.controller_id == zone_cfg.controller_id {
                    if let Some(local_idx) = topo.zones.iter().position(|d| d.id == zone_cfg.id) {
                        matched = Some((c_idx, local_idx));
                        break;
                    }
                }
            }
        }
        // 2. Fallback: match by stable zone.id across all active controllers.
        if matched.is_none() {
            for (c_idx, mc) in controllers.iter().enumerate() {
                if let Some(local_idx) = mc
                    .driver
                    .topology()
                    .zones
                    .iter()
                    .position(|d| d.id == zone_cfg.id)
                {
                    matched = Some((c_idx, local_idx));
                    break;
                }
            }
        }
        routes.push(matched);
    }
    routes
}

fn topology_signature(controllers: &[ManagedController]) -> Vec<(String, Vec<ZoneDescriptor>)> {
    controllers
        .iter()
        .map(|mc| {
            let topo = mc.driver.topology();
            (topo.controller_id.clone(), topo.zones.clone())
        })
        .collect()
}

/// Build the hardware output pixel buffer for a physical zone.
///
/// - Applies perceptual Gamma 2.2 ONLY on physical hardware output (when enabled).
/// - Applies `HARDWARE_PAD_MAX` zero-padding ONLY on `ZoneCapability::Addressable` zones
///   with `max_leds > 1` — NEVER on `FixedMultiLed` / GPU zones.
fn build_physical_hw_frame(
    zone_cfg: &ZoneConfig,
    zone_cap: Option<&ZoneCapability>,
    srgb_frame: &[[u8; 3]],
    gamma_correction: bool,
    master_power: bool,
    pad_frame: bool,
) -> Vec<[u8; 3]> {
    let led_count = (zone_cfg.led_count as usize).clamp(1, zone_cfg.max_leds.max(1) as usize);
    let hw_pixels = if !zone_cfg.enabled || !master_power {
        vec![[0u8; 3]; led_count]
    } else if gamma_correction {
        apply_gamma_22(srgb_frame)
    } else {
        srgb_frame.to_vec()
    };

    let is_addressable_multi = matches!(
        zone_cap,
        Some(ZoneCapability::Addressable { max_leds, .. }) if *max_leds > 1
    );

    if is_addressable_multi && (pad_frame || !zone_cfg.enabled || !master_power) {
        let pad_len = (zone_cfg.max_leds as usize)
            .min(HARDWARE_PAD_MAX)
            .max(hw_pixels.len());
        let mut padded = vec![[0u8; 3]; pad_len];
        if zone_cfg.enabled && master_power {
            let copy_n = hw_pixels.len().min(pad_len);
            padded[..copy_n].copy_from_slice(&hw_pixels[..copy_n]);
        }
        padded
    } else {
        hw_pixels
    }
}

impl AuraEngine {
    pub fn global() -> Arc<Self> {
        GLOBAL_ENGINE
            .get_or_init(|| {
                let mut initial_cfg = AppConfig::load();
                let discovered = discover_all_controllers(initial_cfg.demo_mode);
                let initial_controllers: Vec<ManagedController> = discovered
                    .controllers
                    .into_iter()
                    .map(ManagedController::new)
                    .collect();

                let topo_refs: Vec<&DeviceTopology> = initial_controllers
                    .iter()
                    .map(|mc| mc.driver.topology())
                    .collect();
                initial_cfg.reconcile_with_topologies(&topo_refs);

                let initial_status = build_status_snapshot(
                    &initial_controllers,
                    initial_cfg.demo_mode,
                    &discovered.notices,
                );
                let initial_zone_leds: Vec<Vec<[u8; 3]>> = initial_cfg
                    .zones
                    .iter()
                    .map(|z| vec![[0u8; 3]; (z.led_count as usize).max(1)])
                    .collect();

                let start_minimized =
                    std::env::args().any(|a| a.eq_ignore_ascii_case("--minimized"));
                let ui_visible = !start_minimized;

                let telemetry = TelemetryService::global();
                telemetry.set_pawnio_enabled(initial_cfg.pawnio_enabled);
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
                Self::spawn_worker(Arc::clone(&engine), initial_controllers, discovered.notices);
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

    /// Read the latest 30 FPS sRGB LED frame snapshot for the Live Preview canvas.
    pub fn frame_snapshot(&self) -> LiveFrameSnapshot {
        self.frame_snapshot.lock().unwrap().clone()
    }

    fn sync_telemetry_polling(ui_visible: bool, cfg: &AppConfig) {
        let active = ui_visible || cfg.uses_temperature_sync();
        TelemetryService::global().set_active_polling(active);
    }

    pub fn update_config<F: FnOnce(&mut AppConfig)>(&self, f: F) -> AppConfig {
        let (updated, ui_visible, pawnio_changed) = {
            let mut st = self.state.lock().unwrap();
            let old_led_sig: Vec<(String, u16, bool)> = st
                .config
                .zones
                .iter()
                .map(|z| (z.id.clone(), z.led_count, z.enabled))
                .collect();
            let old_demo = st.config.demo_mode;
            let old_pawnio = st.config.pawnio_enabled;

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
            let pawnio_changed = st.config.pawnio_enabled != old_pawnio;
            st.dirty = true;
            st.save_dirty_since = Some(Instant::now());
            (st.config.clone(), st.ui_visible, pawnio_changed)
        };
        if pawnio_changed {
            TelemetryService::global().set_pawnio_enabled(updated.pawnio_enabled);
        }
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

    pub fn set_pawnio_enabled(&self, enabled: bool) -> AppConfig {
        self.update_config(|cfg| {
            cfg.pawnio_enabled = enabled;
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
                let has_gpu = cfg.zones.iter().any(|z| z.kind == crate::hal::ZoneKind::Gpu);
                if p.gpu_only && has_gpu {
                    let gpu_eff = p.gpu_effect.clone().unwrap_or_else(|| p.global_effect.clone());
                    apply_gpu_only_effect(cfg, p.id, gpu_eff);
                    return;
                }

                cfg.master_power = p.global_effect.mode != EffectMode::Off
                    || p.gpu_effect
                        .as_ref()
                        .is_some_and(|g| g.mode != EffectMode::Off);
                cfg.sync_all = (p.sync_all || p.gpu_only) && p.gpu_effect.is_none();
                cfg.global_effect = p.global_effect.clone();
                if cfg.sync_all {
                    for z in &mut cfg.zones {
                        z.effect = p.global_effect.clone();
                    }
                } else {
                    for z in &mut cfg.zones {
                        if let Some((_, eff)) = p.zone_effects.iter().find(|(id, _)| id == &z.id) {
                            z.effect = eff.clone();
                        } else if z.kind == crate::hal::ZoneKind::Gpu {
                            if let Some(ref gpu_eff) = p.gpu_effect {
                                z.effect = gpu_eff.clone();
                            } else {
                                z.effect = p.global_effect.clone();
                            }
                        } else {
                            z.effect = p.global_effect.clone();
                        }
                    }
                }
                cfg.active_preset_id = Some(p.id.clone());
                cfg.last_preset_id = Some(p.id);
                cfg.active_gpu_preset_id = None;
                cfg.last_gpu_preset_id = None;
            }
        })
    }

    /// Apply any preset strictly to `ZoneKind::Gpu` zones without disturbing case fans.
    pub fn apply_preset_gpu_only(&self, preset_id: &str) -> AppConfig {
        self.update_config(|cfg| {
            if let Some(p) = cfg.presets.iter().find(|p| p.id == preset_id).cloned() {
                let has_gpu = cfg.zones.iter().any(|z| z.kind == crate::hal::ZoneKind::Gpu);
                let gpu_eff = p.gpu_effect.clone().unwrap_or_else(|| p.global_effect.clone());
                if has_gpu {
                    apply_gpu_only_effect(cfg, p.id, gpu_eff);
                } else {
                    cfg.master_power = gpu_eff.mode != EffectMode::Off;
                    cfg.sync_all = true;
                    cfg.global_effect = gpu_eff.clone();
                    for z in &mut cfg.zones {
                        z.effect = gpu_eff.clone();
                    }
                    cfg.active_preset_id = Some(p.id.clone());
                    cfg.last_preset_id = Some(p.id);
                    cfg.active_gpu_preset_id = None;
                    cfg.last_gpu_preset_id = None;
                }
            }
        })
    }

    /// Apply any preset (including GPU-exclusive scenes) across ALL zones in full sync.
    pub fn apply_preset_sync_all(&self, preset_id: &str) -> AppConfig {
        self.update_config(|cfg| {
            if let Some(p) = cfg.presets.iter().find(|p| p.id == preset_id).cloned() {
                let eff = p.global_effect.clone();
                cfg.master_power = eff.mode != EffectMode::Off;
                cfg.sync_all = true;
                cfg.global_effect = eff.clone();
                for z in &mut cfg.zones {
                    z.effect = eff.clone();
                }
                cfg.active_preset_id = Some(p.id.clone());
                cfg.last_preset_id = Some(p.id);
                cfg.active_gpu_preset_id = None;
                cfg.last_gpu_preset_id = None;
            }
        })
    }

    /// Apply a one-click lighting recipe across all zones (or dual-zone Fan+GPU when
    /// `gpu_override` is provided), optionally linking a curated preset ID and Gamma 2.2.
    pub fn apply_recipe<'a>(
        &self,
        eff: config::EffectConfig,
        linked_preset_id: impl Into<Option<&'a str>>,
        enable_gamma: Option<bool>,
    ) -> AppConfig {
        self.apply_recipe_with_gpu(eff, None, linked_preset_id, enable_gamma)
    }

    pub fn apply_recipe_with_gpu<'a>(
        &self,
        eff: config::EffectConfig,
        gpu_override: Option<config::EffectConfig>,
        linked_preset_id: impl Into<Option<&'a str>>,
        enable_gamma: Option<bool>,
    ) -> AppConfig {
        let linked = linked_preset_id.into();
        self.update_config(|cfg| {
            let has_gpu = cfg.zones.iter().any(|z| z.kind == crate::hal::ZoneKind::Gpu);
            let split_gpu = has_gpu && gpu_override.is_some();
            cfg.master_power = eff.mode != EffectMode::Off
                || gpu_override
                    .as_ref()
                    .is_some_and(|g| g.mode != EffectMode::Off);
            cfg.sync_all = !split_gpu;
            cfg.global_effect = eff.clone();
            for z in &mut cfg.zones {
                if z.kind == crate::hal::ZoneKind::Gpu {
                    if let Some(ref gpu_eff) = gpu_override {
                        z.effect = gpu_eff.clone();
                    } else {
                        z.effect = eff.clone();
                    }
                } else {
                    z.effect = eff.clone();
                }
            }
            let resolved_preset_id = linked
                .filter(|id| !id.is_empty() && cfg.presets.iter().any(|p| p.id == *id))
                .map(|id| id.to_string());
            cfg.active_preset_id = resolved_preset_id.clone();
            if let Some(id) = resolved_preset_id {
                cfg.last_preset_id = Some(id);
            }
            cfg.active_gpu_preset_id = None;
            cfg.last_gpu_preset_id = None;
            if let Some(gamma) = enable_gamma {
                cfg.gamma_correction = gamma;
            }
        })
    }

    pub fn save_custom_preset(&self, name: String, vibe_tags: Vec<String>) -> AppConfig {
        let cleaned = sanitize_custom_preset_name(&name);
        let label = if cleaned.is_empty() {
            "Custom Preset".to_string()
        } else {
            cleaned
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
            let mut seq = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis())
                .unwrap_or(0);
            let id = loop {
                let candidate = format!("custom-{seq}");
                if !cfg.presets.iter().any(|p| p.id == candidate) {
                    break candidate;
                }
                seq = seq.saturating_add(1);
            };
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
                gpu_only: false,
                gpu_effect: None,
                zone_effects,
                channel_effects: Vec::new(),
            };
            cfg.presets.push(preset);
            cfg.active_preset_id = Some(id.clone());
            cfg.last_preset_id = Some(id);
            cfg.active_gpu_preset_id = None;
            cfg.last_gpu_preset_id = None;
        })
    }

    pub fn delete_preset(&self, preset_id: &str) -> AppConfig {
        self.update_config(|cfg| {
            let before = cfg.presets.len();
            cfg.presets.retain(|p| p.id != preset_id || p.is_builtin());
            if cfg.presets.len() == before {
                return;
            }
            if cfg.active_preset_id.as_deref() == Some(preset_id) {
                cfg.active_preset_id = None;
            }
            if cfg.active_gpu_preset_id.as_deref() == Some(preset_id) {
                cfg.active_gpu_preset_id = None;
            }
            if cfg.last_preset_id.as_deref() == Some(preset_id) {
                cfg.last_preset_id = None;
            }
            if cfg.last_gpu_preset_id.as_deref() == Some(preset_id) {
                cfg.last_gpu_preset_id = None;
            }
        })
    }

    /// Rename a user-created custom preset in-place while preserving its ID and lighting state.
    pub fn rename_preset(&self, preset_id: &str, new_name: &str) -> RenamePresetOutcome {
        let clean = sanitize_custom_preset_name(new_name);
        if clean.is_empty() {
            return RenamePresetOutcome::EmptyName;
        }

        let outcome = {
            let mut st = self.state.lock().unwrap();
            let Some(preset) = st
                .config
                .presets
                .iter_mut()
                .find(|p| p.id == preset_id && !p.is_builtin())
            else {
                return RenamePresetOutcome::NotEditable;
            };
            if preset.name == clean {
                return RenamePresetOutcome::Unchanged;
            }
            preset.name = clean.clone();
            st.save_dirty_since = Some(Instant::now());
            RenamePresetOutcome::Renamed {
                config: st.config.clone(),
                name: clean,
            }
        };
        self.wake_cv.notify_all();
        outcome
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

    fn spawn_worker(
        engine: Arc<Self>,
        initial_controllers: Vec<ManagedController>,
        initial_notices: Vec<String>,
    ) {
        thread::Builder::new()
            .name("aura-hid-engine".to_string())
            .spawn(move || {
                let start = Instant::now();
                let mut last_frame_tick = Instant::now();
                let mut controllers = initial_controllers;
                let mut discovery_notices = initial_notices;
                let mut zone_routes = {
                    let st = engine.state.lock().unwrap();
                    build_zone_routes(&st.config.zones, &controllers)
                };
                let mut last_reconnect_try = Instant::now();
                let mut audio_meter = AudioPeakMeter::new();
                let mut ema_temp_c: Option<f32> = None;

                loop {
                    let min_retry_delay = controllers
                        .iter()
                        .filter_map(|mc| mc.driver.pending_retry_after())
                        .min();

                    let (mut cfg, reconnect, pad_frame, shutdown, flush_save) = {
                        let mut st = engine.state.lock().unwrap();
                        if st.shutdown {
                            break;
                        }
                        let all_physical_healthy = !controllers.is_empty()
                            && controllers.iter().any(|mc| !mc.driver.topology().is_virtual)
                            && controllers.iter().all(|mc| {
                                mc.driver.topology().is_virtual || mc.driver.is_connected()
                            });
                        let idle_can_sleep_forever = all_physical_healthy || st.config.demo_mode;
                        let save_ready = st
                            .save_dirty_since
                            .is_some_and(|t| t.elapsed() >= SAVE_DEBOUNCE);

                        if !st.dirty
                            && !st.reconnect_requested
                            && !st.config.needs_animation()
                            && !save_ready
                            && min_retry_delay != Some(Duration::ZERO)
                        {
                            let mut wait_timeout: Option<Duration> = None;
                            if let Some(retry) = min_retry_delay {
                                wait_timeout = Some(retry.max(Duration::from_millis(5)));
                            }
                            if let Some(since) = st.save_dirty_since {
                                let save_wait = SAVE_DEBOUNCE
                                    .saturating_sub(since.elapsed())
                                    .max(Duration::from_millis(20));
                                wait_timeout = Some(match wait_timeout {
                                    Some(cur) => cur.min(save_wait),
                                    None => save_wait,
                                });
                            }
                            if !idle_can_sleep_forever {
                                let retry_wait = Duration::from_secs(3);
                                wait_timeout = Some(match wait_timeout {
                                    Some(cur) => cur.min(retry_wait),
                                    None => retry_wait,
                                });
                            }

                            if let Some(timeout) = wait_timeout {
                                let (guard, _) =
                                    engine.wake_cv.wait_timeout(st, timeout).unwrap();
                                st = guard;
                            } else {
                                st = engine.wake_cv.wait(st).unwrap();
                            }

                            if st.shutdown {
                                break;
                            }
                        }

                        let reconnect = st.reconnect_requested;
                        let pad = st.pad_next_frame;
                        let do_save = st
                            .save_dirty_since
                            .is_some_and(|t| t.elapsed() >= SAVE_DEBOUNCE);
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

                    // Re-discover hardware controllers if requested, if demo_mode changed, or
                    // periodically when all controllers are virtual or any physical device dropped.
                    let any_physical_disconnected = controllers
                        .iter()
                        .any(|mc| !mc.driver.topology().is_virtual && !mc.driver.is_connected());
                    let all_virtual = controllers
                        .iter()
                        .all(|mc| mc.driver.topology().is_virtual);
                    let needs_hw_retry = !cfg.demo_mode
                        && (all_virtual || any_physical_disconnected)
                        && last_reconnect_try.elapsed() >= Duration::from_secs(3);

                    if reconnect || needs_hw_retry {
                        last_reconnect_try = Instant::now();
                        let old_sig = topology_signature(&controllers);
                        let discovered = discover_all_controllers(cfg.demo_mode);
                        let new_controllers: Vec<ManagedController> = discovered
                            .controllers
                            .into_iter()
                            .map(ManagedController::new)
                            .collect();
                        let new_sig = topology_signature(&new_controllers);
                        let topo_changed = new_sig != old_sig;

                        controllers = new_controllers;
                        discovery_notices = discovered.notices;

                        if topo_changed {
                            let topo_refs: Vec<&DeviceTopology> = controllers
                                .iter()
                                .map(|mc| mc.driver.topology())
                                .collect();
                            {
                                let mut st = engine.state.lock().unwrap();
                                st.config.reconcile_with_topologies(&topo_refs);
                                st.save_dirty_since = None;
                                cfg = st.config.clone();
                            }
                            let _ = cfg.save();
                        }

                        zone_routes = build_zone_routes(&cfg.zones, &controllers);

                        let new_status = build_status_snapshot(
                            &controllers,
                            cfg.demo_mode,
                            &discovery_notices,
                        );
                        {
                            let mut status = engine.status_snapshot.lock().unwrap();
                            *status = new_status;
                        }
                    } else if zone_routes.len() != cfg.zones.len() {
                        zone_routes = build_zone_routes(&cfg.zones, &controllers);
                    }

                    let frame_start = Instant::now();
                    let now = frame_start;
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
                            let alpha =
                                (1.0 - (-dt_secs / TEMP_EMA_TAU_SECS).exp()).clamp(0.0, 1.0);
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
                    let mut any_write_failed = false;
                    let mut status_dirty = false;
                    let mut touched_controllers = vec![false; controllers.len()];
                    let mut active_zone_idx = 0usize;

                    for (z_idx, zone_cfg) in cfg.zones.iter().enumerate() {
                        let led_count = (zone_cfg.led_count as usize)
                            .clamp(1, zone_cfg.max_leds.max(1) as usize);
                        let eff = cfg.effective_effect(z_idx);
                        let effective_z_idx = active_zone_idx;
                        if zone_cfg.enabled {
                            active_zone_idx += 1;
                        }
                        let ctx = RenderContext {
                            time_s,
                            zone_index: effective_z_idx,
                            temp_c,
                            cpu_load_pct,
                            audio_peak,
                        };
                        // sRGB frame for live UI preview (NO gamma correction)
                        let srgb_frame = render_effect(&eff, led_count, &ctx);

                        if let Some((ctrl_idx, local_zone_idx)) =
                            zone_routes.get(z_idx).copied().flatten()
                        {
                            let mc = &mut controllers[ctrl_idx];
                            let (is_virtual, zone_cap) = {
                                let topo = mc.driver.topology();
                                (
                                    topo.is_virtual,
                                    topo.zones
                                        .get(local_zone_idx)
                                        .map(|z| z.capability.clone()),
                                )
                            };

                            if is_virtual {
                                let _ = mc.driver.set_zone_frame(local_zone_idx, &srgb_frame);
                            } else if mc.driver.is_connected() {
                                let final_hw_frame = build_physical_hw_frame(
                                    zone_cfg,
                                    zone_cap.as_ref(),
                                    &srgb_frame,
                                    cfg.gamma_correction,
                                    cfg.master_power,
                                    pad_frame,
                                );

                                // Per-zone dirty-frame dedup: skip identical frames unless
                                // `pad_frame` is set or a rate-limited write is still pending,
                                // ensuring a static GPU receives 0 I2C writes/sec while fans animate.
                                let has_pending_retry =
                                    mc.driver.pending_retry_after().is_some();
                                let frame_unchanged = !pad_frame
                                    && !has_pending_retry
                                    && mc
                                        .last_sent_frames
                                        .get(local_zone_idx)
                                        .is_some_and(|prev| {
                                            prev.as_slice() == final_hw_frame.as_slice()
                                        });

                                if !frame_unchanged {
                                    match mc
                                        .driver
                                        .set_zone_frame(local_zone_idx, &final_hw_frame)
                                    {
                                        Ok(()) => {
                                            touched_controllers[ctrl_idx] = true;
                                            if mc.driver.pending_retry_after().is_none() {
                                                if let Some(slot) =
                                                    mc.last_sent_frames.get_mut(local_zone_idx)
                                                {
                                                    *slot = final_hw_frame;
                                                }
                                            }
                                            if mc.last_error.take().is_some() {
                                                status_dirty = true;
                                            }
                                        }
                                        Err(err) => {
                                            any_write_failed = true;
                                            status_dirty = true;
                                            mc.last_error =
                                                Some(format!("I/O error (reconnecting): {err}"));
                                        }
                                    }
                                }
                            }
                        }

                        preview_zones.push(srgb_frame);
                    }

                    // Per-controller commit with isolated error tracking
                    for (ctrl_idx, mc) in controllers.iter_mut().enumerate() {
                        if touched_controllers[ctrl_idx]
                            && !mc.driver.topology().is_virtual
                            && mc.driver.is_connected()
                        {
                            if let Err(err) = mc.driver.commit_frame() {
                                any_write_failed = true;
                                status_dirty = true;
                                mc.last_error = Some(format!("Commit error: {err}"));
                            }
                        }
                    }

                    if status_dirty {
                        let next_status = build_status_snapshot(
                            &controllers,
                            cfg.demo_mode,
                            &discovery_notices,
                        );
                        let mut status = engine.status_snapshot.lock().unwrap();
                        *status = next_status;
                    }

                    if any_write_failed {
                        let now = Instant::now();
                        last_reconnect_try =
                            now.checked_sub(Duration::from_secs(1)).unwrap_or(now);
                    }

                    {
                        let mut frame = engine.frame_snapshot.lock().unwrap();
                        frame.zone_leds = preview_zones;
                        frame.frame_seq = frame.frame_seq.wrapping_add(1);
                        frame.anim_time = time_s as f32;
                        frame.audio_peak = audio_peak;
                    }

                    if cfg.needs_animation() {
                        let remaining = FRAME_INTERVAL.saturating_sub(frame_start.elapsed());
                        if !remaining.is_zero() {
                            let st = engine.state.lock().unwrap();
                            if !st.dirty && !st.shutdown && !st.reconnect_requested {
                                let _ = engine.wake_cv.wait_timeout(st, remaining);
                            }
                        }
                    }
                }
            })
            .expect("spawn aura-hid-engine thread");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::config::EffectConfig;
    use crate::hal::{VirtualDemoController, VirtualDemoGpuController, ZoneKind};

    #[test]
    fn zone_routes_and_status_snapshot_support_multiple_controllers() {
        let controllers = vec![
            ManagedController::new(Box::new(VirtualDemoController::new())),
            ManagedController::new(Box::new(VirtualDemoGpuController::new())),
        ];
        let topo_refs: Vec<&DeviceTopology> = controllers
            .iter()
            .map(|mc| mc.driver.topology())
            .collect();

        let mut cfg = AppConfig::default();
        cfg.reconcile_with_topologies(&topo_refs);
        let routes = build_zone_routes(&cfg.zones, &controllers);

        assert_eq!(
            routes,
            vec![Some((0, 0)), Some((0, 1)), Some((0, 2)), Some((1, 0))]
        );

        let snap = build_status_snapshot(&controllers, true, &[]);
        assert!(snap.connected);
        assert!(snap.is_virtual);
        assert_eq!(snap.zones_count, 4);
        assert_eq!(snap.controllers.len(), 2);
        assert_eq!(snap.controllers[0].controller_id, "virtual-demo-studio");
        assert_eq!(snap.controllers[0].zones_count, 3);
        assert_eq!(snap.controllers[1].controller_id, "virtual-demo-gpu");
        assert_eq!(snap.controllers[1].zones_count, 1);
    }

    #[test]
    fn physical_hw_frame_pads_addressable_zones_but_never_pads_fixed_gpu_zones() {
        let fan_zone = ZoneConfig {
            id: "argb-0".to_string(),
            controller_id: "asus-aura".to_string(),
            hw_channel: 0,
            name: "Case Fans".to_string(),
            kind: ZoneKind::CaseFan,
            enabled: true,
            device_count: 3,
            led_count: 20,
            max_leds: 120,
            parallel_units: true,
            effect: EffectConfig::default(),
            layout: None,
        };
        let fan_cap = ZoneCapability::Addressable {
            max_leds: 120,
            default_leds: 20,
        };
        let srgb_fan = vec![[255, 128, 0]; 20];
        let padded_fan =
            build_physical_hw_frame(&fan_zone, Some(&fan_cap), &srgb_fan, false, true, true);
        assert_eq!(padded_fan.len(), HARDWARE_PAD_MAX);
        assert_eq!(padded_fan[0], [255, 128, 0]);
        assert_eq!(padded_fan[20], [0, 0, 0]);

        let gpu_zone = ZoneConfig {
            id: "gpu-0-rgb".to_string(),
            controller_id: "nvapi-gpu-0".to_string(),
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
        };
        let gpu_cap = ZoneCapability::FixedMultiLed {
            led_count: 1,
            rgb_12v_headers: 0,
        };
        let srgb_gpu = vec![[0, 245, 212]];
        let gpu_frame_padded_flag =
            build_physical_hw_frame(&gpu_zone, Some(&gpu_cap), &srgb_gpu, false, true, true);
        assert_eq!(gpu_frame_padded_flag, vec![[0, 245, 212]]);

        let gpu_frame_off =
            build_physical_hw_frame(&gpu_zone, Some(&gpu_cap), &srgb_gpu, false, false, true);
        assert_eq!(gpu_frame_off, vec![[0, 0, 0]]);
    }

    #[test]
    fn apply_recipe_syncs_all_zones_and_accepts_option_or_str() {
        let demo_mb = VirtualDemoController::new();
        let demo_gpu = VirtualDemoGpuController::new();
        let mut cfg = AppConfig::default();
        cfg.reconcile_with_topologies(&[demo_mb.topology(), demo_gpu.topology()]);
        cfg.sync_all = false;
        cfg.gamma_correction = false;

        let engine = AuraEngine {
            state: Mutex::new(EngineState {
                config: cfg,
                ui_visible: true,
                dirty: false,
                reconnect_requested: false,
                shutdown: false,
                pad_next_frame: false,
                save_dirty_since: None,
            }),
            wake_cv: Condvar::new(),
            status_snapshot: Mutex::new(DeviceStatusSnapshot::default()),
            frame_snapshot: Mutex::new(LiveFrameSnapshot::default()),
        };

        let recipe = presets_catalog::find_setup_recipe("night-eye-care").unwrap();
        let eff = recipe.effect_config();
        let updated = engine.apply_recipe(eff.clone(), Some(recipe.preset_id), Some(true));
        assert!(updated.master_power);
        assert!(updated.sync_all);
        assert!(updated.gamma_correction);
        assert_eq!(updated.global_effect, eff);
        assert_eq!(updated.active_preset_id.as_deref(), Some(recipe.preset_id));
        assert!(updated.zones.iter().all(|z| z.effect == eff));

        // Also accepts bare `&str` (used by `store::apply_recipe`)
        let updated_str = engine.apply_recipe(eff.clone(), "aurora-borealis", None);
        assert_eq!(
            updated_str.active_preset_id.as_deref(),
            Some("aurora-borealis")
        );
        assert!(updated_str.gamma_correction);

        // And `None` with Off mode powers off cleanly
        let mut off_eff = eff;
        off_eff.mode = EffectMode::Off;
        let updated_off = engine.apply_recipe(off_eff, None, Some(false));
        assert!(!updated_off.master_power);
        assert!(!updated_off.gamma_correction);
        assert_eq!(updated_off.active_preset_id, None);
    }

    #[test]
    fn gpu_exclusive_and_dual_zone_presets_route_cleanly_without_disturbing_fans() {
        let demo_mb = VirtualDemoController::new();
        let demo_gpu = VirtualDemoGpuController::new();
        let mut cfg = AppConfig::default();
        cfg.reconcile_with_topologies(&[demo_mb.topology(), demo_gpu.topology()]);

        let engine = AuraEngine {
            state: Mutex::new(EngineState {
                config: cfg,
                ui_visible: true,
                dirty: false,
                reconnect_requested: false,
                shutdown: false,
                pad_next_frame: false,
                save_dirty_since: None,
            }),
            wake_cv: Condvar::new(),
            status_snapshot: Mutex::new(DeviceStatusSnapshot::default()),
            frame_snapshot: Mutex::new(LiveFrameSnapshot::default()),
        };

        // 1. Apply whole-rig preset ("aurora-borealis") across all zones
        let rig = engine.apply_preset("aurora-borealis");
        assert!(rig.sync_all);
        assert_eq!(rig.active_preset_id.as_deref(), Some("aurora-borealis"));
        assert_eq!(rig.active_gpu_preset_id, None);
        let fan_effect_before = rig.zones[0].effect.clone();

        // 2. Apply GPU-exclusive preset ("gpu-geforce-emerald") — MUST keep fans on AuroraSilk!
        let gpu_only = engine.apply_preset("gpu-geforce-emerald");
        assert!(!gpu_only.sync_all);
        assert_eq!(gpu_only.active_preset_id.as_deref(), Some("aurora-borealis"));
        assert_eq!(
            gpu_only.active_gpu_preset_id.as_deref(),
            Some("gpu-geforce-emerald")
        );
        assert_eq!(gpu_only.zones[0].effect, fan_effect_before);
        let gpu_z = gpu_only
            .zones
            .iter()
            .find(|z| z.kind == crate::hal::ZoneKind::Gpu)
            .unwrap();
        assert_eq!(gpu_z.effect.mode, EffectMode::Breathing);

        // 3. Apply GPU-exclusive preset with `apply_preset_sync_all` — syncs ALL zones!
        let synced = engine.apply_preset_sync_all("gpu-geforce-emerald");
        assert!(synced.sync_all);
        assert_eq!(synced.active_preset_id.as_deref(), Some("gpu-geforce-emerald"));
        assert_eq!(synced.active_gpu_preset_id, None);
        assert_eq!(synced.zones[0].effect.mode, EffectMode::Breathing);

        // 4. Apply dual-zone contrasting preset ("cyber-ice-fire") — fans get AuroraSilk, GPU gets CyberFire!
        let dual = engine.apply_preset("cyber-ice-fire");
        assert!(!dual.sync_all);
        assert_eq!(dual.active_preset_id.as_deref(), Some("cyber-ice-fire"));
        assert_eq!(dual.zones[0].effect.mode, EffectMode::AuroraSilk);
        let dual_gpu = dual
            .zones
            .iter()
            .find(|z| z.kind == crate::hal::ZoneKind::Gpu)
            .unwrap();
        assert_eq!(dual_gpu.effect.mode, EffectMode::CyberFire);

        // 5. Apply `gpu-stealth-off` — turns OFF only GPU while keeping fans powered ON!
        let blackout = engine.apply_preset("gpu-stealth-off");
        assert!(blackout.master_power);
        assert_eq!(blackout.last_preset_id.as_deref(), Some("cyber-ice-fire"));
        assert_eq!(
            blackout.last_gpu_preset_id.as_deref(),
            Some("gpu-stealth-off")
        );
        assert_eq!(blackout.zones[0].effect.mode, EffectMode::AuroraSilk);
        let off_gpu = blackout
            .zones
            .iter()
            .find(|z| z.kind == crate::hal::ZoneKind::Gpu)
            .unwrap();
        assert_eq!(off_gpu.effect.mode, EffectMode::Off);

        // 6. Save, rename & delete custom preset updates and clears `last_preset_id` cleanly
        let saved = engine.save_custom_preset("My Test Rig".to_string(), vec![]);
        let custom_id = saved.active_preset_id.clone().expect("custom id saved");
        assert_eq!(saved.last_preset_id.as_deref(), Some(custom_id.as_str()));

        // Consecutive saves in the same millisecond must generate strictly unique IDs
        let saved_second = engine.save_custom_preset("Second Rig".to_string(), vec![]);
        let second_id = saved_second
            .active_preset_id
            .clone()
            .expect("second custom id saved");
        assert_ne!(custom_id, second_id);

        // Built-in presets cannot be deleted
        let builtin_before = saved_second.presets.len();
        let after_builtin_del = engine.delete_preset("aurora-borealis");
        assert_eq!(after_builtin_del.presets.len(), builtin_before);
        assert!(after_builtin_del.presets.iter().any(|p| p.id == "aurora-borealis"));
        let _ = engine.delete_preset(&second_id);

        // Re-activate first custom preset to verify rename + delete pointer cleanup
        let _ = engine.apply_preset(&custom_id);

        // Reject empty / whitespace-only rename
        assert!(matches!(
            engine.rename_preset(&custom_id, "   \n\t "),
            RenamePresetOutcome::EmptyName
        ));
        // Reject renaming read-only built-in presets
        assert!(matches!(
            engine.rename_preset("aurora-borealis", "Hacked"),
            RenamePresetOutcome::NotEditable
        ));
        // Same-name rename is a silent no-op
        assert!(matches!(
            engine.rename_preset(&custom_id, "  My Test Rig  "),
            RenamePresetOutcome::Unchanged
        ));
        // Valid rename preserves preset ID and active/last pointers
        match engine.rename_preset(&custom_id, "  Night Desk RGB  ") {
            RenamePresetOutcome::Renamed { config, name } => {
                assert_eq!(name, "Night Desk RGB");
                assert_eq!(config.active_preset_id.as_deref(), Some(custom_id.as_str()));
                assert_eq!(config.last_preset_id.as_deref(), Some(custom_id.as_str()));
                let renamed = config.presets.iter().find(|p| p.id == custom_id).unwrap();
                assert_eq!(renamed.name, "Night Desk RGB");
            }
            other => panic!("expected Renamed, got {other:?}"),
        }

        let after_del = engine.delete_preset(&custom_id);
        assert_eq!(after_del.active_preset_id, None);
        assert_eq!(after_del.last_preset_id, None);
    }
}
