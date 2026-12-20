//! Multi-language (i18n) catalog, system locale detection, and NSH locale synchronization.
//!
//! Supported display languages:
//! - Simplified Chinese (`zh-CN`)
//! - English (`en-US`)
//! - Traditional Chinese (`zh-TW`)
//! - Japanese (`ja-JP`)
//! - `Language::Auto` (follows NSH / Windows user UI locale)

use std::sync::atomic::{AtomicBool, Ordering};

use nsh_core::platform::Locale;
use serde::{Deserialize, Serialize};

use crate::engine::config::EffectMode;

/// Tracks whether we have pushed an explicit locale override into NSH via
/// `nsh_core::i18n::set_locale(Some(...))`.
static NSH_LOCALE_OVERRIDDEN: AtomicBool = AtomicBool::new(false);

/// Tracks whether we just cleared an explicit override via `set_locale(None)` and
/// the NSH ambient `locale()` memo may not have processed the queued action yet.
static NSH_LOCALE_RESET_PENDING: AtomicBool = AtomicBool::new(false);

/// User-selectable language preference persisted in `AppConfig`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum Language {
    #[default]
    Auto,
    ZhCn,
    EnUs,
    ZhTw,
    JaJp,
}

/// Concrete resolved display language used for translation lookup and formatting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ResolvedLang {
    ZhCn,
    EnUs,
    ZhTw,
    JaJp,
}

impl Language {
    /// All selectable language options in display order.
    pub const ALL: &'static [Language] = &[
        Language::Auto,
        Language::ZhCn,
        Language::EnUs,
        Language::ZhTw,
        Language::JaJp,
    ];

    /// Native display name for language selectors and menus.
    pub const fn native_name(self) -> &'static str {
        match self {
            Language::Auto => "自动 / Auto",
            Language::ZhCn => "简体中文",
            Language::EnUs => "English",
            Language::ZhTw => "繁體中文",
            Language::JaJp => "日本語",
        }
    }

    /// Compact pill label for space-constrained sidebar controls.
    pub const fn short_label(self) -> &'static str {
        match self {
            Language::Auto => "Auto",
            Language::ZhCn => "简中",
            Language::EnUs => "EN",
            Language::ZhTw => "繁中",
            Language::JaJp => "JP",
        }
    }

    /// Resolve `Auto` to a concrete display language using NSH's reactive locale
    /// (when inside the NSH runtime) with a Windows / environment locale fallback.
    pub fn resolve(self) -> ResolvedLang {
        match self {
            Language::Auto => detect_system_lang(),
            Language::ZhCn => ResolvedLang::ZhCn,
            Language::EnUs => ResolvedLang::EnUs,
            Language::ZhTw => ResolvedLang::ZhTw,
            Language::JaJp => ResolvedLang::JaJp,
        }
    }

    /// Canonical BCP 47 locale tag (`"zh-CN"`, `"en-US"`, `"zh-TW"`, `"ja-JP"`).
    /// For `Language::Auto`, resolves the active system locale first.
    pub fn bcp47(self) -> &'static str {
        self.resolve().bcp47()
    }
}

impl From<Language> for ResolvedLang {
    fn from(lang: Language) -> Self {
        lang.resolve()
    }
}

impl ResolvedLang {
    /// All 4 concrete display languages.
    pub const ALL: &'static [ResolvedLang] = &[
        ResolvedLang::ZhCn,
        ResolvedLang::EnUs,
        ResolvedLang::ZhTw,
        ResolvedLang::JaJp,
    ];

    /// Canonical BCP 47 locale tag.
    pub const fn bcp47(self) -> &'static str {
        match self {
            ResolvedLang::ZhCn => "zh-CN",
            ResolvedLang::EnUs => "en-US",
            ResolvedLang::ZhTw => "zh-TW",
            ResolvedLang::JaJp => "ja-JP",
        }
    }

    /// Native language name.
    pub const fn native_name(self) -> &'static str {
        match self {
            ResolvedLang::ZhCn => "简体中文",
            ResolvedLang::EnUs => "English",
            ResolvedLang::ZhTw => "繁體中文",
            ResolvedLang::JaJp => "日本語",
        }
    }

    /// Map a BCP 47 or POSIX locale identifier (e.g. `"zh-CN"`, `"zh_Hant_TW.UTF-8"`,
    /// `"zh-HK"`, `"ja-JP"`, `"en-GB"`) to one of the 4 supported display languages.
    pub fn from_locale_tag(tag: &str) -> ResolvedLang {
        let base = tag.split(['.', '@']).next().unwrap_or("").trim();
        if base.is_empty() {
            return ResolvedLang::EnUs;
        }
        let mut parts = base.split(['-', '_']).filter(|p| !p.is_empty());
        let primary = match parts.next() {
            Some(p) => p.to_ascii_lowercase(),
            None => return ResolvedLang::EnUs,
        };

        match primary.as_str() {
            "ja" | "jpn" => ResolvedLang::JaJp,
            "zh" | "zho" | "chi" => {
                let is_traditional = parts.any(|sub| {
                    matches!(
                        sub.to_ascii_lowercase().as_str(),
                        "hant" | "tw" | "hk" | "mo"
                    )
                });
                if is_traditional {
                    ResolvedLang::ZhTw
                } else {
                    ResolvedLang::ZhCn
                }
            }
            _ => ResolvedLang::EnUs,
        }
    }
}

/// Synchronize NSH's ambient locale (used for text shaping, CJK glyph selection,
/// `Intl`, and `nsh_core::prelude::locale()`).
///
/// Verified signature in `nsh-core 0.10.1`:
/// `nsh_core::i18n::set_locale(locale: Option<nsh_core::platform::Locale>)`
///
/// Safe to call outside an active NSH runtime (no-op when `try_os()` is `None`).
pub fn sync_nsh_locale(lang: Language) {
    if nsh_core::prelude::try_os().is_none() {
        return;
    }
    match lang {
        Language::Auto => {
            if NSH_LOCALE_OVERRIDDEN.swap(false, Ordering::Relaxed) {
                NSH_LOCALE_RESET_PENDING.store(true, Ordering::Relaxed);
            }
            nsh_core::i18n::set_locale(None);
        }
        explicit => {
            NSH_LOCALE_OVERRIDDEN.store(true, Ordering::Relaxed);
            NSH_LOCALE_RESET_PENDING.store(false, Ordering::Relaxed);
            nsh_core::i18n::set_locale(Locale::parse(explicit.bcp47()));
        }
    }
}

fn detect_system_lang() -> ResolvedLang {
    if nsh_core::prelude::try_os().is_some() {
        // Reading `nsh_core::prelude::locale()` registers a reactive subscription so
        // UI closures re-render if the OS locale changes while the app is running.
        let nsh_loc = nsh_core::prelude::locale();
        let nsh_resolved = ResolvedLang::from_locale_tag(nsh_loc.as_str());

        // If an explicit NSH override is active (or was just cleared on this tick),
        // read the true OS locale directly so synchronous callers (e.g. tray rebuild
        // or toast formatting right after switching back to Auto) never see a stale tag.
        if NSH_LOCALE_OVERRIDDEN.load(Ordering::Relaxed)
            || NSH_LOCALE_RESET_PENDING.load(Ordering::Relaxed)
        {
            if let Some(os_tag) = detect_os_locale_tag() {
                let os_resolved = ResolvedLang::from_locale_tag(&os_tag);
                if os_resolved == nsh_resolved && !NSH_LOCALE_OVERRIDDEN.load(Ordering::Relaxed) {
                    NSH_LOCALE_RESET_PENDING.store(false, Ordering::Relaxed);
                }
                return os_resolved;
            }
        }

        if !nsh_loc.as_str().is_empty() {
            return nsh_resolved;
        }
    }

    detect_os_locale_tag()
        .map(|tag| ResolvedLang::from_locale_tag(&tag))
        .unwrap_or(ResolvedLang::EnUs)
}

