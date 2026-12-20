//! Reactive NSH UI state synchronized with the background `AuraEngine`, i18n, and ASUS guard.

use nsh_core::prelude::*;

use crate::engine::asus_guard::{self, AsusConflictStatus};
use crate::engine::autostart;
use crate::engine::config::{AppConfig, CloseBehavior, EffectConfig, EffectMode, Rgb};
use crate::engine::{AuraEngine, LiveSnapshot};
use crate::i18n::{self, Language, ResolvedLang, TextKey, tr};

/// Editing target in the sidebar: either Global Sync or a specific ARGB header (0, 1, 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditTarget {
    Global,
    Channel(usize),
}

#[derive(Clone, PartialEq)]
pub struct AppStore {
    pub config: Signal<AppConfig>,
    pub snapshot: Signal<LiveSnapshot>,
    pub target: Signal<EditTarget>,
    pub autostart: Signal<bool>,
    pub main_open: Signal<bool>,
    pub color_slot: Signal<u8>, // 0 = primary, 1 = secondary
    pub toast_msg: Signal<Option<String>>,
    pub asus_conflict: Signal<AsusConflictStatus>,
}

impl Default for AppStore {
    fn default() -> Self {
        let engine = AuraEngine::global();
        let cfg = engine.config();
        let snap = engine.snapshot();
        let start_minimized = std::env::args().any(|a| a.eq_ignore_ascii_case("--minimized"));
        let initial_target = if cfg.sync_all {
            EditTarget::Global
        } else {
            EditTarget::Channel(2)
        };
        let conflict = asus_guard::check_asus_conflict();
        Self {
            config: signal(cfg),
            snapshot: signal(snap),
            target: signal(initial_target),
            autostart: signal(autostart::is_autostart_enabled()),
            main_open: signal(!start_minimized),
            color_slot: signal(0),
            toast_msg: signal(None),
            asus_conflict: signal(conflict),
        }
    }
}

pub fn state() -> Signal<AppStore> {
    global::<AppStore>()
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

pub fn refresh_snapshot() {
    let snap = AuraEngine::global().snapshot();
    state().with(|s| {
        s.snapshot.set(snap);
    });
}

pub fn refresh_asus_conflict() {
    let status = asus_guard::check_asus_conflict();
    state().with(|s| {
        s.asus_conflict.set(status);
    });
}

pub fn stop_asus_lighting_service() {
    let cur_lang = state().with(|s| s.config.get_untracked().language).resolve();
    match asus_guard::stop_lighting_service_now() {
        Ok(()) => {
            refresh_asus_conflict();
            AuraEngine::global().request_reconnect();
            state().with(|s| {
                s.toast_msg
                    .set(Some(tr(cur_lang, TextKey::ToastLightingServiceStopped).to_string()));
            });
        }
        Err(err) => {
            refresh_asus_conflict();
            state().with(|s| s.toast_msg.set(Some(err)));
        }
    }
}

pub fn show_main_window() {
    state().with(|s| s.main_open.set(true));
}

pub fn hide_main_window() {
    state().with(|s| s.main_open.set(false));
}

pub fn toggle_power() {
    let cfg = AuraEngine::global().toggle_power();
    state().with(|s| s.config.set(cfg));
    refresh_snapshot();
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
            s.target.set(EditTarget::Channel(2));
        }
        s.config.set(cfg);
    });
    refresh_snapshot();
}

pub fn select_target(target: EditTarget) {
    let need_unsync = matches!(target, EditTarget::Channel(_));
    let need_sync = matches!(target, EditTarget::Global);
    let cfg = AuraEngine::global().update_config(|c| {
        if need_sync {
            c.sync_all = true;
        } else if need_unsync {
            c.sync_all = false;
        }
    });
    state().with(|s| {
        s.target.set(target);
        s.config.set(cfg);
    });
}

/// Read the `EffectConfig` for whichever target is currently selected.
pub fn active_effect() -> EffectConfig {
    let (cfg, tgt) = state().with(|s| (s.config.get(), s.target.get()));
    match tgt {
        EditTarget::Global => cfg.global_effect,
        EditTarget::Channel(i) => cfg.channels[i.min(2)].effect.clone(),
    }
}

