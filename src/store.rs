//! Reactive NSH UI state synchronized with `AuraEngine`, `TelemetryService`, i18n, and ASUS guard.
//!
//! Splits low-frequency controller/telemetry snapshots from high-frequency 30 FPS LED frames
//! so collapsed previews, non-Studio pages, and static/off effects cause zero idle GPU redraws.

use nsh_core::prelude::*;

use crate::engine::asus_guard::{self, AsusConflictStatus};
use crate::engine::autostart;
use crate::engine::config::{
    AppConfig, CloseBehavior, EffectCategory, EffectConfig, EffectMode, ZoneConfig,
};
use crate::engine::effects::{RenderContext, render_effect};
use crate::engine::{AuraEngine, DeviceStatusSnapshot, LiveFrameSnapshot};
use crate::i18n::{self, Language, ResolvedLang, TextKey, tr};
use crate::telemetry::{TelemetryService, TelemetrySnapshot};

/// Primary 4-section SaaS desktop navigation pages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppPage {
    Studio,
    Presets,
    Devices,
    Settings,
}

/// Active lighting edit scope in Lighting Studio: either all zones synced or one specific zone ID.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EditTarget {
    Global,
    Zone(String),
}

#[derive(Clone, PartialEq)]
pub struct AppStore {
    pub page: Signal<AppPage>,
    pub config: Signal<AppConfig>,
    pub status: Signal<DeviceStatusSnapshot>,
    pub frame: Signal<LiveFrameSnapshot>,
    pub telemetry: Signal<TelemetrySnapshot>,
    pub target: Signal<EditTarget>,
    pub autostart: Signal<bool>,
    pub main_open: Signal<bool>,
    /// 0 = primary, 1 = secondary, 2 = tertiary
    pub color_slot: Signal<u8>,
    pub effect_category: Signal<EffectCategory>,
    pub vibe_filter: Signal<String>,
    pub toast_msg: Signal<Option<String>>,
    pub asus_conflict: Signal<AsusConflictStatus>,
}

fn default_target_for_config(cfg: &AppConfig) -> EditTarget {
    if cfg.sync_all {
        return EditTarget::Global;
    }
    cfg.zones
        .iter()
        .find(|z| z.enabled)
        .or_else(|| cfg.zones.first())
        .map(|z| EditTarget::Zone(z.id.clone()))
        .unwrap_or(EditTarget::Global)
}

fn render_sync_frame(
    cfg: &AppConfig,
    base: &LiveFrameSnapshot,
    telem: &TelemetrySnapshot,
) -> LiveFrameSnapshot {
    let temp_c = telem.gpu.as_ref().and_then(|g| g.temp_c).map(|t| t as f32);
    let mut zone_leds = Vec::with_capacity(cfg.zones.len());
    for (idx, zone) in cfg.zones.iter().enumerate() {
        let led_count = (zone.led_count as usize).clamp(1, zone.max_leds.max(1) as usize);
        let eff = cfg.effective_effect(idx);
        let ctx = RenderContext {
            time_s: base.anim_time as f64,
            zone_index: idx,
            temp_c,
            cpu_load_pct: telem.cpu_usage_pct,
            audio_peak: base.audio_peak,
        };
        zone_leds.push(render_effect(&eff, led_count, &ctx));
    }
    LiveFrameSnapshot {
        frame_seq: base.frame_seq.wrapping_add(1),
        anim_time: base.anim_time,
        zone_leds,
        audio_peak: base.audio_peak,
    }
}

impl Default for AppStore {
    fn default() -> Self {
        let engine = AuraEngine::global();
        let cfg = engine.config();
        let status = engine.status_snapshot();
        let telem = TelemetryService::global().snapshot();
        let base_frame = engine.frame_snapshot();
        let frame = render_sync_frame(&cfg, &base_frame, &telem);
        let start_minimized = std::env::args().any(|a| a.eq_ignore_ascii_case("--minimized"));
        let initial_target = default_target_for_config(&cfg);
        let conflict = asus_guard::check_asus_conflict();

        Self {
            page: signal(AppPage::Studio),
            config: signal(cfg),
            status: signal(status),
            frame: signal(frame),
            telemetry: signal(telem),
            target: signal(initial_target),
            autostart: signal(autostart::is_autostart_enabled()),
            main_open: signal(!start_minimized),
            color_slot: signal(0),
            effect_category: signal(EffectCategory::All),
            vibe_filter: signal("all".to_string()),
            toast_msg: signal(None),
            asus_conflict: signal(conflict),
        }
    }
}