#[cfg(windows)]
#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetUserPreferredUILanguages(
        dw_flags: u32,
        pul_num_languages: *mut u32,
        pwsz_languages_buffer: *mut u16,
        pcch_languages_buffer: *mut u32,
    ) -> i32;
    fn GetUserDefaultLocaleName(lp_locale_name: *mut u16, cch_locale_name: i32) -> i32;
}

#[cfg(windows)]
fn detect_os_locale_tag() -> Option<String> {
    const MUI_LANGUAGE_NAME: u32 = 0x0008;
    const LOCALE_NAME_MAX_LENGTH: usize = 85;

    // 1. Prefer Windows Display Language list (matches OS UI language).
    unsafe {
        let mut num_langs: u32 = 0;
        let mut buf_len: u32 = 0;
        if GetUserPreferredUILanguages(
            MUI_LANGUAGE_NAME,
            &mut num_langs,
            std::ptr::null_mut(),
            &mut buf_len,
        ) != 0
            && buf_len > 1
            && buf_len <= 4096
        {
            let mut buf = vec![0u16; buf_len as usize];
            if GetUserPreferredUILanguages(
                MUI_LANGUAGE_NAME,
                &mut num_langs,
                buf.as_mut_ptr(),
                &mut buf_len,
            ) != 0
            {
                let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
                if end > 0 {
                    return Some(String::from_utf16_lossy(&buf[..end]));
                }
            }
        }

        // 2. Fallback to user regional locale name (e.g. "zh-CN", "en-US").
        let mut buf = [0u16; LOCALE_NAME_MAX_LENGTH];
        let len = GetUserDefaultLocaleName(buf.as_mut_ptr(), buf.len() as i32);
        if len > 1 {
            return Some(String::from_utf16_lossy(&buf[..(len as usize - 1)]));
        }
    }

    detect_env_locale_tag()
}

#[cfg(not(windows))]
fn detect_os_locale_tag() -> Option<String> {
    detect_env_locale_tag()
}

fn detect_env_locale_tag() -> Option<String> {
    for key in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(val) = std::env::var(key) {
            let trimmed = val.trim();
            if !trimmed.is_empty() && !trimmed.eq_ignore_ascii_case("C") && trimmed != "POSIX" {
                return Some(trimmed.to_string());
            }
        }
    }
    None
}

/// Every static user-facing UI string key in Aura Studio.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TextKey {
    // Window & system tray
    WindowTitle,
    TrayTooltip,
    TrayOpenConsole,
    TrayToggleLights,
    TrayReconnect,
    TrayQuit,

    // Sidebar header & hardware status
    BrandName,
    BrandTagline,
    StatusDisconnected,
    HintDisableLightingService,
    FirmwareDetecting,
    StatusLinkLostReconnecting,

    // Master controls & channel navigation
    SwitchMasterPower,
    SwitchSyncAll,
    SectionChannels,
    NavGlobalTitle,
    NavGlobalSubtitle,

    // Presets
    SectionPresets,
    PlaceholderNewPreset,
    BtnSave,
    ActionDeletePreset,
    DefaultCustomPresetName,

    // Footer & language selector
    SwitchAutostart,
    HintGlobalHotkey,
    BtnReconnect,
    LabelLanguage,
    BtnDismiss,

    // Effect modes card
    SectionEffectModes,
    EditingGlobal,

    // Color customizer card
    SectionColorCustomizer,
    ColorSlotPrimary,
    ColorSlotSecondary,
    SliderRed,
    SliderGreen,
    SliderBlue,

    // Brightness & motion card
    SectionDynamicTuning,
    SliderBrightness,
    SliderSpeed,
    SwitchReverseFlow,

    // Hardware topology & LED calibration card
    SectionHardwareCalibration,
    SwitchEnableChannel,
    SliderLedCount,
    SliderFanCount,

    // Live chassis visualizer
    PreviewTitle,
    PreviewLightsOff,
    PreviewPerChannelMode,
    PreviewHardwareSynced,
    PreviewDemoMode,
    PreviewDisabledTag,
    PreviewCh0EnabledBadge,

    // Toasts
    ToastPresetSaved,
    ToastAutostartEnabled,
    ToastAutostartDisabled,
    ToastReconnecting,

    // ASUS LightingService conflict guard
    AsusConflictTitle,
    AsusConflictDesc,
    BtnStopLightingService,
    ToastLightingServiceStopped,

    // Close button behavior setting
    LabelCloseBehavior,
    CloseHideToTray,
    CloseQuitApp,
    ToastCloseHideToTray,
    ToastCloseQuitApp,
}

impl TextKey {
    /// Exhaustive list of every `TextKey` variant (verified by unit tests).
    pub const ALL: &'static [TextKey] = &[
        TextKey::WindowTitle,
        TextKey::TrayTooltip,
        TextKey::TrayOpenConsole,
        TextKey::TrayToggleLights,
        TextKey::TrayReconnect,
        TextKey::TrayQuit,
        TextKey::BrandName,
        TextKey::BrandTagline,
        TextKey::StatusDisconnected,
        TextKey::HintDisableLightingService,
        TextKey::FirmwareDetecting,
        TextKey::StatusLinkLostReconnecting,
        TextKey::SwitchMasterPower,
        TextKey::SwitchSyncAll,
        TextKey::SectionChannels,
        TextKey::NavGlobalTitle,
        TextKey::NavGlobalSubtitle,
        TextKey::SectionPresets,
        TextKey::PlaceholderNewPreset,
        TextKey::BtnSave,
        TextKey::ActionDeletePreset,
        TextKey::DefaultCustomPresetName,
        TextKey::SwitchAutostart,
        TextKey::HintGlobalHotkey,
        TextKey::BtnReconnect,
        TextKey::LabelLanguage,
        TextKey::BtnDismiss,
        TextKey::SectionEffectModes,
        TextKey::EditingGlobal,
        TextKey::SectionColorCustomizer,
        TextKey::ColorSlotPrimary,
        TextKey::ColorSlotSecondary,
        TextKey::SliderRed,
        TextKey::SliderGreen,
        TextKey::SliderBlue,
        TextKey::SectionDynamicTuning,
        TextKey::SliderBrightness,
        TextKey::SliderSpeed,
        TextKey::SwitchReverseFlow,
        TextKey::SectionHardwareCalibration,
        TextKey::SwitchEnableChannel,
        TextKey::SliderLedCount,
        TextKey::SliderFanCount,
        TextKey::PreviewTitle,
        TextKey::PreviewLightsOff,
        TextKey::PreviewPerChannelMode,
        TextKey::PreviewHardwareSynced,
        TextKey::PreviewDemoMode,
        TextKey::PreviewDisabledTag,
        TextKey::PreviewCh0EnabledBadge,
        TextKey::ToastPresetSaved,
        TextKey::ToastAutostartEnabled,
        TextKey::ToastAutostartDisabled,
        TextKey::ToastReconnecting,
        TextKey::AsusConflictTitle,
        TextKey::AsusConflictDesc,
        TextKey::BtnStopLightingService,
        TextKey::ToastLightingServiceStopped,
        TextKey::LabelCloseBehavior,
        TextKey::CloseHideToTray,
        TextKey::CloseQuitApp,
        TextKey::ToastCloseHideToTray,
        TextKey::ToastCloseQuitApp,
    ];
}

