//! Reactive NSH UI state synchronized with `AuraEngine`, `TelemetryService`, i18n, and ASUS guard.
//!
//! Splits low-frequency controller/telemetry snapshots from high-frequency 30 FPS LED frames
//! so collapsed previews, non-Studio pages, and static/off effects skip unnecessary canvas redraws.

use std::path::Path;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use nsh_core::prelude::*;

use crate::engine::asus_guard::{self, AsusConflictStatus};
use crate::engine::autostart;
use crate::engine::config::{
    AppConfig, AppTheme, ChassisProportions, ChassisSlotLayout, CloseBehavior,
    DEFAULT_GLOBAL_HOTKEY, EffectCategory, EffectConfig, EffectMode, FONT_SCALE_MAX_PCT,
    FONT_SCALE_MIN_PCT, FontPreset, FontScalePreset, Preset, ZoneConfig,
    format_global_hotkey_display, normalize_global_hotkey,
};
use crate::engine::effects::{RenderContext, render_effect};
use crate::engine::{
    AuraEngine, ControllerStatus, DeviceStatusSnapshot, LiveFrameSnapshot, RenamePresetOutcome,
};
use crate::i18n::{self, Language, ResolvedLang, TextKey, tr};
use crate::telemetry::pawnio_installer::{
    self, DownloadProgress, PawnIoInstallStage, PawnIoSetupError,
};
use crate::telemetry::{PawnIoState, TelemetryService, TelemetrySnapshot};
use crate::ui::fonts;

/// Primary 5-section SaaS desktop navigation pages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppPage {
    Studio,
    Presets,
    Devices,
    Settings,
    About,
}

/// Sub-view inside the Presets page: curated theme gallery or interactive lighting guide.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PresetsSubView {
    Gallery,
    Guide,
}