pub fn state() -> Signal<AppStore> {
    global::<AppStore>()
}

pub fn page() -> AppPage {
    state().with(|s| s.page.get())
}

pub fn set_page(next: AppPage) {
    let changed = state().with(|s| {
        if s.page.get_untracked() != next {
            s.page.set(next);
            true
        } else {
            false
        }
    });
    if changed {
        match next {
            AppPage::Studio => {
                if !state().with(|s| s.config.get_untracked().preview_collapsed) {
                    force_refresh_frame();
                }
            }
            AppPage::Devices => {
                TelemetryService::global().refresh_now();
                refresh_status_and_telemetry();
            }
            AppPage::Presets | AppPage::Settings => {}
        }
    }
}

/// Reactive helper returning the user's selected `Language` preference (`Auto`, `ZhCn`, etc.).
pub fn selected_language() -> Language {
    state().with(|s| s.config.get().language)
}

/// Reactive helper returning the resolved display language (`ZhCn`, `EnUs`, `ZhTw`, `JaJp`).
pub fn lang() -> ResolvedLang {
    selected_language().resolve()
}

pub fn set_language(language: Language) {
    i18n::sync_nsh_locale(language);
    let resolved = language.resolve();
    let cfg = AuraEngine::global().update_config(|c| {
        c.language = language;
    });
    let msg = i18n::language_switched_fmt(resolved, language);
    state().with(|s| {
        s.config.set(cfg);
        s.toast_msg.set(Some(msg));
    });
}

pub fn close_behavior() -> CloseBehavior {
    state().with(|s| s.config.get().close_behavior)
}

pub fn close_behavior_untracked() -> CloseBehavior {
    state().with(|s| s.config.get_untracked().close_behavior)
}

pub fn set_close_behavior(behavior: CloseBehavior) {
    let cur_lang = state()
        .with(|s| s.config.get_untracked().language)
        .resolve();
    let cfg = AuraEngine::global().update_config(|c| {
        c.close_behavior = behavior;
    });
    let key = match behavior {
        CloseBehavior::MinimizeToTray => TextKey::ToastCloseHideToTray,
        CloseBehavior::QuitApp => TextKey::ToastCloseQuitApp,
    };
    state().with(|s| {
        s.config.set(cfg);
        s.toast_msg.set(Some(tr(cur_lang, key).to_string()));
    });
}

pub fn preview_collapsed() -> bool {
    state().with(|s| s.config.get().preview_collapsed)
}

pub fn toggle_preview_collapsed() {
    let cur = state().with(|s| s.config.get_untracked().preview_collapsed);
    set_preview_collapsed(!cur);
}

pub fn set_preview_collapsed(collapsed: bool) {
    let cfg = AuraEngine::global().set_preview_collapsed(collapsed);
    state().with(|s| s.config.set(cfg));
    if !collapsed {
        force_refresh_frame();
    }
}

pub fn set_gamma_correction(enabled: bool) {
    let cfg = AuraEngine::global().set_gamma_correction(enabled);
    state().with(|s| s.config.set(cfg));
}

pub fn set_demo_mode(enabled: bool) {
    let cfg = AuraEngine::global().set_demo_mode(enabled);
    state().with(|s| s.config.set(cfg));
    refresh_status_and_telemetry();
}

pub fn set_autostart(enabled: bool) {
    let cur_lang = state()
        .with(|s| s.config.get_untracked().language)
        .resolve();
    match autostart::set_autostart_enabled(enabled) {
        Ok(()) => {
            state().with(|s| {
                s.autostart.set(enabled);
                let key = if enabled {
                    TextKey::ToastAutostartEnabled
                } else {
                    TextKey::ToastAutostartDisabled
                };
                s.toast_msg.set(Some(tr(cur_lang, key).to_string()));
            });
        }
        Err(e) => {
            state().with(|s| s.toast_msg.set(Some(e)));
        }
    }
}

pub fn toggle_power() {
    let cfg = AuraEngine::global().toggle_power();
    state().with(|s| s.config.set(cfg));
    force_refresh_frame();
}

pub fn toggle_sync() {
    let cfg = AuraEngine::global().update_config(|c| {
        c.sync_all = !c.sync_all;
        c.active_preset_id = None;
    });
    state().with(|s| {
        if cfg.sync_all {
            s.target.set(EditTarget::Global);
        } else if matches!(s.target.get_untracked(), EditTarget::Global) {
            s.target.set(default_target_for_config(&cfg));
        }
        s.config.set(cfg);
    });
    force_refresh_frame();
}