/// Look up a localized static UI string by `ResolvedLang` and `TextKey`.
pub const fn tr(lang: ResolvedLang, key: TextKey) -> &'static str {
    use ResolvedLang::*;
    use TextKey::*;

    match (lang, key) {
        // Window & system tray
        (ZhCn, WindowTitle) => "Aura Studio — ARGB 控制台",
        (EnUs, WindowTitle) => "Aura Studio — ARGB Console",
        (ZhTw, WindowTitle) => "Aura Studio — ARGB 控制台",
        (JaJp, WindowTitle) => "Aura Studio — ARGB コンソール",

        (ZhCn, TrayTooltip) => "Aura Studio — ASUS ARGB 灯光控制",
        (EnUs, TrayTooltip) => "Aura Studio — ASUS ARGB Control",
        (ZhTw, TrayTooltip) => "Aura Studio — ASUS ARGB 燈光控制",
        (JaJp, TrayTooltip) => "Aura Studio — ASUS ARGB 制御",

        (ZhCn, TrayOpenConsole) => "打开 Aura Studio 控制台",
        (EnUs, TrayOpenConsole) => "Open Aura Studio Console",
        (ZhTw, TrayOpenConsole) => "開啟 Aura Studio 控制台",
        (JaJp, TrayOpenConsole) => "Aura Studio コンソールを開く",

        (ZhCn, TrayToggleLights) => "开关全部灯光 (Ctrl+Alt+L)",
        (EnUs, TrayToggleLights) => "Toggle All Lights (Ctrl+Alt+L)",
        (ZhTw, TrayToggleLights) => "開關全部燈光 (Ctrl+Alt+L)",
        (JaJp, TrayToggleLights) => "全ライト切替 (Ctrl+Alt+L)",

        (ZhCn, TrayReconnect) => "重新连接 AURA 控制器",
        (EnUs, TrayReconnect) => "Reconnect AURA Controller",
        (ZhTw, TrayReconnect) => "重新連線 AURA 控制器",
        (JaJp, TrayReconnect) => "AURA コントローラー再接続",

        (ZhCn, TrayQuit) => "退出 Aura Studio",
        (EnUs, TrayQuit) => "Quit Aura Studio",
        (ZhTw, TrayQuit) => "結束 Aura Studio",
        (JaJp, TrayQuit) => "Aura Studio を終了",

        // Sidebar header & hardware status
        (_, BrandName) => "AURA STUDIO",
        (_, BrandTagline) => "ZERO BLOAT",

        (ZhCn, StatusDisconnected) => "未连接控制器",
        (EnUs, StatusDisconnected) => "Controller Offline",
        (ZhTw, StatusDisconnected) => "未連線控制器",
        (JaJp, StatusDisconnected) => "コントローラー未接続",

        (ZhCn, HintDisableLightingService) => "请确认已停用 LightingService",
        (EnUs, HintDisableLightingService) => "Ensure LightingService is stopped",
        (ZhTw, HintDisableLightingService) => "請確認已停用 LightingService",
        (JaJp, HintDisableLightingService) => "LightingService 停止を確認",

        (ZhCn, FirmwareDetecting) => "检测中...",
        (EnUs, FirmwareDetecting) => "Detecting...",
        (ZhTw, FirmwareDetecting) => "偵測中...",
        (JaJp, FirmwareDetecting) => "検出中...",

        (ZhCn, StatusLinkLostReconnecting) => "通信中断，自动重连中",
        (EnUs, StatusLinkLostReconnecting) => "Link lost, reconnecting...",
        (ZhTw, StatusLinkLostReconnecting) => "通訊中斷，自動重連中",
        (JaJp, StatusLinkLostReconnecting) => "通信中断・自動再接続中",

        // Master controls & channel navigation
        (ZhCn, SwitchMasterPower) => "总灯光开关",
        (EnUs, SwitchMasterPower) => "Master Power",
        (ZhTw, SwitchMasterPower) => "總燈光開關",
        (JaJp, SwitchMasterPower) => "マスター電源",

        (ZhCn, SwitchSyncAll) => "全通道同步",
        (EnUs, SwitchSyncAll) => "Sync All Headers",
        (ZhTw, SwitchSyncAll) => "全通道同步",
        (JaJp, SwitchSyncAll) => "全チャンネル同期",

        (ZhCn, SectionChannels) => "控制区域 / ARGB 通道",
        (EnUs, SectionChannels) => "ZONES / ARGB HEADERS",
        (ZhTw, SectionChannels) => "控制區域 / ARGB 通道",
        (JaJp, SectionChannels) => "制御ゾーン / ARGB 系統",

        (ZhCn, NavGlobalTitle) => "全部风扇同步",
        (EnUs, NavGlobalTitle) => "Sync All Fans",
        (ZhTw, NavGlobalTitle) => "全部風扇同步",
        (JaJp, NavGlobalTitle) => "全ファン同期",

        (ZhCn, NavGlobalSubtitle) => "同步控制所有已启用通道",
        (EnUs, NavGlobalSubtitle) => "Unified effect on active headers",
        (ZhTw, NavGlobalSubtitle) => "同步控制所有已啟用通道",
        (JaJp, NavGlobalSubtitle) => "有効な全チャンネルを一括制御",

        // Presets
        (ZhCn, SectionPresets) => "预设方案 (托盘可快捷切换)",
        (EnUs, SectionPresets) => "PRESETS (TRAY QUICK-SWITCH)",
        (ZhTw, SectionPresets) => "預設方案 (系統列快速切換)",
        (JaJp, SectionPresets) => "プリセット (トレイ切替対応)",

        (ZhCn, PlaceholderNewPreset) => "新预设名称...",
        (EnUs, PlaceholderNewPreset) => "New preset name...",
        (ZhTw, PlaceholderNewPreset) => "新預設名稱...",
        (JaJp, PlaceholderNewPreset) => "新規プリセット名...",

        (ZhCn, BtnSave) => "保存",
        (EnUs, BtnSave) => "Save",
        (ZhTw, BtnSave) => "儲存",
        (JaJp, BtnSave) => "保存",

        (ZhCn, ActionDeletePreset) => "删除预设",
        (EnUs, ActionDeletePreset) => "Delete preset",
        (ZhTw, ActionDeletePreset) => "刪除預設",
        (JaJp, ActionDeletePreset) => "プリセット削除",

        (ZhCn, DefaultCustomPresetName) => "自定义方案",
        (EnUs, DefaultCustomPresetName) => "Custom Preset",
        (ZhTw, DefaultCustomPresetName) => "自訂方案",
        (JaJp, DefaultCustomPresetName) => "カスタム設定",

        // Footer & language selector
        (ZhCn, SwitchAutostart) => "开机静默自启到托盘",
        (EnUs, SwitchAutostart) => "Launch minimized at startup",
        (ZhTw, SwitchAutostart) => "開機靜默自啟至系統列",
        (JaJp, SwitchAutostart) => "起動時にトレイへ最小化",

        (ZhCn, HintGlobalHotkey) => "快捷键 Ctrl+Alt+L 开关灯",
        (EnUs, HintGlobalHotkey) => "Ctrl+Alt+L: Toggle",
        (ZhTw, HintGlobalHotkey) => "快捷鍵 Ctrl+Alt+L 開關燈",
        (JaJp, HintGlobalHotkey) => "Ctrl+Alt+L 点灯切替",

        (ZhCn, BtnReconnect) => "重连",
        (EnUs, BtnReconnect) => "Reconnect",
        (ZhTw, BtnReconnect) => "重連",
        (JaJp, BtnReconnect) => "再接続",

        (ZhCn, LabelLanguage) => "界面语言",
        (EnUs, LabelLanguage) => "Language",
        (ZhTw, LabelLanguage) => "介面語言",
        (JaJp, LabelLanguage) => "表示言語",

        (ZhCn, BtnDismiss) => "知道了",
        (EnUs, BtnDismiss) => "Dismiss",
        (ZhTw, BtnDismiss) => "知道了",
        (JaJp, BtnDismiss) => "閉じる",

        // Effect modes card
        (ZhCn, SectionEffectModes) => "灯效模式 (Direct 模式实时驱动)",
        (EnUs, SectionEffectModes) => "LIGHTING MODES (LIVE DIRECT)",
        (ZhTw, SectionEffectModes) => "燈效模式 (Direct 即時驅動)",
        (JaJp, SectionEffectModes) => "発光モード (Direct リアルタイム)",

        (ZhCn, EditingGlobal) => "当前编辑：全部通道同步",
        (EnUs, EditingGlobal) => "Editing: All Headers Synced",
        (ZhTw, EditingGlobal) => "目前編輯：全部通道同步",
        (JaJp, EditingGlobal) => "編集中：全チャンネル同期",

        // Color customizer card
        (ZhCn, SectionColorCustomizer) => "色彩自定义",
        (EnUs, SectionColorCustomizer) => "COLOR STUDIO",
        (ZhTw, SectionColorCustomizer) => "色彩自訂",
        (JaJp, SectionColorCustomizer) => "カラー設定",

        (ZhCn, ColorSlotPrimary) => "主色",
        (EnUs, ColorSlotPrimary) => "Primary",
        (ZhTw, ColorSlotPrimary) => "主色",
        (JaJp, ColorSlotPrimary) => "メイン",

        (ZhCn, ColorSlotSecondary) => "副色",
        (EnUs, ColorSlotSecondary) => "Secondary",
        (ZhTw, ColorSlotSecondary) => "副色",
        (JaJp, ColorSlotSecondary) => "サブ",

        (ZhCn, SliderRed) => "红色 (R)",
        (EnUs, SliderRed) => "Red (R)",
        (ZhTw, SliderRed) => "紅色 (R)",
        (JaJp, SliderRed) => "赤 (R)",

        (ZhCn, SliderGreen) => "绿色 (G)",
        (EnUs, SliderGreen) => "Green (G)",
        (ZhTw, SliderGreen) => "綠色 (G)",
        (JaJp, SliderGreen) => "緑 (G)",

        (ZhCn, SliderBlue) => "蓝色 (B)",
        (EnUs, SliderBlue) => "Blue (B)",
        (ZhTw, SliderBlue) => "藍色 (B)",
        (JaJp, SliderBlue) => "青 (B)",

        // Brightness & motion card
        (ZhCn, SectionDynamicTuning) => "亮度与动态参数",
        (EnUs, SectionDynamicTuning) => "BRIGHTNESS & MOTION",
        (ZhTw, SectionDynamicTuning) => "亮度與動態參數",
        (JaJp, SectionDynamicTuning) => "輝度・モーション",

        (ZhCn, SliderBrightness) => "亮度",
        (EnUs, SliderBrightness) => "Brightness",
        (ZhTw, SliderBrightness) => "亮度",
        (JaJp, SliderBrightness) => "輝度",

        (ZhCn, SliderSpeed) => "动态速度",
        (EnUs, SliderSpeed) => "Speed",
        (ZhTw, SliderSpeed) => "動態速度",
        (JaJp, SliderSpeed) => "速度",

        (ZhCn, SwitchReverseFlow) => "反转流动方向",
        (EnUs, SwitchReverseFlow) => "Reverse Direction",
        (ZhTw, SwitchReverseFlow) => "反轉流動方向",
        (JaJp, SwitchReverseFlow) => "流れを反転",

        // Hardware topology & LED calibration card
        (ZhCn, SectionHardwareCalibration) => "硬件拓扑与灯珠校准",
        (EnUs, SectionHardwareCalibration) => "HARDWARE & LED CALIBRATION",
        (ZhTw, SectionHardwareCalibration) => "硬體拓撲與燈珠校準",
        (JaJp, SectionHardwareCalibration) => "ハードウェア / LED 校正",

        (ZhCn, SwitchEnableChannel) => "启用该 ARGB 通道输出",
        (EnUs, SwitchEnableChannel) => "Enable ARGB Header Output",
        (ZhTw, SwitchEnableChannel) => "啟用此 ARGB 通道輸出",
        (JaJp, SwitchEnableChannel) => "この ARGB 出力を有効化",

        (ZhCn, SliderLedCount) => "每路灯珠数量 (实时校准)",
        (EnUs, SliderLedCount) => "LEDs per Header (Live)",
        (ZhTw, SliderLedCount) => "每路燈珠數量 (即時校準)",
        (JaJp, SliderLedCount) => "系統あたり LED 数 (即時校正)",

        (ZhCn, SliderFanCount) => "预览风扇数量",
        (EnUs, SliderFanCount) => "Preview Fan Count",
        (ZhTw, SliderFanCount) => "預覽風扇數量",
        (JaJp, SliderFanCount) => "プレビューファン数",

        // Live chassis visualizer
        (ZhCn, PreviewTitle) => "实时机箱灯光渲染",
        (EnUs, PreviewTitle) => "LIVE CHASSIS VISUALIZER",
        (ZhTw, PreviewTitle) => "即時機殼燈光渲染",
        (JaJp, PreviewTitle) => "リアルタイム筐体プレビュー",

        (ZhCn, PreviewLightsOff) => "已熄灯 · 0% CPU",
        (EnUs, PreviewLightsOff) => "Lights Off · 0% CPU",
        (ZhTw, PreviewLightsOff) => "已熄燈 · 0% CPU",
        (JaJp, PreviewLightsOff) => "消灯中 · 0% CPU",

        (ZhCn, PreviewPerChannelMode) => "独立通道模式",
        (EnUs, PreviewPerChannelMode) => "Per-Header Mode",
        (ZhTw, PreviewPerChannelMode) => "獨立通道模式",
        (JaJp, PreviewPerChannelMode) => "個別チャンネル制御",

        (ZhCn, PreviewHardwareSynced) => "硬件已同步",
        (EnUs, PreviewHardwareSynced) => "Hardware Synced",
        (ZhTw, PreviewHardwareSynced) => "硬體已同步",
        (JaJp, PreviewHardwareSynced) => "実機同期中",

        (ZhCn, PreviewDemoMode) => "预览模式",
        (EnUs, PreviewDemoMode) => "Preview Mode",
        (ZhTw, PreviewDemoMode) => "預覽模式",
        (JaJp, PreviewDemoMode) => "プレビュー",

        (ZhCn, PreviewDisabledTag) => "(停用)",
        (EnUs, PreviewDisabledTag) => "(Off)",
        (ZhTw, PreviewDisabledTag) => "(停用)",
        (JaJp, PreviewDisabledTag) => "(無効)",

        (ZhCn, PreviewCh0EnabledBadge) => "ARGB 1 已启用",
        (EnUs, PreviewCh0EnabledBadge) => "ARGB 1 Active",
        (ZhTw, PreviewCh0EnabledBadge) => "ARGB 1 已啟用",
        (JaJp, PreviewCh0EnabledBadge) => "ARGB 1 有効",

        // Toasts
        (ZhCn, ToastPresetSaved) => "已保存当前方案为新预设",
        (EnUs, ToastPresetSaved) => "Saved current lighting as new preset",
        (ZhTw, ToastPresetSaved) => "已儲存目前方案為新預設",
        (JaJp, ToastPresetSaved) => "現在の設定をプリセット保存しました",

        (ZhCn, ToastAutostartEnabled) => "已开启开机静默自启到托盘",
        (EnUs, ToastAutostartEnabled) => "Enabled silent startup to tray",
        (ZhTw, ToastAutostartEnabled) => "已開啟開機靜默自啟至系統列",
        (JaJp, ToastAutostartEnabled) => "起動時のトレイ最小化を有効にしました",

        (ZhCn, ToastAutostartDisabled) => "已关闭开机自启",
        (EnUs, ToastAutostartDisabled) => "Disabled launch at startup",
        (ZhTw, ToastAutostartDisabled) => "已關閉開機自啟",
        (JaJp, ToastAutostartDisabled) => "スタートアップ起動を無効にしました",

        (ZhCn, ToastReconnecting) => "正在重新握手 AURA 控制器...",
        (EnUs, ToastReconnecting) => "Re-handshaking AURA controller...",
        (ZhTw, ToastReconnecting) => "正在重新握手 AURA 控制器...",
        (JaJp, ToastReconnecting) => "AURA コントローラーへ再接続中...",

        // ASUS LightingService conflict guard
        (ZhCn, AsusConflictTitle) => "检测到华硕 LightingService 正在运行",
        (EnUs, AsusConflictTitle) => "ASUS LightingService conflict detected",
        (ZhTw, AsusConflictTitle) => "偵測到華碩 LightingService 正在執行",
        (JaJp, AsusConflictTitle) => "ASUS LightingService の競合を検出",

        (ZhCn, AsusConflictDesc) => "华硕灯光服务正在占用 ARGB 控制器，可能造成灯光闪烁或抢占",
        (EnUs, AsusConflictDesc) => {
            "ASUS LightingService is competing for the ARGB controller and may cause flicker"
        }
        (ZhTw, AsusConflictDesc) => "華碩燈光服務正佔用 ARGB 控制器，可能導致燈光閃爍或搶佔",
        (JaJp, AsusConflictDesc) => {
            "ASUS 照明サービスが ARGB 制御を競合しており、ちらつきの原因になります"
        }

        (ZhCn, BtnStopLightingService) => "停止 LightingService",
        (EnUs, BtnStopLightingService) => "Stop LightingService",
        (ZhTw, BtnStopLightingService) => "停止 LightingService",
        (JaJp, BtnStopLightingService) => "LightingService を停止",

        (ZhCn, ToastLightingServiceStopped) => "已停止 LightingService，正在重新连接控制器...",
        (EnUs, ToastLightingServiceStopped) => "Stopped LightingService, reconnecting controller...",
        (ZhTw, ToastLightingServiceStopped) => "已停止 LightingService，正在重新連線控制器...",
        (JaJp, ToastLightingServiceStopped) => "LightingService を停止し、再接続しています...",

        (ZhCn, LabelCloseBehavior) => "点击关闭按钮时",
        (EnUs, LabelCloseBehavior) => "On Window Close",
        (ZhTw, LabelCloseBehavior) => "點擊關閉按鈕時",
        (JaJp, LabelCloseBehavior) => "閉じるボタンの動作",

        (ZhCn, CloseHideToTray) => "隐藏到托盘",
        (EnUs, CloseHideToTray) => "Hide to Tray",
        (ZhTw, CloseHideToTray) => "隱藏至系統列",
        (JaJp, CloseHideToTray) => "トレイに格納",

        (ZhCn, CloseQuitApp) => "直接退出",
        (EnUs, CloseQuitApp) => "Exit App",
        (ZhTw, CloseQuitApp) => "直接結束",
        (JaJp, CloseQuitApp) => "アプリを終了",

        (ZhCn, ToastCloseHideToTray) => "已设为：关闭窗口时隐藏到右下角托盘继续运行",
        (EnUs, ToastCloseHideToTray) => "Window close will minimize Aura Studio to system tray",
        (ZhTw, ToastCloseHideToTray) => "已設為：關閉視窗時隱藏至右下角系統列背景執行",
        (JaJp, ToastCloseHideToTray) => "ウィンドウを閉じるとシステムトレイに常駐します",

        (ZhCn, ToastCloseQuitApp) => "已设为：关闭窗口时直接退出程序",
        (EnUs, ToastCloseQuitApp) => "Window close will exit Aura Studio directly",
        (ZhTw, ToastCloseQuitApp) => "已設為：關閉視窗時直接結束程式",
        (JaJp, ToastCloseQuitApp) => "ウィンドウを閉じるとアプリを直接終了します",
    }
}