/// Mutate the `EffectConfig` for the currently selected target.
pub fn update_active_effect<F: FnOnce(&mut EffectConfig)>(f: F) {
    let tgt = state().with(|s| s.target.get_untracked());
    let cfg = AuraEngine::global().update_config(|c| {
        c.active_preset_id = None;
        match tgt {
            EditTarget::Global => {
                c.sync_all = true;
                f(&mut c.global_effect);
                if c.global_effect.mode != EffectMode::Off {
                    c.master_power = true;
                }
            }
            EditTarget::Channel(i) => {
                let idx = i.min(2);
                c.sync_all = false;
                f(&mut c.channels[idx].effect);
                if c.channels[idx].effect.mode != EffectMode::Off {
                    c.master_power = true;
                    c.channels[idx].enabled = true;
                }
            }
        }
    });
    state().with(|s| s.config.set(cfg));
    refresh_snapshot();
}

pub fn set_mode(mode: EffectMode) {
    update_active_effect(|e| e.mode = mode);
}

pub fn set_primary_color(color: Rgb) {
    update_active_effect(|e| e.primary = color);
}

pub fn set_secondary_color(color: Rgb) {
    update_active_effect(|e| e.secondary = color);
}

pub fn set_active_slot_color(color: Rgb) {
    let slot = state().with(|s| s.color_slot.get_untracked());
    if slot == 0 {
        set_primary_color(color);
    } else {
        set_secondary_color(color);
    }
}

pub fn set_brightness(val: u8) {
    update_active_effect(|e| e.brightness = val.min(100));
}

pub fn set_speed(val: u8) {
    update_active_effect(|e| e.speed = val.clamp(1, 100));
}

pub fn set_reverse(rev: bool) {
    update_active_effect(|e| e.reverse = rev);
}

pub fn set_channel_enabled(ch: usize, enabled: bool) {
    let cfg = AuraEngine::global().update_config(|c| {
        let idx = ch.min(2);
        c.channels[idx].enabled = enabled;
        if enabled && c.channels[idx].fan_count == 0 {
            c.channels[idx].fan_count = 1;
        }
    });
    state().with(|s| s.config.set(cfg));
    refresh_snapshot();
}

pub fn set_channel_led_count(ch: usize, leds: u16) {
    let cfg = AuraEngine::global().update_config(|c| {
        c.channels[ch.min(2)].led_count = leds.clamp(4, 120);
    });
    state().with(|s| s.config.set(cfg));
    refresh_snapshot();
}

pub fn set_channel_fan_count(ch: usize, fans: u8) {
    let cfg = AuraEngine::global().update_config(|c| {
        c.channels[ch.min(2)].fan_count = fans.min(6);
    });
    state().with(|s| s.config.set(cfg));
    refresh_snapshot();
}

pub fn apply_preset(id: &str) {
    let cfg = AuraEngine::global().apply_preset(id);
    state().with(|s| {
        s.target.set(if cfg.sync_all {
            EditTarget::Global
        } else {
            EditTarget::Channel(2)
        });
        s.config.set(cfg);
    });
    refresh_snapshot();
}

pub fn save_custom_preset(name: String) {
    let cur_lang = state().with(|s| s.config.get_untracked().language).resolve();
    let final_name = if name.trim().is_empty() {
        tr(cur_lang, TextKey::DefaultCustomPresetName).to_string()
    } else {
        name
    };
    let cfg = AuraEngine::global().save_custom_preset(final_name);
    state().with(|s| {
        s.config.set(cfg);
        s.toast_msg
            .set(Some(tr(cur_lang, TextKey::ToastPresetSaved).to_string()));
    });
}

pub fn delete_preset(id: &str) {
    let cfg = AuraEngine::global().delete_preset(id);
    state().with(|s| s.config.set(cfg));
}

pub fn close_behavior() -> CloseBehavior {
    state().with(|s| s.config.get().close_behavior)
}

pub fn close_behavior_untracked() -> CloseBehavior {
    state().with(|s| s.config.get_untracked().close_behavior)
}

pub fn set_close_behavior(behavior: CloseBehavior) {
    let cur_lang = state().with(|s| s.config.get_untracked().language).resolve();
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

pub fn set_autostart(enabled: bool) {
    let cur_lang = state().with(|s| s.config.get_untracked().language).resolve();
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

pub fn reconnect_hardware() {
    let cur_lang = state().with(|s| s.config.get_untracked().language).resolve();
    refresh_asus_conflict();
    AuraEngine::global().request_reconnect();
    state().with(|s| {
        s.toast_msg
            .set(Some(tr(cur_lang, TextKey::ToastReconnecting).to_string()));
    });
}