pub fn set_target(target: EditTarget) {
    let is_global = matches!(target, EditTarget::Global);
    let cfg = AuraEngine::global().update_config(|c| {
        c.sync_all = is_global;
    });
    state().with(|s| {
        s.target.set(target);
        s.config.set(cfg);
    });
    force_refresh_frame();
}

/// Reactive read of the `EffectConfig` for whichever target (Global or Zone) is currently active.
pub fn current_effect() -> EffectConfig {
    let (cfg, tgt) = state().with(|s| (s.config.get(), s.target.get()));
    match tgt {
        EditTarget::Global => cfg.global_effect,
        EditTarget::Zone(ref id) => cfg
            .zones
            .iter()
            .find(|z| &z.id == id)
            .map(|z| z.effect.clone())
            .unwrap_or(cfg.global_effect),
    }
}

/// Mutate the `EffectConfig` for the currently active edit scope (`Global` or `Zone(id)`).
pub fn mutate_active_effect<F: FnOnce(&mut EffectConfig)>(f: F) {
    let tgt = state().with(|s| s.target.get_untracked());
    let cfg = AuraEngine::global().update_config(|c| {
        c.active_preset_id = None;
        match &tgt {
            EditTarget::Global => {
                c.sync_all = true;
                f(&mut c.global_effect);
                if c.global_effect.mode != EffectMode::Off {
                    c.master_power = true;
                }
            }
            EditTarget::Zone(zone_id) => {
                c.sync_all = false;
                if let Some(zone) = c.zones.iter_mut().find(|z| &z.id == zone_id) {
                    f(&mut zone.effect);
                    if zone.effect.mode != EffectMode::Off {
                        c.master_power = true;
                        zone.enabled = true;
                    }
                } else {
                    f(&mut c.global_effect);
                    if c.global_effect.mode != EffectMode::Off {
                        c.master_power = true;
                    }
                }
            }
        }
    });
    state().with(|s| s.config.set(cfg));
    force_refresh_frame();
}

/// Adjust master brightness across global or all zones (used by the sidebar quick brightness slider).
pub fn set_master_brightness(brightness: u8) {
    let b = brightness.min(100);
    let cfg = AuraEngine::global().update_config(|c| {
        c.active_preset_id = None;
        c.global_effect.brightness = b;
        for z in &mut c.zones {
            z.effect.brightness = b;
        }
        if b > 0 && !c.master_power {
            c.master_power = true;
        }
    });
    state().with(|s| s.config.set(cfg));
    force_refresh_frame();
}

pub fn update_zone<F: FnOnce(&mut ZoneConfig)>(zone_id: &str, f: F) {
    let cfg = AuraEngine::global().update_zone(zone_id, f);
    state().with(|s| s.config.set(cfg));
    force_refresh_frame();
}

pub fn apply_preset(id: &str) {
    let cfg = AuraEngine::global().apply_preset(id);
    state().with(|s| {
        s.target.set(default_target_for_config(&cfg));
        s.config.set(cfg);
    });
    force_refresh_frame();
}

pub fn save_custom_preset(name: String, vibe_tags: Vec<String>) {
    let cur_lang = state()
        .with(|s| s.config.get_untracked().language)
        .resolve();
    let final_name = if name.trim().is_empty() {
        tr(cur_lang, TextKey::DefaultCustomPresetName).to_string()
    } else {
        name.trim().to_string()
    };
    let cfg = AuraEngine::global().save_custom_preset(final_name, vibe_tags);
    state().with(|s| {
        s.config.set(cfg);
        s.toast_msg
            .set(Some(tr(cur_lang, TextKey::ToastPresetSaved).to_string()));
    });
}

pub fn delete_preset(id: &str) {
    let cur_lang = state()
        .with(|s| s.config.get_untracked().language)
        .resolve();
    let cfg = AuraEngine::global().delete_preset(id);
    state().with(|s| {
        s.config.set(cfg);
        s.toast_msg
            .set(Some(tr(cur_lang, TextKey::ToastPresetDeleted).to_string()));
    });
}

pub fn reconnect_hardware() {
    let cur_lang = state()
        .with(|s| s.config.get_untracked().language)
        .resolve();
    refresh_asus_conflict();
    AuraEngine::global().request_reconnect();
    state().with(|s| {
        s.toast_msg
            .set(Some(tr(cur_lang, TextKey::ToastReconnecting).to_string()));
    });
}