/// Localized label for an `EffectMode`.
pub const fn effect_label(lang: ResolvedLang, mode: EffectMode) -> &'static str {
    use EffectMode::*;
    use ResolvedLang::*;

    match (lang, mode) {
        (ZhCn, Static) => "纯色常亮",
        (EnUs, Static) => "Static",
        (ZhTw, Static) => "純色恆亮",
        (JaJp, Static) => "単色点灯",

        (ZhCn, RainbowWave) => "彩虹流光",
        (EnUs, RainbowWave) => "Rainbow Wave",
        (ZhTw, RainbowWave) => "彩虹流光",
        (JaJp, RainbowWave) => "レインボー",

        (ZhCn, GradientFlow) => "双色流光",
        (EnUs, GradientFlow) => "Gradient Flow",
        (ZhTw, GradientFlow) => "雙色流光",
        (JaJp, GradientFlow) => "2色フロー",

        (ZhCn, Breathing) => "呼吸渐变",
        (EnUs, Breathing) => "Breathing",
        (ZhTw, Breathing) => "呼吸漸層",
        (JaJp, Breathing) => "ブリージング",

        (ZhCn, Comet) => "彗星追逐",
        (EnUs, Comet) => "Comet",
        (ZhTw, Comet) => "彗星追逐",
        (JaJp, Comet) => "コメット",

        (ZhCn, Starlight) => "星空闪烁",
        (EnUs, Starlight) => "Starlight",
        (ZhTw, Starlight) => "星空閃爍",
        (JaJp, Starlight) => "スターライト",

        (ZhCn, ColorCycle) => "全彩循环",
        (EnUs, ColorCycle) => "Color Cycle",
        (ZhTw, ColorCycle) => "全彩循環",
        (JaJp, ColorCycle) => "カラーサイクル",

        (ZhCn, Off) => "关闭灯光",
        (EnUs, Off) => "Lights Off",
        (ZhTw, Off) => "關閉燈光",
        (JaJp, Off) => "消灯",
    }
}