/// Live Windows `RegisterHotKey` registration status for the configured global toggle shortcut.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HotkeyBindStatus {
    Active,
    Disabled,
    Conflict,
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
    pub presets_tab: Signal<PresetsSubView>,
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
    /// Persisted Studio 3D preview canvas width across page switches (prevents stale clip on remount).
    pub preview_stage_w: Signal<f32>,
    /// Live measured content-area viewport width (points) powering responsive grids across all pages.
    pub content_w: Signal<f32>,
    /// Interactive 3D chassis drag-to-reposition mode toggle.
    pub preview_edit_layout: Signal<bool>,
    /// Sandbox mode: when true, Studio edits preview live on 3D chassis without writing to hardware.
    pub preview_only: Signal<bool>,
    /// Pending unapplied sandbox configuration while `preview_only` is enabled.
    pub draft_config: Signal<Option<AppConfig>>,
    /// Local animation clock for smooth 30 FPS draft previews.
    pub draft_anim_time: Signal<f32>,
    /// Inline collapsible tuning tutorial state inside Color/Motion cards.
    pub show_tuning_tutorial: Signal<bool>,
    /// True while an asynchronous hardware & telemetry refresh is running in the background.
    pub is_refreshing: Signal<bool>,
    /// Live background auto-install / uninstall stage for optional PawnIO hardware telemetry.
    pub pawnio_install_stage: Signal<PawnIoInstallStage>,
    /// Reactive disk-presence indicator for PawnIO driver (powers Settings 1-click Uninstall).
    pub pawnio_driver_detected: Signal<bool>,
    /// True while the Settings shortcut recorder is actively capturing a new key combination.
    pub hotkey_recording: Signal<bool>,
    /// Live OS global shortcut registration state (`Active` / `Disabled` / `Conflict`).
    pub hotkey_status: Signal<HotkeyBindStatus>,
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
    let mut active_zone_idx = 0usize;
    for (idx, zone) in cfg.zones.iter().enumerate() {
        let led_count = (zone.led_count as usize).clamp(1, zone.max_leds.max(1) as usize);
        let eff = cfg.effective_effect(idx);
        let effective_z_idx = active_zone_idx;
        if zone.enabled {
            active_zone_idx += 1;
        }
        let ctx = RenderContext {
            time_s: base.anim_time as f64,
            zone_index: effective_z_idx,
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

fn initial_hotkey_status_for_config(cfg: &AppConfig) -> HotkeyBindStatus {
    if cfg.global_hotkey.trim().is_empty() {
        HotkeyBindStatus::Disabled
    } else {
        HotkeyBindStatus::Active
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
        let initial_hotkey_status = initial_hotkey_status_for_config(&cfg);
        let conflict = asus_guard::check_asus_conflict();

        Self {
            page: signal(AppPage::Studio),
            presets_tab: signal(PresetsSubView::Gallery),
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
            preview_stage_w: signal(920.0_f32),
            content_w: signal(980.0_f32),
            preview_edit_layout: signal(false),
            preview_only: signal(false),
            draft_config: signal(None),
            draft_anim_time: signal(0.0_f32),
            show_tuning_tutorial: signal(false),
            is_refreshing: signal(false),
            pawnio_install_stage: signal(PawnIoInstallStage::Idle),
            pawnio_driver_detected: signal(pawnio_installer::is_driver_installed()),
            hotkey_recording: signal(false),
            hotkey_status: signal(initial_hotkey_status),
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
        state().with(|s| {
            if s.hotkey_recording.get_untracked() {
                s.hotkey_recording.set(false);
            }
        });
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
            AppPage::Presets | AppPage::Settings | AppPage::About => {}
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

/// Reactive read of the user's persisted app color theme preference (`System`, `Dark`, `Light`).
pub fn app_theme() -> AppTheme {
    state().with(|s| s.config.get().theme)
}

/// Persist and immediately activate a new Light / Dark / System app theme.
pub fn set_app_theme(theme: AppTheme) {
    let cur_lang = state()
        .with(|s| s.config.get_untracked().language)
        .resolve();
    let cfg = AuraEngine::global().update_config(|c| {
        c.theme = theme;
    });
    let key = match theme {
        AppTheme::System => TextKey::ToastThemeSystem,
        AppTheme::Dark => TextKey::ToastThemeDark,
        AppTheme::Light => TextKey::ToastThemeLight,
    };
    state().with(|s| {
        s.config.set(cfg);
        s.toast_msg.set(Some(tr(cur_lang, key).to_string()));
    });
}

/// Reactive read of the persisted canonical global toggle hotkey (`""` when disabled).
pub fn global_hotkey() -> String {
    state().with(|s| s.config.get().global_hotkey)
}

/// Non-subscribing read of the persisted canonical global toggle hotkey.
pub fn global_hotkey_untracked() -> String {
    state().with(|s| s.config.get_untracked().global_hotkey)
}

/// Reactive human-readable global toggle hotkey (`Some("Ctrl + Alt + L")`, or `None` if disabled).
pub fn global_hotkey_display() -> Option<String> {
    format_global_hotkey_display(&global_hotkey())
}

/// True when the Settings hotkey recorder is actively listening for a new key combination.
pub fn is_hotkey_recording() -> bool {
    state().with(|s| s.hotkey_recording.get())
}

/// Start or stop recording a custom global toggle hotkey (pauses the active OS hotkey while true).
pub fn set_hotkey_recording(recording: bool) {
    state().with(|s| {
        if s.hotkey_recording.get_untracked() != recording {
            s.hotkey_recording.set(recording);
        }
    });
}

/// Reactive OS registration status for the configured global toggle hotkey.
pub fn hotkey_bind_status() -> HotkeyBindStatus {
    state().with(|s| s.hotkey_status.get())
}

/// Update live OS global shortcut registration status and notify on conflict.
pub fn set_hotkey_bind_status(status: HotkeyBindStatus) {
    let prev = state().with(|s| {
        let old = s.hotkey_status.get_untracked();
        if old != status {
            s.hotkey_status.set(status);
        }
        old
    });
    if status == HotkeyBindStatus::Conflict && prev != HotkeyBindStatus::Conflict {
        let lang = state()
            .with(|s| s.config.get_untracked().language)
            .resolve();
        state().with(|s| {
            s.toast_msg
                .set(Some(tr(lang, TextKey::ToastHotkeyConflict).to_string()));
        });
    }
}

/// Validate, persist, and immediately activate a new global toggle shortcut (`""` disables it).
pub fn set_global_hotkey(raw: &str) -> bool {
    let Ok(canonical) = normalize_global_hotkey(raw) else {
        return false;
    };
    let cur_lang = state()
        .with(|s| s.config.get_untracked().language)
        .resolve();
    let cfg = AuraEngine::global().update_config(|c| {
        c.global_hotkey = canonical.clone();
    });
    let (toast_key, next_status) = if canonical.is_empty() {
        (TextKey::ToastHotkeyDisabled, HotkeyBindStatus::Disabled)
    } else {
        (TextKey::ToastHotkeyUpdated, HotkeyBindStatus::Active)
    };
    state().with(|s| {
        s.hotkey_recording.set(false);
        // Reset status prior to OS re-registration so consecutive conflicting bindings
        // still transition Active -> Conflict and surface `ToastHotkeyConflict`.
        s.hotkey_status.set(next_status);
        s.config.set(cfg);
        s.toast_msg.set(Some(tr(cur_lang, toast_key).to_string()));
    });
    true
}

/// Disable the global toggle shortcut cleanly.
pub fn clear_global_hotkey() {
    let _ = set_global_hotkey("");
}

/// Restore the default `Ctrl + Alt + L` global toggle shortcut.
pub fn reset_global_hotkey() {
    let _ = set_global_hotkey(DEFAULT_GLOBAL_HOTKEY);
}

/// Show a gentle validation toast when the user presses a key without a modifier while recording.
pub fn notify_hotkey_needs_modifier() {
    let cur_lang = state()
        .with(|s| s.config.get_untracked().language)
        .resolve();
    state().with(|s| {
        s.toast_msg.set(Some(
            tr(cur_lang, TextKey::HotkeyNeedsModifierToast).to_string(),
        ));
    });
}

/// Reactive read of the user's persisted typography preset.
pub fn font_preset() -> FontPreset {
    state().with(|s| s.config.get().font_preset)
}

/// Reactive read of the effective global UI text scale percentage (`80..=135`).
pub fn font_scale_pct() -> u16 {
    state().with(|s| s.config.get().effective_font_scale_pct())
}

/// Reactive read of the effective global UI text scale multiplier (`0.80..=1.35`).
pub fn font_scale_factor() -> f32 {
    state().with(|s| s.config.get().effective_font_scale_factor())
}

/// Reactive read of the active custom font family name, if any.
pub fn custom_font_family() -> Option<String> {
    state().with(|s| s.config.get().custom_font_family)
}

/// Reactive read of the persisted local custom font file path, if any.
pub fn custom_font_path() -> Option<String> {
    state().with(|s| s.config.get().custom_font_path)
}

/// Reactive active CSS font fallback stack resolved from `font_preset` and `custom_font_family`.
pub fn resolved_font_stack() -> String {
    state().with(|s| {
        let cfg = s.config.get();
        fonts::resolved_font_stack(cfg.font_preset, cfg.custom_font_family.as_deref())
    })
}

/// Reactive Direct2D `Painter::font(...)` shorthand formatted with the active typography stack.
pub fn canvas_font_spec(weight: u16, size_px: f32) -> String {
    state().with(|s| {
        let cfg = s.config.get();
        fonts::canvas_font_spec(
            weight,
            size_px,
            cfg.font_preset,
            cfg.custom_font_family.as_deref(),
        )
    })
}

/// Persist and activate one of the curated typography presets.
pub fn set_font_preset(preset: FontPreset) {
    let cur_lang = state()
        .with(|s| s.config.get_untracked().language)
        .resolve();
    let cfg = AuraEngine::global().update_config(|c| {
        c.font_preset = preset;
    });
    state().with(|s| {
        s.config.set(cfg);
        s.toast_msg
            .set(Some(tr(cur_lang, TextKey::ToastFontUpdated).to_string()));
    });
}

/// Persist and activate a global UI text scale preset (`92%` / `100%` / `108%` / `115%`).
pub fn set_font_scale(scale: FontScalePreset) {
    let already_active = state().with(|s| {
        let cur = s.config.get_untracked();
        cur.font_scale == scale && cur.effective_font_scale_pct() == scale.percent()
    });
    if already_active {
        return;
    }
    let cfg = AuraEngine::global().update_config(|c| {
        c.font_scale = scale;
        c.font_scale_pct = Some(scale.percent());
    });
    state().with(|s| {
        s.config.set(cfg);
    });
}

/// Persist and activate any continuous global UI text scale percentage (`80%..=135%`).
pub fn set_font_scale_pct(pct: u16) {
    let clamped = pct.clamp(FONT_SCALE_MIN_PCT, FONT_SCALE_MAX_PCT);
    if state().with(|s| s.config.get_untracked().effective_font_scale_pct()) == clamped {
        return;
    }
    let cfg = AuraEngine::global().update_config(|c| {
        c.font_scale_pct = Some(clamped);
        if let Some(preset) = FontScalePreset::from_percent(clamped) {
            c.font_scale = preset;
        }
    });
    state().with(|s| {
        s.config.set(cfg);
    });
}

/// Persist and activate an installed Windows system font family as the custom UI typeface.
pub fn set_custom_system_font(family: &str) {
    let Some(clean_family) = fonts::sanitize_font_family_name(family) else {
        return;
    };
    let cur_lang = state()
        .with(|s| s.config.get_untracked().language)
        .resolve();
    let cfg = AuraEngine::global().update_config(|c| {
        c.font_preset = FontPreset::Custom;
        c.custom_font_family = Some(clean_family.clone());
        c.custom_font_path = None;
    });
    state().with(|s| {
        s.config.set(cfg);
        s.toast_msg
            .set(Some(tr(cur_lang, TextKey::ToastFontUpdated).to_string()));
    });
}

/// Restore the default recommended typography (`ModernSans`, `Standard` 100%, no custom font).
pub fn reset_font_defaults() {
    let cur_lang = state()
        .with(|s| s.config.get_untracked().language)
        .resolve();
    let cfg = AuraEngine::global().update_config(|c| {
        c.font_preset = FontPreset::ModernSans;
        c.font_scale = FontScalePreset::Standard;
        c.font_scale_pct = None;
        c.custom_font_family = None;
        c.custom_font_path = None;
    });
    state().with(|s| {
        s.config.set(cfg);
        s.toast_msg
            .set(Some(tr(cur_lang, TextKey::ToastFontReset).to_string()));
    });
}

fn is_valid_custom_font_file_size(len: u64) -> bool {
    len > 0 && len <= fonts::MAX_CUSTOM_FONT_BYTES as u64
}

fn show_font_import_failed_toast() {
    state().with(|s| {
        let cur_lang = s.config.get_untracked().language.resolve();
        s.toast_msg
            .set(Some(tr(cur_lang, TextKey::ToastFontImportFailed).to_string()));
    });
}

/// Open the native Windows file picker to import a local `.ttf`/`.otf`/`.ttc`/`.woff`/`.woff2`
/// font file, register it dynamically with NSH DirectWrite, and persist its family + path.
pub fn import_custom_font_file() {
    if nsh_core::prelude::try_os().is_none() {
        return;
    }
    let cur_lang = state()
        .with(|s| s.config.get_untracked().language)
        .resolve();

    Owner::detached().run(move || {
        spawn(async move {
            let dialog = nsh_core::file_dialog::OpenDialog::files()
                .title(tr(cur_lang, TextKey::BtnImportFontFile))
                .filter(nsh_core::file_dialog::FileFilter::new(
                    "Fonts",
                    ["ttf", "otf", "ttc", "woff", "woff2"],
                ));

            let picked = match pick_paths(dialog).await {
                Ok(Some(paths)) => paths,
                Ok(None) => return,
                Err(err) => {
                    log::warn!("Font file dialog failed: {err}");
                    show_font_import_failed_toast();
                    return;
                }
            };

            let Some(path) = picked.into_iter().next() else {
                return;
            };

            let valid_size = std::fs::metadata(&path)
                .map(|m| m.is_file() && is_valid_custom_font_file_size(m.len()))
                .unwrap_or(false);
            if !valid_size {
                log::warn!(
                    "Rejected custom font file (missing, empty, or > {} bytes): {}",
                    fonts::MAX_CUSTOM_FONT_BYTES,
                    path.display()
                );
                show_font_import_failed_toast();
                return;
            }

            let bytes = match std::fs::read(&path) {
                Ok(data) if is_valid_custom_font_file_size(data.len() as u64) => data,
                Ok(_) => {
                    show_font_import_failed_toast();
                    return;
                }
                Err(err) => {
                    log::warn!("Failed to read custom font file {}: {err}", path.display());
                    show_font_import_failed_toast();
                    return;
                }
            };

            match register_font(bytes).await {
                Ok(raw_family) => {
                    let Some(clean_family) = fonts::sanitize_font_family_name(&raw_family) else {
                        log::warn!("Imported font reported invalid family name: {raw_family:?}");
                        show_font_import_failed_toast();
                        return;
                    };
                    let path_str = path.to_string_lossy().to_string();
                    let cfg = AuraEngine::global().update_config(|c| {
                        c.font_preset = FontPreset::Custom;
                        c.custom_font_family = Some(clean_family.clone());
                        c.custom_font_path = Some(path_str.clone());
                    });
                    state().with(|s| {
                        let lang = s.config.get_untracked().language.resolve();
                        s.config.set(cfg);
                        s.toast_msg
                            .set(Some(tr(lang, TextKey::ToastFontUpdated).to_string()));
                    });
                }
                Err(err) => {
                    log::warn!(
                        "Failed to register custom font {}: {err}",
                        path.display()
                    );
                    show_font_import_failed_toast();
                }
            }
        });
    });
}

/// Re-register a previously imported local font file on application boot without ever blocking
/// or failing startup if the file was moved or deleted.
pub fn bootstrap_custom_font_on_startup() {
    if nsh_core::prelude::try_os().is_none() {
        return;
    }
    let Some(path_str) = state().with(|s| {
        let cfg = s.config.get_untracked();
        if cfg.font_preset == FontPreset::Custom {
            cfg.custom_font_path
        } else {
            None
        }
    }) else {
        return;
    };
    let path = Path::new(&path_str);
    let meta_ok = std::fs::metadata(path)
        .map(|m| m.is_file() && is_valid_custom_font_file_size(m.len()))
        .unwrap_or(false);
    if !meta_ok {
        log::warn!(
            "Skipping startup custom font bootstrap (missing or oversized): {path_str}"
        );
        return;
    }

    Owner::detached().run(move || {
        spawn(async move {
            let bytes = match std::fs::read(&path_str) {
                Ok(data) if is_valid_custom_font_file_size(data.len() as u64) => data,
                Ok(_) => {
                    log::warn!(
                        "Skipping startup custom font bootstrap (invalid size): {path_str}"
                    );
                    return;
                }
                Err(err) => {
                    log::warn!(
                        "Failed to read custom font on startup ({path_str}): {err}"
                    );
                    return;
                }
            };
            match register_font(bytes).await {
                Ok(family) => {
                    log::debug!("Re-registered custom startup font '{family}' from {path_str}");
                }
                Err(err) => {
                    log::warn!(
                        "Failed to register custom font on startup ({path_str}): {err}"
                    );
                }
            }
        });
    });
}

pub fn preview_edit_layout() -> bool {
    state().with(|s| s.preview_edit_layout.get())
}

pub fn toggle_preview_edit_layout() {
    state().with(|s| {
        let cur = s.preview_edit_layout.get_untracked();
        s.preview_edit_layout.set(!cur);
    });
}

pub fn set_zone_layout(zone_id: &str, layout: ChassisSlotLayout) {
    let cfg = AuraEngine::global().update_zone(zone_id, |z| {
        z.layout = Some(layout);
    });
    state().with(|s| {
        if let Some(mut draft) = s.draft_config.get_untracked() {
            if let Some(dz) = draft.zones.iter_mut().find(|z| z.id == zone_id) {
                dz.layout = Some(layout);
            }
            s.draft_config.set(Some(draft));
        }
        s.config.set(cfg);
    });
}

pub fn chassis_proportions() -> ChassisProportions {
    effective_studio_config().chassis_proportions
}

pub fn set_chassis_proportions(props: ChassisProportions) {
    let clamped = ChassisProportions::clamped(props.width, props.height);
    let cfg = AuraEngine::global().update_config(|c| {
        c.chassis_proportions = clamped;
    });
    state().with(|s| {
        if let Some(mut draft) = s.draft_config.get_untracked() {
            draft.chassis_proportions = clamped;
            s.draft_config.set(Some(draft));
        }
        s.config.set(cfg);
    });
}

pub fn reset_all_zone_layouts() {
    let cur_lang = state()
        .with(|s| s.config.get_untracked().language)
        .resolve();
    let cfg = AuraEngine::global().update_config(|c| {
        c.chassis_proportions = ChassisProportions::default();
        for z in &mut c.zones {
            z.layout = None;
        }
    });
    state().with(|s| {
        if let Some(mut draft) = s.draft_config.get_untracked() {
            draft.chassis_proportions = ChassisProportions::default();
            for z in &mut draft.zones {
                z.layout = None;
            }
            s.draft_config.set(Some(draft));
        }
        s.config.set(cfg);
        s.toast_msg
            .set(Some(tr(cur_lang, TextKey::ToastLayoutReset).to_string()));
    });
}

pub fn open_studio_for_zone(zone_id: String) {
    set_target(EditTarget::Zone(zone_id));
    if state().with(|s| s.config.get_untracked().preview_collapsed) {
        set_preview_collapsed(false);
    }
    set_page(AppPage::Studio);
}

pub fn preview_only() -> bool {
    state().with(|s| s.preview_only.get())
}

pub fn has_pending_draft() -> bool {
    state().with(|s| s.draft_config.get().is_some())
}

/// Reactive active Studio config: returns pending sandbox draft if editing in Preview-Only mode,
/// otherwise the live committed `AppConfig`.
pub fn effective_studio_config() -> AppConfig {
    state().with(|s| {
        s.draft_config
            .get()
            .unwrap_or_else(|| s.config.get())
    })
}

pub fn set_preview_only(enabled: bool) {
    let cur_lang = state()
        .with(|s| s.config.get_untracked().language)
        .resolve();
    state().with(|s| {
        s.preview_only.set(enabled);
        if !enabled && s.draft_config.get_untracked().is_some() {
            s.draft_config.set(None);
        }
        let key = if enabled {
            TextKey::ToastPreviewSandboxOn
        } else {
            TextKey::ToastPreviewLiveOn
        };
        s.toast_msg.set(Some(tr(cur_lang, key).to_string()));
    });
    force_refresh_frame();
}

pub fn apply_draft_to_hardware() {
    let Some(draft) = state().with(|s| s.draft_config.get_untracked()) else {
        return;
    };
    let cur_lang = state()
        .with(|s| s.config.get_untracked().language)
        .resolve();
    let cfg = AuraEngine::global().update_config(|c| {
        c.master_power = draft.master_power;
        c.sync_all = draft.sync_all;
        c.global_effect = draft.global_effect.clone();
        c.active_preset_id = draft.active_preset_id.clone();
        c.active_gpu_preset_id = draft.active_gpu_preset_id.clone();
        c.last_preset_id = draft.last_preset_id.clone();
        c.last_gpu_preset_id = draft.last_gpu_preset_id.clone();
        for dz in &draft.zones {
            if let Some(z) = c.zones.iter_mut().find(|z| z.id == dz.id) {
                z.effect = dz.effect.clone();
                z.enabled = dz.enabled;
            }
        }
    });
    state().with(|s| {
        s.draft_config.set(None);
        s.config.set(cfg);
        s.toast_msg
            .set(Some(tr(cur_lang, TextKey::ToastDraftApplied).to_string()));
    });
    force_refresh_frame();
}

pub fn discard_draft() {
    let cur_lang = state()
        .with(|s| s.config.get_untracked().language)
        .resolve();
    state().with(|s| {
        s.draft_config.set(None);
        s.toast_msg
            .set(Some(tr(cur_lang, TextKey::ToastDraftDiscarded).to_string()));
    });
    force_refresh_frame();
}

pub fn show_tuning_tutorial() -> bool {
    state().with(|s| s.show_tuning_tutorial.get())
}

pub fn toggle_tuning_tutorial() {
    state().with(|s| {
        let cur = s.show_tuning_tutorial.get_untracked();
        s.show_tuning_tutorial.set(!cur);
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

pub fn sidebar_collapsed() -> bool {
    state().with(|s| s.config.get().sidebar_collapsed)
}

pub fn toggle_sidebar_collapsed() {
    let cur = state().with(|s| s.config.get_untracked().sidebar_collapsed);
    let cfg = AuraEngine::global().update_config(|c| {
        c.sidebar_collapsed = !cur;
    });
    state().with(|s| {
        if let Some(mut draft) = s.draft_config.get_untracked() {
            draft.sidebar_collapsed = !cur;
            s.draft_config.set(Some(draft));
        }
        s.config.set(cfg);
    });
}

pub fn content_w() -> f32 {
    state().with(|s| s.content_w.get())
}

pub fn set_content_w(w: f32) {
    if w > 120.0 {
        state().with(|s| {
            if (s.content_w.get_untracked() - w).abs() > 2.0 {
                s.content_w.set(w);
            }
        });
    }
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

pub fn pawnio_enabled() -> bool {
    state().with(|s| s.config.get().pawnio_enabled)
}

/// Reactive live progress stage for PawnIO auto-installation and uninstallation.
pub fn pawnio_install_stage() -> PawnIoInstallStage {
    state().with(|s| s.pawnio_install_stage.get())
}

/// Reactive indicator of whether the PawnIO driver is detected on disk.
pub fn pawnio_driver_installed() -> bool {
    state().with(|s| s.pawnio_driver_detected.get())
}

pub fn set_pawnio_enabled(enabled: bool) {
    let cur_lang = state()
        .with(|s| s.config.get_untracked().language)
        .resolve();
    let cfg = AuraEngine::global().set_pawnio_enabled(enabled);
    let driver_present = pawnio_installer::is_driver_installed();

    if enabled {
        state().with(|s| {
            s.config.set(cfg);
            s.pawnio_driver_detected.set(driver_present);
        });
        if pawnio_installer::needs_auto_install() {
            install_pawnio_async();
        } else {
            state().with(|s| {
                if !s.pawnio_install_stage.get_untracked().is_busy() {
                    s.pawnio_install_stage.set(PawnIoInstallStage::Idle);
                }
                s.toast_msg
                    .set(Some(tr(cur_lang, TextKey::ToastPawnIoEnabled).to_string()));
            });
            TelemetryService::global().reset_pawnio_probe();
            refresh_status_and_telemetry();

            // Refresh once more shortly after the telemetry worker finishes probing PawnIOLib.dll
            // so the Settings status badge reflects the live connection state without waiting 1s.
            if nsh_core::prelude::try_os().is_some() {
                Owner::detached().run(|| {
                    spawn(async {
                        timer(Duration::from_millis(160)).await;
                        refresh_status_and_telemetry();
                    });
                });
            }
        }
    } else {
        state().with(|s| {
            s.config.set(cfg);
            s.pawnio_driver_detected.set(driver_present);
            if !s.pawnio_install_stage.get_untracked().is_busy() {
                s.pawnio_install_stage.set(PawnIoInstallStage::Idle);
            }
            s.toast_msg
                .set(Some(tr(cur_lang, TextKey::ToastPawnIoDisabled).to_string()));
        });
        refresh_status_and_telemetry();
    }
}

enum PawnIoInstallEvent {
    Stage(PawnIoInstallStage),
    Finished {
        result: Result<(), PawnIoSetupError>,
        telemetry: TelemetrySnapshot,
        driver_installed: bool,
    },
}

struct PawnIoUninstallResult {
    result: Result<(), PawnIoSetupError>,
    telemetry: TelemetrySnapshot,
    driver_installed: bool,
}

const PAWNIO_UI_POLL_STEP: Duration = Duration::from_millis(50);

/// Asynchronously download, verify, and install the official PawnIO driver and/or signed `.bin`
/// modules in a background thread, streaming live stage updates safely onto the NSH UI thread.
///
/// Idempotent: clicking while an install or uninstall is already active is a safe no-op.
pub fn install_pawnio_async() {
    let initial_stage = if !pawnio_installer::is_driver_installed() {
        PawnIoInstallStage::DownloadingDriver(DownloadProgress::default())
    } else {
        PawnIoInstallStage::DownloadingModules(DownloadProgress::default())
    };

    let should_start = state().with(|s| {
        if s.pawnio_install_stage.get_untracked().is_busy() {
            return false;
        }
        if !s.config.get_untracked().pawnio_enabled {
            let cfg = AuraEngine::global().set_pawnio_enabled(true);
            s.config.set(cfg);
        }
        s.pawnio_install_stage.set(initial_stage.clone());
        true
    });
    if !should_start {
        return;
    }

    let (tx, rx) = mpsc::channel::<PawnIoInstallEvent>();
    let spawn_res = std::thread::Builder::new()
        .name("aura-pawnio-setup".to_string())
        .spawn(move || {
            let tx_stage = tx.clone();
            let result = pawnio_installer::auto_install_pawnio(move |stage| {
                let _ = tx_stage.send(PawnIoInstallEvent::Stage(stage));
            });

            let telemetry_svc = TelemetryService::global();
            let telemetry = if result.is_ok() {
                let seq_before = telemetry_svc.poll_seq();
                telemetry_svc.reset_pawnio_probe();
                let deadline = Instant::now() + Duration::from_secs(2);
                while telemetry_svc.poll_seq() == seq_before && Instant::now() < deadline {
                    std::thread::sleep(Duration::from_millis(30));
                }
                telemetry_svc.snapshot()
            } else {
                telemetry_svc.snapshot()
            };
            let driver_installed = pawnio_installer::is_driver_installed();
            let _ = tx.send(PawnIoInstallEvent::Finished {
                result,
                telemetry,
                driver_installed,
            });
        });

    if let Err(err) = spawn_res {
        log::warn!("Failed to spawn background PawnIO installer thread: {err}");
        let msg = format!("Failed to start installer thread: {err}");
        batch(|| {
            state().with(|s| {
                let cur_lang = s.config.get_untracked().language.resolve();
                s.pawnio_install_stage
                    .set(PawnIoInstallStage::Failed(msg.clone()));
                s.toast_msg.set(Some(format!(
                    "{}: {msg}",
                    tr(cur_lang, TextKey::ToastPawnIoInstallFailed)
                )));
            });
        });
        return;
    }

    if nsh_core::prelude::try_os().is_none() {
        return;
    }

    Owner::detached().run(move || {
        spawn(async move {
            let mut needs_followup_refresh = false;
            'poll: loop {
                let mut latest_stage: Option<PawnIoInstallStage> = None;
                let mut finished: Option<(Result<(), PawnIoSetupError>, TelemetrySnapshot, bool)> =
                    None;
                let mut disconnected = false;

                // Drain every queued progress update in this tick so the UI always displays the
                // latest streamed transfer state without lagging behind the channel.
                loop {
                    match rx.try_recv() {
                        Ok(PawnIoInstallEvent::Stage(stage)) => {
                            latest_stage = Some(stage);
                        }
                        Ok(PawnIoInstallEvent::Finished {
                            result,
                            telemetry,
                            driver_installed,
                        }) => {
                            finished = Some((result, telemetry, driver_installed));
                            break;
                        }
                        Err(mpsc::TryRecvError::Empty) => break,
                        Err(mpsc::TryRecvError::Disconnected) => {
                            disconnected = true;
                            break;
                        }
                    }
                }

                if let Some((result, telemetry, driver_installed)) = finished {
                    needs_followup_refresh = result.is_ok()
                        && !matches!(
                            telemetry.pawnio_state,
                            PawnIoState::Connected { .. }
                        );
                    batch(|| {
                        state().with(|s| {
                            let cur_lang = s.config.get_untracked().language.resolve();
                            s.pawnio_driver_detected.set(driver_installed);
                            if s.telemetry.get_untracked() != telemetry {
                                s.telemetry.set(telemetry);
                            }
                            match result {
                                Ok(()) => {
                                    s.pawnio_install_stage.set(PawnIoInstallStage::Idle);
                                    s.toast_msg.set(Some(
                                        tr(cur_lang, TextKey::ToastPawnIoInstallSuccess)
                                            .to_string(),
                                    ));
                                }
                                Err(PawnIoSetupError::Cancelled) => {
                                    let msg = tr(
                                        cur_lang,
                                        TextKey::ToastPawnIoInstallCancelled,
                                    )
                                    .to_string();
                                    s.pawnio_install_stage
                                        .set(PawnIoInstallStage::Failed(msg.clone()));
                                    s.toast_msg.set(Some(msg));
                                }
                                Err(PawnIoSetupError::Message(err)) => {
                                    let toast = i18n::colon_pair(
                                        cur_lang,
                                        tr(cur_lang, TextKey::ToastPawnIoInstallFailed),
                                        &err,
                                    );
                                    s.pawnio_install_stage
                                        .set(PawnIoInstallStage::Failed(err));
                                    s.toast_msg.set(Some(toast));
                                }
                            }
                        });
                    });
                    break 'poll;
                }

                if let Some(stage) = latest_stage {
                    batch(|| {
                        state().with(|s| {
                            if s.pawnio_install_stage.get_untracked() != stage {
                                s.pawnio_install_stage.set(stage);
                            }
                        });
                    });
                }

                if disconnected {
                    batch(|| {
                        state().with(|s| {
                            s.pawnio_install_stage.set(PawnIoInstallStage::Idle);
                        });
                    });
                    break 'poll;
                }

                timer(PAWNIO_UI_POLL_STEP).await;
            }

            if needs_followup_refresh {
                timer(Duration::from_millis(500)).await;
                TelemetryService::global().reset_pawnio_probe();
                timer(Duration::from_millis(250)).await;
                refresh_status_and_telemetry();
            }
        });
    });
}

/// Disable PawnIO (closing driver handles and unloading `PawnIOLib.dll` first), run the
/// elevated PawnIO uninstaller on a background thread, and refresh UI state on completion.
pub fn uninstall_pawnio_async() {
    let should_start = state().with(|s| {
        if s.pawnio_install_stage.get_untracked().is_busy() {
            return false;
        }
        let cfg = AuraEngine::global().set_pawnio_enabled(false);
        s.config.set(cfg);
        s.pawnio_install_stage.set(PawnIoInstallStage::Uninstalling);
        true
    });
    if !should_start {
        return;
    }

    let (tx, rx) = mpsc::channel::<PawnIoUninstallResult>();
    let spawn_res = std::thread::Builder::new()
        .name("aura-pawnio-uninstall".to_string())
        .spawn(move || {
            let telemetry_svc = TelemetryService::global();
            // Ensure PawnIoReader drops handles & calls FreeLibrary before invoking uninstaller.
            telemetry_svc.disable_pawnio_and_wait_unload(Duration::from_secs(2));

            let result = pawnio_installer::uninstall_pawnio();

            let seq_before = telemetry_svc.poll_seq();
            telemetry_svc.refresh_now();
            let deadline = Instant::now() + Duration::from_millis(1200);
            while telemetry_svc.poll_seq() == seq_before && Instant::now() < deadline {
                std::thread::sleep(Duration::from_millis(30));
            }

            let telemetry = telemetry_svc.snapshot();
            let driver_installed = pawnio_installer::is_driver_installed();
            let _ = tx.send(PawnIoUninstallResult {
                result,
                telemetry,
                driver_installed,
            });
        });

    if let Err(err) = spawn_res {
        log::warn!("Failed to spawn background PawnIO uninstall thread: {err}");
        batch(|| {
            state().with(|s| {
                s.pawnio_install_stage.set(PawnIoInstallStage::Idle);
                s.toast_msg
                    .set(Some(format!("Failed to start uninstall thread: {err}")));
            });
        });
        return;
    }

    if nsh_core::prelude::try_os().is_none() {
        return;
    }

    Owner::detached().run(move || {
        spawn(async move {
            let outcome = loop {
                match rx.try_recv() {
                    Ok(res) => break Some(res),
                    Err(mpsc::TryRecvError::Empty) => {
                        timer(PAWNIO_UI_POLL_STEP).await;
                    }
                    Err(mpsc::TryRecvError::Disconnected) => break None,
                }
            };

            batch(|| {
                state().with(|s| {
                    let cur_lang = s.config.get_untracked().language.resolve();
                    s.pawnio_install_stage.set(PawnIoInstallStage::Idle);
                    if let Some(done) = outcome {
                        s.pawnio_driver_detected.set(done.driver_installed);
                        if s.telemetry.get_untracked() != done.telemetry {
                            s.telemetry.set(done.telemetry);
                        }
                        match done.result {
                            Ok(()) => {
                                s.toast_msg.set(Some(
                                    tr(cur_lang, TextKey::ToastPawnIoUninstallDone).to_string(),
                                ));
                            }
                            Err(PawnIoSetupError::Cancelled) => {
                                s.toast_msg.set(Some(
                                    tr(cur_lang, TextKey::ToastPawnIoInstallCancelled).to_string(),
                                ));
                            }
                            Err(PawnIoSetupError::Message(err)) => {
                                s.toast_msg.set(Some(err));
                            }
                        }
                    }
                });
            });
        });
    });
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
    state().with(|s| {
        if let Some(mut draft) = s.draft_config.get_untracked() {
            draft.master_power = cfg.master_power;
            s.draft_config.set(Some(draft));
        }
        s.config.set(cfg);
    });
    force_refresh_frame();
}

/// Transition `AppConfig` from global sync (`sync_all == true`) to independent per-zone
/// control (`sync_all == false`), snapshotting `global_effect` into every zone first so
/// unmodified zones continue displaying the exact current synced lighting instead of
/// jumping back to stale per-zone values.
fn enter_per_zone_mode(c: &mut AppConfig) {
    if c.sync_all {
        let snapshot = c.global_effect.clone();
        for z in &mut c.zones {
            z.effect = snapshot.clone();
        }
        c.sync_all = false;
    }
}

pub fn set_target(target: EditTarget) {
    let is_global = matches!(target, EditTarget::Global);
    let is_sandbox = state().with(|s| s.preview_only.get_untracked());
    if is_sandbox {
        state().with(|s| {
            let had_draft = s.draft_config.get_untracked().is_some();
            let mut draft = s
                .draft_config
                .get_untracked()
                .unwrap_or_else(|| s.config.get_untracked());
            let was_sync_all = draft.sync_all;
            if is_global {
                draft.sync_all = true;
                draft.active_gpu_preset_id = None;
            } else {
                enter_per_zone_mode(&mut draft);
            }
            s.target.set(target);
            if had_draft || (is_global && !was_sync_all) {
                s.draft_config.set(Some(draft));
            }
        });
        force_refresh_frame();
        return;
    }

    let cfg = AuraEngine::global().update_config(|c| {
        if is_global {
            c.sync_all = true;
            c.active_gpu_preset_id = None;
        } else {
            enter_per_zone_mode(c);
        }
    });
    state().with(|s| {
        s.target.set(target);
        s.config.set(cfg);
    });
    force_refresh_frame();
}

fn effective_effect_for_target<'a>(cfg: &'a AppConfig, target: &EditTarget) -> &'a EffectConfig {
    match target {
        EditTarget::Global => &cfg.global_effect,
        EditTarget::Zone(id) => {
            if cfg.sync_all {
                &cfg.global_effect
            } else {
                cfg.zones
                    .iter()
                    .find(|z| &z.id == id)
                    .map(|z| &z.effect)
                    .unwrap_or(&cfg.global_effect)
            }
        }
    }
}

/// Reactive read of the `EffectConfig` for whichever target (Global or Zone) is currently active.
/// Automatically reflects pending sandbox edits while in Preview-Only mode.
pub fn current_effect() -> EffectConfig {
    let (cfg, tgt) = state().with(|s| {
        let eff_cfg = s.draft_config.get().unwrap_or_else(|| s.config.get());
        (eff_cfg, s.target.get())
    });
    effective_effect_for_target(&cfg, &tgt).clone()
}

/// Non-subscribing read of the active `EffectConfig` for event handlers and no-op guards.
pub fn current_effect_untracked() -> EffectConfig {
    let (cfg, tgt) = state().with(|s| {
        let eff_cfg = s
            .draft_config
            .get_untracked()
            .unwrap_or_else(|| s.config.get_untracked());
        (eff_cfg, s.target.get_untracked())
    });
    effective_effect_for_target(&cfg, &tgt).clone()
}

/// Mutate the `EffectConfig` for the currently active edit scope (`Global` or `Zone(id)`).
/// When `preview_only` is enabled, updates ONLY the local sandbox draft without touching hardware.
pub fn mutate_active_effect<F: FnOnce(&mut EffectConfig)>(f: F) {
    let (tgt, is_sandbox) =
        state().with(|s| (s.target.get_untracked(), s.preview_only.get_untracked()));

    let apply_mutation = |c: &mut AppConfig, f: F| match &tgt {
        EditTarget::Global => {
            c.active_preset_id = None;
            c.active_gpu_preset_id = None;
            c.sync_all = true;
            f(&mut c.global_effect);
            if c.global_effect.mode != EffectMode::Off {
                c.master_power = true;
            }
        }
        EditTarget::Zone(zone_id) => {
            enter_per_zone_mode(c);
            if let Some(zone) = c.zones.iter_mut().find(|z| &z.id == zone_id) {
                if zone.kind == crate::hal::ZoneKind::Gpu {
                    c.active_gpu_preset_id = None;
                } else {
                    c.active_preset_id = None;
                }
                f(&mut zone.effect);
                if zone.effect.mode != EffectMode::Off {
                    c.master_power = true;
                    zone.enabled = true;
                }
            } else {
                c.active_preset_id = None;
                f(&mut c.global_effect);
                if c.global_effect.mode != EffectMode::Off {
                    c.master_power = true;
                }
            }
        }
    };

    if is_sandbox {
        state().with(|s| {
            let mut draft = s
                .draft_config
                .get_untracked()
                .unwrap_or_else(|| s.config.get_untracked());
            apply_mutation(&mut draft, f);
            s.draft_config.set(Some(draft));
        });
        force_refresh_frame();
        return;
    }

    let cfg = AuraEngine::global().update_config(|c| {
        apply_mutation(c, f);
    });
    state().with(|s| {
        if s.draft_config.get_untracked().is_some() {
            s.draft_config.set(None);
        }
        s.config.set(cfg);
    });
    force_refresh_frame();
}

/// Adjust master brightness across global or all zones (used by the sidebar quick brightness slider).
pub fn set_master_brightness(brightness: u8) {
    let b = brightness.min(100);
    let apply_brightness = |c: &mut AppConfig| {
        c.active_preset_id = None;
        c.active_gpu_preset_id = None;
        c.global_effect.brightness = b;
        for z in &mut c.zones {
            z.effect.brightness = b;
        }
        if b > 0 && !c.master_power {
            c.master_power = true;
        }
    };
    let cfg = AuraEngine::global().update_config(apply_brightness);
    state().with(|s| {
        if let Some(mut draft) = s.draft_config.get_untracked() {
            apply_brightness(&mut draft);
            s.draft_config.set(Some(draft));
        }
        s.config.set(cfg);
    });
    force_refresh_frame();
}

pub fn update_zone<F: FnOnce(&mut ZoneConfig)>(zone_id: &str, f: F) {
    let cfg = AuraEngine::global().update_zone(zone_id, f);
    state().with(|s| {
        if let Some(mut draft) = s.draft_config.get_untracked() {
            if let (Some(updated), Some(dz)) = (
                cfg.zones.iter().find(|z| z.id == zone_id),
                draft.zones.iter_mut().find(|z| z.id == zone_id),
            ) {
                dz.name = updated.name.clone();
                dz.kind = updated.kind;
                dz.led_count = updated.led_count;
                dz.device_count = updated.device_count;
                dz.enabled = updated.enabled;
            }
            s.draft_config.set(Some(draft));
        }
        s.config.set(cfg);
    });
    force_refresh_frame();
}

fn format_preset_toast(
    lang: ResolvedLang,
    prefix_key: TextKey,
    preset_id: &str,
    fallback: &str,
) -> String {
    let label = i18n::preset_name(lang, preset_id, fallback);
    i18n::colon_pair(lang, tr(lang, prefix_key), label)
}

fn target_is_gpu_zone(cfg: &AppConfig, target: &EditTarget) -> bool {
    match target {
        EditTarget::Zone(id) => cfg
            .zones
            .iter()
            .find(|z| &z.id == id)
            .is_some_and(|z| z.kind == crate::hal::ZoneKind::Gpu),
        EditTarget::Global => false,
    }
}

fn resolve_canonical_preset(cfg: &AppConfig, preset_id: &str) -> Option<Preset> {
    crate::engine::presets_catalog::find_preset_meta(preset_id)
        .map(|meta| meta.preset())
        .or_else(|| cfg.presets.iter().find(|p| p.id == preset_id).cloned())
}

fn resolve_reset_target_preset_id(cfg: &AppConfig, target: &EditTarget) -> Option<String> {
    let has_preset = |pid: &String| resolve_canonical_preset(cfg, pid).is_some();
    if target_is_gpu_zone(cfg, target) {
        cfg.active_gpu_preset_id
            .as_ref()
            .filter(|pid| has_preset(pid))
            .or_else(|| cfg.last_gpu_preset_id.as_ref().filter(|pid| has_preset(pid)))
            .or_else(|| cfg.active_preset_id.as_ref().filter(|pid| has_preset(pid)))
            .or_else(|| cfg.last_preset_id.as_ref().filter(|pid| has_preset(pid)))
            .cloned()
    } else {
        cfg.active_preset_id
            .as_ref()
            .filter(|pid| has_preset(pid))
            .or_else(|| cfg.last_preset_id.as_ref().filter(|pid| has_preset(pid)))
            .cloned()
    }
}

fn canonical_effect_for_target(
    cfg: &AppConfig,
    target: &EditTarget,
    preset: Option<&Preset>,
) -> EffectConfig {
    let Some(p) = preset else {
        return EffectConfig::default();
    };
    match target {
        EditTarget::Global => p.global_effect.clone(),
        EditTarget::Zone(zone_id) => {
            if let Some((_, eff)) = p.zone_effects.iter().find(|(id, _)| id == zone_id) {
                eff.clone()
            } else if target_is_gpu_zone(cfg, target) {
                p.gpu_effect
                    .clone()
                    .unwrap_or_else(|| p.global_effect.clone())
            } else {
                p.global_effect.clone()
            }
        }
    }
}

fn check_modified_from_preset_default(cfg: &AppConfig, target: &EditTarget) -> bool {
    let cur = effective_effect_for_target(cfg, target);
    let target_pid = resolve_reset_target_preset_id(cfg, target);
    let preset = target_pid
        .as_deref()
        .and_then(|pid| resolve_canonical_preset(cfg, pid));
    let canonical = canonical_effect_for_target(cfg, target, preset.as_ref());
    if cur != &canonical {
        return true;
    }
    if matches!(target, EditTarget::Global) {
        if let Some(ref p) = preset {
            if let Some(ref gpu_eff) = p.gpu_effect {
                if cfg
                    .zones
                    .iter()
                    .any(|z| z.kind == crate::hal::ZoneKind::Gpu && &z.effect != gpu_eff)
                {
                    return true;
                }
            }
        }
    }
    false
}

/// Restores `target` in `cfg` back to its resolved preset's canonical default `EffectConfig`
/// (or `EffectConfig::default()` if no preset is associated).
///
/// Returns `Some((preset_id, fallback_name))` when a specific preset was restored.
fn apply_reset_to_preset_default(
    cfg: &mut AppConfig,
    target: &EditTarget,
) -> Option<(String, String)> {
    let target_pid = resolve_reset_target_preset_id(cfg, target);
    let preset = target_pid
        .as_deref()
        .and_then(|pid| resolve_canonical_preset(cfg, pid));

    match (target, preset) {
        (EditTarget::Global, Some(p)) => {
            let has_gpu = cfg
                .zones
                .iter()
                .any(|z| z.kind == crate::hal::ZoneKind::Gpu);
            let is_dual_zone = (p.gpu_effect.is_some() && has_gpu)
                || (!p.sync_all && !p.zone_effects.is_empty());

            cfg.master_power = p.global_effect.mode != EffectMode::Off
                || p.gpu_effect
                    .as_ref()
                    .is_some_and(|g| g.mode != EffectMode::Off);
            cfg.global_effect = p.global_effect.clone();

            if is_dual_zone {
                cfg.sync_all = false;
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
            } else {
                cfg.sync_all = true;
                for z in &mut cfg.zones {
                    z.effect = p.global_effect.clone();
                }
            }

            cfg.active_preset_id = Some(p.id.clone());
            cfg.last_preset_id = Some(p.id.clone());
            cfg.active_gpu_preset_id = None;
            cfg.last_gpu_preset_id = None;
            Some((p.id, p.name))
        }
        (EditTarget::Global, None) => {
            let fallback = EffectConfig::default();
            cfg.master_power = fallback.mode != EffectMode::Off;
            cfg.sync_all = true;
            cfg.global_effect = fallback.clone();
            for z in &mut cfg.zones {
                z.effect = fallback.clone();
            }
            cfg.active_preset_id = None;
            cfg.active_gpu_preset_id = None;
            None
        }
        (EditTarget::Zone(zone_id), Some(p)) => {
            enter_per_zone_mode(cfg);
            let is_gpu = target_is_gpu_zone(cfg, target);
            let canonical = canonical_effect_for_target(cfg, target, Some(&p));
            if let Some(zone) = cfg.zones.iter_mut().find(|z| &z.id == zone_id) {
                zone.effect = canonical;
                if zone.effect.mode != EffectMode::Off {
                    cfg.master_power = true;
                    zone.enabled = true;
                }
            } else {
                cfg.global_effect = canonical;
                if cfg.global_effect.mode != EffectMode::Off {
                    cfg.master_power = true;
                }
            }

            if is_gpu {
                let came_from_gpu_slot =
                    cfg.active_gpu_preset_id.as_deref() == Some(p.id.as_str())
                        || cfg.last_gpu_preset_id.as_deref() == Some(p.id.as_str())
                        || p.gpu_only;
                if came_from_gpu_slot {
                    cfg.active_gpu_preset_id = Some(p.id.clone());
                    cfg.last_gpu_preset_id = Some(p.id.clone());
                } else {
                    cfg.active_preset_id = Some(p.id.clone());
                    cfg.last_preset_id = Some(p.id.clone());
                }
            } else {
                cfg.global_effect = p.global_effect.clone();
                cfg.active_preset_id = Some(p.id.clone());
                cfg.last_preset_id = Some(p.id.clone());
            }
            Some((p.id, p.name))
        }
        (EditTarget::Zone(zone_id), None) => {
            enter_per_zone_mode(cfg);
            let fallback = EffectConfig::default();
            let is_gpu = target_is_gpu_zone(cfg, target);
            if let Some(zone) = cfg.zones.iter_mut().find(|z| &z.id == zone_id) {
                zone.effect = fallback;
                if zone.effect.mode != EffectMode::Off {
                    cfg.master_power = true;
                    zone.enabled = true;
                }
            } else {
                cfg.global_effect = fallback;
            }
            if is_gpu {
                cfg.active_gpu_preset_id = None;
            } else {
                cfg.active_preset_id = None;
            }
            None
        }
    }
}

fn format_reset_toast(lang: ResolvedLang, restored: Option<&(String, String)>) -> String {
    match restored {
        Some((pid, fallback)) => format_preset_toast(lang, TextKey::ToastPresetReset, pid, fallback),
        None => tr(lang, TextKey::ToastDefaultEffectReset).to_string(),
    }
}

/// Reactive preset ID that one-click "Reset Default" will restore for the active `EditTarget`.
pub fn reset_target_preset_id() -> Option<String> {
    let cfg = effective_studio_config();
    let tgt = state().with(|s| s.target.get());
    resolve_reset_target_preset_id(&cfg, &tgt)
}

/// Reactive indicator of whether the currently edited effect differs from its preset's canonical default.
pub fn is_modified_from_preset_default() -> bool {
    let cfg = effective_studio_config();
    let tgt = state().with(|s| s.target.get());
    check_modified_from_preset_default(&cfg, &tgt)
}

/// One-click restore of the active Studio scope back to its preset's canonical factory default
/// colors and parameters (supporting both Preview-Only Sandbox and Live Sync modes).
pub fn reset_to_preset_default() {
    let (tgt, is_sandbox, cur_lang) = state().with(|s| {
        (
            s.target.get_untracked(),
            s.preview_only.get_untracked(),
            s.config.get_untracked().language.resolve(),
        )
    });

    if is_sandbox {
        state().with(|s| {
            let live_cfg = s.config.get_untracked();
            let mut draft = s
                .draft_config
                .get_untracked()
                .unwrap_or_else(|| live_cfg.clone());
            let restored = apply_reset_to_preset_default(&mut draft, &tgt);
            if matches!(tgt, EditTarget::Global) && !draft.sync_all {
                s.target.set(default_target_for_config(&draft));
            }
            let toast = format_reset_toast(cur_lang, restored.as_ref());
            if draft == live_cfg {
                s.draft_config.set(None);
            } else {
                s.draft_config.set(Some(draft));
            }
            s.toast_msg.set(Some(toast));
        });
        force_refresh_frame();
        return;
    }

    let mut restored: Option<(String, String)> = None;
    let cfg = AuraEngine::global().update_config(|c| {
        restored = apply_reset_to_preset_default(c, &tgt);
    });
    let toast = format_reset_toast(cur_lang, restored.as_ref());
    state().with(|s| {
        if s.draft_config.get_untracked().is_some() {
            s.draft_config.set(None);
        }
        if matches!(tgt, EditTarget::Global) && !cfg.sync_all {
            s.target.set(default_target_for_config(&cfg));
        }
        s.config.set(cfg);
        s.toast_msg.set(Some(toast));
    });
    force_refresh_frame();
}

pub fn apply_preset(id: &str) {
    let cur_lang = state()
        .with(|s| s.config.get_untracked().language)
        .resolve();
    let cfg = AuraEngine::global().apply_preset(id);
    let is_gpu_applied = cfg.active_gpu_preset_id.as_deref() == Some(id);
    let toast = if is_gpu_applied {
        let fallback = cfg
            .presets
            .iter()
            .find(|p| p.id == id)
            .map(|p| p.name.as_str())
            .unwrap_or(id);
        Some(format_preset_toast(
            cur_lang,
            TextKey::ToastGpuPresetApplied,
            id,
            fallback,
        ))
    } else {
        None
    };
    state().with(|s| {
        s.draft_config.set(None);
        if is_gpu_applied {
            if let Some(gpu_z) = cfg.zones.iter().find(|z| z.kind == crate::hal::ZoneKind::Gpu) {
                s.target.set(EditTarget::Zone(gpu_z.id.clone()));
            }
        } else {
            s.target.set(default_target_for_config(&cfg));
        }
        s.config.set(cfg);
        if let Some(msg) = toast {
            s.toast_msg.set(Some(msg));
        }
    });
    force_refresh_frame();
}

/// Apply ANY preset exclusively to GPU zone(s) while preserving case-fan lighting.
pub fn apply_preset_gpu_only(id: &str) {
    let cur_lang = state()
        .with(|s| s.config.get_untracked().language)
        .resolve();
    let cfg = AuraEngine::global().apply_preset_gpu_only(id);
    let fallback = cfg
        .presets
        .iter()
        .find(|p| p.id == id)
        .map(|p| p.name.as_str())
        .unwrap_or(id);
    let toast = format_preset_toast(cur_lang, TextKey::ToastGpuPresetApplied, id, fallback);
    state().with(|s| {
        s.draft_config.set(None);
        if let Some(gpu_z) = cfg.zones.iter().find(|z| z.kind == crate::hal::ZoneKind::Gpu) {
            s.target.set(EditTarget::Zone(gpu_z.id.clone()));
        } else {
            s.target.set(default_target_for_config(&cfg));
        }
        s.config.set(cfg);
        s.toast_msg.set(Some(toast));
    });
    force_refresh_frame();
}

/// Apply ANY preset (including GPU-exclusive presets) synced across all lighting zones.
pub fn apply_preset_sync_all(id: &str) {
    let cur_lang = state()
        .with(|s| s.config.get_untracked().language)
        .resolve();
    let cfg = AuraEngine::global().apply_preset_sync_all(id);
    let fallback = cfg
        .presets
        .iter()
        .find(|p| p.id == id)
        .map(|p| p.name.as_str())
        .unwrap_or(id);
    let toast = format_preset_toast(cur_lang, TextKey::ToastSyncAllPresetApplied, id, fallback);
    state().with(|s| {
        s.draft_config.set(None);
        s.target.set(EditTarget::Global);
        s.config.set(cfg);
        s.toast_msg.set(Some(toast));
    });
    force_refresh_frame();
}

/// Apply one of the Interactive Lighting Guide's curated one-click recipes by ID.
pub fn apply_recipe(recipe_id: &str) {
    let Some(recipe) = crate::engine::presets_catalog::find_setup_recipe(recipe_id) else {
        return;
    };
    let cur_lang = state()
        .with(|s| s.config.get_untracked().language)
        .resolve();
    let cfg = AuraEngine::global().apply_recipe_with_gpu(
        recipe.effect_config(),
        recipe.gpu_effect_override.map(|o| o.to_effect_config()),
        recipe.preset_id,
        if recipe.recommend_gamma {
            Some(true)
        } else {
            None
        },
    );
    let toast = i18n::colon_pair(
        cur_lang,
        tr(cur_lang, TextKey::ToastRecipeApplied),
        recipe.title(cur_lang),
    );
    state().with(|s| {
        s.draft_config.set(None);
        s.target.set(default_target_for_config(&cfg));
        s.config.set(cfg);
        s.toast_msg.set(Some(toast));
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
        if let Some(mut draft) = s.draft_config.get_untracked() {
            draft.presets = cfg.presets.clone();
            s.draft_config.set(Some(draft));
        }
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
        if let Some(mut draft) = s.draft_config.get_untracked() {
            draft.presets = cfg.presets.clone();
            if draft.active_preset_id.as_deref() == Some(id) {
                draft.active_preset_id = None;
            }
            if draft.active_gpu_preset_id.as_deref() == Some(id) {
                draft.active_gpu_preset_id = None;
            }
            if draft.last_preset_id.as_deref() == Some(id) {
                draft.last_preset_id = None;
            }
            if draft.last_gpu_preset_id.as_deref() == Some(id) {
                draft.last_gpu_preset_id = None;
            }
            s.draft_config.set(Some(draft));
        }
        s.config.set(cfg);
        s.toast_msg
            .set(Some(tr(cur_lang, TextKey::ToastPresetDeleted).to_string()));
    });
}

/// Rename a custom preset in-place. Returns `true` when editing should exit (renamed or unchanged),
/// and `false` when the input was empty so the inline editor can remain open.
pub fn rename_preset(id: &str, new_name: &str) -> bool {
    let cur_lang = state()
        .with(|s| s.config.get_untracked().language)
        .resolve();
    match AuraEngine::global().rename_preset(id, new_name) {
        RenamePresetOutcome::Renamed { config, name } => {
            let toast = i18n::colon_pair(cur_lang, tr(cur_lang, TextKey::ToastPresetRenamed), &name);
            state().with(|s| {
                if let Some(mut draft) = s.draft_config.get_untracked() {
                    draft.presets = config.presets.clone();
                    s.draft_config.set(Some(draft));
                }
                s.config.set(config);
                s.toast_msg.set(Some(toast));
            });
            true
        }
        RenamePresetOutcome::Unchanged => true,
        RenamePresetOutcome::EmptyName => {
            state().with(|s| {
                s.toast_msg
                    .set(Some(tr(cur_lang, TextKey::ToastPresetNameEmpty).to_string()));
            });
            false
        }
        RenamePresetOutcome::NotEditable => true,
    }
}

const MIN_REFRESH_SPIN_DURATION: Duration = Duration::from_millis(450);
const MAX_REFRESH_WAIT_DURATION: Duration = Duration::from_millis(2000);
const REFRESH_BG_POLL_STEP: Duration = Duration::from_millis(25);
const REFRESH_UI_POLL_STEP: Duration = Duration::from_millis(30);

struct RefreshCompletion {
    status: DeviceStatusSnapshot,
    telemetry: TelemetrySnapshot,
    engine_cfg: AppConfig,
    base_frame: LiveFrameSnapshot,
    asus_conflict: AsusConflictStatus,
    pawnio_driver_installed: bool,
}

fn refresh_summary_counts(status: &DeviceStatusSnapshot, demo_mode: bool) -> (usize, usize, bool) {
    if demo_mode {
        let total = status.controllers.len().max(1);
        let connected = status.controllers.iter().filter(|c| c.connected).count();
        return (connected, total, true);
    }
    let physical: Vec<&ControllerStatus> = status
        .controllers
        .iter()
        .filter(|c| !c.is_virtual)
        .collect();
    if !physical.is_empty() {
        let total = physical.len();
        let connected = physical.iter().filter(|c| c.connected).count();
        (connected, total, false)
    } else if !status.is_virtual {
        (usize::from(status.connected), 1, false)
    } else {
        // Demo mode is off and hardware discovery fell back to an offline virtual placeholder.
        (0, 0, false)
    }
}

fn apply_refresh_completion(completed: Option<RefreshCompletion>) {
    batch(|| {
        state().with(|s| {
            if let Some(res) = completed {
                let cur_cfg = s.config.get_untracked();
                let demo_mode = res.engine_cfg.demo_mode;
                let cur_lang = cur_cfg.language.resolve();

                if s.status.get_untracked() != res.status {
                    s.status.set(res.status.clone());
                }
                if s.telemetry.get_untracked() != res.telemetry {
                    s.telemetry.set(res.telemetry.clone());
                }
                if s.asus_conflict.get_untracked() != res.asus_conflict {
                    s.asus_conflict.set(res.asus_conflict);
                }
                if s.pawnio_driver_detected.get_untracked() != res.pawnio_driver_installed {
                    s.pawnio_driver_detected.set(res.pawnio_driver_installed);
                }

                let active_cfg = if cur_cfg.zones != res.engine_cfg.zones {
                    let cur_target = s.target.get_untracked();
                    if let EditTarget::Zone(ref z_id) = cur_target {
                        if !res.engine_cfg.zones.iter().any(|z| &z.id == z_id) {
                            s.target.set(default_target_for_config(&res.engine_cfg));
                        }
                    }
                    if let Some(draft) = s.draft_config.get_untracked() {
                        let same_ids = draft.zones.len() == res.engine_cfg.zones.len()
                            && draft
                                .zones
                                .iter()
                                .zip(&res.engine_cfg.zones)
                                .all(|(a, b)| a.id == b.id);
                        if !same_ids {
                            s.draft_config.set(None);
                        }
                    }
                    s.config.set(res.engine_cfg.clone());
                    res.engine_cfg
                } else {
                    cur_cfg
                };

                let frame_cfg = s.draft_config.get_untracked().unwrap_or(active_cfg);
                let mut clock_base = res.base_frame;
                if s.draft_config.get_untracked().is_some() {
                    clock_base.anim_time = s
                        .draft_anim_time
                        .get_untracked()
                        .max(clock_base.anim_time);
                }
                let rendered = render_sync_frame(&frame_cfg, &clock_base, &res.telemetry);
                s.frame.set(rendered);

                let (connected, total, is_virtual) =
                    refresh_summary_counts(&res.status, demo_mode);
                s.is_refreshing.set(false);
                s.toast_msg.set(Some(i18n::refresh_done_fmt(
                    cur_lang, connected, total, is_virtual,
                )));
            } else {
                s.is_refreshing.set(false);
            }
        });
    });
}

/// Reactive indicator of whether a hardware & telemetry refresh is currently in progress.
pub fn is_refreshing() -> bool {
    state().with(|s| s.is_refreshing.get())
}

/// Asynchronously re-probes lighting controllers, refreshes cooling telemetry, and checks ASUS
/// LightingService conflicts off the UI thread, then delivers all signal updates and the
/// localized completion toast back on the NSH UI main thread.
pub fn refresh_devices() {
    let started_refresh = state().with(|s| {
        if s.is_refreshing.get_untracked() {
            return false;
        }
        let cur_lang = s.config.get_untracked().language.resolve();
        s.is_refreshing.set(true);
        s.toast_msg
            .set(Some(tr(cur_lang, TextKey::ToastReconnecting).to_string()));
        true
    });
    if !started_refresh {
        return;
    }

    let (tx, rx) = mpsc::channel::<RefreshCompletion>();
    let spawn_res = std::thread::Builder::new()
        .name("aura-refresh".to_string())
        .spawn(move || {
            let started = Instant::now();
            let engine = AuraEngine::global();
            let telemetry_svc = TelemetryService::global();

            let seq_before = engine.frame_snapshot().frame_seq;
            telemetry_svc.refresh_now();
            engine.request_reconnect();

            // Run subprocess-based ASUS service conflict check off the UI thread in parallel
            // with controller discovery and sensor polling.
            let asus_conflict = asus_guard::check_asus_conflict();

            // Enforce the minimum ~450ms visual spin floor on this background thread (never on UI).
            let remaining_floor = MIN_REFRESH_SPIN_DURATION.saturating_sub(started.elapsed());
            if !remaining_floor.is_zero() {
                std::thread::sleep(remaining_floor);
            }

            // Ensure the engine's reconnect pass has finished before reading snapshots:
            // - In Static/Off modes, `frame_seq != seq_before` confirms the reconnect pass ran.
            // - In animated modes, waiting for one post-floor tick guarantees we aren't mid-probe.
            let wait_target_seq = if engine.config().needs_animation() {
                engine.frame_snapshot().frame_seq
            } else {
                seq_before
            };
            while engine.frame_snapshot().frame_seq == wait_target_seq
                && started.elapsed() < MAX_REFRESH_WAIT_DURATION
            {
                std::thread::sleep(REFRESH_BG_POLL_STEP);
            }

            let completion = RefreshCompletion {
                status: engine.status_snapshot(),
                telemetry: telemetry_svc.snapshot(),
                engine_cfg: engine.config(),
                base_frame: engine.frame_snapshot(),
                asus_conflict,
                pawnio_driver_installed: pawnio_installer::is_driver_installed(),
            };
            let _ = tx.send(completion);
        });

    if let Err(err) = spawn_res {
        log::warn!("Failed to spawn background hardware refresh thread: {err}");
        state().with(|s| {
            s.is_refreshing.set(false);
        });
        return;
    }

    // Deliver the result on the NSH UI main thread under a detached owner so page switches or
    // minimizing to tray cannot cancel the task and leave `is_refreshing` stuck at `true`.
    Owner::detached().run(move || {
        spawn(async move {
            timer(MIN_REFRESH_SPIN_DURATION).await;
            let completed = loop {
                match rx.try_recv() {
                    Ok(res) => break Some(res),
                    Err(mpsc::TryRecvError::Empty) => {
                        timer(REFRESH_UI_POLL_STEP).await;
                    }
                    Err(mpsc::TryRecvError::Disconnected) => break None,
                }
            };
            apply_refresh_completion(completed);
        });
    });
}

pub fn reconnect_hardware() {
    refresh_devices();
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
            if let Some(draft) = s.draft_config.get_untracked() {
                let same_ids = draft.zones.len() == engine_cfg.zones.len()
                    && draft
                        .zones
                        .iter()
                        .zip(&engine_cfg.zones)
                        .all(|(a, b)| a.id == b.id);
                if !same_ids {
                    s.draft_config.set(None);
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
    let (should_update, draft_opt) = state().with(|s| {
        if !s.main_open.get_untracked() {
            return (false, None);
        }
        if s.page.get_untracked() != AppPage::Studio {
            return (false, None);
        }
        let live_cfg = s.config.get_untracked();
        if live_cfg.preview_collapsed {
            return (false, None);
        }
        if let Some(draft) = s.draft_config.get_untracked() {
            (draft.needs_animation(), Some(draft))
        } else {
            (live_cfg.needs_animation(), None)
        }
    });
    if !should_update {
        return;
    }

    if let Some(draft) = draft_opt {
        let telem = TelemetryService::global().snapshot();
        state().with(|s| {
            let next_t = s.draft_anim_time.get_untracked() + (1.0 / 30.0);
            s.draft_anim_time.set(next_t);
            let mut base = s.frame.get_untracked();
            base.anim_time = next_t;
            let rendered = render_sync_frame(&draft, &base, &telem);
            s.frame.set(rendered);
        });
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
/// power toggles, sandbox edits, and preview expand so even Static/Off modes update with zero latency).
pub fn force_refresh_frame() {
    let base = AuraEngine::global().frame_snapshot();
    let telem = TelemetryService::global().snapshot();
    state().with(|s| {
        let cfg = s
            .draft_config
            .get_untracked()
            .unwrap_or_else(|| s.config.get_untracked());
        let mut clock_base = base;
        if s.draft_config.get_untracked().is_some() {
            clock_base.anim_time = s.draft_anim_time.get_untracked().max(clock_base.anim_time);
        }
        let rendered = render_sync_frame(&cfg, &clock_base, &telem);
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

pub fn presets_tab() -> PresetsSubView {
    state().with(|s| s.presets_tab.get())
}

pub fn set_presets_tab(tab: PresetsSubView) {
    state().with(|s| s.presets_tab.set(tab));
}

pub fn open_presets_guide() {
    set_presets_tab(PresetsSubView::Guide);
    set_page(AppPage::Presets);
}

// ---------------------------------------------------------------------------
// About Showcase Metadata, Native External URL Launch & Win32 Clipboard Copy
// ---------------------------------------------------------------------------

pub const GITHUB_AUTHOR_NAME: &str = "woodwhale";
pub const GITHUB_AUTHOR_HANDLE: &str = "@Awoodwhale";
pub const GITHUB_AUTHOR_URL: &str = "https://github.com/Awoodwhale";
pub const GITHUB_REPO_URL: &str = "https://github.com/Awoodwhale/aura-studio";
pub const GITHUB_RELEASES_URL: &str = "https://github.com/Awoodwhale/aura-studio/releases";
pub const GITHUB_ISSUES_URL: &str = "https://github.com/Awoodwhale/aura-studio/issues";

fn is_safe_external_https_url(url: &str) -> bool {
    let trimmed = url.trim();
    trimmed.starts_with("https://")
        && trimmed.len() > "https://".len()
        && !trimmed
            .chars()
            .any(|c| c.is_control() || c.is_whitespace())
}

/// Open a verified `https://` URL in the user's default browser via native Win32 `ShellExecuteW`
/// (zero console window flash, strict HTTPS scheme allow-list).
pub fn open_external_url(url: &str) {
    let trimmed = url.trim();
    if !is_safe_external_https_url(trimmed) {
        log::warn!("Blocked unsafe external URL launch attempt: {trimmed:?}");
        return;
    }

    #[cfg(windows)]
    {
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;
        use windows::Win32::UI::Shell::ShellExecuteW;
        use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
        use windows::core::{PCWSTR, w};

        let wide_url: Vec<u16> = OsStr::new(trimmed)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        let res = unsafe {
            ShellExecuteW(
                None,
                w!("open"),
                PCWSTR(wide_url.as_ptr()),
                PCWSTR::null(),
                PCWSTR::null(),
                SW_SHOWNORMAL,
            )
        };
        if (res.0 as isize) <= 32 {
            log::warn!(
                "ShellExecuteW failed to open {trimmed} (code={})",
                res.0 as isize
            );
        }
    }
}

#[cfg(windows)]
fn copy_unicode_text_to_clipboard(content: &str) -> Result<(), String> {
    use windows::Win32::Foundation::{GlobalFree, HANDLE, HGLOBAL};
    use windows::Win32::System::DataExchange::{
        CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
    };
    use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock};

    const CF_UNICODETEXT: u32 = 13;

    let wide: Vec<u16> = content
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let byte_len = wide.len() * std::mem::size_of::<u16>();

    let mut opened = false;
    for attempt in 0..3 {
        if unsafe { OpenClipboard(None) }.is_ok() {
            opened = true;
            break;
        }
        if attempt < 2 {
            std::thread::sleep(Duration::from_millis(5));
        }
    }
    if !opened {
        return Err("OpenClipboard failed".to_string());
    }

    struct ClipboardGuard;
    impl Drop for ClipboardGuard {
        fn drop(&mut self) {
            unsafe {
                let _ = CloseClipboard();
            }
        }
    }
    let _guard = ClipboardGuard;

    unsafe {
        EmptyClipboard().map_err(|e| format!("EmptyClipboard failed: {e}"))?;
        let hmem: HGLOBAL =
            GlobalAlloc(GMEM_MOVEABLE, byte_len).map_err(|e| format!("GlobalAlloc failed: {e}"))?;
        let ptr = GlobalLock(hmem);
        if ptr.is_null() {
            let _ = GlobalFree(Some(hmem));
            return Err("GlobalLock returned null".to_string());
        }
        std::ptr::copy_nonoverlapping(wide.as_ptr() as *const u8, ptr as *mut u8, byte_len);
        let _ = GlobalUnlock(hmem);

        if let Err(err) = SetClipboardData(CF_UNICODETEXT, Some(HANDLE(hmem.0))) {
            // Ownership only transfers to Windows when SetClipboardData succeeds.
            let _ = GlobalFree(Some(hmem));
            return Err(format!("SetClipboardData failed: {err}"));
        }
    }

    Ok(())
}

#[cfg(not(windows))]
fn copy_unicode_text_to_clipboard(_content: &str) -> Result<(), String> {
    Err("Clipboard copy is only supported on Windows".to_string())
}

/// Copy the official Aura Studio GitHub repository URL to the Windows clipboard and display
/// a localized toast confirmation.
pub fn copy_repo_url() {
    match copy_unicode_text_to_clipboard(GITHUB_REPO_URL) {
        Ok(()) => {
            let cur_lang = state()
                .with(|s| s.config.get_untracked().language)
                .resolve();
            state().with(|s| {
                s.toast_msg
                    .set(Some(tr(cur_lang, TextKey::ToastRepoUrlCopied).to_string()));
            });
        }
        Err(err) => {
            log::warn!("Failed to copy GitHub repo URL to clipboard: {err}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::config::Rgb;
    use crate::hal::{RgbController, VirtualDemoController, VirtualDemoGpuController};

    #[test]
    fn enter_per_zone_mode_snapshots_global_effect_before_zone_override() {
        let demo = VirtualDemoController::new();
        let mut cfg = AppConfig::default();
        cfg.reconcile_with_topology(demo.topology());
        assert!(cfg.zones.len() >= 2);

        // Give zones stale effects distinct from the current synced global_effect
        let stale = EffectConfig {
            mode: EffectMode::Static,
            primary: Rgb::new(0x11, 0x22, 0x33),
            brightness: 15,
            ..EffectConfig::default()
        };
        for z in &mut cfg.zones {
            z.effect = stale.clone();
        }

        let synced = EffectConfig {
            mode: EffectMode::NeonPulse,
            primary: Rgb::new(0x00, 0xF0, 0xFF),
            secondary: Rgb::new(0xFF, 0x2A, 0x85),
            brightness: 88,
            ..EffectConfig::default()
        };
        cfg.sync_all = true;
        cfg.global_effect = synced.clone();

        // Transition sync_all: true -> false snapshots global_effect into every zone
        enter_per_zone_mode(&mut cfg);
        assert!(!cfg.sync_all);
        for z in &cfg.zones {
            assert_eq!(z.effect, synced);
        }

        // Independently modify only the last zone (e.g. GPU), then call enter_per_zone_mode again:
        // existing per-zone overrides must be preserved when sync_all is already false.
        let gpu_idx = cfg.zones.len() - 1;
        cfg.zones[gpu_idx].effect.brightness = 30;
        enter_per_zone_mode(&mut cfg);
        assert_eq!(cfg.zones[gpu_idx].effect.brightness, 30);
        assert_eq!(cfg.zones[0].effect, synced);
    }

    #[test]
    fn reset_preset_default_restores_exact_factory_colors_and_parameters() {
        let demo_mb = VirtualDemoController::new();
        let demo_gpu = VirtualDemoGpuController::new();
        let mut cfg = AppConfig::default();
        cfg.reconcile_with_topologies(&[demo_mb.topology(), demo_gpu.topology()]);

        // 1. Apply a whole-rig curated preset ("neon-tokyo")
        let neon_meta = crate::engine::presets_catalog::find_preset_meta("neon-tokyo")
            .expect("neon-tokyo preset exists");
        let factory_neon = neon_meta.effect_config();
        cfg.sync_all = true;
        cfg.global_effect = factory_neon.clone();
        for z in &mut cfg.zones {
            z.effect = factory_neon.clone();
        }
        cfg.active_preset_id = Some("neon-tokyo".to_string());
        cfg.last_preset_id = Some("neon-tokyo".to_string());
        cfg.active_gpu_preset_id = None;
        cfg.last_gpu_preset_id = None;

        assert_eq!(
            resolve_reset_target_preset_id(&cfg, &EditTarget::Global).as_deref(),
            Some("neon-tokyo")
        );
        assert!(!check_modified_from_preset_default(
            &cfg,
            &EditTarget::Global
        ));

        // 2. Simulate user mutating primary color & speed (clears active_preset_id, keeps last_preset_id)
        cfg.active_preset_id = None;
        cfg.global_effect.primary = Rgb::new(0x12, 0x34, 0x56);
        cfg.global_effect.speed = 99;
        cfg.global_effect.reverse = !factory_neon.reverse;

        assert_eq!(
            resolve_reset_target_preset_id(&cfg, &EditTarget::Global).as_deref(),
            Some("neon-tokyo")
        );
        assert!(check_modified_from_preset_default(
            &cfg,
            &EditTarget::Global
        ));

        // 3. Reset restores exact factory default preset colors & parameters and re-activates preset ID
        let restored = apply_reset_to_preset_default(&mut cfg, &EditTarget::Global);
        assert_eq!(
            restored.as_ref().map(|(id, _)| id.as_str()),
            Some("neon-tokyo")
        );
        assert_eq!(cfg.global_effect, factory_neon);
        assert!(cfg.zones.iter().all(|z| z.effect == factory_neon));
        assert_eq!(cfg.active_preset_id.as_deref(), Some("neon-tokyo"));
        assert_eq!(cfg.last_preset_id.as_deref(), Some("neon-tokyo"));
        assert!(!check_modified_from_preset_default(
            &cfg,
            &EditTarget::Global
        ));

        // 4. GPU-exclusive preset flow: mutate GPU zone, reset ONLY GPU while preserving fans
        let gpu_id = cfg
            .zones
            .iter()
            .find(|z| z.kind == crate::hal::ZoneKind::Gpu)
            .expect("demo GPU zone")
            .id
            .clone();
        let gpu_target = EditTarget::Zone(gpu_id.clone());
        let gpu_meta = crate::engine::presets_catalog::find_preset_meta("gpu-geforce-emerald")
            .expect("gpu-geforce-emerald exists");
        let factory_gpu = gpu_meta.effect_config();

        enter_per_zone_mode(&mut cfg);
        cfg.zones
            .iter_mut()
            .find(|z| z.id == gpu_id)
            .unwrap()
            .effect = factory_gpu.clone();
        cfg.active_gpu_preset_id = Some("gpu-geforce-emerald".to_string());
        cfg.last_gpu_preset_id = Some("gpu-geforce-emerald".to_string());
        assert!(!check_modified_from_preset_default(&cfg, &gpu_target));

        // Mutate GPU color & speed -> clears active_gpu_preset_id while keeping last_gpu_preset_id
        cfg.active_gpu_preset_id = None;
        {
            let gz = cfg.zones.iter_mut().find(|z| z.id == gpu_id).unwrap();
            gz.effect.primary = Rgb::new(0xFF, 0x00, 0x00);
            gz.effect.speed = 77;
        }
        assert!(check_modified_from_preset_default(&cfg, &gpu_target));
        assert_eq!(
            resolve_reset_target_preset_id(&cfg, &gpu_target).as_deref(),
            Some("gpu-geforce-emerald")
        );

        let gpu_restored = apply_reset_to_preset_default(&mut cfg, &gpu_target);
        assert_eq!(
            gpu_restored.as_ref().map(|(id, _)| id.as_str()),
            Some("gpu-geforce-emerald")
        );
        assert_eq!(
            cfg.zones.iter().find(|z| z.id == gpu_id).unwrap().effect,
            factory_gpu
        );
        assert_eq!(cfg.zones[0].effect, factory_neon);
        assert_eq!(
            cfg.active_gpu_preset_id.as_deref(),
            Some("gpu-geforce-emerald")
        );
        assert!(!check_modified_from_preset_default(&cfg, &gpu_target));

        // 5. Dual-zone preset ("cyber-ice-fire"): resetting Global restores both fans and GPU override
        let dual_meta = crate::engine::presets_catalog::find_preset_meta("cyber-ice-fire")
            .expect("cyber-ice-fire exists");
        let dual_fans = dual_meta.effect_config();
        let dual_gpu = dual_meta.gpu_effect_config().expect("dual-zone gpu effect");
        cfg.active_preset_id = None;
        cfg.last_preset_id = Some("cyber-ice-fire".to_string());
        cfg.active_gpu_preset_id = None;
        cfg.last_gpu_preset_id = None;
        cfg.global_effect.primary = Rgb::new(0xAA, 0xBB, 0xCC);
        assert!(check_modified_from_preset_default(
            &cfg,
            &EditTarget::Global
        ));

        let dual_restored = apply_reset_to_preset_default(&mut cfg, &EditTarget::Global);
        assert_eq!(
            dual_restored.as_ref().map(|(id, _)| id.as_str()),
            Some("cyber-ice-fire")
        );
        assert!(!cfg.sync_all);
        assert_eq!(cfg.global_effect, dual_fans);
        assert_eq!(cfg.zones[0].effect, dual_fans);
        assert_eq!(
            cfg.zones.iter().find(|z| z.id == gpu_id).unwrap().effect,
            dual_gpu
        );
        assert!(!check_modified_from_preset_default(&cfg, &gpu_target));

        // 6. Legacy JSON seeding: config without `last_preset_id` seeds from `active_preset_id`
        let raw_json = serde_json::json!({
            "master_power": true,
            "sync_all": true,
            "global_effect": factory_neon,
            "active_preset_id": "neon-tokyo",
            "active_gpu_preset_id": "gpu-geforce-emerald"
        })
        .to_string();
        let seeded = AppConfig::from_json_str(&raw_json).expect("legacy json loads");
        assert_eq!(seeded.last_preset_id.as_deref(), Some("neon-tokyo"));
        assert_eq!(
            seeded.last_gpu_preset_id.as_deref(),
            Some("gpu-geforce-emerald")
        );
    }

    #[test]
    fn refresh_summary_counts_distinguishes_physical_virtual_and_offline() {
        // 1. Virtual demo mode enabled
        let demo_snap = DeviceStatusSnapshot {
            connected: true,
            is_virtual: true,
            controllers: vec![
                ControllerStatus {
                    display_name: "Virtual Studio PC".to_string(),
                    connected: true,
                    is_virtual: true,
                    ..Default::default()
                },
                ControllerStatus {
                    display_name: "Virtual GPU".to_string(),
                    connected: true,
                    is_virtual: true,
                    ..Default::default()
                },
            ],
            ..Default::default()
        };
        assert_eq!(refresh_summary_counts(&demo_snap, true), (2, 2, true));

        // 2. Demo mode off with zero physical hardware (fallback virtual placeholder)
        let offline_fallback = DeviceStatusSnapshot {
            connected: false,
            is_virtual: true,
            controllers: vec![ControllerStatus {
                display_name: "Virtual Studio PC".to_string(),
                connected: false,
                is_virtual: true,
                ..Default::default()
            }],
            ..Default::default()
        };
        assert_eq!(
            refresh_summary_counts(&offline_fallback, false),
            (0, 0, false)
        );

        // 3. Two physical controllers, both connected
        let two_connected = DeviceStatusSnapshot {
            connected: true,
            is_virtual: false,
            controllers: vec![
                ControllerStatus {
                    display_name: "ASUS TUF B850M-PLUS".to_string(),
                    connected: true,
                    is_virtual: false,
                    ..Default::default()
                },
                ControllerStatus {
                    display_name: "NVIDIA RTX 5070 Ti".to_string(),
                    connected: true,
                    is_virtual: false,
                    ..Default::default()
                },
            ],
            ..Default::default()
        };
        assert_eq!(refresh_summary_counts(&two_connected, false), (2, 2, false));

        // 4. Two physical controllers, 1 connected / 1 offline
        let mut partial = two_connected;
        partial.controllers[1].connected = false;
        assert_eq!(refresh_summary_counts(&partial, false), (1, 2, false));

        // 5. Physical controller present but disconnected
        partial.controllers[0].connected = false;
        partial.connected = false;
        assert_eq!(refresh_summary_counts(&partial, false), (0, 2, false));
    }

    #[test]
    fn external_url_allowlist_accepts_only_clean_https_urls() {
        assert!(is_safe_external_https_url(GITHUB_REPO_URL));
        assert!(is_safe_external_https_url(GITHUB_AUTHOR_URL));
        assert!(is_safe_external_https_url(GITHUB_RELEASES_URL));
        assert!(is_safe_external_https_url(GITHUB_ISSUES_URL));
        assert_eq!(GITHUB_REPO_URL, env!("CARGO_PKG_REPOSITORY"));

        assert!(!is_safe_external_https_url("http://github.com/Awoodwhale"));
        assert!(!is_safe_external_https_url("file:///C:/Windows/cmd.exe"));
        assert!(!is_safe_external_https_url("javascript:alert(1)"));
        assert!(!is_safe_external_https_url("https://"));
        assert!(!is_safe_external_https_url("https://github.com/a b"));
        assert!(!is_safe_external_https_url("https://github.com/a\ncmd"));
    }

    #[test]
    fn custom_font_file_size_guard_rejects_empty_and_oversized() {
        assert!(!is_valid_custom_font_file_size(0));
        assert!(is_valid_custom_font_file_size(1));
        assert!(is_valid_custom_font_file_size(
            fonts::MAX_CUSTOM_FONT_BYTES as u64
        ));
        assert!(!is_valid_custom_font_file_size(
            fonts::MAX_CUSTOM_FONT_BYTES as u64 + 1
        ));
    }

    #[test]
    fn initial_hotkey_status_reflects_empty_vs_configured_shortcut() {
        let mut cfg = AppConfig::default();
        assert_eq!(
            initial_hotkey_status_for_config(&cfg),
            HotkeyBindStatus::Active
        );
        cfg.global_hotkey.clear();
        assert_eq!(
            initial_hotkey_status_for_config(&cfg),
            HotkeyBindStatus::Disabled
        );
        cfg.global_hotkey = "   ".to_string();
        assert_eq!(
            initial_hotkey_status_for_config(&cfg),
            HotkeyBindStatus::Disabled
        );
    }

    #[test]
    fn sync_all_zone_inspection_reads_global_effect_instead_of_stale_zone_effect() {
        let demo = VirtualDemoController::new();
        let mut cfg = AppConfig::default();
        cfg.reconcile_with_topology(demo.topology());
        let zone_id = cfg.zones[0].id.clone();

        let neon_meta = crate::engine::presets_catalog::find_preset_meta("neon-tokyo")
            .expect("neon-tokyo preset exists");
        let factory_neon = neon_meta.effect_config();

        // Simulate sync_all == true with stale per-zone effect stored in zone[0]
        cfg.sync_all = true;
        cfg.global_effect = factory_neon.clone();
        cfg.active_preset_id = Some("neon-tokyo".to_string());
        cfg.last_preset_id = Some("neon-tokyo".to_string());
        cfg.zones[0].effect = EffectConfig {
            mode: EffectMode::Static,
            primary: Rgb::new(0x11, 0x22, 0x33),
            brightness: 10,
            ..EffectConfig::default()
        };

        let zone_target = EditTarget::Zone(zone_id);
        assert_eq!(
            effective_effect_for_target(&cfg, &zone_target),
            &factory_neon
        );
        assert!(!check_modified_from_preset_default(&cfg, &zone_target));
    }
}