/// Polled at 1 Hz while the main window is open. Updates low-frequency controller status,
/// hardware telemetry, and reconciles zone topology changes (e.g. Demo Mode toggle or reconnect).
pub fn refresh_status_and_telemetry() {
    let engine = AuraEngine::global();
    let next_status = engine.status_snapshot();
    let next_telem = TelemetryService::global().snapshot();
    let engine_cfg = engine.config();

    let mut topology_updated = false;
    state().with(|s| {
        if s.status.get_untracked() != next_status {
            s.status.set(next_status);
        }
        if s.telemetry.get_untracked() != next_telem {
            s.telemetry.set(next_telem);
        }
        let cur_cfg = s.config.get_untracked();
        if cur_cfg.zones != engine_cfg.zones {
            let cur_target = s.target.get_untracked();
            if let EditTarget::Zone(ref z_id) = cur_target {
                if !engine_cfg.zones.iter().any(|z| &z.id == z_id) {
                    s.target.set(default_target_for_config(&engine_cfg));
                }
            }
            s.config.set(engine_cfg);
            topology_updated = true;
        }
    });

    if topology_updated {
        force_refresh_frame();
    }
}

/// Polled at 30 FPS (33ms) while the main window is open.
/// Strictly gated: ONLY updates `frame` when on `AppPage::Studio`, preview is expanded,
/// window is visible, and an animated effect is active — guaranteeing 0 continuous GPU redraws
/// when collapsed, on other tabs, or in Static / Off mode!
pub fn refresh_frame_if_needed() {
    let should_update = state().with(|s| {
        if !s.main_open.get_untracked() {
            return false;
        }
        if s.page.get_untracked() != AppPage::Studio {
            return false;
        }
        let cfg = s.config.get_untracked();
        !cfg.preview_collapsed && cfg.needs_animation()
    });
    if !should_update {
        return;
    }

    let next = AuraEngine::global().frame_snapshot();
    state().with(|s| {
        if s.frame.get_untracked().frame_seq != next.frame_seq {
            s.frame.set(next);
        }
    });
}

/// Synchronously refreshes the preview LED frame immediately (used on user edits, preset apply,
/// power toggles, and preview expand so even Static/Off modes update with zero frame latency).
pub fn force_refresh_frame() {
    let base = AuraEngine::global().frame_snapshot();
    let telem = TelemetryService::global().snapshot();
    state().with(|s| {
        let cfg = s.config.get_untracked();
        let rendered = render_sync_frame(&cfg, &base, &telem);
        s.frame.set(rendered);
    });
}

pub fn refresh_asus_conflict() {
    let status = asus_guard::check_asus_conflict();
    state().with(|s| {
        if s.asus_conflict.get_untracked() != status {
            s.asus_conflict.set(status);
        }
    });
}

pub fn stop_asus_lighting_service() {
    let cur_lang = state()
        .with(|s| s.config.get_untracked().language)
        .resolve();
    match asus_guard::stop_lighting_service_now() {
        Ok(()) => {
            refresh_asus_conflict();
            AuraEngine::global().request_reconnect();
            state().with(|s| {
                s.toast_msg.set(Some(
                    tr(cur_lang, TextKey::ToastLightingServiceStopped).to_string(),
                ));
            });
        }
        Err(err) => {
            refresh_asus_conflict();
            state().with(|s| s.toast_msg.set(Some(err)));
        }
    }
}

pub fn show_main_window() {
    AuraEngine::global().set_ui_visible(true);
    state().with(|s| s.main_open.set(true));
    force_refresh_frame();
}

pub fn hide_main_window() {
    AuraEngine::global().set_ui_visible(false);
    state().with(|s| s.main_open.set(false));
}

pub fn set_toast(msg: impl Into<String>) {
    let text = msg.into();
    state().with(|s| s.toast_msg.set(Some(text)));
}

pub fn clear_toast() {
    state().with(|s| s.toast_msg.set(None));
}

// ---------------------------------------------------------------------------
// Studio / Presets UI Filter Helpers
// ---------------------------------------------------------------------------

pub fn color_slot() -> u8 {
    state().with(|s| s.color_slot.get())
}

pub fn set_color_slot(slot: u8) {
    state().with(|s| s.color_slot.set(slot.min(2)));
}

pub fn effect_category() -> EffectCategory {
    state().with(|s| s.effect_category.get())
}

pub fn set_effect_category(cat: EffectCategory) {
    state().with(|s| s.effect_category.set(cat));
}

pub fn vibe_filter() -> String {
    state().with(|s| s.vibe_filter.get())
}

pub fn set_vibe_filter(vibe: impl Into<String>) {
    state().with(|s| s.vibe_filter.set(vibe.into()));
}