/// Localized display name for a built-in preset ID, falling back to `fallback` for
/// user-created custom presets.
pub fn preset_name<'a>(lang: ResolvedLang, preset_id: &str, fallback: &'a str) -> &'a str {
    use ResolvedLang::*;

    match (lang, preset_id) {
        (ZhCn, "aurora") => "极光流光",
        (EnUs, "aurora") => "Aurora Flow",
        (ZhTw, "aurora") => "極光流光",
        (JaJp, "aurora") => "オーロラ",

        (ZhCn, "rainbow") => "经典彩虹",
        (EnUs, "rainbow") => "Classic Rainbow",
        (ZhTw, "rainbow") => "經典彩虹",
        (JaJp, "rainbow") => "定番レインボー",

        (ZhCn, "cyber-cyan") => "冰川青蓝",
        (EnUs, "cyber-cyan") => "Glacier Cyan",
        (ZhTw, "cyber-cyan") => "冰川青藍",
        (JaJp, "cyber-cyan") => "氷河シアン",

        (ZhCn, "crimson-comet") => "赤焰彗星",
        (EnUs, "crimson-comet") => "Crimson Comet",
        (ZhTw, "crimson-comet") => "赤焰彗星",
        (JaJp, "crimson-comet") => "紅蓮コメット",

        (ZhCn, "warm-desk") => "暖白护眼",
        (EnUs, "warm-desk") => "Warm Desk",
        (ZhTw, "warm-desk") => "暖白護眼",
        (JaJp, "warm-desk") => "暖白デスク",

        (ZhCn, "starlight") => "深空星尘",
        (EnUs, "starlight") => "Deep Starlight",
        (ZhTw, "starlight") => "深空星塵",
        (JaJp, "starlight") => "深空の星屑",

        (ZhCn, "night-off") => "夜间熄灯",
        (EnUs, "night-off") => "Night Off",
        (ZhTw, "night-off") => "夜間熄燈",
        (JaJp, "night-off") => "夜間消灯",

        _ => fallback,
    }
}

/// Localized default display name for motherboard ARGB header index `0..=2`.
pub const fn default_channel_name(lang: ResolvedLang, idx: usize) -> &'static str {
    use ResolvedLang::*;

    match (lang, idx) {
        (ZhCn, 0) => "ARGB 1 (空口)",
        (EnUs, 0) => "ARGB 1 (Unused)",
        (ZhTw, 0) => "ARGB 1 (空埠)",
        (JaJp, 0) => "ARGB 1 (未使用)",

        (ZhCn, 1) => "ARGB 2 (单风扇 ×1)",
        (EnUs, 1) => "ARGB 2 (Rear Fan ×1)",
        (ZhTw, 1) => "ARGB 2 (單風扇 ×1)",
        (JaJp, 1) => "ARGB 2 (単体ファン ×1)",

        (ZhCn, 2) => "ARGB 3 (主风扇组 ×5)",
        (EnUs, 2) => "ARGB 3 (Case Fans ×5)",
        (ZhTw, 2) => "ARGB 3 (主風扇組 ×5)",
        (JaJp, 2) => "ARGB 3 (メインファン ×5)",

        _ => "ARGB",
    }
}

/// Returns the localized default name if `stored_name` is empty or matches any
/// built-in default channel name (e.g. persisted from a previous language in `config.json`),
/// otherwise preserves the user's custom channel name verbatim.
pub fn display_channel_name<'a>(lang: ResolvedLang, idx: usize, stored_name: &'a str) -> &'a str {
    if stored_name.is_empty()
        || ResolvedLang::ALL
            .iter()
            .any(|&l| default_channel_name(l, idx) == stored_name)
    {
        default_channel_name(lang, idx)
    } else {
        stored_name
    }
}

/// Sidebar navigation primary title for motherboard ARGB header index `0..=2`.
pub const fn channel_nav_title(lang: ResolvedLang, idx: usize) -> &'static str {
    use ResolvedLang::*;

    match (lang, idx) {
        (ZhCn, 0) => "ARGB 1 · 空口",
        (EnUs, 0) => "ARGB 1 · Unused",
        (ZhTw, 0) => "ARGB 1 · 空埠",
        (JaJp, 0) => "ARGB 1 · 未使用",

        (ZhCn, 1) => "ARGB 2 · 单风扇 ×1",
        (EnUs, 1) => "ARGB 2 · Single Fan ×1",
        (ZhTw, 1) => "ARGB 2 · 單風扇 ×1",
        (JaJp, 1) => "ARGB 2 · 単体ファン ×1",

        (ZhCn, 2) => "ARGB 3 · 主风扇组 ×5",
        (EnUs, 2) => "ARGB 3 · Fan Group ×5",
        (ZhTw, 2) => "ARGB 3 · 主風扇組 ×5",
        (JaJp, 2) => "ARGB 3 · メイン群 ×5",

        _ => "ARGB",
    }
}

/// Sidebar navigation subtitle for motherboard ARGB header index `0..=2`.
pub const fn channel_nav_subtitle(lang: ResolvedLang, idx: usize) -> &'static str {
    use ResolvedLang::*;

    match (lang, idx) {
        (ZhCn, 0) => "主板通道 0 · 预留扩展",
        (EnUs, 0) => "Header 0 · Reserved",
        (ZhTw, 0) => "主機板通道 0 · 預留擴充",
        (JaJp, 0) => "ヘッダー 0 · 拡張予備",

        (ZhCn, 1) => "主板通道 1 · 后置风扇",
        (EnUs, 1) => "Header 1 · Rear Fan",
        (ZhTw, 1) => "主機板通道 1 · 後置風扇",
        (JaJp, 1) => "ヘッダー 1 · リアファン",

        (ZhCn, 2) => "主板通道 2 · 5把并联",
        (EnUs, 2) => "Header 2 · 5 Parallel",
        (ZhTw, 2) => "主機板通道 2 · 5顆並聯",
        (JaJp, 2) => "ヘッダー 2 · 5基並列",

        _ => "",
    }
}

/// Localized name for the 12 curated color swatches in `ui::theme::COLOR_SWATCHES` (`0..12`).
pub const fn swatch_name(lang: ResolvedLang, idx: usize) -> &'static str {
    use ResolvedLang::*;

    match (lang, idx) {
        (ZhCn, 0) => "极光青",
        (EnUs, 0) => "Aurora Cyan",
        (ZhTw, 0) => "極光青",
        (JaJp, 0) => "オーロラシアン",

        (ZhCn, 1) => "电光蓝",
        (EnUs, 1) => "Electric Blue",
        (ZhTw, 1) => "電光藍",
        (JaJp, 1) => "エレクトリックブルー",

        (ZhCn, 2) => "幻影紫",
        (EnUs, 2) => "Phantom Violet",
        (ZhTw, 2) => "幻影紫",
        (JaJp, 2) => "ファントムバイオレット",

        (ZhCn, 3) => "霓虹粉",
        (EnUs, 3) => "Neon Pink",
        (ZhTw, 3) => "霓虹粉",
        (JaJp, 3) => "ネオンピンク",

        (ZhCn, 4) => "赤焰红",
        (EnUs, 4) => "Crimson Red",
        (ZhTw, 4) => "赤焰紅",
        (JaJp, 4) => "クリムゾンレッド",

        (ZhCn, 5) => "烈日橙",
        (EnUs, 5) => "Solar Orange",
        (ZhTw, 5) => "烈日橙",
        (JaJp, 5) => "ソーラーオレンジ",

        (ZhCn, 6) => "琥珀金",
        (EnUs, 6) => "Amber Gold",
        (ZhTw, 6) => "琥珀金",
        (JaJp, 6) => "アンバーゴールド",

        (ZhCn, 7) => "翡翠绿",
        (EnUs, 7) => "Emerald Green",
        (ZhTw, 7) => "翡翠綠",
        (JaJp, 7) => "エメラルドグリーン",

        (ZhCn, 8) => "荧光绿",
        (EnUs, 8) => "Neon Lime",
        (ZhTw, 8) => "螢光綠",
        (JaJp, 8) => "ネオンライム",

        (ZhCn, 9) => "冰川白",
        (EnUs, 9) => "Glacier White",
        (ZhTw, 9) => "冰川白",
        (JaJp, 9) => "グレイシャーホワイト",

        (ZhCn, 10) => "暖光白",
        (EnUs, 10) => "Warm White",
        (ZhTw, 10) => "暖光白",
        (JaJp, 10) => "ウォームホワイト",

        (ZhCn, 11) => "深海靛",
        (EnUs, 11) => "Deep Sky",
        (ZhTw, 11) => "深海靛",
        (JaJp, 11) => "ディープスカイ",

        _ => "",
    }
}

// ---------------------------------------------------------------------------
// Dynamic formatting helpers
// ---------------------------------------------------------------------------

/// Format hardware connected status pill: e.g. `"已直连 · 0B05:1BED"` / `"Direct USB · 0B05:1BED"`.
pub fn connected_fmt(lang: ResolvedLang, vid_pid: &str) -> String {
    match lang {
        ResolvedLang::ZhCn => format!("已直连 · {vid_pid}"),
        ResolvedLang::EnUs => format!("Direct USB · {vid_pid}"),
        ResolvedLang::ZhTw => format!("已直連 · {vid_pid}"),
        ResolvedLang::JaJp => format!("直結接続 · {vid_pid}"),
    }
}

/// Format firmware readout: e.g. `"固件 AULA3-AR36-0104"` / `"FW AULA3-AR36-0104"`.
pub fn firmware_fmt(lang: ResolvedLang, firmware: &str) -> String {
    match lang {
        ResolvedLang::ZhCn => format!("固件 {firmware}"),
        ResolvedLang::EnUs => format!("FW {firmware}"),
        ResolvedLang::ZhTw => format!("韌體 {firmware}"),
        ResolvedLang::JaJp => format!("FW {firmware}"),
    }
}

/// Format live preview header summary: e.g. `"6 Fans · Gradient Flow · Hardware Synced"`.
pub fn fans_status_fmt(
    lang: ResolvedLang,
    total_fans: u8,
    mode_label: &str,
    connected: bool,
) -> String {
    let state = if connected {
        tr(lang, TextKey::PreviewHardwareSynced)
    } else {
        tr(lang, TextKey::PreviewDemoMode)
    };
    match lang {
        ResolvedLang::ZhCn => format!("{total_fans} 把风扇 · {mode_label} · {state}"),
        ResolvedLang::EnUs => {
            let unit = if total_fans == 1 { "Fan" } else { "Fans" };
            format!("{total_fans} {unit} · {mode_label} · {state}")
        }
        ResolvedLang::ZhTw => format!("{total_fans} 顆風扇 · {mode_label} · {state}"),
        ResolvedLang::JaJp => format!("ファン {total_fans} 基 · {mode_label} · {state}"),
    }
}

/// Format LED count slider readout: e.g. `"20 颗"` / `"20 LEDs"` / `"20 個"`.
pub fn led_count_fmt(lang: ResolvedLang, count: u16) -> String {
    match lang {
        ResolvedLang::ZhCn => format!("{count} 颗"),
        ResolvedLang::EnUs => {
            if count == 1 {
                "1 LED".to_string()
            } else {
                format!("{count} LEDs")
            }
        }
        ResolvedLang::ZhTw => format!("{count} 顆"),
        ResolvedLang::JaJp => format!("{count} 個"),
    }
}

/// Format preview fan count slider readout: e.g. `"5 把"` / `"5 Fans"` / `"5 基"`.
pub fn fan_count_fmt(lang: ResolvedLang, count: u8) -> String {
    match lang {
        ResolvedLang::ZhCn => format!("{count} 把"),
        ResolvedLang::EnUs => {
            if count == 1 {
                "1 Fan".to_string()
            } else {
                format!("{count} Fans")
            }
        }
        ResolvedLang::ZhTw => format!("{count} 顆"),
        ResolvedLang::JaJp => format!("{count} 基"),
    }
}

/// Format active channel editing badge: e.g. `"当前编辑：ARGB 2 (单风扇 ×1)"`.
pub fn editing_channel_fmt(lang: ResolvedLang, channel_name: &str) -> String {
    match lang {
        ResolvedLang::ZhCn => format!("当前编辑：{channel_name}"),
        ResolvedLang::EnUs => format!("Editing: {channel_name}"),
        ResolvedLang::ZhTw => format!("目前編輯：{channel_name}"),
        ResolvedLang::JaJp => format!("編集中：{channel_name}"),
    }
}

/// Format left preview bay title (ARGB 2 single/rear fan).
pub fn bay_title_single_fmt(lang: ResolvedLang, fan_count: u8, enabled: bool) -> String {
    let suffix = if enabled {
        ""
    } else {
        match lang {
            ResolvedLang::ZhCn | ResolvedLang::ZhTw => " (停用)",
            ResolvedLang::EnUs => " (Off)",
            ResolvedLang::JaJp => " (無効)",
        }
    };
    match lang {
        ResolvedLang::ZhCn => format!("ARGB 2 · {fan_count} 把风扇{suffix}"),
        ResolvedLang::EnUs => {
            let unit = if fan_count == 1 { "Fan" } else { "Fans" };
            format!("ARGB 2 · {fan_count} {unit}{suffix}")
        }
        ResolvedLang::ZhTw => format!("ARGB 2 · {fan_count} 顆風扇{suffix}"),
        ResolvedLang::JaJp => format!("ARGB 2 · ファン {fan_count} 基{suffix}"),
    }
}

/// Format right preview bay title (ARGB 3 parallel case fan group).
pub fn bay_title_group_fmt(lang: ResolvedLang, fan_count: u8, enabled: bool) -> String {
    let suffix = if enabled {
        ""
    } else {
        match lang {
            ResolvedLang::ZhCn | ResolvedLang::ZhTw => " (停用)",
            ResolvedLang::EnUs => " (Off)",
            ResolvedLang::JaJp => " (無効)",
        }
    };
    match lang {
        ResolvedLang::ZhCn => format!("ARGB 3 · {fan_count} 把风扇 (并联同步){suffix}"),
        ResolvedLang::EnUs => {
            let unit = if fan_count == 1 { "Fan" } else { "Fans" };
            format!("ARGB 3 · {fan_count} {unit} (Parallel){suffix}")
        }
        ResolvedLang::ZhTw => format!("ARGB 3 · {fan_count} 顆風扇 (並聯同步){suffix}"),
        ResolvedLang::JaJp => format!("ARGB 3 · ファン {fan_count} 基 (並列同期){suffix}"),
    }
}

/// Format a tray menu preset entry: e.g. `"预设：极光流光"` / `"Preset: Aurora Flow"`.
pub fn tray_preset_fmt(lang: ResolvedLang, preset_id: &str, fallback: &str) -> String {
    let name = preset_name(lang, preset_id, fallback);
    match lang {
        ResolvedLang::ZhCn => format!("预设：{name}"),
        ResolvedLang::EnUs => format!("Preset: {name}"),
        ResolvedLang::ZhTw => format!("預設：{name}"),
        ResolvedLang::JaJp => format!("プリセット：{name}"),
    }
}

/// Format toast notification after changing interface language.
pub fn language_switched_fmt(lang: ResolvedLang, selected: Language) -> String {
    match selected {
        Language::Auto => match lang {
            ResolvedLang::ZhCn => format!("语言已设为自动跟随系统 ({})", lang.native_name()),
            ResolvedLang::EnUs => format!("Language set to Auto ({})", lang.native_name()),
            ResolvedLang::ZhTw => format!("語言已設為自動跟隨系統 ({})", lang.native_name()),
            ResolvedLang::JaJp => {
                format!("言語をシステム自動に設定しました ({})", lang.native_name())
            }
        },
        _ => match lang {
            ResolvedLang::ZhCn => format!("界面语言已切换为 {}", selected.native_name()),
            ResolvedLang::EnUs => format!("Interface language switched to {}", selected.native_name()),
            ResolvedLang::ZhTw => format!("介面語言已切換為 {}", selected.native_name()),
            ResolvedLang::JaJp => format!("表示言語を {} に切り替えました", selected.native_name()),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::config::builtin_presets;
    use crate::ui::theme::COLOR_SWATCHES;

    #[test]
    fn all_text_keys_non_empty_in_all_languages() {
        for &lang in ResolvedLang::ALL {
            for &key in TextKey::ALL {
                let s = tr(lang, key);
                assert!(
                    !s.trim().is_empty(),
                    "Empty translation for ({lang:?}, {key:?})"
                );
            }
        }
    }

    #[test]
    fn all_effect_modes_non_empty_in_all_languages() {
        for &lang in ResolvedLang::ALL {
            for &mode in EffectMode::ALL {
                let s = effect_label(lang, mode);
                assert!(
                    !s.trim().is_empty(),
                    "Empty effect label for ({lang:?}, {mode:?})"
                );
            }
        }
    }

    #[test]
    fn all_builtin_presets_channels_and_swatches_localized() {
        let presets = builtin_presets();
        for &lang in ResolvedLang::ALL {
            for p in &presets {
                let name = preset_name(lang, &p.id, "__FALLBACK__");
                assert_ne!(
                    name, "__FALLBACK__",
                    "Missing localized preset name for ({lang:?}, {})",
                    p.id
                );
                assert!(!name.trim().is_empty());
            }
            assert_eq!(preset_name(lang, "custom-1234", "My Preset"), "My Preset");

            for idx in 0..3 {
                assert!(!default_channel_name(lang, idx).trim().is_empty());
                assert!(!channel_nav_title(lang, idx).trim().is_empty());
                assert!(!channel_nav_subtitle(lang, idx).trim().is_empty());
            }

            for idx in 0..COLOR_SWATCHES.len() {
                assert!(
                    !swatch_name(lang, idx).trim().is_empty(),
                    "Missing swatch name for ({lang:?}, {idx})"
                );
            }
        }
    }

    #[test]
    fn locale_tag_parsing_and_nsh_locale_tags_valid() {
        assert_eq!(ResolvedLang::from_locale_tag("zh-CN"), ResolvedLang::ZhCn);
        assert_eq!(
            ResolvedLang::from_locale_tag("zh-Hans-CN"),
            ResolvedLang::ZhCn
        );
        assert_eq!(ResolvedLang::from_locale_tag("zh_SG"), ResolvedLang::ZhCn);
        assert_eq!(ResolvedLang::from_locale_tag("zh-TW"), ResolvedLang::ZhTw);
        assert_eq!(
            ResolvedLang::from_locale_tag("zh-Hant-HK"),
            ResolvedLang::ZhTw
        );
        assert_eq!(
            ResolvedLang::from_locale_tag("zh_MO.UTF-8"),
            ResolvedLang::ZhTw
        );
        assert_eq!(ResolvedLang::from_locale_tag("ja-JP"), ResolvedLang::JaJp);
        assert_eq!(ResolvedLang::from_locale_tag("ja"), ResolvedLang::JaJp);
        assert_eq!(ResolvedLang::from_locale_tag("en-US"), ResolvedLang::EnUs);
        assert_eq!(ResolvedLang::from_locale_tag("de-DE"), ResolvedLang::EnUs);
        assert_eq!(ResolvedLang::from_locale_tag(""), ResolvedLang::EnUs);

        for &lang in Language::ALL {
            assert!(!lang.native_name().is_empty());
            assert!(!lang.short_label().is_empty());
            let tag = lang.bcp47();
            assert!(
                Locale::parse(tag).is_some(),
                "nsh_core::platform::Locale failed to parse {tag:?}"
            );
        }

        // Safe no-op outside an NSH runtime.
        sync_nsh_locale(Language::Auto);
        sync_nsh_locale(Language::EnUs);
    }

    #[test]
    fn dynamic_formatters_and_channel_name_resolution() {
        for &lang in ResolvedLang::ALL {
            assert!(connected_fmt(lang, "0B05:1BED").contains("0B05:1BED"));
            assert!(firmware_fmt(lang, "AULA3-AR36-0104").contains("AULA3-AR36-0104"));
            assert!(fans_status_fmt(lang, 6, "Test", true).contains("6"));
            assert!(fans_status_fmt(lang, 1, "Test", false).contains("1"));
            assert!(led_count_fmt(lang, 20).contains("20"));
            assert!(fan_count_fmt(lang, 5).contains("5"));
            assert!(editing_channel_fmt(lang, "ARGB 2").contains("ARGB 2"));
            assert!(bay_title_single_fmt(lang, 1, true).contains("ARGB 2"));
            assert!(bay_title_single_fmt(lang, 1, false).contains("ARGB 2"));
            assert!(bay_title_group_fmt(lang, 5, true).contains("ARGB 3"));
            assert!(bay_title_group_fmt(lang, 5, false).contains("ARGB 3"));
            assert!(!tray_preset_fmt(lang, "aurora", "Aurora").is_empty());
            assert!(!language_switched_fmt(lang, Language::Auto).is_empty());
            assert!(!language_switched_fmt(lang, Language::JaJp).is_empty());
        }

        // Stored Chinese default name adapts to English when switching languages.
        assert_eq!(
            display_channel_name(ResolvedLang::EnUs, 2, "ARGB 3 (主风扇组 ×5)"),
            "ARGB 3 (Case Fans ×5)"
        );
        // Custom user channel name is preserved verbatim.
        assert_eq!(
            display_channel_name(ResolvedLang::EnUs, 2, "Top Radiator"),
            "Top Radiator"
        );
    }
}
