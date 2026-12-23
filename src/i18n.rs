//! Multi-language (i18n) catalog, system locale detection, and NSH locale synchronization
//! for Aura Studio.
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

    /// Compact pill label for space-constrained controls.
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
        let nsh_loc = nsh_core::prelude::locale();
        let nsh_resolved = ResolvedLang::from_locale_tag(nsh_loc.as_str());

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
    // Window, Brand & System Tray
    WindowTitle,
    BrandName,
    TrayTooltip,
    TrayOpenConsole,
    TrayToggleLights,
    TrayReconnect,
    TrayQuit,
    TrayGpuPresetsMenu,

    // Primary 5-Section Navigation
    NavLightingStudio,
    NavPresets,
    NavDevicesFans,
    NavSettings,
    NavAbout,

    // Header, Status & Collapsible Live Preview
    PreviewTitle,
    PreviewCollapse,
    PreviewExpand,
    PreviewCollapsedHint,
    PreviewLightsOff,
    PreviewPerZoneMode,
    PreviewDisabledTag,
    BtnMasterPower,
    StatusReady,
    StatusDemoMode,
    StatusDisconnected,

    // Effect Categories
    CatAll,
    CatEssential,
    CatAmbient,
    CatDynamic,
    CatReactive,

    // Studio Controls
    SectionEffectModes,
    SectionColorStudio,
    ColorPrimary,
    ColorSecondary,
    ColorTertiary,
    ColorPalettePreview,
    SectionMotionTuning,
    LabelBrightness,
    LabelSpeed,
    LabelWaveScale,
    LabelZonePhase,
    LabelSmoothness,
    SwitchReverse,
    LabelTempSource,
    TempSourceGpu,
    TempSourceCpuLoad,
    LabelTempCool,
    LabelTempHot,
    LabelAudioSensitivity,
    ScopeSyncAll,
    EditingGlobal,
    StudioGuideLink,
    TipPerZoneOverride,
    TipStaticIdle,
    TipFlowPhase,
    TipReactiveTemp,
    TipReactiveAudio,
    TipGpuSync,

    // Presets Gallery, Interactive Guide & Vibe Tags
    PresetsTabGallery,
    PresetsTabGuide,
    GuideRecipesTitle,
    GuideRecipesSubtitle,
    GuideParamsTitle,
    GuideParamsSubtitle,
    BtnApplyRecipe,
    ToastRecipeApplied,
    LabelSweetSpot,
    ScenarioAll,
    ScenarioCustom,
    VibeAll,
    VibeCyberpunk,
    VibeNordic,
    VibeCozy,
    VibeVaporwave,
    VibeStealth,
    VibeNature,
    VibeReactive,
    VibeMinimal,
    VibeCustom,
    PresetsTitle,
    PresetsSubtitle,
    PlaceholderNewPreset,
    BtnSavePreset,
    DefaultCustomPresetName,
    ToastPresetSaved,
    ToastPresetDeleted,
    ToastPresetRenamed,
    ToastPresetNameEmpty,
    PlaceholderRenamePreset,
    TooltipRenamePreset,
    TooltipDeletePreset,
    TooltipConfirmRename,
    TooltipCancelRename,
    ToastGpuPresetApplied,
    ToastSyncAllPresetApplied,
    BadgeActive,
    BadgeGpuActive,
    BadgeDualZone,
    BtnApplyGpuOnly,
    BtnSyncAllRig,

    // Device Info Page (Universal Topology + Live Telemetry)
    DevicesTitle,
    DevicesSubtitle,
    SectionTelemetry,
    TelemetryGpuTemp,
    TelemetryGpuFans,
    TelemetryGpuLoad,
    TelemetryGpuPower,
    TelemetryVram,
    TelemetryCpu,
    TelemetryCpuLoad,
    TelemetryMemory,
    TelemetryNoGpu,
    SectionController,
    ZoneKindCaseFan,
    ZoneKindLedStrip,
    ZoneKindAioPump,
    ZoneKindMotherboard,
    ZoneKindRam,
    ZoneKindGpu,
    ZoneKindCustom,
    LabelZoneName,
    LabelZoneKind,
    LabelLedCount,
    LabelDeviceCount,
    SwitchZoneEnabled,
    BadgeVirtualDemo,

    // Settings Page
    SettingsTitle,
    SettingsSubtitle,
    SettingsGroupGeneral,
    SettingsGroupRendering,
    SettingsGroupDiagnostics,
    SettingsGroupAbout,
    LabelAppTheme,
    ThemeSystem,
    ThemeDark,
    ThemeLight,
    LabelLanguage,
    LabelCloseBehavior,
    CloseHideToTray,
    CloseQuitApp,
    SwitchAutostart,
    LabelGlobalHotkey,
    HintGlobalHotkey,
    HotkeyRecordingPrompt,
    HotkeyRecordingHint,
    HotkeyDisabledLabel,
    HotkeyConflictHint,
    HotkeyNeedsModifierToast,
    ToastHotkeyUpdated,
    ToastHotkeyDisabled,
    ToastHotkeyConflict,
    BtnClearHotkey,
    BtnResetHotkey,
    TooltipClickToEditHotkey,
    SwitchGammaCorrection,
    DescGammaCorrection,
    SwitchDemoMode,
    DescDemoMode,
    SwitchPawnIo,
    DescPawnIo,
    PawnIoStatusDisabled,
    PawnIoStatusConnected,
    PawnIoStatusDriverMissing,
    PawnIoStatusModulesMissing,
    PawnIoStatusError,
    PawnIoStageDownloadingDriver,
    PawnIoStageInstallingDriver,
    PawnIoStageDownloadingModules,
    PawnIoStageUninstalling,
    BtnInstallPawnIo,
    BtnRetryInstall,
    BtnUninstallPawnIo,
    DiagVendorProduct,
    DiagFirmware,
    DiagProtocol,
    DiagDevicePath,
    DiagChannels,
    BtnReconnect,
    AsusGuardTitle,
    AsusGuardClear,
    AsusGuardConflict,
    BtnStopAsus,
    AboutDescription,
    AboutPageSubtitle,
    AboutVersion,
    AboutTagline,
    AboutOpenSourceBadge,
    AboutBadgeMitLicense,
    AboutBtnGitHub,
    AboutBtnReleases,
    AboutBtnIssues,
    AboutBtnCopyUrl,
    AboutLabelAuthor,
    AboutLabelRepository,
    AboutLabelLicense,
    AboutLabelRuntime,
    AboutLabelTelemetry,
    AboutLabelConfigPath,
    AboutArchUserMode,
    AboutArchPawnIo,
    AboutSectionCapabilities,
    AboutHighlightEngineTitle,
    AboutHighlightEngineBody,
    AboutHighlightSyncTitle,
    AboutHighlightSyncBody,
    AboutHighlight3dTitle,
    AboutHighlight3dBody,
    AboutHighlightPresetsTitle,
    AboutHighlightPresetsBody,
    AboutHighlightCurvesTitle,
    AboutHighlightCurvesBody,
    AboutHighlightSafeTitle,
    AboutHighlightSafeBody,
    AboutSectionCompatibility,
    AboutCompatMbLabel,
    AboutCompatMbValue,
    AboutCompatGpuLabel,
    AboutCompatGpuValue,
    AboutCompatFanLabel,
    AboutCompatFanValue,
    AboutCompatSysLabel,
    AboutCompatSysValue,
    AboutSectionProject,
    AboutSectionTips,
    AboutTipHotkeyTitle,
    AboutTipHotkeyBody,
    AboutTipOrbitTitle,
    AboutTipOrbitBody,
    AboutTipSandboxTitle,
    AboutTipSandboxBody,
    AboutCommunityTitle,
    AboutCommunityBody,

    // 3D Chassis, Sandbox Preview, Tuning Tutorial, Fan RPMs & Clean Devices
    Preview3dBadge,
    BtnEditLayout,
    BtnDoneLayout,
    BtnResetLayout,
    BtnResetView,
    BtnAutoOrbit,
    BtnStopOrbit,
    PreviewClickHint,
    PreviewDragHint,
    SizeCompact,
    SizeMidTower,
    SizeWide,
    SidebarCollapse,
    SidebarExpand,
    MountAuto,
    MountRear,
    MountTop,
    MountSide,
    MountBottom,
    MountFront,
    MountGpuHorizontal,
    MountGpuVertical,
    ModeLiveSync,
    ModePreviewSandbox,
    BtnApplyToHardware,
    BtnDiscardDraft,
    DraftPendingHint,
    BtnTuningTutorial,
    LabelLiveEffectStrip,
    TutorialColorTitle,
    TutorialColorBody,
    TutorialMotionTitle,
    TutorialMotionBody,
    BtnTuneInStudio,
    BtnBrowsePresets,
    LabelCurrentPreset,
    TelemetryMbFans,
    TelemetryCpuTemp,
    TelemetryFanZeroRpm,
    TelemetryMbFansMissingTitle,
    TelemetryMbFansMissingBody,
    TelemetryPawnIoDriverMissingHint,
    TelemetryPawnIoModulesMissingHint,
    TelemetryPawnIoErrorHint,
    TelemetrySensorSource,
    TelemetryIdleHeadersLabel,
    TelemetryPumpBadge,
    SectionBiosFanCurves,
    BiosFanSourceLabel,
    BiosFanLowLimitLabel,
    BiosFanPresetManagedHint,
    BiosFanReadOnlyBadge,
    BiosFanSuperIoBadge,
    ZoneStatusOn,
    ZoneStatusOff,
    BtnTuneZone,
    BtnAdvancedCalib,
    HintAdvancedCalib,
    ToastThemeSystem,
    ToastThemeDark,
    ToastThemeLight,
    ToastLayoutReset,
    ToastPreviewSandboxOn,
    ToastPreviewLiveOn,
    ToastDraftApplied,
    ToastDraftDiscarded,
    BtnResetPresetDefault,
    ToastPresetReset,
    ToastDefaultEffectReset,
    TooltipResetPreset,

    // Common Feedback & Toasts
    ToastAutostartEnabled,
    ToastAutostartDisabled,
    ToastReconnecting,
    ToastRefreshComplete,
    ToastRefreshDoneVirtual,
    ToastRefreshDoneNone,
    ToastLightingServiceStopped,
    ToastCloseHideToTray,
    ToastCloseQuitApp,
    ToastPawnIoEnabled,
    ToastPawnIoDisabled,
    ToastPawnIoInstallSuccess,
    ToastPawnIoInstallCancelled,
    ToastPawnIoInstallFailed,
    ToastPawnIoUninstallDone,
    ToastRepoUrlCopied,

    // Typography & Custom Fonts
    SettingsGroupTypography,
    LabelFontPreset,
    LabelFontScale,
    LabelCustomFont,
    BadgeRecommended,
    FontPresetModernSansTitle,
    FontPresetModernSansDesc,
    FontPresetNotoSansTitle,
    FontPresetNotoSansDesc,
    FontPresetTechGeometricTitle,
    FontPresetTechGeometricDesc,
    FontPresetDevMonoTitle,
    FontPresetDevMonoDesc,
    FontPresetEditorialSerifTitle,
    FontPresetEditorialSerifDesc,
    FontScaleCompact,
    FontScaleStandard,
    FontScaleComfortable,
    FontScaleLarge,
    BtnImportFontFile,
    BtnBrowseSystemFonts,
    BtnHideSystemFonts,
    BtnResetFontDefault,
    PlaceholderSearchFonts,
    FontSpecimenLabel,
    FontSpecimenHeadline,
    FontSpecimenBody,
    FontNoMatches,
    FontActiveCustomLabel,
    ToastFontUpdated,
    ToastFontReset,
    ToastFontImportFailed,
}

impl TextKey {
    /// Exhaustive list of every `TextKey` variant (verified by unit tests).
    pub const ALL: &'static [TextKey] = &[
        TextKey::WindowTitle,
        TextKey::BrandName,
        TextKey::TrayTooltip,
        TextKey::TrayOpenConsole,
        TextKey::TrayToggleLights,
        TextKey::TrayReconnect,
        TextKey::TrayQuit,
        TextKey::TrayGpuPresetsMenu,
        TextKey::NavLightingStudio,
        TextKey::NavPresets,
        TextKey::NavDevicesFans,
        TextKey::NavSettings,
        TextKey::NavAbout,
        TextKey::PreviewTitle,
        TextKey::PreviewCollapse,
        TextKey::PreviewExpand,
        TextKey::PreviewCollapsedHint,
        TextKey::PreviewLightsOff,
        TextKey::PreviewPerZoneMode,
        TextKey::PreviewDisabledTag,
        TextKey::BtnMasterPower,
        TextKey::StatusReady,
        TextKey::StatusDemoMode,
        TextKey::StatusDisconnected,
        TextKey::CatAll,
        TextKey::CatEssential,
        TextKey::CatAmbient,
        TextKey::CatDynamic,
        TextKey::CatReactive,
        TextKey::SectionEffectModes,
        TextKey::SectionColorStudio,
        TextKey::ColorPrimary,
        TextKey::ColorSecondary,
        TextKey::ColorTertiary,
        TextKey::ColorPalettePreview,
        TextKey::SectionMotionTuning,
        TextKey::LabelBrightness,
        TextKey::LabelSpeed,
        TextKey::LabelWaveScale,
        TextKey::LabelZonePhase,
        TextKey::LabelSmoothness,
        TextKey::SwitchReverse,
        TextKey::LabelTempSource,
        TextKey::TempSourceGpu,
        TextKey::TempSourceCpuLoad,
        TextKey::LabelTempCool,
        TextKey::LabelTempHot,
        TextKey::LabelAudioSensitivity,
        TextKey::ScopeSyncAll,
        TextKey::EditingGlobal,
        TextKey::StudioGuideLink,
        TextKey::TipPerZoneOverride,
        TextKey::TipStaticIdle,
        TextKey::TipFlowPhase,
        TextKey::TipReactiveTemp,
        TextKey::TipReactiveAudio,
        TextKey::TipGpuSync,
        TextKey::PresetsTabGallery,
        TextKey::PresetsTabGuide,
        TextKey::GuideRecipesTitle,
        TextKey::GuideRecipesSubtitle,
        TextKey::GuideParamsTitle,
        TextKey::GuideParamsSubtitle,
        TextKey::BtnApplyRecipe,
        TextKey::ToastRecipeApplied,
        TextKey::LabelSweetSpot,
        TextKey::ScenarioAll,
        TextKey::ScenarioCustom,
        TextKey::VibeAll,
        TextKey::VibeCyberpunk,
        TextKey::VibeNordic,
        TextKey::VibeCozy,
        TextKey::VibeVaporwave,
        TextKey::VibeStealth,
        TextKey::VibeNature,
        TextKey::VibeReactive,
        TextKey::VibeMinimal,
        TextKey::VibeCustom,
        TextKey::PresetsTitle,
        TextKey::PresetsSubtitle,
        TextKey::PlaceholderNewPreset,
        TextKey::BtnSavePreset,
        TextKey::DefaultCustomPresetName,
        TextKey::ToastPresetSaved,
        TextKey::ToastPresetDeleted,
        TextKey::ToastPresetRenamed,
        TextKey::ToastPresetNameEmpty,
        TextKey::PlaceholderRenamePreset,
        TextKey::TooltipRenamePreset,
        TextKey::TooltipDeletePreset,
        TextKey::TooltipConfirmRename,
        TextKey::TooltipCancelRename,
        TextKey::ToastGpuPresetApplied,
        TextKey::ToastSyncAllPresetApplied,
        TextKey::BadgeActive,
        TextKey::BadgeGpuActive,
        TextKey::BadgeDualZone,
        TextKey::BtnApplyGpuOnly,
        TextKey::BtnSyncAllRig,
        TextKey::DevicesTitle,
        TextKey::DevicesSubtitle,
        TextKey::SectionTelemetry,
        TextKey::TelemetryGpuTemp,
        TextKey::TelemetryGpuFans,
        TextKey::TelemetryGpuLoad,
        TextKey::TelemetryGpuPower,
        TextKey::TelemetryVram,
        TextKey::TelemetryCpu,
        TextKey::TelemetryCpuLoad,
        TextKey::TelemetryMemory,
        TextKey::TelemetryNoGpu,
        TextKey::SectionController,
        TextKey::ZoneKindCaseFan,
        TextKey::ZoneKindLedStrip,
        TextKey::ZoneKindAioPump,
        TextKey::ZoneKindMotherboard,
        TextKey::ZoneKindRam,
        TextKey::ZoneKindGpu,
        TextKey::ZoneKindCustom,
        TextKey::LabelZoneName,
        TextKey::LabelZoneKind,
        TextKey::LabelLedCount,
        TextKey::LabelDeviceCount,
        TextKey::SwitchZoneEnabled,
        TextKey::BadgeVirtualDemo,
        TextKey::SettingsTitle,
        TextKey::SettingsSubtitle,
        TextKey::SettingsGroupGeneral,
        TextKey::SettingsGroupRendering,
        TextKey::SettingsGroupDiagnostics,
        TextKey::SettingsGroupAbout,
        TextKey::LabelAppTheme,
        TextKey::ThemeSystem,
        TextKey::ThemeDark,
        TextKey::ThemeLight,
        TextKey::LabelLanguage,
        TextKey::LabelCloseBehavior,
        TextKey::CloseHideToTray,
        TextKey::CloseQuitApp,
        TextKey::SwitchAutostart,
        TextKey::LabelGlobalHotkey,
        TextKey::HintGlobalHotkey,
        TextKey::HotkeyRecordingPrompt,
        TextKey::HotkeyRecordingHint,
        TextKey::HotkeyDisabledLabel,
        TextKey::HotkeyConflictHint,
        TextKey::HotkeyNeedsModifierToast,
        TextKey::ToastHotkeyUpdated,
        TextKey::ToastHotkeyDisabled,
        TextKey::ToastHotkeyConflict,
        TextKey::BtnClearHotkey,
        TextKey::BtnResetHotkey,
        TextKey::TooltipClickToEditHotkey,
        TextKey::SwitchGammaCorrection,
        TextKey::DescGammaCorrection,
        TextKey::SwitchDemoMode,
        TextKey::DescDemoMode,
        TextKey::SwitchPawnIo,
        TextKey::DescPawnIo,
        TextKey::PawnIoStatusDisabled,
        TextKey::PawnIoStatusConnected,
        TextKey::PawnIoStatusDriverMissing,
        TextKey::PawnIoStatusModulesMissing,
        TextKey::PawnIoStatusError,
        TextKey::PawnIoStageDownloadingDriver,
        TextKey::PawnIoStageInstallingDriver,
        TextKey::PawnIoStageDownloadingModules,
        TextKey::PawnIoStageUninstalling,
        TextKey::BtnInstallPawnIo,
        TextKey::BtnRetryInstall,
        TextKey::BtnUninstallPawnIo,
        TextKey::DiagVendorProduct,
        TextKey::DiagFirmware,
        TextKey::DiagProtocol,
        TextKey::DiagDevicePath,
        TextKey::DiagChannels,
        TextKey::BtnReconnect,
        TextKey::AsusGuardTitle,
        TextKey::AsusGuardClear,
        TextKey::AsusGuardConflict,
        TextKey::BtnStopAsus,
        TextKey::AboutDescription,
        TextKey::AboutPageSubtitle,
        TextKey::AboutVersion,
        TextKey::AboutTagline,
        TextKey::AboutOpenSourceBadge,
        TextKey::AboutBadgeMitLicense,
        TextKey::AboutBtnGitHub,
        TextKey::AboutBtnReleases,
        TextKey::AboutBtnIssues,
        TextKey::AboutBtnCopyUrl,
        TextKey::AboutLabelAuthor,
        TextKey::AboutLabelRepository,
        TextKey::AboutLabelLicense,
        TextKey::AboutLabelRuntime,
        TextKey::AboutLabelTelemetry,
        TextKey::AboutLabelConfigPath,
        TextKey::AboutArchUserMode,
        TextKey::AboutArchPawnIo,
        TextKey::AboutSectionCapabilities,
        TextKey::AboutHighlightEngineTitle,
        TextKey::AboutHighlightEngineBody,
        TextKey::AboutHighlightSyncTitle,
        TextKey::AboutHighlightSyncBody,
        TextKey::AboutHighlight3dTitle,
        TextKey::AboutHighlight3dBody,
        TextKey::AboutHighlightPresetsTitle,
        TextKey::AboutHighlightPresetsBody,
        TextKey::AboutHighlightCurvesTitle,
        TextKey::AboutHighlightCurvesBody,
        TextKey::AboutHighlightSafeTitle,
        TextKey::AboutHighlightSafeBody,
        TextKey::AboutSectionCompatibility,
        TextKey::AboutCompatMbLabel,
        TextKey::AboutCompatMbValue,
        TextKey::AboutCompatGpuLabel,
        TextKey::AboutCompatGpuValue,
        TextKey::AboutCompatFanLabel,
        TextKey::AboutCompatFanValue,
        TextKey::AboutCompatSysLabel,
        TextKey::AboutCompatSysValue,
        TextKey::AboutSectionProject,
        TextKey::AboutSectionTips,
        TextKey::AboutTipHotkeyTitle,
        TextKey::AboutTipHotkeyBody,
        TextKey::AboutTipOrbitTitle,
        TextKey::AboutTipOrbitBody,
        TextKey::AboutTipSandboxTitle,
        TextKey::AboutTipSandboxBody,
        TextKey::AboutCommunityTitle,
        TextKey::AboutCommunityBody,
        TextKey::Preview3dBadge,
        TextKey::BtnEditLayout,
        TextKey::BtnDoneLayout,
        TextKey::BtnResetLayout,
        TextKey::BtnResetView,
        TextKey::BtnAutoOrbit,
        TextKey::BtnStopOrbit,
        TextKey::PreviewClickHint,
        TextKey::PreviewDragHint,
        TextKey::SizeCompact,
        TextKey::SizeMidTower,
        TextKey::SizeWide,
        TextKey::SidebarCollapse,
        TextKey::SidebarExpand,
        TextKey::MountAuto,
        TextKey::MountRear,
        TextKey::MountTop,
        TextKey::MountSide,
        TextKey::MountBottom,
        TextKey::MountFront,
        TextKey::MountGpuHorizontal,
        TextKey::MountGpuVertical,
        TextKey::ModeLiveSync,
        TextKey::ModePreviewSandbox,
        TextKey::BtnApplyToHardware,
        TextKey::BtnDiscardDraft,
        TextKey::DraftPendingHint,
        TextKey::BtnTuningTutorial,
        TextKey::LabelLiveEffectStrip,
        TextKey::TutorialColorTitle,
        TextKey::TutorialColorBody,
        TextKey::TutorialMotionTitle,
        TextKey::TutorialMotionBody,
        TextKey::BtnTuneInStudio,
        TextKey::BtnBrowsePresets,
        TextKey::LabelCurrentPreset,
        TextKey::TelemetryMbFans,
        TextKey::TelemetryCpuTemp,
        TextKey::TelemetryFanZeroRpm,
        TextKey::TelemetryMbFansMissingTitle,
        TextKey::TelemetryMbFansMissingBody,
        TextKey::TelemetryPawnIoDriverMissingHint,
        TextKey::TelemetryPawnIoModulesMissingHint,
        TextKey::TelemetryPawnIoErrorHint,
        TextKey::TelemetrySensorSource,
        TextKey::TelemetryIdleHeadersLabel,
        TextKey::TelemetryPumpBadge,
        TextKey::SectionBiosFanCurves,
        TextKey::BiosFanSourceLabel,
        TextKey::BiosFanLowLimitLabel,
        TextKey::BiosFanPresetManagedHint,
        TextKey::BiosFanReadOnlyBadge,
        TextKey::BiosFanSuperIoBadge,
        TextKey::ZoneStatusOn,
        TextKey::ZoneStatusOff,
        TextKey::BtnTuneZone,
        TextKey::BtnAdvancedCalib,
        TextKey::HintAdvancedCalib,
        TextKey::ToastThemeSystem,
        TextKey::ToastThemeDark,
        TextKey::ToastThemeLight,
        TextKey::ToastLayoutReset,
        TextKey::ToastPreviewSandboxOn,
        TextKey::ToastPreviewLiveOn,
        TextKey::ToastDraftApplied,
        TextKey::ToastDraftDiscarded,
        TextKey::BtnResetPresetDefault,
        TextKey::ToastPresetReset,
        TextKey::ToastDefaultEffectReset,
        TextKey::TooltipResetPreset,
        TextKey::ToastAutostartEnabled,
        TextKey::ToastAutostartDisabled,
        TextKey::ToastReconnecting,
        TextKey::ToastRefreshComplete,
        TextKey::ToastRefreshDoneVirtual,
        TextKey::ToastRefreshDoneNone,
        TextKey::ToastLightingServiceStopped,
        TextKey::ToastCloseHideToTray,
        TextKey::ToastCloseQuitApp,
        TextKey::ToastPawnIoEnabled,
        TextKey::ToastPawnIoDisabled,
        TextKey::ToastPawnIoInstallSuccess,
        TextKey::ToastPawnIoInstallCancelled,
        TextKey::ToastPawnIoInstallFailed,
        TextKey::ToastPawnIoUninstallDone,
        TextKey::ToastRepoUrlCopied,
        TextKey::SettingsGroupTypography,
        TextKey::LabelFontPreset,
        TextKey::LabelFontScale,
        TextKey::LabelCustomFont,
        TextKey::BadgeRecommended,
        TextKey::FontPresetModernSansTitle,
        TextKey::FontPresetModernSansDesc,
        TextKey::FontPresetNotoSansTitle,
        TextKey::FontPresetNotoSansDesc,
        TextKey::FontPresetTechGeometricTitle,
        TextKey::FontPresetTechGeometricDesc,
        TextKey::FontPresetDevMonoTitle,
        TextKey::FontPresetDevMonoDesc,
        TextKey::FontPresetEditorialSerifTitle,
        TextKey::FontPresetEditorialSerifDesc,
        TextKey::FontScaleCompact,
        TextKey::FontScaleStandard,
        TextKey::FontScaleComfortable,
        TextKey::FontScaleLarge,
        TextKey::BtnImportFontFile,
        TextKey::BtnBrowseSystemFonts,
        TextKey::BtnHideSystemFonts,
        TextKey::BtnResetFontDefault,
        TextKey::PlaceholderSearchFonts,
        TextKey::FontSpecimenLabel,
        TextKey::FontSpecimenHeadline,
        TextKey::FontSpecimenBody,
        TextKey::FontNoMatches,
        TextKey::FontActiveCustomLabel,
        TextKey::ToastFontUpdated,
        TextKey::ToastFontReset,
        TextKey::ToastFontImportFailed,
    ];
}

/// Look up a localized static UI string by `ResolvedLang` and `TextKey`.
pub const fn tr(lang: ResolvedLang, key: TextKey) -> &'static str {
    use ResolvedLang::*;
    use TextKey::*;

    match (lang, key) {
        // Window, Brand & System Tray
        (_, WindowTitle) => "Aura Studio",
        (_, BrandName) => "Aura Studio",

        (ZhCn, TrayTooltip) => "Aura Studio — ARGB 灯光工作室",
        (EnUs, TrayTooltip) => "Aura Studio — ARGB Lighting",
        (ZhTw, TrayTooltip) => "Aura Studio — ARGB 燈光工作室",
        (JaJp, TrayTooltip) => "Aura Studio — ARGB ライティング",

        (ZhCn, TrayOpenConsole) => "打开 Aura Studio",
        (EnUs, TrayOpenConsole) => "Open Aura Studio",
        (ZhTw, TrayOpenConsole) => "開啟 Aura Studio",
        (JaJp, TrayOpenConsole) => "Aura Studio を開く",

        (ZhCn, TrayToggleLights) => "开关全部灯光",
        (EnUs, TrayToggleLights) => "Toggle All Lights",
        (ZhTw, TrayToggleLights) => "開關全部燈光",
        (JaJp, TrayToggleLights) => "全ライト切替",

        (ZhCn, TrayReconnect) => "刷新设备",
        (EnUs, TrayReconnect) => "Refresh Devices",
        (ZhTw, TrayReconnect) => "重新整理裝置",
        (JaJp, TrayReconnect) => "デバイスを更新",

        (ZhCn, TrayQuit) => "退出 Aura Studio",
        (EnUs, TrayQuit) => "Quit Aura Studio",
        (ZhTw, TrayQuit) => "結束 Aura Studio",
        (JaJp, TrayQuit) => "Aura Studio を終了",

        (ZhCn, TrayGpuPresetsMenu) => "显卡专属预设",
        (EnUs, TrayGpuPresetsMenu) => "GPU Presets",
        (ZhTw, TrayGpuPresetsMenu) => "顯示卡專屬預設",
        (JaJp, TrayGpuPresetsMenu) => "GPU 専用プリセット",

        // Primary 5-Section Navigation
        (ZhCn, NavLightingStudio) => "灯光编辑",
        (EnUs, NavLightingStudio) => "Lighting Editor",
        (ZhTw, NavLightingStudio) => "燈光編輯",
        (JaJp, NavLightingStudio) => "ライティング編集",

        (ZhCn, NavPresets) => "精选预设",
        (EnUs, NavPresets) => "Presets",
        (ZhTw, NavPresets) => "精選預設",
        (JaJp, NavPresets) => "プリセット",

        (ZhCn, NavDevicesFans) => "设备信息",
        (EnUs, NavDevicesFans) => "Device Info",
        (ZhTw, NavDevicesFans) => "裝置資訊",
        (JaJp, NavDevicesFans) => "デバイス情報",

        (ZhCn, NavSettings) => "应用设置",
        (EnUs, NavSettings) => "Settings",
        (ZhTw, NavSettings) => "應用程式設定",
        (JaJp, NavSettings) => "設定",

        (ZhCn, NavAbout) => "关于应用",
        (EnUs, NavAbout) => "About",
        (ZhTw, NavAbout) => "關於應用",
        (JaJp, NavAbout) => "このアプリについて",

        // Header, Status & Collapsible Live Preview
        (ZhCn, PreviewTitle) => "实时机箱预览",
        (EnUs, PreviewTitle) => "Live Chassis Preview",
        (ZhTw, PreviewTitle) => "即時機殼預覽",
        (JaJp, PreviewTitle) => "リアルタイムプレビュー",

        (ZhCn, PreviewCollapse) => "收起预览",
        (EnUs, PreviewCollapse) => "Hide Preview",
        (ZhTw, PreviewCollapse) => "收合預覽",
        (JaJp, PreviewCollapse) => "プレビューを隠す",

        (ZhCn, PreviewExpand) => "展开预览",
        (EnUs, PreviewExpand) => "Show Preview",
        (ZhTw, PreviewExpand) => "展開預覽",
        (JaJp, PreviewExpand) => "プレビューを表示",

        (ZhCn, PreviewCollapsedHint) => "预览已收起",
        (EnUs, PreviewCollapsedHint) => "Preview hidden",
        (ZhTw, PreviewCollapsedHint) => "預覽已收合",
        (JaJp, PreviewCollapsedHint) => "プレビュー非表示",

        (ZhCn, PreviewLightsOff) => "已熄灯",
        (EnUs, PreviewLightsOff) => "Lights Off",
        (ZhTw, PreviewLightsOff) => "已熄燈",
        (JaJp, PreviewLightsOff) => "消灯中",

        (ZhCn, PreviewPerZoneMode) => "独立区域模式",
        (EnUs, PreviewPerZoneMode) => "Per-Zone Mode",
        (ZhTw, PreviewPerZoneMode) => "獨立區域模式",
        (JaJp, PreviewPerZoneMode) => "ゾーン個別制御",

        (ZhCn, PreviewDisabledTag) => "已停用",
        (EnUs, PreviewDisabledTag) => "Off",
        (ZhTw, PreviewDisabledTag) => "已停用",
        (JaJp, PreviewDisabledTag) => "無効",

        (ZhCn, BtnMasterPower) => "灯光电源",
        (EnUs, BtnMasterPower) => "Lights",
        (ZhTw, BtnMasterPower) => "燈光電源",
        (JaJp, BtnMasterPower) => "ライト",

        (ZhCn, StatusReady) => "已连接",
        (EnUs, StatusReady) => "Connected",
        (ZhTw, StatusReady) => "已連線",
        (JaJp, StatusReady) => "接続済み",

        (ZhCn, StatusDemoMode) => "演示模式",
        (EnUs, StatusDemoMode) => "Demo Mode",
        (ZhTw, StatusDemoMode) => "展示模式",
        (JaJp, StatusDemoMode) => "デモモード",

        (ZhCn, StatusDisconnected) => "未检测到设备",
        (EnUs, StatusDisconnected) => "No Device",
        (ZhTw, StatusDisconnected) => "未偵測到裝置",
        (JaJp, StatusDisconnected) => "デバイス未検出",

        // Effect Categories
        (ZhCn, CatAll) => "全部",
        (EnUs, CatAll) => "All",
        (ZhTw, CatAll) => "全部",
        (JaJp, CatAll) => "すべて",

        (ZhCn, CatEssential) => "基础",
        (EnUs, CatEssential) => "Essential",
        (ZhTw, CatEssential) => "基礎",
        (JaJp, CatEssential) => "基本",

        (ZhCn, CatAmbient) => "氛围",
        (EnUs, CatAmbient) => "Ambient",
        (ZhTw, CatAmbient) => "氛圍",
        (JaJp, CatAmbient) => "アンビエント",

        (ZhCn, CatDynamic) => "动感",
        (EnUs, CatDynamic) => "Dynamic",
        (ZhTw, CatDynamic) => "動感",
        (JaJp, CatDynamic) => "ダイナミック",

        (ZhCn, CatReactive) => "联动",
        (EnUs, CatReactive) => "Reactive",
        (ZhTw, CatReactive) => "聯動",
        (JaJp, CatReactive) => "リアクティブ",

        // Studio Controls
        (ZhCn, SectionEffectModes) => "灯效模式",
        (EnUs, SectionEffectModes) => "Effect Modes",
        (ZhTw, SectionEffectModes) => "燈效模式",
        (JaJp, SectionEffectModes) => "エフェクトモード",

        (ZhCn, SectionColorStudio) => "色彩工作室",
        (EnUs, SectionColorStudio) => "Color Studio",
        (ZhTw, SectionColorStudio) => "色彩工作室",
        (JaJp, SectionColorStudio) => "カラースタジオ",

        (ZhCn, ColorPrimary) => "主色",
        (EnUs, ColorPrimary) => "Primary",
        (ZhTw, ColorPrimary) => "主色",
        (JaJp, ColorPrimary) => "メイン",

        (ZhCn, ColorSecondary) => "副色",
        (EnUs, ColorSecondary) => "Secondary",
        (ZhTw, ColorSecondary) => "副色",
        (JaJp, ColorSecondary) => "サブ",

        (ZhCn, ColorTertiary) => "点缀色",
        (EnUs, ColorTertiary) => "Tertiary",
        (ZhTw, ColorTertiary) => "點綴色",
        (JaJp, ColorTertiary) => "アクセント",

        (ZhCn, ColorPalettePreview) => "三段色阶预览",
        (EnUs, ColorPalettePreview) => "3-Stop Palette",
        (ZhTw, ColorPalettePreview) => "三段色階預覽",
        (JaJp, ColorPalettePreview) => "3色パレット",

        (ZhCn, SectionMotionTuning) => "动态与质感调校",
        (EnUs, SectionMotionTuning) => "Motion & Tuning",
        (ZhTw, SectionMotionTuning) => "動態與質感調校",
        (JaJp, SectionMotionTuning) => "モーション・微調整",

        (ZhCn, LabelBrightness) => "亮度",
        (EnUs, LabelBrightness) => "Brightness",
        (ZhTw, LabelBrightness) => "亮度",
        (JaJp, LabelBrightness) => "輝度",

        (ZhCn, LabelSpeed) => "动态速度",
        (EnUs, LabelSpeed) => "Speed",
        (ZhTw, LabelSpeed) => "動態速度",
        (JaJp, LabelSpeed) => "速度",

        (ZhCn, LabelWaveScale) => "波纹密度",
        (EnUs, LabelWaveScale) => "Wave Scale",
        (ZhTw, LabelWaveScale) => "波紋密度",
        (JaJp, LabelWaveScale) => "波形スケール",

        (ZhCn, LabelZonePhase) => "区域相位差",
        (EnUs, LabelZonePhase) => "Zone Phase",
        (ZhTw, LabelZonePhase) => "區域相位差",
        (JaJp, LabelZonePhase) => "ゾーン位相差",

        (ZhCn, LabelSmoothness) => "过渡柔和度",
        (EnUs, LabelSmoothness) => "Smoothness",
        (ZhTw, LabelSmoothness) => "過渡柔和度",
        (JaJp, LabelSmoothness) => "なめらかさ",

        (ZhCn, SwitchReverse) => "反转流动方向",
        (EnUs, SwitchReverse) => "Reverse Direction",
        (ZhTw, SwitchReverse) => "反轉流動方向",
        (JaJp, SwitchReverse) => "流れを反転",

        (ZhCn, LabelTempSource) => "温控信号源",
        (EnUs, LabelTempSource) => "Thermal Source",
        (ZhTw, LabelTempSource) => "溫控訊號源",
        (JaJp, LabelTempSource) => "温度センサー",

        (ZhCn, TempSourceGpu) => "显卡温度 (NVML)",
        (EnUs, TempSourceGpu) => "GPU Temp (NVML)",
        (ZhTw, TempSourceGpu) => "顯示卡溫度 (NVML)",
        (JaJp, TempSourceGpu) => "GPU 温度 (NVML)",

        (ZhCn, TempSourceCpuLoad) => "处理器负载",
        (EnUs, TempSourceCpuLoad) => "CPU Load",
        (ZhTw, TempSourceCpuLoad) => "處理器負載",
        (JaJp, TempSourceCpuLoad) => "CPU 使用率",

        (ZhCn, LabelTempCool) => "低温色温起点",
        (EnUs, LabelTempCool) => "Cool Threshold",
        (ZhTw, LabelTempCool) => "低溫色溫起點",
        (JaJp, LabelTempCool) => "低温しきい値",

        (ZhCn, LabelTempHot) => "高温警戒上限",
        (EnUs, LabelTempHot) => "Hot Threshold",
        (ZhTw, LabelTempHot) => "高溫警戒上限",
        (JaJp, LabelTempHot) => "高温しきい値",

        (ZhCn, LabelAudioSensitivity) => "声波灵敏度",
        (EnUs, LabelAudioSensitivity) => "Audio Sensitivity",
        (ZhTw, LabelAudioSensitivity) => "聲波靈敏度",
        (JaJp, LabelAudioSensitivity) => "オーディオ感度",

        (ZhCn, ScopeSyncAll) => "全区域同步",
        (EnUs, ScopeSyncAll) => "Sync All Zones",
        (ZhTw, ScopeSyncAll) => "全區域同步",
        (JaJp, ScopeSyncAll) => "全ゾーン同期",

        (ZhCn, EditingGlobal) => "当前作用域：全部区域同步",
        (EnUs, EditingGlobal) => "Scope: All Zones Synced",
        (ZhTw, EditingGlobal) => "目前作用域：全部區域同步",
        (JaJp, EditingGlobal) => "編集中：全ゾーン同期",

        (ZhCn, StudioGuideLink) => "调光指南",
        (EnUs, StudioGuideLink) => "Lighting Guide",
        (ZhTw, StudioGuideLink) => "調光指南",
        (JaJp, StudioGuideLink) => "調光ガイド",

        (ZhCn, TipPerZoneOverride) => {
            "当前为独立区域模式：可单独为显卡或风扇设定专属灯效与亮度，点左侧「全区域同步」可一键联动。"
        }
        (EnUs, TipPerZoneOverride) => {
            "Per-zone mode active: customize GPU or fan lighting independently, or click Sync All to unify everything."
        }
        (ZhTw, TipPerZoneOverride) => {
            "目前為獨立區域模式：可單獨為顯示卡或風扇設定專屬燈效與亮度，點左側「全區域同步」可一鍵聯動。"
        }
        (JaJp, TipPerZoneOverride) => {
            "ゾーン個別モード中：GPU やファンごとに独立設定でき、「全ゾーン同期」で一括連動に戻せます。"
        }

        (ZhCn, TipStaticIdle) => {
            "小贴士：静态常亮在 40%–60% 亮度下色彩最饱和不发白；开启「设置 → Gamma 2.2」可让灯珠色彩更贴近屏幕预览。"
        }
        (EnUs, TipStaticIdle) => {
            "Tip: Static colors look richest at 40%–60% brightness without glare; keep Gamma 2.2 on in Settings for true-to-screen LED tones."
        }
        (ZhTw, TipStaticIdle) => {
            "小提示：靜態常亮在 40%–60% 亮度下色彩最飽和不發白；開啟「設定 → Gamma 2.2」可讓燈珠色彩更貼近螢幕預覽。"
        }
        (JaJp, TipStaticIdle) => {
            "ヒント：単色点灯は輝度 40%–60% が最も発色が良く、Gamma 2.2 オンで実機とプレビューが近づきます。"
        }

        (ZhCn, TipFlowPhase) => {
            "小贴士：将「区域相位差」调至 18%–30%、「过渡柔和度」调至 75%+，多组风扇与显卡会产生丝滑的机箱流动波浪感。"
        }
        (EnUs, TipFlowPhase) => {
            "Tip: Set Zone Phase to 18%–30% and Smoothness to 75%+ to create a silky cascading wave across fans and GPU."
        }
        (ZhTw, TipFlowPhase) => {
            "小提示：將「區域相位差」調至 18%–30%、「過渡柔和度」調至 75%+，多組風扇與顯示卡會產生絲滑的機殼流動波浪感。"
        }
        (JaJp, TipFlowPhase) => {
            "ヒント：ゾーン位相差 18%–30%、滑らかさ 75%+ にするとファンと GPU 間で流れるような波状演出になります。"
        }

        (ZhCn, TipReactiveTemp) => {
            "小贴士：温控光谱推荐 38°C（冷静蓝）→ 82°C（高温红），无需切出游戏即可通过机箱颜色一眼感知显卡温度。"
        }
        (EnUs, TipReactiveTemp) => {
            "Tip: Temperature Sync works best from 38°C (cool) to 82°C (hot) so you can read GPU thermals at a glance."
        }
        (ZhTw, TipReactiveTemp) => {
            "小提示：溫控光譜推薦 38°C（冷靜藍）→ 82°C（高溫紅），無需切出遊戲即可透過機殼顏色一眼感知顯示卡溫度。"
        }
        (JaJp, TipReactiveTemp) => {
            "ヒント：温度連動は 38°C〜82°C 設定がおすすめ。ゲーム中でも筐体の色で GPU 温度を直感的に把握できます。"
        }

        (ZhCn, TipReactiveAudio) => {
            "小贴士：声波律动建议将灵敏度调至 100%–130%，在低音量音乐下也能保持自然灵动的节奏感。"
        }
        (EnUs, TipReactiveAudio) => {
            "Tip: Set Audio Sensitivity to 100%–130% for lively rhythm response even at comfortable listening volumes."
        }
        (ZhTw, TipReactiveAudio) => {
            "小提示：聲波律動建議將靈敏度調至 100%–130%，在低音量音樂下也能保持自然靈動的節奏感。"
        }
        (JaJp, TipReactiveAudio) => {
            "ヒント：オーディオ感度を 100%–130% にすると、控えめな音量でも心地よいリズム反応が得られます。"
        }

        (ZhCn, TipGpuSync) => {
            "已连接独立显卡灯光：支持与机箱风扇一键同步流光，或在上方点击显卡胶囊单独调节亮度与呼吸/常亮效果。"
        }
        (EnUs, TipGpuSync) => {
            "GPU lighting connected: sync smoothly with case fans via Sync All, or select the GPU pill above for independent control."
        }
        (ZhTw, TipGpuSync) => {
            "已連接獨立顯示卡燈光：支援與機殼風扇一鍵同步流光，或在上方點擊顯示卡膠囊單獨調節亮度與呼吸/常亮效果。"
        }
        (JaJp, TipGpuSync) => {
            "GPU ライティング接続中：全ゾーン同期でファンと連動、または上部の GPU タグから個別に輝度やモードを調整できます。"
        }

        // Presets Gallery, Interactive Guide & Vibe Tags
        (ZhCn, PresetsTabGallery) => "精选主题",
        (EnUs, PresetsTabGallery) => "Curated Themes",
        (ZhTw, PresetsTabGallery) => "精選主題",
        (JaJp, PresetsTabGallery) => "テーマ一覧",

        (ZhCn, PresetsTabGuide) => "调光指南与最佳搭配",
        (EnUs, PresetsTabGuide) => "Lighting Guide & Recipes",
        (ZhTw, PresetsTabGuide) => "調光指南與最佳搭配",
        (JaJp, PresetsTabGuide) => "調光ガイド＆おすすめ配合",

        (ZhCn, GuideRecipesTitle) => "场景最佳搭配方案",
        (EnUs, GuideRecipesTitle) => "Recommended Scene Recipes",
        (ZhTw, GuideRecipesTitle) => "場景最佳搭配方案",
        (JaJp, GuideRecipesTitle) => "シーン別おすすめ設定",

        (ZhCn, GuideRecipesSubtitle) => "点击即可一键套用经过实测的灯光参数，零门槛获得高级氛围",
        (EnUs, GuideRecipesSubtitle) => {
            "One-click tuned lighting setups tested for balanced brightness, color harmony, and zero glare"
        }
        (ZhTw, GuideRecipesSubtitle) => "點擊即可一鍵套用經過實測的燈光參數，零門檻獲得高級氛圍",
        (JaJp, GuideRecipesSubtitle) => {
            "ワンクリックでプロ調整済みのライティング設定を適用できます"
        }

        (ZhCn, GuideParamsTitle) => "核心调光参数甜点指南",
        (EnUs, GuideParamsTitle) => "Parameter Sweet-Spot Guide",
        (ZhTw, GuideParamsTitle) => "核心調光參數甜點指南",
        (JaJp, GuideParamsTitle) => "主要パラメーター調整ガイド",

        (ZhCn, GuideParamsSubtitle) => "了解每项参数的真实物理效果，轻松微调出最耐看的机箱光效",
        (EnUs, GuideParamsSubtitle) => {
            "Understand what each slider changes on physical LEDs to fine-tune your ideal look"
        }
        (ZhTw, GuideParamsSubtitle) => "了解每項參數的真實物理效果，輕鬆微調出最耐看的機殼光效",
        (JaJp, GuideParamsSubtitle) => {
            "各スライダーの物理的な効果を理解して理想の光表現に仕上げましょう"
        }

        (ZhCn, BtnApplyRecipe) => "一键应用推荐",
        (EnUs, BtnApplyRecipe) => "Apply Recipe",
        (ZhTw, BtnApplyRecipe) => "一鍵套用推薦",
        (JaJp, BtnApplyRecipe) => "おすすめを適用",

        (ZhCn, ToastRecipeApplied) => "已套用推荐调光搭配",
        (EnUs, ToastRecipeApplied) => "Applied recommended lighting recipe",
        (ZhTw, ToastRecipeApplied) => "已套用推薦調光搭配",
        (JaJp, ToastRecipeApplied) => "おすすめ設定を適用しました",

        (ZhCn, LabelSweetSpot) => "推荐区间",
        (EnUs, LabelSweetSpot) => "Sweet Spot",
        (ZhTw, LabelSweetSpot) => "推薦區間",
        (JaJp, LabelSweetSpot) => "推奨レンジ",

        (ZhCn, ScenarioAll) => "全部场景",
        (EnUs, ScenarioAll) => "All Scenes",
        (ZhTw, ScenarioAll) => "全部場景",
        (JaJp, ScenarioAll) => "すべて",

        (ZhCn, ScenarioCustom) => "自定义",
        (EnUs, ScenarioCustom) => "Custom",
        (ZhTw, ScenarioCustom) => "自訂",
        (JaJp, ScenarioCustom) => "カスタム",

        (ZhCn, VibeAll) => "全部风格",
        (EnUs, VibeAll) => "All",
        (ZhTw, VibeAll) => "全部風格",
        (JaJp, VibeAll) => "すべて",

        (ZhCn, VibeCyberpunk) => "赛博朋克",
        (EnUs, VibeCyberpunk) => "Cyberpunk",
        (ZhTw, VibeCyberpunk) => "賽博龐克",
        (JaJp, VibeCyberpunk) => "サイバーパンク",

        (ZhCn, VibeNordic) => "北欧极简",
        (EnUs, VibeNordic) => "Nordic",
        (ZhTw, VibeNordic) => "北歐極簡",
        (JaJp, VibeNordic) => "ノルディック",

        (ZhCn, VibeCozy) => "温馨书桌",
        (EnUs, VibeCozy) => "Cozy Desk",
        (ZhTw, VibeCozy) => "溫馨書桌",
        (JaJp, VibeCozy) => "コージーデスク",

        (ZhCn, VibeVaporwave) => "蒸汽波",
        (EnUs, VibeVaporwave) => "Vaporwave",
        (ZhTw, VibeVaporwave) => "蒸汽波",
        (JaJp, VibeVaporwave) => "ヴェイパー",

        (ZhCn, VibeStealth) => "暗夜隐匿",
        (EnUs, VibeStealth) => "Stealth",
        (ZhTw, VibeStealth) => "暗夜隱匿",
        (JaJp, VibeStealth) => "ステルス",

        (ZhCn, VibeNature) => "自然生态",
        (EnUs, VibeNature) => "Nature",
        (ZhTw, VibeNature) => "自然生態",
        (JaJp, VibeNature) => "ネイチャー",

        (ZhCn, VibeReactive) => "智能联动",
        (EnUs, VibeReactive) => "Reactive",
        (ZhTw, VibeReactive) => "智慧聯動",
        (JaJp, VibeReactive) => "リアクティブ",

        (ZhCn, VibeMinimal) => "极简纯粹",
        (EnUs, VibeMinimal) => "Minimal",
        (ZhTw, VibeMinimal) => "極簡純粹",
        (JaJp, VibeMinimal) => "ミニマル",

        (ZhCn, VibeCustom) => "自定义",
        (EnUs, VibeCustom) => "Custom",
        (ZhTw, VibeCustom) => "自訂",
        (JaJp, VibeCustom) => "カスタム",

        (ZhCn, PresetsTitle) => "精选灯效预设",
        (EnUs, PresetsTitle) => "Preset Gallery",
        (ZhTw, PresetsTitle) => "精選燈效預設",
        (JaJp, PresetsTitle) => "プリセットギャラリー",

        (ZhCn, PresetsSubtitle) => "一键切换设计师调校的氛围主题，或保存你的专属方案",
        (EnUs, PresetsSubtitle) => {
            "Switch curated aesthetic themes in one click, or save your own setups"
        }
        (ZhTw, PresetsSubtitle) => "一鍵切換設計師調校的氛圍主題，或儲存你的專屬方案",
        (JaJp, PresetsSubtitle) => {
            "厳選された雰囲気テーマをワンクリック切替、独自の設定も保存できます"
        }

        (ZhCn, PlaceholderNewPreset) => "输入新预设名称...",
        (EnUs, PlaceholderNewPreset) => "New preset name...",
        (ZhTw, PlaceholderNewPreset) => "輸入新預設名稱...",
        (JaJp, PlaceholderNewPreset) => "新規プリセット名...",

        (ZhCn, BtnSavePreset) => "保存当前方案",
        (EnUs, BtnSavePreset) => "Save Current",
        (ZhTw, BtnSavePreset) => "儲存目前方案",
        (JaJp, BtnSavePreset) => "現在を保存",

        (ZhCn, DefaultCustomPresetName) => "自定义方案",
        (EnUs, DefaultCustomPresetName) => "Custom Preset",
        (ZhTw, DefaultCustomPresetName) => "自訂方案",
        (JaJp, DefaultCustomPresetName) => "カスタム設定",

        (ZhCn, ToastPresetSaved) => "已保存当前灯效为新预设",
        (EnUs, ToastPresetSaved) => "Saved current lighting as a new preset",
        (ZhTw, ToastPresetSaved) => "已儲存目前燈效為新預設",
        (JaJp, ToastPresetSaved) => "現在の設定をプリセット保存しました",

        (ZhCn, ToastPresetDeleted) => "已删除自定义预设",
        (EnUs, ToastPresetDeleted) => "Deleted custom preset",
        (ZhTw, ToastPresetDeleted) => "已刪除自訂預設",
        (JaJp, ToastPresetDeleted) => "カスタムプリセットを削除しました",

        (ZhCn, ToastPresetRenamed) => "已重命名方案",
        (EnUs, ToastPresetRenamed) => "Renamed preset",
        (ZhTw, ToastPresetRenamed) => "已重新命名方案",
        (JaJp, ToastPresetRenamed) => "プリセット名を変更しました",

        (ZhCn, ToastPresetNameEmpty) => "方案名称不能为空",
        (EnUs, ToastPresetNameEmpty) => "Preset name cannot be empty",
        (ZhTw, ToastPresetNameEmpty) => "方案名稱不能為空",
        (JaJp, ToastPresetNameEmpty) => "プリセット名を入力してください",

        (ZhCn, PlaceholderRenamePreset) => "输入新方案名称",
        (EnUs, PlaceholderRenamePreset) => "Enter preset name",
        (ZhTw, PlaceholderRenamePreset) => "輸入新方案名稱",
        (JaJp, PlaceholderRenamePreset) => "プリセット名を入力",

        (ZhCn, TooltipRenamePreset) => "重命名方案",
        (EnUs, TooltipRenamePreset) => "Rename preset",
        (ZhTw, TooltipRenamePreset) => "重新命名方案",
        (JaJp, TooltipRenamePreset) => "プリセット名を変更",

        (ZhCn, TooltipDeletePreset) => "删除自定义方案",
        (EnUs, TooltipDeletePreset) => "Delete custom preset",
        (ZhTw, TooltipDeletePreset) => "刪除自訂方案",
        (JaJp, TooltipDeletePreset) => "カスタムプリセットを削除",

        (ZhCn, TooltipConfirmRename) => "保存名称 (Enter)",
        (EnUs, TooltipConfirmRename) => "Save name (Enter)",
        (ZhTw, TooltipConfirmRename) => "儲存名稱 (Enter)",
        (JaJp, TooltipConfirmRename) => "名前を保存 (Enter)",

        (ZhCn, TooltipCancelRename) => "取消 (Esc)",
        (EnUs, TooltipCancelRename) => "Cancel (Esc)",
        (ZhTw, TooltipCancelRename) => "取消 (Esc)",
        (JaJp, TooltipCancelRename) => "キャンセル (Esc)",

        (ZhCn, ToastGpuPresetApplied) => "已单独应用到显卡",
        (EnUs, ToastGpuPresetApplied) => "Applied to GPU",
        (ZhTw, ToastGpuPresetApplied) => "已單獨套用到顯示卡",
        (JaJp, ToastGpuPresetApplied) => "GPU に個別適用しました",

        (ZhCn, ToastSyncAllPresetApplied) => "已全机同步应用",
        (EnUs, ToastSyncAllPresetApplied) => "Synced across all zones",
        (ZhTw, ToastSyncAllPresetApplied) => "已全機同步套用",
        (JaJp, ToastSyncAllPresetApplied) => "全ゾーンに同期適用しました",

        (ZhCn, BadgeActive) => "当前使用",
        (EnUs, BadgeActive) => "Active",
        (ZhTw, BadgeActive) => "使用中",
        (JaJp, BadgeActive) => "適用中",

        (ZhCn, BadgeGpuActive) => "显卡生效",
        (EnUs, BadgeGpuActive) => "GPU Active",
        (ZhTw, BadgeGpuActive) => "顯示卡生效",
        (JaJp, BadgeGpuActive) => "GPU 適用中",

        (ZhCn, BadgeDualZone) => "双区撞色",
        (EnUs, BadgeDualZone) => "Dual-Zone",
        (ZhTw, BadgeDualZone) => "雙區撞色",
        (JaJp, BadgeDualZone) => "デュアル配色",

        (ZhCn, BtnApplyGpuOnly) => "仅显卡",
        (EnUs, BtnApplyGpuOnly) => "GPU Only",
        (ZhTw, BtnApplyGpuOnly) => "僅顯示卡",
        (JaJp, BtnApplyGpuOnly) => "GPU のみ",

        (ZhCn, BtnSyncAllRig) => "同步全机",
        (EnUs, BtnSyncAllRig) => "Sync All",
        (ZhTw, BtnSyncAllRig) => "同步全機",
        (JaJp, BtnSyncAllRig) => "全同期",

        // Device Info Page
        (ZhCn, DevicesTitle) => "设备信息",
        (EnUs, DevicesTitle) => "Device Info",
        (ZhTw, DevicesTitle) => "裝置資訊",
        (JaJp, DevicesTitle) => "デバイス情報",

        (ZhCn, DevicesSubtitle) => "实时系统遥测读数与动态 ARGB 灯光区域校准",
        (EnUs, DevicesSubtitle) => "Live hardware telemetry and dynamic ARGB zone calibration",
        (ZhTw, DevicesSubtitle) => "即時系統遙測讀數與動態 ARGB 燈光區域校準",
        (JaJp, DevicesSubtitle) => "リアルタイム計測データと動的 ARGB ゾーン校正",

        (ZhCn, SectionTelemetry) => "实时散热与系统遥测",
        (EnUs, SectionTelemetry) => "Live Cooling & System Telemetry",
        (ZhTw, SectionTelemetry) => "即時散熱與系統遙測",
        (JaJp, SectionTelemetry) => "リアルタイム冷却・システム計測",

        (ZhCn, TelemetryGpuTemp) => "显卡温度",
        (EnUs, TelemetryGpuTemp) => "GPU Temp",
        (ZhTw, TelemetryGpuTemp) => "顯示卡溫度",
        (JaJp, TelemetryGpuTemp) => "GPU 温度",

        (ZhCn, TelemetryGpuFans) => "显卡风扇",
        (EnUs, TelemetryGpuFans) => "GPU Fans",
        (ZhTw, TelemetryGpuFans) => "顯示卡風扇",
        (JaJp, TelemetryGpuFans) => "GPU ファン",

        (ZhCn, TelemetryGpuLoad) => "显卡负载",
        (EnUs, TelemetryGpuLoad) => "GPU Load",
        (ZhTw, TelemetryGpuLoad) => "顯示卡負載",
        (JaJp, TelemetryGpuLoad) => "GPU 使用率",

        (ZhCn, TelemetryGpuPower) => "显卡功耗",
        (EnUs, TelemetryGpuPower) => "GPU Power",
        (ZhTw, TelemetryGpuPower) => "顯示卡功耗",
        (JaJp, TelemetryGpuPower) => "GPU 消費電力",

        (ZhCn, TelemetryVram) => "显存占用",
        (EnUs, TelemetryVram) => "VRAM",
        (ZhTw, TelemetryVram) => "視訊記憶體",
        (JaJp, TelemetryVram) => "VRAM",

        (ZhCn, TelemetryCpu) => "处理器",
        (EnUs, TelemetryCpu) => "Processor",
        (ZhTw, TelemetryCpu) => "處理器",
        (JaJp, TelemetryCpu) => "プロセッサ",

        (ZhCn, TelemetryCpuLoad) => "处理器负载",
        (EnUs, TelemetryCpuLoad) => "CPU Load",
        (ZhTw, TelemetryCpuLoad) => "處理器負載",
        (JaJp, TelemetryCpuLoad) => "CPU 使用率",

        (ZhCn, TelemetryMemory) => "系统内存",
        (EnUs, TelemetryMemory) => "Memory",
        (ZhTw, TelemetryMemory) => "系統記憶體",
        (JaJp, TelemetryMemory) => "メモリ",

        (ZhCn, TelemetryNoGpu) => "未检测到可用显卡遥测适配器",
        (EnUs, TelemetryNoGpu) => "No GPU telemetry adapter detected on this system",
        (ZhTw, TelemetryNoGpu) => "未偵測到可用顯示卡遙測介面",
        (JaJp, TelemetryNoGpu) => "利用可能な GPU 計測アダプターが検出されませんでした",

        (ZhCn, SectionController) => "已连接控制器",
        (EnUs, SectionController) => "Connected Controller",
        (ZhTw, SectionController) => "已連線控制器",
        (JaJp, SectionController) => "接続コントローラー",

        (ZhCn, ZoneKindCaseFan) => "机箱风扇",
        (EnUs, ZoneKindCaseFan) => "Case Fan",
        (ZhTw, ZoneKindCaseFan) => "機殼風扇",
        (JaJp, ZoneKindCaseFan) => "ケースファン",

        (ZhCn, ZoneKindLedStrip) => "LED 灯带",
        (EnUs, ZoneKindLedStrip) => "LED Strip",
        (ZhTw, ZoneKindLedStrip) => "LED 燈條",
        (JaJp, ZoneKindLedStrip) => "LED ストリップ",

        (ZhCn, ZoneKindAioPump) => "水冷冷头",
        (EnUs, ZoneKindAioPump) => "AIO Pump",
        (ZhTw, ZoneKindAioPump) => "水冷冷頭",
        (JaJp, ZoneKindAioPump) => "水冷ポンプ",

        (ZhCn, ZoneKindMotherboard) => "主板灯区",
        (EnUs, ZoneKindMotherboard) => "Motherboard",
        (ZhTw, ZoneKindMotherboard) => "主機板燈區",
        (JaJp, ZoneKindMotherboard) => "マザーボード",

        (ZhCn, ZoneKindRam) => "内存灯条",
        (EnUs, ZoneKindRam) => "Memory / RAM",
        (ZhTw, ZoneKindRam) => "記憶體燈條",
        (JaJp, ZoneKindRam) => "メモリ / RAM",

        (ZhCn, ZoneKindGpu) => "显卡灯光",
        (EnUs, ZoneKindGpu) => "GPU Lighting",
        (ZhTw, ZoneKindGpu) => "顯示卡燈光",
        (JaJp, ZoneKindGpu) => "GPU ライティング",

        (ZhCn, ZoneKindCustom) => "自定义区域",
        (EnUs, ZoneKindCustom) => "Custom Zone",
        (ZhTw, ZoneKindCustom) => "自訂區域",
        (JaJp, ZoneKindCustom) => "カスタムゾーン",

        (ZhCn, LabelZoneName) => "区域名称",
        (EnUs, LabelZoneName) => "Zone Name",
        (ZhTw, LabelZoneName) => "區域名稱",
        (JaJp, LabelZoneName) => "ゾーン名",

        (ZhCn, LabelZoneKind) => "设备类型",
        (EnUs, LabelZoneKind) => "Device Type",
        (ZhTw, LabelZoneKind) => "裝置類型",
        (JaJp, LabelZoneKind) => "デバイス種別",

        (ZhCn, LabelLedCount) => "灯珠数量 (实时校准)",
        (EnUs, LabelLedCount) => "LED Count (Live)",
        (ZhTw, LabelLedCount) => "燈珠數量 (即時校準)",
        (JaJp, LabelLedCount) => "LED 数 (即時校正)",

        (ZhCn, LabelDeviceCount) => "预览单元 / 风扇数",
        (EnUs, LabelDeviceCount) => "Visual Units / Fans",
        (ZhTw, LabelDeviceCount) => "預覽單元 / 風扇數",
        (JaJp, LabelDeviceCount) => "プレビュー基数",

        (ZhCn, SwitchZoneEnabled) => "灯光开关",
        (EnUs, SwitchZoneEnabled) => "Zone Lighting",
        (ZhTw, SwitchZoneEnabled) => "燈光開關",
        (JaJp, SwitchZoneEnabled) => "ライト電源",

        (ZhCn, BadgeVirtualDemo) => "虚拟演示",
        (EnUs, BadgeVirtualDemo) => "Virtual Demo",
        (ZhTw, BadgeVirtualDemo) => "虛擬展示",
        (JaJp, BadgeVirtualDemo) => "仮想デモ",

        // Settings Page
        (ZhCn, SettingsTitle) => "应用设置与诊断",
        (EnUs, SettingsTitle) => "Settings & Diagnostics",
        (ZhTw, SettingsTitle) => "應用程式設定與診斷",
        (JaJp, SettingsTitle) => "設定・診断",

        (ZhCn, SettingsSubtitle) => "偏好配置、感知色彩管线以及控制器底层诊断",
        (EnUs, SettingsSubtitle) => {
            "Preferences, perceptual rendering pipeline, and controller diagnostics"
        }
        (ZhTw, SettingsSubtitle) => "偏好設定、感知色彩管線以及控制器底層診斷",
        (JaJp, SettingsSubtitle) => "基本設定、知覚色補正パイプライン、コントローラー診断",

        (ZhCn, SettingsGroupGeneral) => "常规偏好",
        (EnUs, SettingsGroupGeneral) => "General",
        (ZhTw, SettingsGroupGeneral) => "一般偏好",
        (JaJp, SettingsGroupGeneral) => "一般",

        (ZhCn, SettingsGroupRendering) => "渲染与性能",
        (EnUs, SettingsGroupRendering) => "Rendering & Performance",
        (ZhTw, SettingsGroupRendering) => "渲染與效能",
        (JaJp, SettingsGroupRendering) => "描画・パフォーマンス",

        (ZhCn, SettingsGroupDiagnostics) => "硬件诊断与冲突防护",
        (EnUs, SettingsGroupDiagnostics) => "Hardware Diagnostics & Guard",
        (ZhTw, SettingsGroupDiagnostics) => "硬體診斷與衝突防護",
        (JaJp, SettingsGroupDiagnostics) => "ハードウェア診断・競合ガード",

        (ZhCn, SettingsGroupAbout) => "关于 Aura Studio",
        (EnUs, SettingsGroupAbout) => "About Aura Studio",
        (ZhTw, SettingsGroupAbout) => "關於 Aura Studio",
        (JaJp, SettingsGroupAbout) => "Aura Studio について",

        (ZhCn, LabelAppTheme) => "外观主题",
        (EnUs, LabelAppTheme) => "Appearance",
        (ZhTw, LabelAppTheme) => "外觀主題",
        (JaJp, LabelAppTheme) => "外観テーマ",

        (ZhCn, ThemeSystem) => "跟随系统",
        (EnUs, ThemeSystem) => "System",
        (ZhTw, ThemeSystem) => "跟隨系統",
        (JaJp, ThemeSystem) => "システム",

        (ZhCn, ThemeDark) => "深色",
        (EnUs, ThemeDark) => "Dark",
        (ZhTw, ThemeDark) => "深色",
        (JaJp, ThemeDark) => "ダーク",

        (ZhCn, ThemeLight) => "浅色",
        (EnUs, ThemeLight) => "Light",
        (ZhTw, ThemeLight) => "淺色",
        (JaJp, ThemeLight) => "ライト",

        (ZhCn, LabelLanguage) => "界面语言",
        (EnUs, LabelLanguage) => "Language",
        (ZhTw, LabelLanguage) => "介面語言",
        (JaJp, LabelLanguage) => "表示言語",

        (ZhCn, LabelCloseBehavior) => "点击关闭按钮时",
        (EnUs, LabelCloseBehavior) => "On Window Close",
        (ZhTw, LabelCloseBehavior) => "點擊關閉按鈕時",
        (JaJp, LabelCloseBehavior) => "ウィンドウを閉じる時",

        (ZhCn, CloseHideToTray) => "隐藏到托盘",
        (EnUs, CloseHideToTray) => "Hide to Tray",
        (ZhTw, CloseHideToTray) => "隱藏至系統列",
        (JaJp, CloseHideToTray) => "トレイに格納",

        (ZhCn, CloseQuitApp) => "直接退出",
        (EnUs, CloseQuitApp) => "Quit App",
        (ZhTw, CloseQuitApp) => "直接結束",
        (JaJp, CloseQuitApp) => "アプリを終了",

        (ZhCn, SwitchAutostart) => "开机静默启动到系统托盘",
        (EnUs, SwitchAutostart) => "Launch minimized to tray at startup",
        (ZhTw, SwitchAutostart) => "開機靜默啟動至系統列",
        (JaJp, SwitchAutostart) => "起動時にトレイへ最小化常駐",

        (ZhCn, LabelGlobalHotkey) => "全局灯光快捷键",
        (EnUs, LabelGlobalHotkey) => "Global Lights Shortcut",
        (ZhTw, LabelGlobalHotkey) => "全域燈光快捷鍵",
        (JaJp, LabelGlobalHotkey) => "グローバル点灯切替キー",

        (ZhCn, HintGlobalHotkey) => "点击右侧按键自定义组合键，在游戏或任意窗口内一键开关灯光",
        (EnUs, HintGlobalHotkey) => "Click the key badge to customize; toggles all lights from any app or game",
        (ZhTw, HintGlobalHotkey) => "點擊右側按鍵自訂組合鍵，在遊戲或任意視窗內一鍵開關燈光",
        (JaJp, HintGlobalHotkey) => "右のキー表示をクリックして変更可能。ゲームや他アプリ上からも点灯切替",

        (ZhCn, HotkeyRecordingPrompt) => "请按下组合键...",
        (EnUs, HotkeyRecordingPrompt) => "Press shortcut...",
        (ZhTw, HotkeyRecordingPrompt) => "請按下組合鍵...",
        (JaJp, HotkeyRecordingPrompt) => "キーを押してください...",

        (ZhCn, HotkeyRecordingHint) => "按下目标组合键保存 · Esc 取消 · Backspace 禁用",
        (EnUs, HotkeyRecordingHint) => "Press a key combo to save · Esc to cancel · Backspace to disable",
        (ZhTw, HotkeyRecordingHint) => "按下目標組合鍵儲存 · Esc 取消 · Backspace 停用",
        (JaJp, HotkeyRecordingHint) => "組み合わせキーで保存 · Esc で取消 · Backspace で無効化",

        (ZhCn, HotkeyDisabledLabel) => "未启用",
        (EnUs, HotkeyDisabledLabel) => "Disabled",
        (ZhTw, HotkeyDisabledLabel) => "未啟用",
        (JaJp, HotkeyDisabledLabel) => "無効",

        (ZhCn, HotkeyConflictHint) => "该快捷键已被其他程序占用，请点击重新录制",
        (EnUs, HotkeyConflictHint) => "Already taken by another app — click to record a different shortcut",
        (ZhTw, HotkeyConflictHint) => "該快捷鍵已被其他程式佔用，請點擊重新錄製",
        (JaJp, HotkeyConflictHint) => "他アプリで使用中です。クリックして別のキーを登録してください",

        (ZhCn, HotkeyNeedsModifierToast) => "请配合 Ctrl / Alt / Shift / Win 修饰键，或使用 F1–F12 功能键",
        (EnUs, HotkeyNeedsModifierToast) => "Combine with Ctrl, Alt, Shift, or Win — or use an F1–F12 function key",
        (ZhTw, HotkeyNeedsModifierToast) => "請搭配 Ctrl / Alt / Shift / Win 修飾鍵，或使用 F1–F12 功能鍵",
        (JaJp, HotkeyNeedsModifierToast) => "Ctrl / Alt / Shift / Win と組み合わせるか、F1–F12 を指定してください",

        (ZhCn, ToastHotkeyUpdated) => "全局灯光快捷键已更新并即时生效",
        (EnUs, ToastHotkeyUpdated) => "Global lighting shortcut updated",
        (ZhTw, ToastHotkeyUpdated) => "全域燈光快捷鍵已更新並即時生效",
        (JaJp, ToastHotkeyUpdated) => "グローバル点灯ショートカットを更新しました",

        (ZhCn, ToastHotkeyDisabled) => "已禁用全局灯光快捷键",
        (EnUs, ToastHotkeyDisabled) => "Global lighting shortcut disabled",
        (ZhTw, ToastHotkeyDisabled) => "已停用全域燈光快捷鍵",
        (JaJp, ToastHotkeyDisabled) => "グローバル点灯ショートカットを無効にしました",

        (ZhCn, ToastHotkeyConflict) => "该快捷键已被其他程序占用，未能注册",
        (EnUs, ToastHotkeyConflict) => "Shortcut is already held by another application",
        (ZhTw, ToastHotkeyConflict) => "該快捷鍵已被其他程式佔用，無法註冊",
        (JaJp, ToastHotkeyConflict) => "このショートカットは他アプリで使用中のため登録できません",

        (ZhCn, BtnClearHotkey) => "禁用",
        (EnUs, BtnClearHotkey) => "Disable",
        (ZhTw, BtnClearHotkey) => "停用",
        (JaJp, BtnClearHotkey) => "無効化",

        (ZhCn, BtnResetHotkey) => "默认",
        (EnUs, BtnResetHotkey) => "Default",
        (ZhTw, BtnResetHotkey) => "預設",
        (JaJp, BtnResetHotkey) => "既定",

        (ZhCn, TooltipClickToEditHotkey) => "点击录制新的全局快捷键",
        (EnUs, TooltipClickToEditHotkey) => "Click to record a new global shortcut",
        (ZhTw, TooltipClickToEditHotkey) => "點擊錄製新的全域快捷鍵",
        (JaJp, TooltipClickToEditHotkey) => "クリックして新しいショートカットを登録",

        (ZhCn, SwitchGammaCorrection) => "Gamma 2.2 感知色彩校正",
        (EnUs, SwitchGammaCorrection) => "Perceptual Gamma 2.2 Correction",
        (ZhTw, SwitchGammaCorrection) => "Gamma 2.2 感知色彩校正",
        (JaJp, SwitchGammaCorrection) => "ガンマ 2.2 知覚色補正",

        (ZhCn, DescGammaCorrection) => {
            "开启：按人眼视觉对物理灯珠做 Gamma 2.2 校正，颜色更饱满深邃且低亮度不泛白（推荐）。关闭：直接输出原始线性 RGB，低亮度下灯珠会明显偏亮泛白。"
        }
        (EnUs, DescGammaCorrection) => {
            "ON: Applies perceptual Gamma 2.2 to physical LEDs for rich, screen-accurate colors without washed-out low brightness (recommended). OFF: Sends raw linear RGB, making dim colors look noticeably brighter and paler."
        }
        (ZhTw, DescGammaCorrection) => {
            "開啟：按人眼視覺對實體燈珠套用 Gamma 2.2 校正，色彩更飽滿深邃且低亮度不泛白（推薦）。關閉：直接輸出原始線性 RGB，低亮度下燈珠會明顯偏亮泛白。"
        }
        (JaJp, DescGammaCorrection) => {
            "オン：物理 LED に Gamma 2.2 補正を適用し、低輝度でも白飛びしない深みのある発色にします（推奨）。オフ：リニア RGB をそのまま出力するため、暗めの色が明るく白っぽくなります。"
        }

        (ZhCn, SwitchDemoMode) => "虚拟演示模式",
        (EnUs, SwitchDemoMode) => "Virtual Demo Mode",
        (ZhTw, SwitchDemoMode) => "虛擬展示模式",
        (JaJp, SwitchDemoMode) => "バーチャルデモモード",

        (ZhCn, DescDemoMode) => {
            "开启：挂载内置虚拟主机（含风扇、灯带、水冷与显卡），未接硬件或离线时也能体验全部灯效与 3D 机箱。关闭：直接控制您本机的真实 RGB 硬件设备。"
        }
        (EnUs, DescDemoMode) => {
            "ON: Simulates a complete virtual PC (fans, strip, AIO & GPU) so you can try every effect and the 3D chassis without physical hardware. OFF: Connects directly to your real PC lighting hardware."
        }
        (ZhTw, DescDemoMode) => {
            "開啟：掛載內建虛擬主機（含風扇、燈條、水冷與顯示卡），未接硬體也能體驗全部燈效與 3D 機殼。關閉：直接控制本機真實 RGB 硬體裝置。"
        }
        (JaJp, DescDemoMode) => {
            "オン：仮想 PC（ファン・ストリップ・水冷・GPU）を表示し、実機無しでも全エフェクトと 3D 筐体を試せます。オフ：接続済みの実機 RGB ハードウェアを直接制御します。"
        }

        (ZhCn, SwitchPawnIo) => "PawnIO 硬件传感器支持（可选）",
        (EnUs, SwitchPawnIo) => "PawnIO Hardware Sensors (Optional)",
        (ZhTw, SwitchPawnIo) => "PawnIO 硬體感測器支援（選用）",
        (JaJp, SwitchPawnIo) => "PawnIO ハードウェアセンサー（任意）",

        (ZhCn, DescPawnIo) => {
            "关闭（默认）：纯用户态运行，不加载任何驱动，100% 兼容反作弊。开启：自动下载并安装官方签名 PawnIO 驱动与模块，直接读取 CPU 温度与主板/机箱风扇转速，无需常驻 HWiNFO64，随时可一键卸载。"
        }
        (EnUs, DescPawnIo) => {
            "OFF (default): 100% user-mode and anti-cheat safe with zero driver contact. ON: Automatically downloads and installs the official signed PawnIO driver and modules to read CPU temperature and motherboard/case fan RPM directly without HWiNFO64, with 1-click uninstall anytime."
        }
        (ZhTw, DescPawnIo) => {
            "關閉（預設）：純使用者態運作，不載入任何驅動，100% 相容反作弊。開啟：自動下載並安裝官方簽章 PawnIO 驅動與模組，直接讀取 CPU 溫度與主機板/機殼風扇轉速，無需常駐 HWiNFO64，隨時可一鍵解除安裝。"
        }
        (JaJp, DescPawnIo) => {
            "オフ（既定）：完全ユーザーモードで動作し、ドライバには一切触れずアンチチート安全です。オン：公式署名済み PawnIO ドライバとモジュールを自動ダウンロード・導入し、HWiNFO64 無しで CPU 温度とマザーボード／ケースファン RPM を直接取得します（いつでも 1 クリック削除可能）。"
        }

        (ZhCn, PawnIoStatusDisabled) => "已关闭 · 纯用户态",
        (EnUs, PawnIoStatusDisabled) => "Disabled · User-Mode",
        (ZhTw, PawnIoStatusDisabled) => "已關閉 · 純使用者態",
        (JaJp, PawnIoStatusDisabled) => "オフ · ユーザーモード",

        (ZhCn, PawnIoStatusConnected) => "已连接",
        (EnUs, PawnIoStatusConnected) => "Connected",
        (ZhTw, PawnIoStatusConnected) => "已連線",
        (JaJp, PawnIoStatusConnected) => "接続済み",

        (ZhCn, PawnIoStatusDriverMissing) => "未安装驱动",
        (EnUs, PawnIoStatusDriverMissing) => "Driver Not Installed",
        (ZhTw, PawnIoStatusDriverMissing) => "未安裝驅動",
        (JaJp, PawnIoStatusDriverMissing) => "ドライバ未導入",

        (ZhCn, PawnIoStatusModulesMissing) => "缺少签名模块",
        (EnUs, PawnIoStatusModulesMissing) => "Modules Missing",
        (ZhTw, PawnIoStatusModulesMissing) => "缺少簽章模組",
        (JaJp, PawnIoStatusModulesMissing) => "モジュール不足",

        (ZhCn, PawnIoStatusError) => "连接异常",
        (EnUs, PawnIoStatusError) => "Connection Error",
        (ZhTw, PawnIoStatusError) => "連線異常",
        (JaJp, PawnIoStatusError) => "接続エラー",

        (ZhCn, PawnIoStageDownloadingDriver) => "正在下载 PawnIO 驱动...",
        (EnUs, PawnIoStageDownloadingDriver) => "Downloading PawnIO driver...",
        (ZhTw, PawnIoStageDownloadingDriver) => "正在下載 PawnIO 驅動...",
        (JaJp, PawnIoStageDownloadingDriver) => "PawnIO ドライバをダウンロード中...",

        (ZhCn, PawnIoStageInstallingDriver) => "正在安装驱动（请在 UAC 窗口中允许）...",
        (EnUs, PawnIoStageInstallingDriver) => "Installing driver (approve UAC prompt)...",
        (ZhTw, PawnIoStageInstallingDriver) => "正在安裝驅動（請在 UAC 視窗中允許）...",
        (JaJp, PawnIoStageInstallingDriver) => "ドライバをインストール中（UAC を許可）...",

        (ZhCn, PawnIoStageDownloadingModules) => "正在下载官方签名模块...",
        (EnUs, PawnIoStageDownloadingModules) => "Downloading signed modules...",
        (ZhTw, PawnIoStageDownloadingModules) => "正在下載官方簽章模組...",
        (JaJp, PawnIoStageDownloadingModules) => "署名済みモジュールをダウンロード中...",

        (ZhCn, PawnIoStageUninstalling) => "正在卸载 PawnIO 驱动...",
        (EnUs, PawnIoStageUninstalling) => "Uninstalling PawnIO driver...",
        (ZhTw, PawnIoStageUninstalling) => "正在解除安裝 PawnIO 驅動...",
        (JaJp, PawnIoStageUninstalling) => "PawnIO ドライバを削除中...",

        (ZhCn, BtnInstallPawnIo) => "自动安装 PawnIO",
        (EnUs, BtnInstallPawnIo) => "Auto-Install PawnIO",
        (ZhTw, BtnInstallPawnIo) => "自動安裝 PawnIO",
        (JaJp, BtnInstallPawnIo) => "PawnIO を自動インストール",

        (ZhCn, BtnRetryInstall) => "重试安装",
        (EnUs, BtnRetryInstall) => "Retry Install",
        (ZhTw, BtnRetryInstall) => "重試安裝",
        (JaJp, BtnRetryInstall) => "再試行",

        (ZhCn, BtnUninstallPawnIo) => "卸载驱动",
        (EnUs, BtnUninstallPawnIo) => "Uninstall Driver",
        (ZhTw, BtnUninstallPawnIo) => "解除安裝驅動",
        (JaJp, BtnUninstallPawnIo) => "ドライバ削除",

        (_, DiagVendorProduct) => "USB VID : PID",

        (ZhCn, DiagFirmware) => "控制器固件",
        (EnUs, DiagFirmware) => "Firmware",
        (ZhTw, DiagFirmware) => "控制器韌體",
        (JaJp, DiagFirmware) => "ファームウェア",

        (ZhCn, DiagProtocol) => "通信协议",
        (EnUs, DiagProtocol) => "Protocol",
        (ZhTw, DiagProtocol) => "通訊協定",
        (JaJp, DiagProtocol) => "プロトコル",

        (ZhCn, DiagDevicePath) => "HID 设备路径",
        (EnUs, DiagDevicePath) => "HID Device Path",
        (ZhTw, DiagDevicePath) => "HID 裝置路徑",
        (JaJp, DiagDevicePath) => "HID デバイスパス",

        (ZhCn, DiagChannels) => "硬件通道摘要",
        (EnUs, DiagChannels) => "Hardware Channels",
        (ZhTw, DiagChannels) => "硬體通道摘要",
        (JaJp, DiagChannels) => "物理チャンネル構成",

        (ZhCn, BtnReconnect) => "刷新设备",
        (EnUs, BtnReconnect) => "Refresh",
        (ZhTw, BtnReconnect) => "重新整理",
        (JaJp, BtnReconnect) => "更新",

        (ZhCn, AsusGuardTitle) => "ASUS LightingService 冲突防护",
        (EnUs, AsusGuardTitle) => "ASUS LightingService Conflict Guard",
        (ZhTw, AsusGuardTitle) => "ASUS LightingService 衝突防護",
        (JaJp, AsusGuardTitle) => "ASUS LightingService 競合ガード",

        (ZhCn, AsusGuardClear) => "状态正常 · 未检测到 LightingService 抢占",
        (EnUs, AsusGuardClear) => "All clear · No LightingService conflict detected",
        (ZhTw, AsusGuardClear) => "狀態正常 · 未偵測到 LightingService 搶佔",
        (JaJp, AsusGuardClear) => "正常 · LightingService の競合は検出されませんでした",

        (ZhCn, AsusGuardConflict) => {
            "检测到华硕 LightingService 正在运行，可能抢占 USB 控制器并导致灯光闪烁"
        }
        (EnUs, AsusGuardConflict) => {
            "ASUS LightingService is running and may compete for the ARGB controller, causing flicker"
        }
        (ZhTw, AsusGuardConflict) => {
            "偵測到華碩 LightingService 正在執行，可能搶佔 USB 控制器並導致燈光閃爍"
        }
        (JaJp, AsusGuardConflict) => {
            "ASUS LightingService が稼働中のため ARGB 制御が競合し、ちらつきの原因になります"
        }

        (ZhCn, BtnStopAsus) => "停止 LightingService",
        (EnUs, BtnStopAsus) => "Stop LightingService",
        (ZhTw, BtnStopAsus) => "停止 LightingService",
        (JaJp, BtnStopAsus) => "LightingService を停止",

        (ZhCn, AboutDescription) => {
            "Aura Studio 是一款使用纯 Rust 与 Direct2D 打造的开源 Windows 桌面应用，用于统一控制主板 ARGB 与独立显卡光效，并提供实时散热、风扇转速与 BIOS 调速曲线监控。告别臃肿的厂商套件，轻巧常驻系统托盘，专注流畅、稳定与可玩性。"
        }
        (EnUs, AboutDescription) => {
            "Aura Studio is an open-source Windows desktop app built in pure Rust and Direct2D for unified motherboard ARGB and GPU lighting control alongside real-time thermal, fan RPM, and BIOS curve monitoring. Designed as a clean, lightweight alternative to bloated vendor suites focused on speed, stability, and craft."
        }
        (ZhTw, AboutDescription) => {
            "Aura Studio 是一款以純 Rust 與 Direct2D 打造的開源 Windows 桌面應用，可統一控制主機板 ARGB 與獨立顯示卡光效，並提供即時散熱、風扇轉速與 BIOS 調速曲線監控。告別臃腫的廠商套件，輕巧常駐系統列，專注流暢、穩定與可玩性。"
        }
        (JaJp, AboutDescription) => {
            "Aura Studio は純 Rust と Direct2D で構築されたオープンソースの Windows デスクトップアプリです。マザーボード ARGB と GPU ライティングの一括制御に加え、リアルタイムな温度・ファン回転数・BIOS カーブ監視に対応。肥大化した純正ソフトに代わる、軽快で安定した環境を目指しています。"
        }

        (ZhCn, AboutPageSubtitle) => "项目概览、核心特性、硬件兼容矩阵与开源社区",
        (EnUs, AboutPageSubtitle) => {
            "Project overview, core capabilities, hardware compatibility, and open-source community"
        }
        (ZhTw, AboutPageSubtitle) => "專案概覽、核心特性、硬體相容矩陣與開源社群",
        (JaJp, AboutPageSubtitle) => {
            "プロジェクト概要、主要機能、対応ハードウェア、オープンソースコミュニティ"
        }

        (ZhCn, AboutVersion) => "版本",
        (EnUs, AboutVersion) => "Version",
        (ZhTw, AboutVersion) => "版本",
        (JaJp, AboutVersion) => "バージョン",

        (ZhCn, AboutTagline) => "轻量原生 Windows ARGB 光效与硬件监控控制台",
        (EnUs, AboutTagline) => "Lightweight native Windows ARGB lighting & telemetry console",
        (ZhTw, AboutTagline) => "輕量原生 Windows ARGB 光效與硬體監控控制台",
        (JaJp, AboutTagline) => "軽量ネイティブ Windows ARGB ライティング＆ハードウェア監視コンソール",

        (ZhCn, AboutOpenSourceBadge) => "开源项目",
        (EnUs, AboutOpenSourceBadge) => "Open Source",
        (ZhTw, AboutOpenSourceBadge) => "開源專案",
        (JaJp, AboutOpenSourceBadge) => "オープンソース",

        (ZhCn, AboutBadgeMitLicense) => "MIT 开源协议",
        (EnUs, AboutBadgeMitLicense) => "MIT License",
        (ZhTw, AboutBadgeMitLicense) => "MIT 開源授權",
        (JaJp, AboutBadgeMitLicense) => "MIT ライセンス",

        (ZhCn, AboutBtnGitHub) => "GitHub 仓库",
        (EnUs, AboutBtnGitHub) => "GitHub Repo",
        (ZhTw, AboutBtnGitHub) => "GitHub 倉庫",
        (JaJp, AboutBtnGitHub) => "GitHub リポジトリ",

        (ZhCn, AboutBtnReleases) => "发行版本",
        (EnUs, AboutBtnReleases) => "Releases",
        (ZhTw, AboutBtnReleases) => "發行版本",
        (JaJp, AboutBtnReleases) => "リリース",

        (ZhCn, AboutBtnIssues) => "问题反馈",
        (EnUs, AboutBtnIssues) => "Report Issue",
        (ZhTw, AboutBtnIssues) => "問題回報",
        (JaJp, AboutBtnIssues) => "不具合報告",

        (ZhCn, AboutBtnCopyUrl) => "复制链接",
        (EnUs, AboutBtnCopyUrl) => "Copy URL",
        (ZhTw, AboutBtnCopyUrl) => "複製連結",
        (JaJp, AboutBtnCopyUrl) => "URL をコピー",

        (ZhCn, AboutLabelAuthor) => "作者",
        (EnUs, AboutLabelAuthor) => "Author",
        (ZhTw, AboutLabelAuthor) => "作者",
        (JaJp, AboutLabelAuthor) => "作者",

        (ZhCn, AboutLabelRepository) => "仓库地址",
        (EnUs, AboutLabelRepository) => "Repository",
        (ZhTw, AboutLabelRepository) => "倉庫位址",
        (JaJp, AboutLabelRepository) => "リポジトリ",

        (ZhCn, AboutLabelLicense) => "开源协议",
        (EnUs, AboutLabelLicense) => "License",
        (ZhTw, AboutLabelLicense) => "開源授權",
        (JaJp, AboutLabelLicense) => "ライセンス",

        (ZhCn, AboutLabelRuntime) => "技术栈",
        (EnUs, AboutLabelRuntime) => "Runtime",
        (ZhTw, AboutLabelRuntime) => "技術堆疊",
        (JaJp, AboutLabelRuntime) => "ランタイム",

        (ZhCn, AboutLabelTelemetry) => "安全架构",
        (EnUs, AboutLabelTelemetry) => "Architecture",
        (ZhTw, AboutLabelTelemetry) => "安全架構",
        (JaJp, AboutLabelTelemetry) => "アーキテクチャ",

        (ZhCn, AboutLabelConfigPath) => "配置文件",
        (EnUs, AboutLabelConfigPath) => "Config Path",
        (ZhTw, AboutLabelConfigPath) => "設定檔路徑",
        (JaJp, AboutLabelConfigPath) => "設定ファイル",

        (ZhCn, AboutArchUserMode) => "纯用户态运行（零内核驱动）",
        (EnUs, AboutArchUserMode) => "Pure User-Mode (Zero Kernel Drivers)",
        (ZhTw, AboutArchUserMode) => "純使用者態運作（零核心驅動）",
        (JaJp, AboutArchUserMode) => "完全ユーザーモード（カーネルドライバ不使用）",

        (ZhCn, AboutArchPawnIo) => "已启用 PawnIO 硬件遥测（官方签名驱动）",
        (EnUs, AboutArchPawnIo) => "PawnIO Active (Signed Telemetry)",
        (ZhTw, AboutArchPawnIo) => "已啟用 PawnIO 硬體遙測（官方簽章驅動）",
        (JaJp, AboutArchPawnIo) => "PawnIO 有効（署名済み計測）",

        (ZhCn, AboutSectionCapabilities) => "核心能力与工程设计",
        (EnUs, AboutSectionCapabilities) => "Core Capabilities",
        (ZhTw, AboutSectionCapabilities) => "核心能力與工程設計",
        (JaJp, AboutSectionCapabilities) => "主要機能とアーキテクチャ",

        (ZhCn, AboutHighlightEngineTitle) => "纯 Rust + Direct2D 原生引擎",
        (EnUs, AboutHighlightEngineTitle) => "Native Rust + Direct2D Engine",
        (ZhTw, AboutHighlightEngineTitle) => "純 Rust + Direct2D 原生引擎",
        (JaJp, AboutHighlightEngineTitle) => "純 Rust + Direct2D ネイティブ",

        (ZhCn, AboutHighlightEngineBody) => {
            "纯 Rust + Direct2D 原生编译单文件架构，无 Electron / WebView2 浏览器内核常驻，开窗迅捷流畅，隐藏至托盘时自动暂停界面重绘。"
        }
        (EnUs, AboutHighlightEngineBody) => {
            "Compiled native Rust + Direct2D single-file binary with no Electron or WebView2 runtime overhead; opens instantly and pauses UI redraws when minimized to tray."
        }
        (ZhTw, AboutHighlightEngineBody) => {
            "純 Rust + Direct2D 原生編譯單一執行檔架構，無 Electron / WebView2 瀏覽器核心常駐，開啟迅捷流暢，縮小至系統列時自動暫停介面重繪。"
        }
        (JaJp, AboutHighlightEngineBody) => {
            "Electron や WebView2 を含まない純 Rust + Direct2D の単一バイナリ設計。軽快に起動し、トレイ格納時は UI 描画を自動停止します。"
        }

        (ZhCn, AboutHighlightSyncTitle) => "主板风扇与显卡 30 FPS 统一同步",
        (EnUs, AboutHighlightSyncTitle) => "30 FPS Fan & GPU Sync",
        (ZhTw, AboutHighlightSyncTitle) => "主機板風扇與顯示卡 30 FPS 統一同步",
        (JaJp, AboutHighlightSyncTitle) => "30 FPS ファン＆GPU 統合同期",

        (ZhCn, AboutHighlightSyncBody) => {
            "统一 30 FPS 时钟协调主板 ARGB 风扇与 RTX 显卡光效，内置 128 套精选预设（涵盖全机与显卡专属）及 Gamma 2.2 感知校色。"
        }
        (EnUs, AboutHighlightSyncBody) => {
            "Single 30 FPS clock coordinating motherboard ARGB fans and RTX GPU zones with 128 curated presets (whole-rig & GPU-exclusive) and Gamma 2.2 color accuracy."
        }
        (ZhTw, AboutHighlightSyncBody) => {
            "統一 30 FPS 時鐘協調主機板 ARGB 風扇與 RTX 顯示卡光效，內建 128 套精選預設（涵蓋全機與顯示卡專屬）及 Gamma 2.2 感知校色。"
        }
        (JaJp, AboutHighlightSyncBody) => {
            "単一 30 FPS クロックでマザーボード ARGB ファンと RTX GPU を同期。全機・GPU 専用を含む 128 種のプリセットと Gamma 2.2 補正を搭載。"
        }

        (ZhCn, AboutHighlight3dTitle) => "交互式 3D 旋转机箱预览",
        (EnUs, AboutHighlight3dTitle) => "Interactive 3D Orbit Chassis",
        (ZhTw, AboutHighlight3dTitle) => "互動式 3D 旋轉機殼預覽",
        (JaJp, AboutHighlight3dTitle) => "インタラクティブ 3D オービット筐体",

        (ZhCn, AboutHighlight3dBody) => {
            "纯 Direct2D 360° 轨道机箱自动适配雪白海景房（浅色）与曜石黑（深色）主题，支持点击选区调光与试看沙盒预览。"
        }
        (EnUs, AboutHighlight3dBody) => {
            "Native Direct2D 360° orbit chassis adapting between Snow-White Light and Obsidian Dark themes with click-to-select zones and Preview-Only Sandbox."
        }
        (ZhTw, AboutHighlight3dBody) => {
            "純 Direct2D 360° 軌道機殼自動適配雪白海景房（淺色）與曜石黑（深色）主題，支援點擊選區調光與試看沙盒預覽。"
        }
        (JaJp, AboutHighlight3dBody) => {
            "Direct2D 製 360° オービット筐体がライト（雪白）／ダーク（黒曜）テーマに自動適応。パーツ選択や試作プレビューに対応します。"
        }

        (ZhCn, AboutHighlightPresetsTitle) => "128 套精选预设与 14 种动效",
        (EnUs, AboutHighlightPresetsTitle) => "128 Curated Presets & 14 Effects",
        (ZhTw, AboutHighlightPresetsTitle) => "128 套精選預設與 14 種動效",
        (JaJp, AboutHighlightPresetsTitle) => "128 種のプリセット＆14 エフェクト",

        (ZhCn, AboutHighlightPresetsBody) => {
            "涵盖 78 套全机 / 双区撞色主题与 50 套显卡专属光效，覆盖 14 种工作室级动效、温控光谱、声波律动与一键还原默认。"
        }
        (EnUs, AboutHighlightPresetsBody) => {
            "78 whole-rig & dual-zone scenes plus 50 GPU-exclusive themes across 14 studio effects, including thermal sync, audio reactive, and 1-click reset."
        }
        (ZhTw, AboutHighlightPresetsBody) => {
            "涵蓋 78 套全機 / 雙區撞色主題與 50 套顯示卡專屬光效，覆蓋 14 種工作室級動效、溫控光譜、聲波律動與一鍵還原預設。"
        }
        (JaJp, AboutHighlightPresetsBody) => {
            "全機・デュアル配色 78 種と GPU 専用 50 種を収録。温度連動・音声反応を含む 14 種のエフェクトとワンクリック復元を備えます。"
        }

        (ZhCn, AboutHighlightCurvesTitle) => "只读 BIOS Q-Fan 曲线与遥测",
        (EnUs, AboutHighlightCurvesTitle) => "Read-Only BIOS Curves & Telemetry",
        (ZhTw, AboutHighlightCurvesTitle) => "唯讀 BIOS Q-Fan 曲線與遙測",
        (JaJp, AboutHighlightCurvesTitle) => "読取専用 BIOS 曲線＆リアルタイム計測",

        (ZhCn, AboutHighlightCurvesBody) => {
            "实时监控显卡温度、功耗与风扇转速，严格以只读方式解析 ASUS BIOS Q-Fan 与 Nuvoton 10 点调速曲线，不改动任何主板固件。"
        }
        (EnUs, AboutHighlightCurvesBody) => {
            "Tracks live GPU thermals, power, and fan RPMs while strictly read-only parsing ASUS BIOS Q-Fan and Nuvoton 10-point curves without touching firmware."
        }
        (ZhTw, AboutHighlightCurvesBody) => {
            "即時監控顯示卡溫度、功耗與風扇轉速，嚴格以唯讀方式解析 ASUS BIOS Q-Fan 與 Nuvoton 10 點調速曲線，不更動任何主機板韌體。"
        }
        (JaJp, AboutHighlightCurvesBody) => {
            "GPU 温度・電力・ファン回転数を監視し、ASUS BIOS Q-Fan や Nuvoton 10 点カーブをファームウェア非改変の読み取り専用で表示します。"
        }

        (ZhCn, AboutHighlightSafeTitle) => "默认纯用户态 · 反作弊友好",
        (EnUs, AboutHighlightSafeTitle) => "Pure User-Mode & Anti-Cheat Friendly",
        (ZhTw, AboutHighlightSafeTitle) => "預設純使用者態 · 反作弊友善",
        (JaJp, AboutHighlightSafeTitle) => "完全ユーザーモード・アンチチート安全",

        (ZhCn, AboutHighlightSafeBody) => {
            "默认不加载任何内核驱动，兼容主流竞技游戏反作弊；按需一键启用官方签名 PawnIO 即可直读 CPU 温度与主板风扇转速。"
        }
        (EnUs, AboutHighlightSafeBody) => {
            "Zero kernel drivers loaded by default for full anti-cheat peace of mind; optionally enable signed PawnIO anytime for direct CPU temp and fan RPM."
        }
        (ZhTw, AboutHighlightSafeBody) => {
            "預設不載入任何核心驅動，相容主流競技遊戲反作弊；按需一鍵啟用官方簽章 PawnIO 即可直讀 CPU 溫度與主機板風扇轉速。"
        }
        (JaJp, AboutHighlightSafeBody) => {
            "既定ではカーネルドライバを一切読み込まずアンチチートに安全。必要に応じて署名済み PawnIO を有効化し CPU 温度や回転数を取得できます。"
        }

        (ZhCn, AboutSectionCompatibility) => "硬件与平台兼容矩阵",
        (EnUs, AboutSectionCompatibility) => "Hardware & Platform Compatibility",
        (ZhTw, AboutSectionCompatibility) => "硬體與平台相容矩陣",
        (JaJp, AboutSectionCompatibility) => "対応ハードウェア＆プラットフォーム",

        (ZhCn, AboutCompatMbLabel) => "主板 ARGB 控光",
        (EnUs, AboutCompatMbLabel) => "Motherboard ARGB",
        (ZhTw, AboutCompatMbLabel) => "主機板 ARGB 控光",
        (JaJp, AboutCompatMbLabel) => "マザーボード ARGB",

        (ZhCn, AboutCompatMbValue) => {
            "ASUS Aura USB 0xEC（Gen1–Gen5）与传统协议 · Win32 原生 HID 多通道直驱与独立灯珠校准"
        }
        (EnUs, AboutCompatMbValue) => {
            "ASUS Aura USB 0xEC (Gen1–Gen5) & Legacy · Direct Win32 HID multi-channel control with per-zone LED calibration"
        }
        (ZhTw, AboutCompatMbValue) => {
            "ASUS Aura USB 0xEC（Gen1–Gen5）與傳統協定 · Win32 原生 HID 多通道直驅與獨立燈珠校準"
        }
        (JaJp, AboutCompatMbValue) => {
            "ASUS Aura USB 0xEC（Gen1–Gen5）＆レガシー · Win32 ネイティブ HID 多チャンネル制御＆LED 数校正"
        }

        (ZhCn, AboutCompatGpuLabel) => "显卡 RGB 与遥测",
        (EnUs, AboutCompatGpuLabel) => "GPU RGB & Telemetry",
        (ZhTw, AboutCompatGpuLabel) => "顯示卡 RGB 與遙測",
        (JaJp, AboutCompatGpuLabel) => "GPU RGB＆テレメトリ",

        (ZhCn, AboutCompatGpuValue) => {
            "Gainward 耕升 / GALAX 影驰 / Palit 同德 RTX NVAPI I2C 控光 · NVIDIA NVML、DXGI 与 AMD ADL2 实时遥测"
        }
        (EnUs, AboutCompatGpuValue) => {
            "Gainward / GALAX / Palit RTX NVAPI I2C lighting · NVIDIA NVML, DXGI & AMD ADL2 live thermal/fan telemetry"
        }
        (ZhTw, AboutCompatGpuValue) => {
            "Gainward 耕升 / GALAX 影馳 / Palit 同德 RTX NVAPI I2C 控光 · NVIDIA NVML、DXGI 與 AMD ADL2 即時遙測"
        }
        (JaJp, AboutCompatGpuValue) => {
            "Gainward / GALAX / Palit RTX NVAPI I2C 制御 · NVIDIA NVML・DXGI・AMD ADL2 リアルタイム計測"
        }

        (ZhCn, AboutCompatFanLabel) => "风扇转速与 BIOS 曲线",
        (EnUs, AboutCompatFanLabel) => "Fan Speeds & BIOS Curves",
        (ZhTw, AboutCompatFanLabel) => "風扇轉速與 BIOS 曲線",
        (JaJp, AboutCompatFanLabel) => "ファン回転数＆BIOS 曲線",

        (ZhCn, AboutCompatFanValue) => {
            "ASUS WMI Q-Fan 只读曲线 · 可选 PawnIO（Nuvoton SuperIO 10 点 SmartFan IV）· HWiNFO64 SM2 共享内存"
        }
        (EnUs, AboutCompatFanValue) => {
            "ASUS WMI Q-Fan read-only profiles · Opt-In Nuvoton SuperIO 10-Point SmartFan IV via PawnIO · HWiNFO64 SM2"
        }
        (ZhTw, AboutCompatFanValue) => {
            "ASUS WMI Q-Fan 唯讀曲線 · 選用 PawnIO（Nuvoton SuperIO 10 點 SmartFan IV）· HWiNFO64 SM2 共享記憶體"
        }
        (JaJp, AboutCompatFanValue) => {
            "ASUS WMI Q-Fan 読取専用 · 任意 PawnIO（Nuvoton SuperIO 10 点 SmartFan IV）· HWiNFO64 SM2 共有メモリ"
        }

        (ZhCn, AboutCompatSysLabel) => "音频联动与系统平台",
        (EnUs, AboutCompatSysLabel) => "Audio & System",
        (ZhTw, AboutCompatSysLabel) => "音訊聯動與系統平台",
        (JaJp, AboutCompatSysLabel) => "音声連動＆システム環境",

        (ZhCn, AboutCompatSysValue) => {
            "Windows 10 / 11 x64 原生支持 · WASAPI Loopback 系统内录声波律动 · 自适应浅色 / 深色与 4 种语言"
        }
        (EnUs, AboutCompatSysValue) => {
            "Windows 10 / 11 x64 native · WASAPI Loopback audio reactivity · Adaptive Light/Dark & 4 UI locales"
        }
        (ZhTw, AboutCompatSysValue) => {
            "Windows 10 / 11 x64 原生支援 · WASAPI Loopback 系統內錄聲波律動 · 自適應淺色 / 深色與 4 種語言"
        }
        (JaJp, AboutCompatSysValue) => {
            "Windows 10 / 11 x64 ネイティブ · WASAPI ループバック音声反応 · ライト／ダーク切替＆4 言語対応"
        }

        (ZhCn, AboutSectionProject) => "项目与维护者信息",
        (EnUs, AboutSectionProject) => "Project & Maintainer Details",
        (ZhTw, AboutSectionProject) => "專案與維護者資訊",
        (JaJp, AboutSectionProject) => "プロジェクト＆メンテナー情報",

        (ZhCn, AboutSectionTips) => "快捷键与实用技巧",
        (EnUs, AboutSectionTips) => "Shortcuts & Quick Tips",
        (ZhTw, AboutSectionTips) => "快捷鍵與實用技巧",
        (JaJp, AboutSectionTips) => "ショートカット＆活用ヒント",

        (ZhCn, AboutTipHotkeyTitle) => "全局灯光快捷键",
        (EnUs, AboutTipHotkeyTitle) => "Global Lighting Toggle",
        (ZhTw, AboutTipHotkeyTitle) => "全域燈光快捷鍵",
        (JaJp, AboutTipHotkeyTitle) => "グローバル点灯ショートカット",

        (ZhCn, AboutTipHotkeyBody) => {
            "在全屏游戏或任意窗口内按下全局快捷键，即可一键开关整机 ARGB 与显卡灯光（可在「应用设置」中自定义或禁用）。"
        }
        (EnUs, AboutTipHotkeyBody) => {
            "Press your global shortcut from any full-screen game or app to toggle all chassis and GPU lighting instantly (customizable in Settings)."
        }
        (ZhTw, AboutTipHotkeyBody) => {
            "在全螢幕遊戲或任意視窗內按下全域快捷鍵，即可一鍵開關整機 ARGB 與顯示卡燈光（可在「應用程式設定」中自訂或停用）。"
        }
        (JaJp, AboutTipHotkeyBody) => {
            "フルスクリーンゲームや他アプリ上でもグローバルショートカットで筐体と GPU のライトを一括切替できます（設定で自由に変更可能）。"
        }

        (ZhCn, AboutTipOrbitTitle) => "3D 机箱 360° 拖拽与点击选区",
        (EnUs, AboutTipOrbitTitle) => "3D Orbit & Click-to-Select",
        (ZhTw, AboutTipOrbitTitle) => "3D 機殼 360° 拖曳與點擊選區",
        (JaJp, AboutTipOrbitTitle) => "3D 筐体 360° 回転＆クリック選択",

        (ZhCn, AboutTipOrbitBody) => {
            "拖拽 3D 机箱 360° 环视不同角度的光效折射，单击风扇或显卡配件即可直接切入该区域独立调光。"
        }
        (EnUs, AboutTipOrbitBody) => {
            "Drag anywhere on the 3D chassis to orbit 360° and click any fan or GPU component to jump straight into tuning its zone."
        }
        (ZhTw, AboutTipOrbitBody) => {
            "拖曳 3D 機殼 360° 環視不同角度的光效折射，單擊風扇或顯示卡配件即可直接切入該區域獨立調光。"
        }
        (JaJp, AboutTipOrbitBody) => {
            "3D ケースをドラッグして 360° 回転。ファンや GPU をクリックすると対象ゾーンの調光へすぐ移動できます。"
        }

        (ZhCn, AboutTipSandboxTitle) => "试看预览沙盒与一键还原默认",
        (EnUs, AboutTipSandboxTitle) => "Preview Sandbox & 1-Click Reset",
        (ZhTw, AboutTipSandboxTitle) => "試看預覽沙盒與一鍵還原預設",
        (JaJp, AboutTipSandboxTitle) => "プレビュー試作＆ワンクリック復元",

        (ZhCn, AboutTipSandboxBody) => {
            "开启「仅试看预览」先在 3D 机箱中反复试色再写入硬件；随时点击「还原默认」即可恢复当前预设原厂配色。"
        }
        (EnUs, AboutTipSandboxBody) => {
            "Toggle Preview Only to iterate in the 3D stage without altering physical LEDs, or click Reset Default anytime to restore preset colors."
        }
        (ZhTw, AboutTipSandboxBody) => {
            "開啟「僅試看預覽」先在 3D 機殼中反覆試色再寫入硬體；隨時點擊「還原預設」即可恢復目前預設原廠配色。"
        }
        (JaJp, AboutTipSandboxBody) => {
            "「プレビュー試作」で実機に影響させず調整でき、「デフォルトに戻す」でいつでもプリセット初期配色へ復元できます。"
        }

        (ZhCn, AboutCommunityTitle) => "开源社区与 MIT 许可",
        (EnUs, AboutCommunityTitle) => "Open-Source Community & MIT License",
        (ZhTw, AboutCommunityTitle) => "開源社群與 MIT 授權",
        (JaJp, AboutCommunityTitle) => "オープンソース＆MIT ライセンス",

        (ZhCn, AboutCommunityBody) => {
            "Aura Studio 基于 MIT 开源协议免费发布。欢迎前往 GitHub 点亮 Star、反馈新硬件适配需求或提交 Pull Request 一起打磨体验。"
        }
        (EnUs, AboutCommunityBody) => {
            "Aura Studio is open-source under the MIT License. Stars, hardware compatibility reports, Issues, and Pull Requests on GitHub are warmly welcomed."
        }
        (ZhTw, AboutCommunityBody) => {
            "Aura Studio 基於 MIT 開源授權免費發佈。歡迎前往 GitHub 點亮 Star、回報新硬體適配需求或提交 Pull Request 一起打磨體驗。"
        }
        (JaJp, AboutCommunityBody) => {
            "Aura Studio は MIT ライセンスのもとで公開されています。GitHub での Star、新ハードウェア要望、Issue、Pull Request を歓迎します。"
        }

        (ZhCn, ToastRepoUrlCopied) => "已复制 GitHub 仓库地址",
        (EnUs, ToastRepoUrlCopied) => "Copied GitHub repository URL",
        (ZhTw, ToastRepoUrlCopied) => "已複製 GitHub 倉庫位址",
        (JaJp, ToastRepoUrlCopied) => "GitHub リポジトリ URL をコピーしました",

        // Common Feedback & Toasts
        (ZhCn, ToastAutostartEnabled) => "已开启开机静默启动到托盘",
        (EnUs, ToastAutostartEnabled) => "Enabled silent startup to tray",
        (ZhTw, ToastAutostartEnabled) => "已開啟開機靜默啟動至系統列",
        (JaJp, ToastAutostartEnabled) => "起動時のトレイ最小化を有効にしました",

        (ZhCn, ToastAutostartDisabled) => "已关闭开机自启",
        (EnUs, ToastAutostartDisabled) => "Disabled launch at startup",
        (ZhTw, ToastAutostartDisabled) => "已關閉開機自啟",
        (JaJp, ToastAutostartDisabled) => "スタートアップ起動を無効にしました",

        (ZhCn, ToastReconnecting) => "正在刷新设备与传感器...",
        (EnUs, ToastReconnecting) => "Refreshing devices & sensors...",
        (ZhTw, ToastReconnecting) => "正在重新整理裝置與感測器...",
        (JaJp, ToastReconnecting) => "デバイスとセンサーを更新中...",

        (ZhCn, ToastRefreshComplete) => "刷新完成",
        (EnUs, ToastRefreshComplete) => "Refresh complete",
        (ZhTw, ToastRefreshComplete) => "重新整理完成",
        (JaJp, ToastRefreshComplete) => "更新完了",

        (ZhCn, ToastRefreshDoneVirtual) => "刷新完成：虚拟演示模式已就绪",
        (EnUs, ToastRefreshDoneVirtual) => "Refresh complete: Virtual demo mode ready",
        (ZhTw, ToastRefreshDoneVirtual) => "重新整理完成：虛擬示範模式已就緒",
        (JaJp, ToastRefreshDoneVirtual) => "更新完了：仮想デモモードが準備完了",

        (ZhCn, ToastRefreshDoneNone) => "刷新完成：未检测到已连接的灯光控制器",
        (EnUs, ToastRefreshDoneNone) => "Refresh complete: No connected lighting controllers found",
        (ZhTw, ToastRefreshDoneNone) => "重新整理完成：未偵測到已連線的燈光控制器",
        (JaJp, ToastRefreshDoneNone) => "更新完了：接続済みのライティングコントローラが見つかりません",

        // 3D Chassis, Sandbox Preview, Tutorial, Motherboard Fans & Clean Devices
        (ZhCn, Preview3dBadge) => "3D 交互机箱",
        (EnUs, Preview3dBadge) => "3D Interactive Case",
        (ZhTw, Preview3dBadge) => "3D 互動機殼",
        (JaJp, Preview3dBadge) => "3D ケース表示",

        (ZhCn, BtnEditLayout) => "编辑机箱布局",
        (EnUs, BtnEditLayout) => "Edit Layout",
        (ZhTw, BtnEditLayout) => "編輯機殼佈局",
        (JaJp, BtnEditLayout) => "配置を編集",

        (ZhCn, BtnDoneLayout) => "完成布局",
        (EnUs, BtnDoneLayout) => "Done Editing",
        (ZhTw, BtnDoneLayout) => "完成佈局",
        (JaJp, BtnDoneLayout) => "編集完了",

        (ZhCn, BtnResetLayout) => "重置布局",
        (EnUs, BtnResetLayout) => "Reset Layout",
        (ZhTw, BtnResetLayout) => "重設佈局",
        (JaJp, BtnResetLayout) => "配置リセット",

        (ZhCn, BtnResetView) => "复位视角",
        (EnUs, BtnResetView) => "Reset View",
        (ZhTw, BtnResetView) => "重設視角",
        (JaJp, BtnResetView) => "視点リセット",

        (ZhCn, BtnAutoOrbit) => "自动旋转",
        (EnUs, BtnAutoOrbit) => "Auto-Orbit",
        (ZhTw, BtnAutoOrbit) => "自動旋轉",
        (JaJp, BtnAutoOrbit) => "自動回転",

        (ZhCn, BtnStopOrbit) => "停止旋转",
        (EnUs, BtnStopOrbit) => "Pause Orbit",
        (ZhTw, BtnStopOrbit) => "停止旋轉",
        (JaJp, BtnStopOrbit) => "回転停止",

        (ZhCn, PreviewClickHint) => "拖拽 360° 旋转视角 · 点击配件直接调光",
        (EnUs, PreviewClickHint) => "Drag to orbit 360° · Click any component to edit lighting",
        (ZhTw, PreviewClickHint) => "拖曳 360° 旋轉視角 · 點擊配件直接調光",
        (JaJp, PreviewClickHint) => "ドラッグで360°回転 · パーツをクリックして調光",

        (ZhCn, PreviewDragHint) => "编辑模式：拖拽配件调整位置 · 拖拽机箱四边/右下角可自由收缩拉伸机箱",
        (EnUs, PreviewDragHint) => "Edit Mode: Drag components to move · Drag chassis edges/corner to shrink or stretch",
        (ZhTw, PreviewDragHint) => "編輯模式：拖曳配件調整位置 · 拖曳機殼四邊/右下角可自由收縮拉伸機殼",
        (JaJp, PreviewDragHint) => "編集モード：パーツを移動・ケース端や右下角をドラッグしてサイズ変更",

        (ZhCn, SizeCompact) => "紧凑机箱",
        (EnUs, SizeCompact) => "Compact",
        (ZhTw, SizeCompact) => "緊湊機殼",
        (JaJp, SizeCompact) => "コンパクト",

        (ZhCn, SizeMidTower) => "标准中塔",
        (EnUs, SizeMidTower) => "Mid-Tower",
        (ZhTw, SizeMidTower) => "標準中塔",
        (JaJp, SizeMidTower) => "ミドルタワー",

        (ZhCn, SizeWide) => "宽体海景房",
        (EnUs, SizeWide) => "Wide Case",
        (ZhTw, SizeWide) => "寬體海景房",
        (JaJp, SizeWide) => "ワイド筐体",

        (ZhCn, SidebarCollapse) => "收起侧边栏",
        (EnUs, SidebarCollapse) => "Collapse Sidebar",
        (ZhTw, SidebarCollapse) => "收合側邊欄",
        (JaJp, SidebarCollapse) => "サイドバーを格納",

        (ZhCn, SidebarExpand) => "展开侧边栏",
        (EnUs, SidebarExpand) => "Expand Sidebar",
        (ZhTw, SidebarExpand) => "展開側邊欄",
        (JaJp, SidebarExpand) => "サイドバーを展開",

        (ZhCn, MountAuto) => "自动排布",
        (EnUs, MountAuto) => "Auto",
        (ZhTw, MountAuto) => "自動排布",
        (JaJp, MountAuto) => "自動",

        (ZhCn, MountRear) => "后置排风",
        (EnUs, MountRear) => "Rear",
        (ZhTw, MountRear) => "後置排風",
        (JaJp, MountRear) => "背面",

        (ZhCn, MountTop) => "顶部冷排",
        (EnUs, MountTop) => "Top",
        (ZhTw, MountTop) => "頂部冷排",
        (JaJp, MountTop) => "上面",

        (ZhCn, MountSide) => "侧面进风",
        (EnUs, MountSide) => "Side",
        (ZhTw, MountSide) => "側面進風",
        (JaJp, MountSide) => "側面",

        (ZhCn, MountBottom) => "底部进风",
        (EnUs, MountBottom) => "Bottom",
        (ZhTw, MountBottom) => "底部進風",
        (JaJp, MountBottom) => "底面",

        (ZhCn, MountFront) => "前面板",
        (EnUs, MountFront) => "Front",
        (ZhTw, MountFront) => "前面板",
        (JaJp, MountFront) => "前面",

        (ZhCn, MountGpuHorizontal) => "显卡横装",
        (EnUs, MountGpuHorizontal) => "Horizontal GPU",
        (ZhTw, MountGpuHorizontal) => "顯示卡橫裝",
        (JaJp, MountGpuHorizontal) => "GPU 横置き",

        (ZhCn, MountGpuVertical) => "显卡竖装",
        (EnUs, MountGpuVertical) => "Vertical GPU",
        (ZhTw, MountGpuVertical) => "顯示卡豎裝",
        (JaJp, MountGpuVertical) => "GPU 縦置き",

        (ZhCn, ModeLiveSync) => "实时同步硬件",
        (EnUs, ModeLiveSync) => "Live Sync",
        (ZhTw, ModeLiveSync) => "即時同步硬體",
        (JaJp, ModeLiveSync) => "即時反映",

        (ZhCn, ModePreviewSandbox) => "仅试看预览",
        (EnUs, ModePreviewSandbox) => "Preview Only",
        (ZhTw, ModePreviewSandbox) => "僅試看預覽",
        (JaJp, ModePreviewSandbox) => "プレビュー試作",

        (ZhCn, BtnApplyToHardware) => "应用到设备",
        (EnUs, BtnApplyToHardware) => "Apply to Hardware",
        (ZhTw, BtnApplyToHardware) => "套用到裝置",
        (JaJp, BtnApplyToHardware) => "実機に適用",

        (ZhCn, BtnDiscardDraft) => "撤销还原",
        (EnUs, BtnDiscardDraft) => "Discard",
        (ZhTw, BtnDiscardDraft) => "復原",
        (JaJp, BtnDiscardDraft) => "破棄",

        (ZhCn, DraftPendingHint) => "试看中：当前颜色与动态参数仅在 3D 机箱与预览条内模拟，点击右侧按钮后才写入真实硬件",
        (EnUs, DraftPendingHint) => "Previewing draft locally in 3D chassis — hardware is untouched until you click Apply",
        (ZhTw, DraftPendingHint) => "試看中：目前顏色與動態參數僅在 3D 機殼與預覽條內模擬，點擊右側按鈕後才寫入真實硬體",
        (JaJp, DraftPendingHint) => "試作中：3D ケースのみでプレビューしています。実機へ反映するには「実機に適用」を押してください",

        (ZhCn, BtnTuningTutorial) => "调光教程",
        (EnUs, BtnTuningTutorial) => "Tuning Guide",
        (ZhTw, BtnTuningTutorial) => "調光教學",
        (JaJp, BtnTuningTutorial) => "調光ガイド",

        (ZhCn, LabelLiveEffectStrip) => "动态波形与渐变实时模拟",
        (EnUs, LabelLiveEffectStrip) => "Live Motion & Gradient Preview",
        (ZhTw, LabelLiveEffectStrip) => "動態波形與漸層即時模擬",
        (JaJp, LabelLiveEffectStrip) => "モーション＆グラデーション即時プレビュー",

        (ZhCn, TutorialColorTitle) => "三段色彩怎么配更高级？",
        (EnUs, TutorialColorTitle) => "How to pair the 3-color palette",
        (ZhTw, TutorialColorTitle) => "三段色彩怎麼配更高級？",
        (JaJp, TutorialColorTitle) => "3 色パレットの上手な組み合わせ方",

        (ZhCn, TutorialColorBody) => {
            "主色决定机箱的主氛围（建议高饱和亮色）；辅色负责流动过渡（同色系如青+蓝更柔和，撞色如青+粉更赛博）；点缀色作为波谷暗部过渡（保持偏深更有立体层次）。建议开启「仅试看预览」先在上方 3D 机箱里看到满意再应用！"
        }
        (EnUs, TutorialColorBody) => {
            "Primary sets the core mood (bright saturated tones work best); Secondary creates gradient motion (analogous hues feel calm, contrasting hues feel cyberpunk); Tertiary anchors wave valleys (keep darker for rich depth). Toggle Preview Only to experiment in the 3D case before applying!"
        }
        (ZhTw, TutorialColorBody) => {
            "主色決定機殼的主氛圍（建議高飽和亮色）；輔色負責流動過渡（同色系如青+藍更柔和，撞色如青+粉更賽博）；點綴色作為波谷暗部過渡（保持偏深更有立體層次）。建議開啟「僅試看預覽」先在上方 3D 機殼裡看到滿意再套用！"
        }
        (JaJp, TutorialColorBody) => {
            "メイン色は全体の雰囲気（鮮やかな色が映えます）、サブ色はグラデーション変化（同系色は穏やか、対比色はサイバー感）、アクセント色は波の谷の陰影（暗めにすると立体感が出ます）。「プレビュー試作」で 3D 確認してから適用できます。"
        }

        (ZhCn, TutorialMotionTitle) => "五个核心动态参数有什么区别？",
        (EnUs, TutorialMotionTitle) => "What each motion slider changes",
        (ZhTw, TutorialMotionTitle) => "五個核心動態參數有什麼區別？",
        (JaJp, TutorialMotionTitle) => "5 つのモーション項目の効果",

        (ZhCn, TutorialMotionBody) => {
            "亮度 65%–85% 色彩最通透不刺眼 · 速度 25–45 流动最耐看 · 波长密度越小色带越宽广，越大光效越细碎紧凑 · 区域相位调高可让风扇与显卡错峰接力流动 · 柔和度高如丝绸过渡，调低则呈现利落的赛博光斑。"
        }
        (EnUs, TutorialMotionBody) => {
            "Brightness 65–85% keeps colors rich without glare · Speed 25–45 feels natural · Lower Wave Scale stretches wide ribbons, higher packs tighter ripples · Zone Phase staggers flow across fans & GPU · Higher Smoothness blends like silk, lower creates crisp neon bands."
        }
        (ZhTw, TutorialMotionBody) => {
            "亮度 65%–85% 色彩最通透不刺眼 · 速度 25–45 流動最耐看 · 波長密度越小色帶越寬廣，越大光效越細碎緊湊 · 區域相位調高可讓風扇與顯示卡錯峰接力流動 · 柔和度高如絲綢過渡，調低則呈現俐落的賽博光斑。"
        }
        (JaJp, TutorialMotionBody) => {
            "輝度 65–85% が最も自然 · 速度 25–45 が見やすく快適 · 波長が低いほど広い帯、高いほど細かな波に · ゾーン位相を上げるとファン間で光がリレー連動 · 滑らかさ高めでシルク調、低めでシャープなネオン表現になります。"
        }

        (ZhCn, BtnTuneInStudio) => "去灯光编辑",
        (EnUs, BtnTuneInStudio) => "Fine-Tune",
        (ZhTw, BtnTuneInStudio) => "去燈光編輯",
        (JaJp, BtnTuneInStudio) => "編集で微調整",

        (ZhCn, BtnBrowsePresets) => "浏览全部预设",
        (EnUs, BtnBrowsePresets) => "All Presets",
        (ZhTw, BtnBrowsePresets) => "瀏覽全部預設",
        (JaJp, BtnBrowsePresets) => "プリセット一覧",

        (ZhCn, LabelCurrentPreset) => "当前预设",
        (EnUs, LabelCurrentPreset) => "Active Preset",
        (ZhTw, LabelCurrentPreset) => "目前預設",
        (JaJp, LabelCurrentPreset) => "適用中プリセット",

        (ZhCn, TelemetryMbFans) => "主板与机箱风扇转速",
        (EnUs, TelemetryMbFans) => "Motherboard & Case Fan RPM",
        (ZhTw, TelemetryMbFans) => "主機板與機殼風扇轉速",
        (JaJp, TelemetryMbFans) => "マザーボード＆ケースファン回転数",

        (ZhCn, TelemetryCpuTemp) => "处理器温度",
        (EnUs, TelemetryCpuTemp) => "CPU Temp",
        (ZhTw, TelemetryCpuTemp) => "處理器溫度",
        (JaJp, TelemetryCpuTemp) => "CPU 温度",

        (ZhCn, TelemetryFanZeroRpm) => "0 RPM · 智能停转",
        (EnUs, TelemetryFanZeroRpm) => "0 RPM · Zero-RPM Idle",
        (ZhTw, TelemetryFanZeroRpm) => "0 RPM · 智慧停轉",
        (JaJp, TelemetryFanZeroRpm) => "0 RPM · ファン停止中",

        (ZhCn, TelemetryMbFansMissingTitle) => "暂未接入主板风扇传感器",
        (EnUs, TelemetryMbFansMissingTitle) => "Motherboard Fan Sensors Not Connected",
        (ZhTw, TelemetryMbFansMissingTitle) => "暫未接入主機板風扇感測器",
        (JaJp, TelemetryMbFansMissingTitle) => "マザーボードファンセンサー未検出",

        (ZhCn, TelemetryMbFansMissingBody) => {
            "Windows 默认屏蔽了主板测速芯片的用户态读取。您可以后台运行 HWiNFO64（开启 Shared Memory 共享内存）或 LibreHardwareMonitor，或在「应用设置」中按需开启可选的 PawnIO 硬件传感器，然后点击右上角「刷新设备」。"
        }
        (EnUs, TelemetryMbFansMissingBody) => {
            "Windows restricts direct user-mode reads from motherboard SuperIO chips. Run HWiNFO64 (with Shared Memory enabled) or LibreHardwareMonitor in the background, or opt into PawnIO hardware sensors in Settings, then click Refresh."
        }
        (ZhTw, TelemetryMbFansMissingBody) => {
            "Windows 預設屏蔽了主機板測速晶片的使用者態讀取。您可以背景執行 HWiNFO64（開啟 Shared Memory 共享記憶體）或 LibreHardwareMonitor，或在「應用程式設定」中按需開啟選用的 PawnIO 硬體感測器，然後點擊右上角「重新整理」。"
        }
        (JaJp, TelemetryMbFansMissingBody) => {
            "Windows ではユーザーモードからマザーボードの SuperIO チップへ直接アクセスできません。HWiNFO64（Shared Memory 有効）または LibreHardwareMonitor を起動するか、設定で任意の PawnIO ハードウェアセンサーを有効にして右上の「更新」を押してください。"
        }

        (ZhCn, TelemetryPawnIoDriverMissingHint) => {
            "已启用 PawnIO，但尚未安装驱动。点击「自动安装 PawnIO」即可自动下载、校验签名并安装，无需手动操作。"
        }
        (EnUs, TelemetryPawnIoDriverMissingHint) => {
            "PawnIO is enabled, but the driver is not installed yet. Click Auto-Install PawnIO to download, verify, and install it automatically."
        }
        (ZhTw, TelemetryPawnIoDriverMissingHint) => {
            "已啟用 PawnIO，但尚未安裝驅動。點擊「自動安裝 PawnIO」即可自動下載、驗證簽章並安裝，無需手動操作。"
        }
        (JaJp, TelemetryPawnIoDriverMissingHint) => {
            "PawnIO が有効ですがドライバが未導入です。「PawnIO を自動インストール」を押すと、公式ドライバを自動取得・検証して導入します。"
        }

        (ZhCn, TelemetryPawnIoModulesMissingHint) => {
            "已检测到 PawnIO 驱动，但缺少官方签名模块。点击「自动安装 PawnIO」即可自动下载并部署所需模块。"
        }
        (EnUs, TelemetryPawnIoModulesMissingHint) => {
            "PawnIO driver detected, but official signed modules are missing. Click Auto-Install PawnIO to download and deploy them automatically."
        }
        (ZhTw, TelemetryPawnIoModulesMissingHint) => {
            "已偵測到 PawnIO 驅動，但缺少官方簽章模組。點擊「自動安裝 PawnIO」即可自動下載並部署所需模組。"
        }
        (JaJp, TelemetryPawnIoModulesMissingHint) => {
            "PawnIO ドライバを検出しましたが署名済みモジュールが不足しています。「PawnIO を自動インストール」で自動ダウンロード・配置できます。"
        }

        (ZhCn, TelemetryPawnIoErrorHint) => {
            "PawnIO 传感器读取失败（可能需要管理员权限），当前已自动回退到用户态数据源。"
        }
        (EnUs, TelemetryPawnIoErrorHint) => {
            "PawnIO sensor access failed (Administrator privileges may be required); falling back to user-mode sources."
        }
        (ZhTw, TelemetryPawnIoErrorHint) => {
            "PawnIO 感測器讀取失敗（可能需要管理員權限），目前已自動回退至使用者態資料來源。"
        }
        (JaJp, TelemetryPawnIoErrorHint) => {
            "PawnIO センサーの読み取りに失敗しました（管理者権限が必要な場合があります）。ユーザーモード取得元へフォールバックしています。"
        }

        (ZhCn, TelemetrySensorSource) => "数据来源",
        (EnUs, TelemetrySensorSource) => "Source",
        (ZhTw, TelemetrySensorSource) => "資料來源",
        (JaJp, TelemetrySensorSource) => "取得元",

        (ZhCn, TelemetryIdleHeadersLabel) => "其他已检测接口（未接入 / 0 RPM）",
        (EnUs, TelemetryIdleHeadersLabel) => "Other detected headers (0 RPM / idle)",
        (ZhTw, TelemetryIdleHeadersLabel) => "其他已偵測介面（未接入 / 0 RPM）",
        (JaJp, TelemetryIdleHeadersLabel) => "その他の検出ヘッダー（未接続 / 0 RPM）",

        (ZhCn, TelemetryPumpBadge) => "水泵",
        (EnUs, TelemetryPumpBadge) => "Pump",
        (ZhTw, TelemetryPumpBadge) => "水泵",
        (JaJp, TelemetryPumpBadge) => "ポンプ",

        (ZhCn, ZoneStatusOn) => "运行中",
        (EnUs, ZoneStatusOn) => "Active",
        (ZhTw, ZoneStatusOn) => "運行中",
        (JaJp, ZoneStatusOn) => "点灯中",

        (ZhCn, ZoneStatusOff) => "已关闭",
        (EnUs, ZoneStatusOff) => "Off",
        (ZhTw, ZoneStatusOff) => "已關閉",
        (JaJp, ZoneStatusOff) => "消灯",

        (ZhCn, BtnTuneZone) => "去调光",
        (EnUs, BtnTuneZone) => "Tune Lights",
        (ZhTw, BtnTuneZone) => "去調光",
        (JaJp, BtnTuneZone) => "調光する",

        (ZhCn, BtnAdvancedCalib) => "高级硬件校准",
        (EnUs, BtnAdvancedCalib) => "Hardware Calibration",
        (ZhTw, BtnAdvancedCalib) => "進階硬體校準",
        (JaJp, BtnAdvancedCalib) => "ハードウェア詳細校正",

        (ZhCn, HintAdvancedCalib) => {
            "仅在您更换风扇/灯带硬件、修正灯珠数量或修改 3D 机箱配件造型时才需要调整，日常使用直接开关灯光或点击「去调光」即可。"
        }
        (EnUs, HintAdvancedCalib) => {
            "Only needed if you swap fans/strips, change LED counts, or adjust how a component looks in the 3D chassis. For daily use, just toggle lights or click Tune Lights."
        }
        (ZhTw, HintAdvancedCalib) => {
            "僅在您更換風扇/燈條硬體、修正燈珠數量或修改 3D 機殼配件造型時才需要調整，日常使用直接開關燈光或點擊「去調光」即可。"
        }
        (JaJp, HintAdvancedCalib) => {
            "ファンやストリップを換装した際や LED 数・3D 表示タイプを変更したい場合のみ使用します。普段はライト電源と「調光する」だけで完結します。"
        }

        (ZhCn, ToastThemeSystem) => "外观主题已设为跟随系统自动切换",
        (EnUs, ToastThemeSystem) => "Appearance set to follow system theme",
        (ZhTw, ToastThemeSystem) => "外觀主題已設為跟隨系統自動切換",
        (JaJp, ToastThemeSystem) => "外観をシステム設定に追従するよう変更しました",

        (ZhCn, ToastThemeDark) => "已切换为深色主题",
        (EnUs, ToastThemeDark) => "Switched to Dark theme",
        (ZhTw, ToastThemeDark) => "已切換為深色主題",
        (JaJp, ToastThemeDark) => "ダークテーマに切り替えました",

        (ZhCn, ToastThemeLight) => "已切换为浅色主题",
        (EnUs, ToastThemeLight) => "Switched to Light theme",
        (ZhTw, ToastThemeLight) => "已切換為淺色主題",
        (JaJp, ToastThemeLight) => "ライトテーマに切り替えました",

        (ZhCn, ToastLayoutReset) => "已恢复默认 3D 机箱配件布局",
        (EnUs, ToastLayoutReset) => "Reset 3D chassis component layout to default",
        (ZhTw, ToastLayoutReset) => "已恢復預設 3D 機殼配件佈局",
        (JaJp, ToastLayoutReset) => "3D ケースのパーツ配置を初期状態に戻しました",

        (ZhCn, ToastPreviewSandboxOn) => "已开启试看预览：调光仅在机箱中模拟，点击「应用到设备」后生效",
        (EnUs, ToastPreviewSandboxOn) => "Preview Only enabled: edits simulate in 3D until you click Apply",
        (ZhTw, ToastPreviewSandboxOn) => "已開啟試看預覽：調光僅在機殼中模擬，點擊「套用到裝置」後生效",
        (JaJp, ToastPreviewSandboxOn) => "プレビュー試作オン：適用を押すまで実機には反映されません",

        (ZhCn, ToastPreviewLiveOn) => "已切回实时同步：调光将即时生效到物理设备",
        (EnUs, ToastPreviewLiveOn) => "Live Sync enabled: changes apply to hardware immediately",
        (ZhTw, ToastPreviewLiveOn) => "已切回即時同步：調光將即時生效到實體裝置",
        (JaJp, ToastPreviewLiveOn) => "即時反映オン：変更がすぐにハードウェアへ反映されます",

        (ZhCn, ToastDraftApplied) => "已将试看方案应用到物理设备",
        (EnUs, ToastDraftApplied) => "Applied previewed lighting to hardware",
        (ZhTw, ToastDraftApplied) => "已將試看方案套用到實體裝置",
        (JaJp, ToastDraftApplied) => "プレビュー設定を実機に適用しました",

        (ZhCn, ToastDraftDiscarded) => "已撤销未应用的试看更改",
        (EnUs, ToastDraftDiscarded) => "Discarded unapplied preview changes",
        (ZhTw, ToastDraftDiscarded) => "已撤銷未套用的試看變更",
        (JaJp, ToastDraftDiscarded) => "未適用の試作変更を破棄しました",

        (ZhCn, BtnResetPresetDefault) => "还原默认",
        (EnUs, BtnResetPresetDefault) => "Reset Default",
        (ZhTw, BtnResetPresetDefault) => "還原預設",
        (JaJp, BtnResetPresetDefault) => "デフォルトに戻す",

        (ZhCn, ToastPresetReset) => "已还原预设默认配置",
        (EnUs, ToastPresetReset) => "Restored preset defaults",
        (ZhTw, ToastPresetReset) => "已還原預設配置",
        (JaJp, ToastPresetReset) => "プリセット初期設定を復元しました",

        (ZhCn, ToastDefaultEffectReset) => "已还原为默认光效配置",
        (EnUs, ToastDefaultEffectReset) => "Restored factory default lighting",
        (ZhTw, ToastDefaultEffectReset) => "已還原為預設光效配置",
        (JaJp, ToastDefaultEffectReset) => "初期ライティング設定を復元しました",

        (ZhCn, TooltipResetPreset) => "一键还原当前预设的默认配色与参数",
        (EnUs, TooltipResetPreset) => "Restore this preset's default colors and parameters",
        (ZhTw, TooltipResetPreset) => "一鍵還原目前預設的配色與參數",
        (JaJp, TooltipResetPreset) => "このプリセットの初期配色とパラメータを復元",

        (ZhCn, ToastLightingServiceStopped) => "已停止 LightingService，正在重新连接控制器...",
        (EnUs, ToastLightingServiceStopped) => "Stopped LightingService, reconnecting controller...",
        (ZhTw, ToastLightingServiceStopped) => "已停止 LightingService，正在重新連線控制器...",
        (JaJp, ToastLightingServiceStopped) => "LightingService を停止し、再接続しています...",

        (ZhCn, ToastCloseHideToTray) => "已设为：关闭窗口时隐藏到系统托盘继续运行",
        (EnUs, ToastCloseHideToTray) => "Window close will minimize Aura Studio to system tray",
        (ZhTw, ToastCloseHideToTray) => "已設為：關閉視窗時隱藏至系統列背景執行",
        (JaJp, ToastCloseHideToTray) => "ウィンドウを閉じるとシステムトレイに常駐します",

        (ZhCn, ToastCloseQuitApp) => "已设为：关闭窗口时直接退出程序",
        (EnUs, ToastCloseQuitApp) => "Window close will quit Aura Studio directly",
        (ZhTw, ToastCloseQuitApp) => "已設為：關閉視窗時直接結束程式",
        (JaJp, ToastCloseQuitApp) => "ウィンドウを閉じるとアプリを直接終了します",

        (ZhCn, ToastPawnIoEnabled) => "已启用 PawnIO 硬件传感器，正在检测驱动与签名模块...",
        (EnUs, ToastPawnIoEnabled) => "Enabled PawnIO hardware sensors, probing driver & signed modules...",
        (ZhTw, ToastPawnIoEnabled) => "已啟用 PawnIO 硬體感測器，正在偵測驅動與簽章模組...",
        (JaJp, ToastPawnIoEnabled) => "PawnIO ハードウェアセンサーを有効にしました。ドライバとモジュールを検出中...",

        (ZhCn, ToastPawnIoDisabled) => "已关闭 PawnIO，已切回纯用户态安全模式",
        (EnUs, ToastPawnIoDisabled) => "Disabled PawnIO — returned to pure user-mode",
        (ZhTw, ToastPawnIoDisabled) => "已關閉 PawnIO，已切回純使用者態安全模式",
        (JaJp, ToastPawnIoDisabled) => "PawnIO をオフにし、完全ユーザーモードへ戻しました",

        (ZhCn, ToastPawnIoInstallSuccess) => {
            "PawnIO 驱动与签名模块已就绪，正在读取 CPU 温度与主板风扇转速"
        }
        (EnUs, ToastPawnIoInstallSuccess) => {
            "PawnIO driver & signed modules installed — reading CPU temp & fan RPM"
        }
        (ZhTw, ToastPawnIoInstallSuccess) => {
            "PawnIO 驅動與簽章模組已就緒，正在讀取 CPU 溫度與主機板風扇轉速"
        }
        (JaJp, ToastPawnIoInstallSuccess) => {
            "PawnIO ドライバと署名済みモジュールの導入が完了しました"
        }

        (ZhCn, ToastPawnIoInstallCancelled) => "已取消管理员授权（UAC），未完成 PawnIO 操作",
        (EnUs, ToastPawnIoInstallCancelled) => {
            "Administrator UAC prompt cancelled — PawnIO setup aborted"
        }
        (ZhTw, ToastPawnIoInstallCancelled) => "已取消系統管理員授權（UAC），未完成 PawnIO 操作",
        (JaJp, ToastPawnIoInstallCancelled) => {
            "管理者権限（UAC）がキャンセルされ、PawnIO の処理を中止しました"
        }

        (ZhCn, ToastPawnIoInstallFailed) => "PawnIO 自动安装失败",
        (EnUs, ToastPawnIoInstallFailed) => "PawnIO auto-install failed",
        (ZhTw, ToastPawnIoInstallFailed) => "PawnIO 自動安裝失敗",
        (JaJp, ToastPawnIoInstallFailed) => "PawnIO の自動インストールに失敗しました",

        (ZhCn, ToastPawnIoUninstallDone) => "PawnIO 驱动已卸载，已切回纯用户态模式",
        (EnUs, ToastPawnIoUninstallDone) => "PawnIO driver uninstalled — returned to pure user-mode",
        (ZhTw, ToastPawnIoUninstallDone) => "PawnIO 驅動已解除安裝，已切回純使用者態模式",
        (JaJp, ToastPawnIoUninstallDone) => "PawnIO ドライバを削除し、完全ユーザーモードへ戻しました",

        // Read-Only BIOS Q-Fan Curves
        (ZhCn, SectionBiosFanCurves) => "BIOS 风扇调速配置",
        (EnUs, SectionBiosFanCurves) => "BIOS Fan Curves",
        (ZhTw, SectionBiosFanCurves) => "BIOS 風扇調速設定",
        (JaJp, SectionBiosFanCurves) => "BIOS ファンカーブ設定",

        (ZhCn, BiosFanSourceLabel) => "温控源",
        (EnUs, BiosFanSourceLabel) => "Temp Source",
        (ZhTw, BiosFanSourceLabel) => "溫控來源",
        (JaJp, BiosFanSourceLabel) => "温度ソース",

        (ZhCn, BiosFanLowLimitLabel) => "最低转速限",
        (EnUs, BiosFanLowLimitLabel) => "Min Limit",
        (ZhTw, BiosFanLowLimitLabel) => "最低轉速限",
        (JaJp, BiosFanLowLimitLabel) => "下限回転数",

        (ZhCn, BiosFanPresetManagedHint) => {
            "当前使用主板 BIOS 内置策略（在 BIOS Q-Fan 切至 Manual 后可显示自定义温度曲线）"
        }
        (EnUs, BiosFanPresetManagedHint) => {
            "Managed by motherboard BIOS preset (switch to Manual in BIOS Q-Fan to expose custom points)"
        }
        (ZhTw, BiosFanPresetManagedHint) => {
            "目前使用主機板 BIOS 內建策略（於 BIOS Q-Fan 切至 Manual 可顯示自訂溫度曲線）"
        }
        (JaJp, BiosFanPresetManagedHint) => {
            "マザーボード BIOS プリセット制御中（BIOS Q-Fan で Manual にするとカスタムカーブを表示）"
        }

        (ZhCn, BiosFanReadOnlyBadge) => "BIOS 只读读取",
        (EnUs, BiosFanReadOnlyBadge) => "BIOS Read-Only",
        (ZhTw, BiosFanReadOnlyBadge) => "BIOS 唯讀讀取",
        (JaJp, BiosFanReadOnlyBadge) => "BIOS 読み取り専用",

        (ZhCn, BiosFanSuperIoBadge) => "硬件实时曲线 · 只读",
        (EnUs, BiosFanSuperIoBadge) => "Hardware Curve · Read-Only",
        (ZhTw, BiosFanSuperIoBadge) => "硬體即時曲線 · 唯讀",
        (JaJp, BiosFanSuperIoBadge) => "ハードウェア曲線・読取専用",

        // Typography & Custom Fonts
        (ZhCn, SettingsGroupTypography) => "字体与排版",
        (EnUs, SettingsGroupTypography) => "Typography & Fonts",
        (ZhTw, SettingsGroupTypography) => "字體與排版",
        (JaJp, SettingsGroupTypography) => "フォントとタイポグラフィ",

        (ZhCn, LabelFontPreset) => "界面字体方案",
        (EnUs, LabelFontPreset) => "Interface Font",
        (ZhTw, LabelFontPreset) => "介面字體方案",
        (JaJp, LabelFontPreset) => "UI フォント",

        (ZhCn, LabelFontScale) => "全局字号缩放",
        (EnUs, LabelFontScale) => "Text Size",
        (ZhTw, LabelFontScale) => "全域字級縮放",
        (JaJp, LabelFontScale) => "文字サイズ",

        (ZhCn, LabelCustomFont) => "自定义字体",
        (EnUs, LabelCustomFont) => "Custom Font",
        (ZhTw, LabelCustomFont) => "自訂字體",
        (JaJp, LabelCustomFont) => "カスタムフォント",

        (ZhCn, BadgeRecommended) => "推荐",
        (EnUs, BadgeRecommended) => "Recommended",
        (ZhTw, BadgeRecommended) => "推薦",
        (JaJp, BadgeRecommended) => "おすすめ",

        (ZhCn, FontPresetModernSansTitle) => "现代无衬线",
        (EnUs, FontPresetModernSansTitle) => "Modern Sans",
        (ZhTw, FontPresetModernSansTitle) => "現代無襯線",
        (JaJp, FontPresetModernSansTitle) => "モダンサンセリフ",

        (ZhCn, FontPresetModernSansDesc) => "Segoe UI Variable + 思源黑体，清爽利落",
        (EnUs, FontPresetModernSansDesc) => "Segoe UI Variable + Noto Sans, crisp and balanced",
        (ZhTw, FontPresetModernSansDesc) => "Segoe UI Variable + 思源黑體，清爽俐落",
        (JaJp, FontPresetModernSansDesc) => "Segoe UI Variable + 源ノ角ゴシック、軽快で整った視認性",

        (ZhCn, FontPresetNotoSansTitle) => "思源黑体",
        (EnUs, FontPresetNotoSansTitle) => "Noto Sans",
        (ZhTw, FontPresetNotoSansTitle) => "思源黑體",
        (JaJp, FontPresetNotoSansTitle) => "源ノ角ゴシック",

        (ZhCn, FontPresetNotoSansDesc) => "中英统一比例，字重层次细腻",
        (EnUs, FontPresetNotoSansDesc) => "Unified Source Han Sans across Latin & CJK",
        (ZhTw, FontPresetNotoSansDesc) => "中英統一比例，字重層次細膩",
        (JaJp, FontPresetNotoSansDesc) => "和欧の均整が取れた繊細なウェイト表現",

        (ZhCn, FontPresetTechGeometricTitle) => "硬核几何",
        (EnUs, FontPresetTechGeometricTitle) => "Tech Geometric",
        (ZhTw, FontPresetTechGeometricTitle) => "硬核幾何",
        (JaJp, FontPresetTechGeometricTitle) => "テックジオメトリック",

        (ZhCn, FontPresetTechGeometricDesc) => "DIN 工业几何数字与标题，极客主机风",
        (EnUs, FontPresetTechGeometricDesc) => "DIN-1451 geometric precision for hardware metrics",
        (ZhTw, FontPresetTechGeometricDesc) => "DIN 工業幾何數字與標題，極客主機風",
        (JaJp, FontPresetTechGeometricDesc) => "DIN-1451 の工業的ジオメトリ、計測数値が際立つ造形",

        (ZhCn, FontPresetDevMonoTitle) => "极客等宽",
        (EnUs, FontPresetDevMonoTitle) => "Developer Mono",
        (ZhTw, FontPresetDevMonoTitle) => "極客等寬",
        (JaJp, FontPresetDevMonoTitle) => "デベロッパー等幅",

        (ZhCn, FontPresetDevMonoDesc) => "Cascadia 等宽数字与代码质感，遥测对齐",
        (EnUs, FontPresetDevMonoDesc) => "Cascadia Mono numerals paired with clean CJK",
        (ZhTw, FontPresetDevMonoDesc) => "Cascadia 等寬數字與程式碼質感，遙測整齊對齊",
        (JaJp, FontPresetDevMonoDesc) => "Cascadia Mono の等幅数字で計測値が端正に揃う",

        (ZhCn, FontPresetEditorialSerifTitle) => "人文衬线",
        (EnUs, FontPresetEditorialSerifTitle) => "Editorial Serif",
        (ZhTw, FontPresetEditorialSerifTitle) => "人文襯線",
        (JaJp, FontPresetEditorialSerifTitle) => "エディトリアル明朝",

        (ZhCn, FontPresetEditorialSerifDesc) => "思源宋体高对比衬线，克制优雅",
        (EnUs, FontPresetEditorialSerifDesc) => "High-contrast Noto Serif with refined rhythm",
        (ZhTw, FontPresetEditorialSerifDesc) => "思源宋體高對比襯線，克制優雅",
        (JaJp, FontPresetEditorialSerifDesc) => "源ノ明朝の高コントラストで品格ある佇まい",

        (ZhCn, FontScaleCompact) => "紧凑 92%",
        (EnUs, FontScaleCompact) => "Compact 92%",
        (ZhTw, FontScaleCompact) => "緊湊 92%",
        (JaJp, FontScaleCompact) => "コンパクト 92%",

        (ZhCn, FontScaleStandard) => "标准 100%",
        (EnUs, FontScaleStandard) => "Standard 100%",
        (ZhTw, FontScaleStandard) => "標準 100%",
        (JaJp, FontScaleStandard) => "標準 100%",

        (ZhCn, FontScaleComfortable) => "舒适 108%",
        (EnUs, FontScaleComfortable) => "Comfortable 108%",
        (ZhTw, FontScaleComfortable) => "舒適 108%",
        (JaJp, FontScaleComfortable) => "ゆったり 108%",

        (ZhCn, FontScaleLarge) => "大号 115%",
        (EnUs, FontScaleLarge) => "Large 115%",
        (ZhTw, FontScaleLarge) => "大號 115%",
        (JaJp, FontScaleLarge) => "大きめ 115%",

        (ZhCn, BtnImportFontFile) => "导入字体文件 (.ttf / .otf)",
        (EnUs, BtnImportFontFile) => "Import Font File (.ttf / .otf)",
        (ZhTw, BtnImportFontFile) => "匯入字體檔案 (.ttf / .otf)",
        (JaJp, BtnImportFontFile) => "フォント読込 (.ttf / .otf)",

        (ZhCn, BtnBrowseSystemFonts) => "选择系统字体",
        (EnUs, BtnBrowseSystemFonts) => "System Fonts",
        (ZhTw, BtnBrowseSystemFonts) => "選擇系統字體",
        (JaJp, BtnBrowseSystemFonts) => "システムフォント",

        (ZhCn, BtnHideSystemFonts) => "收起系统字体",
        (EnUs, BtnHideSystemFonts) => "Hide Fonts",
        (ZhTw, BtnHideSystemFonts) => "收合系統字體",
        (JaJp, BtnHideSystemFonts) => "一覧を閉じる",

        (ZhCn, BtnResetFontDefault) => "恢复默认",
        (EnUs, BtnResetFontDefault) => "Reset Default",
        (ZhTw, BtnResetFontDefault) => "還原預設",
        (JaJp, BtnResetFontDefault) => "既定に戻す",

        (ZhCn, PlaceholderSearchFonts) => "搜索已安装的字体名称...",
        (EnUs, PlaceholderSearchFonts) => "Search installed fonts...",
        (ZhTw, PlaceholderSearchFonts) => "搜尋已安裝的字體名稱...",
        (JaJp, PlaceholderSearchFonts) => "インストール済みフォントを検索...",

        (ZhCn, FontSpecimenLabel) => "实时排版预览",
        (EnUs, FontSpecimenLabel) => "Live Typography Preview",
        (ZhTw, FontSpecimenLabel) => "即時排版預覽",
        (JaJp, FontSpecimenLabel) => "リアルタイム書体プレビュー",

        (ZhCn, FontSpecimenHeadline) => "Aura Studio · 光效与硬件监控控制台",
        (EnUs, FontSpecimenHeadline) => "Aura Studio · ARGB Lighting & Telemetry",
        (ZhTw, FontSpecimenHeadline) => "Aura Studio · 光效與硬體監控主控台",
        (JaJp, FontSpecimenHeadline) => "Aura Studio · ARGB ライティング＆計測",

        (ZhCn, FontSpecimenBody) => {
            "实时同步 6 颗机箱风扇与 RTX 5070 Ti · AIO_PUMP 1,692 RPM · 46.5°C · #00F0FF"
        }
        (EnUs, FontSpecimenBody) => {
            "Syncing 6 case fans & RTX 5070 Ti live · AIO_PUMP 1,692 RPM · 46.5°C · #00F0FF"
        }
        (ZhTw, FontSpecimenBody) => {
            "即時同步 6 顆機殼風扇與 RTX 5070 Ti · AIO_PUMP 1,692 RPM · 46.5°C · #00F0FF"
        }
        (JaJp, FontSpecimenBody) => {
            "ケースファン 6 基と RTX 5070 Ti を同期 · AIO_PUMP 1,692 RPM · 46.5°C · #00F0FF"
        }

        (ZhCn, FontNoMatches) => "未找到匹配的系统字体",
        (EnUs, FontNoMatches) => "No matching system fonts found",
        (ZhTw, FontNoMatches) => "找不到相符的系統字體",
        (JaJp, FontNoMatches) => "一致するフォントが見つかりません",

        (ZhCn, FontActiveCustomLabel) => "当前自定义",
        (EnUs, FontActiveCustomLabel) => "Active Custom",
        (ZhTw, FontActiveCustomLabel) => "目前自訂",
        (JaJp, FontActiveCustomLabel) => "適用中のカスタム",

        (ZhCn, ToastFontUpdated) => "已切换界面字体",
        (EnUs, ToastFontUpdated) => "Updated interface font",
        (ZhTw, ToastFontUpdated) => "已切換介面字體",
        (JaJp, ToastFontUpdated) => "フォントを変更しました",

        (ZhCn, ToastFontReset) => "已恢复默认推荐字体",
        (EnUs, ToastFontReset) => "Restored default typography",
        (ZhTw, ToastFontReset) => "已還原預設推薦字體",
        (JaJp, ToastFontReset) => "既定のフォントに戻しました",

        (ZhCn, ToastFontImportFailed) => "字体文件加载失败，请确认是有效的 TTF / OTF 字体",
        (EnUs, ToastFontImportFailed) => {
            "Failed to load font file — please select a valid TTF / OTF font"
        }
        (ZhTw, ToastFontImportFailed) => "字體檔案載入失敗，請確認為有效的 TTF / OTF 字體",
        (JaJp, ToastFontImportFailed) => {
            "フォントの読み込みに失敗しました（有効な TTF / OTF を選択してください）"
        }
    }
}

/// Localized progress label for an active `PawnIoInstallStage`.
pub fn pawnio_stage_label(
    lang: ResolvedLang,
    stage: &crate::telemetry::PawnIoInstallStage,
) -> &'static str {
    use crate::telemetry::PawnIoInstallStage;
    match stage {
        PawnIoInstallStage::DownloadingDriver(_) => {
            tr(lang, TextKey::PawnIoStageDownloadingDriver)
        }
        PawnIoInstallStage::InstallingDriver => tr(lang, TextKey::PawnIoStageInstallingDriver),
        PawnIoInstallStage::DownloadingModules(_) => {
            tr(lang, TextKey::PawnIoStageDownloadingModules)
        }
        PawnIoInstallStage::Uninstalling => tr(lang, TextKey::PawnIoStageUninstalling),
        PawnIoInstallStage::Idle | PawnIoInstallStage::Failed(_) => "",
    }
}

// ---------------------------------------------------------------------------
// Effect Modes (All 14 Modes) & Categories
// ---------------------------------------------------------------------------

/// Localized display name for all 14 `EffectMode` variants.
pub const fn effect_mode_label(lang: ResolvedLang, mode: EffectMode) -> &'static str {
    use EffectMode::*;
    use ResolvedLang::*;

    match (lang, mode) {
        (ZhCn, Static) => "纯色常亮",
        (EnUs, Static) => "Static",
        (ZhTw, Static) => "純色恆亮",
        (JaJp, Static) => "単色点灯",

        (ZhCn, Breathing) => "呼吸渐变",
        (EnUs, Breathing) => "Breathing",
        (ZhTw, Breathing) => "呼吸漸層",
        (JaJp, Breathing) => "ブリージング",

        (ZhCn, ColorCycle) => "全彩循环",
        (EnUs, ColorCycle) => "Color Cycle",
        (ZhTw, ColorCycle) => "全彩循環",
        (JaJp, ColorCycle) => "カラーサイクル",

        (ZhCn, Off) => "关闭灯光",
        (EnUs, Off) => "Off",
        (ZhTw, Off) => "關閉燈光",
        (JaJp, Off) => "消灯",

        (ZhCn, AuroraSilk) => "极光丝绸",
        (EnUs, AuroraSilk) => "Aurora Silk",
        (ZhTw, AuroraSilk) => "極光絲綢",
        (JaJp, AuroraSilk) => "オーロラシルク",

        (ZhCn, GradientFlow) => "流光渐变",
        (EnUs, GradientFlow) => "Gradient Flow",
        (ZhTw, GradientFlow) => "流光漸層",
        (JaJp, GradientFlow) => "グラデフロー",

        (ZhCn, PlasmaFlow) => "液态等离子",
        (EnUs, PlasmaFlow) => "Plasma Flow",
        (ZhTw, PlasmaFlow) => "液態電漿",
        (JaJp, PlasmaFlow) => "プラズマフロー",

        (ZhCn, Starlight) => "深空星尘",
        (EnUs, Starlight) => "Starlight",
        (ZhTw, Starlight) => "深空星塵",
        (JaJp, Starlight) => "スターライト",

        (ZhCn, RainbowWave) => "彩虹波浪",
        (EnUs, RainbowWave) => "Rainbow Wave",
        (ZhTw, RainbowWave) => "彩虹波浪",
        (JaJp, RainbowWave) => "レインボーウェーブ",

        (ZhCn, NeonPulse) => "霓虹脉冲",
        (EnUs, NeonPulse) => "Neon Pulse",
        (ZhTw, NeonPulse) => "霓虹脈衝",
        (JaJp, NeonPulse) => "ネオンパルス",

        (ZhCn, Comet) => "彗星追逐",
        (EnUs, Comet) => "Comet",
        (ZhTw, Comet) => "彗星追逐",
        (JaJp, Comet) => "コメット",

        (ZhCn, CyberFire) => "赛博余烬",
        (EnUs, CyberFire) => "Cyber Fire",
        (ZhTw, CyberFire) => "賽博餘燼",
        (JaJp, CyberFire) => "サイバーファイア",

        (ZhCn, TemperatureSync) => "温控光谱",
        (EnUs, TemperatureSync) => "Thermal Sync",
        (ZhTw, TemperatureSync) => "溫控光譜",
        (JaJp, TemperatureSync) => "温度シンク",

        (ZhCn, AudioReactive) => "声波律动",
        (EnUs, AudioReactive) => "Audio Pulse",
        (ZhTw, AudioReactive) => "聲波律動",
        (JaJp, AudioReactive) => "オーディオ連動",
    }
}

/// Alias for [`effect_mode_label`] preserving v1 call-site ergonomics.
pub const fn effect_label(lang: ResolvedLang, mode: EffectMode) -> &'static str {
    effect_mode_label(lang, mode)
}

/// Localized display name for an effect mode by string ID (`snake_case`, `kebab-case`,
/// or `PascalCase`, e.g. `"aurora_silk"`, `"aurora-silk"`, `"AuroraSilk"`).
pub fn effect_mode_name(lang: ResolvedLang, mode_id: &str) -> &'static str {
    let mode = if mode_id.eq_ignore_ascii_case("static") {
        EffectMode::Static
    } else if mode_id.eq_ignore_ascii_case("breathing") {
        EffectMode::Breathing
    } else if mode_id.eq_ignore_ascii_case("color_cycle")
        || mode_id.eq_ignore_ascii_case("color-cycle")
        || mode_id.eq_ignore_ascii_case("colorcycle")
    {
        EffectMode::ColorCycle
    } else if mode_id.eq_ignore_ascii_case("off") {
        EffectMode::Off
    } else if mode_id.eq_ignore_ascii_case("aurora_silk")
        || mode_id.eq_ignore_ascii_case("aurora-silk")
        || mode_id.eq_ignore_ascii_case("aurorasilk")
    {
        EffectMode::AuroraSilk
    } else if mode_id.eq_ignore_ascii_case("gradient_flow")
        || mode_id.eq_ignore_ascii_case("gradient-flow")
        || mode_id.eq_ignore_ascii_case("gradientflow")
    {
        EffectMode::GradientFlow
    } else if mode_id.eq_ignore_ascii_case("plasma_flow")
        || mode_id.eq_ignore_ascii_case("plasma-flow")
        || mode_id.eq_ignore_ascii_case("plasmaflow")
    {
        EffectMode::PlasmaFlow
    } else if mode_id.eq_ignore_ascii_case("starlight") {
        EffectMode::Starlight
    } else if mode_id.eq_ignore_ascii_case("rainbow_wave")
        || mode_id.eq_ignore_ascii_case("rainbow-wave")
        || mode_id.eq_ignore_ascii_case("rainbowwave")
    {
        EffectMode::RainbowWave
    } else if mode_id.eq_ignore_ascii_case("neon_pulse")
        || mode_id.eq_ignore_ascii_case("neon-pulse")
        || mode_id.eq_ignore_ascii_case("neonpulse")
    {
        EffectMode::NeonPulse
    } else if mode_id.eq_ignore_ascii_case("comet") {
        EffectMode::Comet
    } else if mode_id.eq_ignore_ascii_case("cyber_fire")
        || mode_id.eq_ignore_ascii_case("cyber-fire")
        || mode_id.eq_ignore_ascii_case("cyberfire")
    {
        EffectMode::CyberFire
    } else if mode_id.eq_ignore_ascii_case("temperature_sync")
        || mode_id.eq_ignore_ascii_case("temperature-sync")
        || mode_id.eq_ignore_ascii_case("temperaturesync")
        || mode_id.eq_ignore_ascii_case("thermal_sync")
    {
        EffectMode::TemperatureSync
    } else if mode_id.eq_ignore_ascii_case("audio_reactive")
        || mode_id.eq_ignore_ascii_case("audio-reactive")
        || mode_id.eq_ignore_ascii_case("audioreactive")
    {
        EffectMode::AudioReactive
    } else {
        EffectMode::Static
    };
    effect_mode_label(lang, mode)
}

/// Localized label for an effect category string (`"all"`, `"essential"`, `"ambient"`,
/// `"dynamic"`, `"reactive"`).
pub fn effect_category_label(lang: ResolvedLang, category_id: &str) -> &'static str {
    let key = if category_id.eq_ignore_ascii_case("essential") {
        TextKey::CatEssential
    } else if category_id.eq_ignore_ascii_case("ambient") {
        TextKey::CatAmbient
    } else if category_id.eq_ignore_ascii_case("dynamic") {
        TextKey::CatDynamic
    } else if category_id.eq_ignore_ascii_case("reactive") {
        TextKey::CatReactive
    } else {
        TextKey::CatAll
    };
    tr(lang, key)
}

// ---------------------------------------------------------------------------
// Vibe Tags, Built-In Presets & Zone Kinds
// ---------------------------------------------------------------------------

/// Localized label for a preset gallery vibe tag (`"All"`, `"Cyberpunk"`, `"Nordic"`,
/// `"Cozy Desk"`, `"Vaporwave"`, `"Stealth"`, `"Nature"`, `"Reactive"`, `"Minimal"`,
/// `"Custom"` — case- and separator-insensitive).
pub fn vibe_tag_label(lang: ResolvedLang, tag: &str) -> &'static str {
    let trimmed = tag.trim();
    let key = if trimmed.eq_ignore_ascii_case("all") {
        TextKey::VibeAll
    } else if trimmed.eq_ignore_ascii_case("cyberpunk") {
        TextKey::VibeCyberpunk
    } else if trimmed.eq_ignore_ascii_case("nordic") {
        TextKey::VibeNordic
    } else if trimmed.eq_ignore_ascii_case("cozy")
        || trimmed.eq_ignore_ascii_case("cozy desk")
        || trimmed.eq_ignore_ascii_case("cozy-desk")
        || trimmed.eq_ignore_ascii_case("cozy_desk")
    {
        TextKey::VibeCozy
    } else if trimmed.eq_ignore_ascii_case("vaporwave") {
        TextKey::VibeVaporwave
    } else if trimmed.eq_ignore_ascii_case("stealth") {
        TextKey::VibeStealth
    } else if trimmed.eq_ignore_ascii_case("nature") {
        TextKey::VibeNature
    } else if trimmed.eq_ignore_ascii_case("reactive") {
        TextKey::VibeReactive
    } else if trimmed.eq_ignore_ascii_case("minimal") {
        TextKey::VibeMinimal
    } else if trimmed.eq_ignore_ascii_case("gpu") {
        TextKey::ZoneKindGpu
    } else {
        TextKey::VibeCustom
    };
    tr(lang, key)
}

/// Localized label for a `ZoneKind` identifier (`"case_fan"` / `"CaseFan"`, `"led_strip"`,
/// `"aio_pump"`, `"motherboard"`, `"ram"`, `"gpu"`, `"custom"`).
pub fn zone_kind_label(lang: ResolvedLang, kind_id: &str) -> &'static str {
    let trimmed = kind_id.trim();
    let key = if trimmed.eq_ignore_ascii_case("case_fan")
        || trimmed.eq_ignore_ascii_case("case-fan")
        || trimmed.eq_ignore_ascii_case("casefan")
        || trimmed.eq_ignore_ascii_case("fan")
    {
        TextKey::ZoneKindCaseFan
    } else if trimmed.eq_ignore_ascii_case("led_strip")
        || trimmed.eq_ignore_ascii_case("led-strip")
        || trimmed.eq_ignore_ascii_case("ledstrip")
        || trimmed.eq_ignore_ascii_case("strip")
    {
        TextKey::ZoneKindLedStrip
    } else if trimmed.eq_ignore_ascii_case("aio_pump")
        || trimmed.eq_ignore_ascii_case("aio-pump")
        || trimmed.eq_ignore_ascii_case("aiopump")
        || trimmed.eq_ignore_ascii_case("aio")
    {
        TextKey::ZoneKindAioPump
    } else if trimmed.eq_ignore_ascii_case("motherboard")
        || trimmed.eq_ignore_ascii_case("mainboard")
        || trimmed.eq_ignore_ascii_case("mb")
    {
        TextKey::ZoneKindMotherboard
    } else if trimmed.eq_ignore_ascii_case("ram") || trimmed.eq_ignore_ascii_case("memory") {
        TextKey::ZoneKindRam
    } else if trimmed.eq_ignore_ascii_case("gpu")
        || trimmed.eq_ignore_ascii_case("graphics")
        || trimmed.eq_ignore_ascii_case("vga")
    {
        TextKey::ZoneKindGpu
    } else {
        TextKey::ZoneKindCustom
    };
    tr(lang, key)
}

/// Localized label for a thermal source identifier (`"gpu"` vs `"cpu_load"` / `"CpuLoad"`).
pub fn temp_source_label(lang: ResolvedLang, source_id: &str) -> &'static str {
    if source_id.eq_ignore_ascii_case("cpu")
        || source_id.eq_ignore_ascii_case("cpu_load")
        || source_id.eq_ignore_ascii_case("cpu-load")
        || source_id.eq_ignore_ascii_case("cpuload")
    {
        tr(lang, TextKey::TempSourceCpuLoad)
    } else {
        tr(lang, TextKey::TempSourceGpu)
    }
}

/// Localized display name for all built-in preset IDs (plus legacy v1 ID fallback),
/// falling back to `fallback` for user-created custom presets.
pub fn preset_name<'a>(lang: ResolvedLang, preset_id: &str, fallback: &'a str) -> &'a str {
    use ResolvedLang::*;

    let legacy_or_fallback = match (lang, preset_id) {
        // Legacy v1 preset IDs (graceful compatibility for migrated config.json)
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
    };

    crate::engine::presets_catalog::localized_preset_name(lang, preset_id, legacy_or_fallback)
}

/// Localized name for the 12 curated designer color swatches in `ui::theme::COLOR_SWATCHES`.
pub const fn swatch_name(lang: ResolvedLang, idx: usize) -> &'static str {
    use ResolvedLang::*;

    match (lang, idx) {
        (ZhCn, 0) => "极光青",
        (EnUs, 0) => "Aurora Cyan",
        (ZhTw, 0) => "極光青",
        (JaJp, 0) => "オーロラシアン",

        (ZhCn, 1) => "北欧冰蓝",
        (EnUs, 1) => "Nordic Sky",
        (ZhTw, 1) => "北歐冰藍",
        (JaJp, 1) => "ノルディックスカイ",

        (ZhCn, 2) => "电光蓝",
        (EnUs, 2) => "Electric Blue",
        (ZhTw, 2) => "電光藍",
        (JaJp, 2) => "エレクトリックブルー",

        (ZhCn, 3) => "幻影紫",
        (EnUs, 3) => "Phantom Violet",
        (ZhTw, 3) => "幻影紫",
        (JaJp, 3) => "ファントムバイオレット",

        (ZhCn, 4) => "霓虹粉",
        (EnUs, 4) => "Neon Pink",
        (ZhTw, 4) => "霓虹粉",
        (JaJp, 4) => "ネオンピンク",

        (ZhCn, 5) => "赤焰玫红",
        (EnUs, 5) => "Crimson Rose",
        (ZhTw, 5) => "赤焰玫紅",
        (JaJp, 5) => "クリムゾンローズ",

        (ZhCn, 6) => "烈日余烬",
        (EnUs, 6) => "Solar Flame",
        (ZhTw, 6) => "烈日餘燼",
        (JaJp, 6) => "ソーラーフレイム",

        (ZhCn, 7) => "琥珀金",
        (EnUs, 7) => "Amber Gold",
        (ZhTw, 7) => "琥珀金",
        (JaJp, 7) => "アンバーゴールド",

        (ZhCn, 8) => "翡翠绿",
        (EnUs, 8) => "Emerald Glow",
        (ZhTw, 8) => "翡翠綠",
        (JaJp, 8) => "エメラルドグロー",

        (ZhCn, 9) => "薄荷极光",
        (EnUs, 9) => "Mint Aurora",
        (ZhTw, 9) => "薄荷極光",
        (JaJp, 9) => "ミントオーロラ",

        (ZhCn, 10) => "冰川白",
        (EnUs, 10) => "Glacier White",
        (ZhTw, 10) => "冰川白",
        (JaJp, 10) => "グレイシャーホワイト",

        (ZhCn, 11) => "京都暖白",
        (EnUs, 11) => "Kyoto Warm",
        (ZhTw, 11) => "京都暖白",
        (JaJp, 11) => "京都ウォーム",

        _ => "",
    }
}

// ---------------------------------------------------------------------------
// Dynamic formatting helpers
// ---------------------------------------------------------------------------

/// Format a tray menu preset entry: e.g. `"预设：极地极光"` / `"Preset: Aurora Borealis"`.
pub fn tray_preset_fmt(lang: ResolvedLang, preset_id: &str, fallback: &str) -> String {
    let name = preset_name(lang, preset_id, fallback);
    match lang {
        ResolvedLang::ZhCn => format!("预设：{name}"),
        ResolvedLang::EnUs => format!("Preset: {name}"),
        ResolvedLang::ZhTw => format!("預設：{name}"),
        ResolvedLang::JaJp => format!("プリセット：{name}"),
    }
}

/// Format LED count readout: e.g. `"20 颗"` / `"20 LEDs"` / `"20 個"`.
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

/// Format visual unit / fan count readout: e.g. `"5 把"` / `"5 Fans"` / `"5 基"`.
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

/// Format compact active-zone summary for the Live Preview header / collapsed ribbon.
pub fn zone_summary_fmt(lang: ResolvedLang, active_zones: usize, total_leds: usize) -> String {
    match lang {
        ResolvedLang::ZhCn => format!("{active_zones} 个区域 · {total_leds} 颗灯珠"),
        ResolvedLang::EnUs => {
            let z = if active_zones == 1 { "Zone" } else { "Zones" };
            let l = if total_leds == 1 { "LED" } else { "LEDs" };
            format!("{active_zones} {z} · {total_leds} {l}")
        }
        ResolvedLang::ZhTw => format!("{active_zones} 個區域 · {total_leds} 顆燈珠"),
        ResolvedLang::JaJp => format!("{active_zones} ゾーン · {total_leds} LED"),
    }
}

/// Format active zone editing scope label: e.g. `"当前作用域：Rear Fan"`.
pub fn editing_zone_fmt(lang: ResolvedLang, zone_name: &str) -> String {
    match lang {
        ResolvedLang::ZhCn => format!("当前作用域：{zone_name}"),
        ResolvedLang::EnUs => format!("Scope: {zone_name}"),
        ResolvedLang::ZhTw => format!("目前作用域：{zone_name}"),
        ResolvedLang::JaJp => format!("編集中：{zone_name}"),
    }
}

/// Format a GPU fan telemetry line: e.g. `"风扇 #1 · 37% · 881 RPM"`.
pub fn gpu_fan_fmt(
    lang: ResolvedLang,
    index: u32,
    duty_pct: Option<u32>,
    rpm: Option<u32>,
) -> String {
    let prefix = match lang {
        ResolvedLang::ZhCn => format!("风扇 #{}", index + 1),
        ResolvedLang::EnUs => format!("Fan #{}", index + 1),
        ResolvedLang::ZhTw => format!("風扇 #{}", index + 1),
        ResolvedLang::JaJp => format!("ファン #{}", index + 1),
    };
    match (duty_pct, rpm) {
        (Some(pct), Some(r)) => format!("{prefix} · {pct}% · {r} RPM"),
        (Some(pct), None) => format!("{prefix} · {pct}%"),
        (None, Some(r)) => format!("{prefix} · {r} RPM"),
        (None, None) => format!("{prefix} · --"),
    }
}

/// Format multi-controller readiness badge: e.g. `"2/2 台设备已就绪"` / `"2/2 Devices Ready"`.
pub fn multi_device_ready_fmt(lang: ResolvedLang, connected: usize, total: usize) -> String {
    match lang {
        ResolvedLang::ZhCn => format!("{connected}/{total} 台设备已就绪"),
        ResolvedLang::EnUs => {
            let unit = if total == 1 { "Device" } else { "Devices" };
            format!("{connected}/{total} {unit} Ready")
        }
        ResolvedLang::ZhTw => format!("{connected}/{total} 台裝置已就緒"),
        ResolvedLang::JaJp => format!("{connected}/{total} デバイス準備完了"),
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

/// Format toast notification after an asynchronous hardware & sensor refresh completes.
pub fn refresh_done_fmt(
    lang: ResolvedLang,
    connected: usize,
    total: usize,
    is_virtual: bool,
) -> String {
    if is_virtual {
        return tr(lang, TextKey::ToastRefreshDoneVirtual).to_string();
    }
    if connected == 0 {
        return tr(lang, TextKey::ToastRefreshDoneNone).to_string();
    }
    let total = total.max(connected);
    let prefix = tr(lang, TextKey::ToastRefreshComplete);
    match lang {
        ResolvedLang::ZhCn => format!("{prefix}：{connected}/{total} 台设备已就绪"),
        ResolvedLang::EnUs => {
            let unit = if total == 1 { "device" } else { "devices" };
            format!("{prefix}: {connected}/{total} {unit} ready")
        }
        ResolvedLang::ZhTw => format!("{prefix}：{connected}/{total} 台裝置已就緒"),
        ResolvedLang::JaJp => format!("{prefix}：{connected}/{total} 台のデバイスが準備完了"),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::engine::config::builtin_presets;
    use crate::engine::presets_catalog::BUILTIN_PRESET_IDS;
    use crate::hal::ZoneKind;
    use crate::ui::theme::COLOR_SWATCHES;

    const LEGACY_V1_PRESET_IDS: &[&str] = &[
        "aurora",
        "rainbow",
        "cyber-cyan",
        "crimson-comet",
        "warm-desk",
        "starlight",
        "night-off",
    ];

    const VIBE_TAGS: &[&str] = &[
        "All",
        "Cyberpunk",
        "Nordic",
        "Cozy Desk",
        "Vaporwave",
        "Stealth",
        "Nature",
        "Reactive",
        "Minimal",
        "Custom",
    ];

    const ZONE_KINDS: &[&str] = &[
        "CaseFan",
        "LedStrip",
        "AioPump",
        "Motherboard",
        "Ram",
        "Gpu",
        "Custom",
    ];

    const NEW_GUIDE_AND_GPU_KEYS: &[TextKey] = &[
        TextKey::ZoneKindGpu,
        TextKey::PresetsTabGallery,
        TextKey::PresetsTabGuide,
        TextKey::GuideRecipesTitle,
        TextKey::GuideRecipesSubtitle,
        TextKey::GuideParamsTitle,
        TextKey::GuideParamsSubtitle,
        TextKey::BtnApplyRecipe,
        TextKey::ToastRecipeApplied,
        TextKey::LabelSweetSpot,
        TextKey::StudioGuideLink,
        TextKey::ScenarioAll,
        TextKey::ScenarioCustom,
        TextKey::TipPerZoneOverride,
        TextKey::TipStaticIdle,
        TextKey::TipFlowPhase,
        TextKey::TipReactiveTemp,
        TextKey::TipReactiveAudio,
        TextKey::TipGpuSync,
    ];

    #[test]
    fn brand_name_is_proper_title_case_and_no_zero_bloat_tagline() {
        let mut unique_keys = HashSet::new();
        for &key in TextKey::ALL {
            assert!(
                unique_keys.insert(key),
                "Duplicate TextKey in TextKey::ALL: {key:?}"
            );
        }
        for &key in NEW_GUIDE_AND_GPU_KEYS {
            assert!(
                unique_keys.contains(&key),
                "New TextKey missing from TextKey::ALL: {key:?}"
            );
        }

        for &lang in ResolvedLang::ALL {
            assert_eq!(tr(lang, TextKey::BrandName), "Aura Studio");
            for &key in TextKey::ALL {
                let s = tr(lang, key);
                assert!(
                    !s.trim().is_empty(),
                    "Empty translation for ({lang:?}, {key:?})"
                );
                assert!(
                    !s.to_ascii_uppercase().contains("ZERO BLOAT"),
                    "Forbidden ZERO BLOAT copy found in ({lang:?}, {key:?}): {s}"
                );
            }
        }
    }

    #[test]
    fn all_14_effect_modes_and_ids_localized_in_all_languages() {
        let mode_ids = [
            "static",
            "breathing",
            "color_cycle",
            "off",
            "aurora_silk",
            "gradient_flow",
            "plasma_flow",
            "starlight",
            "rainbow_wave",
            "neon_pulse",
            "comet",
            "cyber_fire",
            "temperature_sync",
            "audio_reactive",
        ];
        for &lang in ResolvedLang::ALL {
            for &mode in EffectMode::ALL {
                let s = effect_mode_label(lang, mode);
                assert!(
                    !s.trim().is_empty(),
                    "Empty effect label for ({lang:?}, {mode:?})"
                );
                assert_eq!(s, effect_label(lang, mode));
                assert_eq!(s, effect_mode_name(lang, mode.id()));
            }
            for id in mode_ids {
                let s = effect_mode_name(lang, id);
                assert!(
                    !s.trim().is_empty(),
                    "Empty effect_mode_name for ({lang:?}, {id})"
                );
            }
        }
    }

    #[test]
    fn all_128_presets_vibe_tags_zone_kinds_and_swatches_localized() {
        assert_eq!(BUILTIN_PRESET_IDS.len(), 128);
        let presets = builtin_presets();
        assert_eq!(presets.len(), 128);
        let gpu_kind_name = format!("{:?}", ZoneKind::Gpu);

        for &lang in ResolvedLang::ALL {
            for &id in BUILTIN_PRESET_IDS {
                let name = preset_name(lang, id, "__FALLBACK__");
                assert_ne!(
                    name, "__FALLBACK__",
                    "Missing localized 128-catalog preset name for ({lang:?}, {id})"
                );
                assert!(!name.trim().is_empty());
            }
            for &id in LEGACY_V1_PRESET_IDS {
                let name = preset_name(lang, id, "__FALLBACK__");
                assert_ne!(
                    name, "__FALLBACK__",
                    "Missing localized legacy v1 preset name for ({lang:?}, {id})"
                );
                assert!(!name.trim().is_empty());
            }
            for p in &presets {
                let name = preset_name(lang, &p.id, "__FALLBACK__");
                assert_ne!(
                    name, "__FALLBACK__",
                    "Missing localized builtin preset name for ({lang:?}, {})",
                    p.id
                );
            }
            assert_eq!(preset_name(lang, "custom-1234", "My Preset"), "My Preset");

            for &tag in VIBE_TAGS {
                assert!(!vibe_tag_label(lang, tag).trim().is_empty());
            }
            for &kind in ZONE_KINDS {
                assert!(!zone_kind_label(lang, kind).trim().is_empty());
            }
            let expected_gpu = tr(lang, TextKey::ZoneKindGpu);
            assert_eq!(zone_kind_label(lang, &gpu_kind_name), expected_gpu);
            assert_eq!(zone_kind_label(lang, "gpu"), expected_gpu);
            assert_eq!(zone_kind_label(lang, "graphics"), expected_gpu);
            assert_eq!(zone_kind_label(lang, "vga"), expected_gpu);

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
    fn dynamic_formatters_non_empty_in_all_languages() {
        for &lang in ResolvedLang::ALL {
            assert!(led_count_fmt(lang, 20).contains("20"));
            assert!(fan_count_fmt(lang, 5).contains("5"));
            assert!(zone_summary_fmt(lang, 3, 64).contains("64"));
            assert!(editing_zone_fmt(lang, "Case Fans").contains("Case Fans"));
            assert!(gpu_fan_fmt(lang, 0, Some(37), Some(881)).contains("881"));
            assert!(gpu_fan_fmt(lang, 1, Some(40), None).contains("40%"));
            assert!(!tray_preset_fmt(lang, "aurora-borealis", "Aurora").is_empty());
            assert!(!language_switched_fmt(lang, Language::Auto).is_empty());
            assert!(!language_switched_fmt(lang, Language::JaJp).is_empty());
            assert!(!effect_category_label(lang, "ambient").is_empty());
            assert!(!temp_source_label(lang, "gpu").is_empty());
            assert!(!temp_source_label(lang, "cpu_load").is_empty());
            assert!(multi_device_ready_fmt(lang, 2, 2).contains("2/2"));
            assert!(multi_device_ready_fmt(lang, 1, 1).contains("1/1"));
        }
    }

    #[test]
    fn device_info_nav_and_title_localized_across_all_languages() {
        assert_eq!(tr(ResolvedLang::ZhCn, TextKey::NavDevicesFans), "设备信息");
        assert_eq!(tr(ResolvedLang::ZhTw, TextKey::NavDevicesFans), "裝置資訊");
        assert_eq!(tr(ResolvedLang::EnUs, TextKey::NavDevicesFans), "Device Info");
        assert_eq!(tr(ResolvedLang::JaJp, TextKey::NavDevicesFans), "デバイス情報");

        assert_eq!(tr(ResolvedLang::ZhCn, TextKey::DevicesTitle), "设备信息");
        assert_eq!(tr(ResolvedLang::ZhTw, TextKey::DevicesTitle), "裝置資訊");
        assert_eq!(tr(ResolvedLang::EnUs, TextKey::DevicesTitle), "Device Info");
        assert_eq!(tr(ResolvedLang::JaJp, TextKey::DevicesTitle), "デバイス情報");
    }

    #[test]
    fn lighting_editor_nav_and_button_localized_across_all_languages() {
        assert_eq!(tr(ResolvedLang::ZhCn, TextKey::NavLightingStudio), "灯光编辑");
        assert_eq!(
            tr(ResolvedLang::EnUs, TextKey::NavLightingStudio),
            "Lighting Editor"
        );
        assert_eq!(tr(ResolvedLang::ZhTw, TextKey::NavLightingStudio), "燈光編輯");
        assert_eq!(
            tr(ResolvedLang::JaJp, TextKey::NavLightingStudio),
            "ライティング編集"
        );

        assert_eq!(tr(ResolvedLang::ZhCn, TextKey::BtnTuneInStudio), "去灯光编辑");
        assert_eq!(tr(ResolvedLang::EnUs, TextKey::BtnTuneInStudio), "Fine-Tune");
        assert_eq!(tr(ResolvedLang::ZhTw, TextKey::BtnTuneInStudio), "去燈光編輯");
        assert_eq!(
            tr(ResolvedLang::JaJp, TextKey::BtnTuneInStudio),
            "編集で微調整"
        );

        assert_eq!(
            tr(ResolvedLang::ZhCn, TextKey::SectionColorStudio),
            "色彩工作室"
        );
    }

    #[test]
    fn refresh_done_fmt_covers_all_languages_and_states() {
        for key in [
            TextKey::ToastRefreshComplete,
            TextKey::ToastRefreshDoneVirtual,
            TextKey::ToastRefreshDoneNone,
        ] {
            assert!(
                TextKey::ALL.contains(&key),
                "Refresh TextKey missing from TextKey::ALL: {key:?}"
            );
        }

        for &lang in ResolvedLang::ALL {
            let prefix = tr(lang, TextKey::ToastRefreshComplete);

            // Connected multiple controllers
            let multi = refresh_done_fmt(lang, 2, 2, false);
            assert!(multi.starts_with(prefix), "({lang:?}) multi={multi}");
            assert!(multi.contains("2/2"), "({lang:?}) multi={multi}");

            // Connected partial controllers
            let partial = refresh_done_fmt(lang, 1, 2, false);
            assert!(partial.starts_with(prefix), "({lang:?}) partial={partial}");
            assert!(partial.contains("1/2"), "({lang:?}) partial={partial}");

            // Connected single controller
            let single = refresh_done_fmt(lang, 1, 1, false);
            assert!(single.starts_with(prefix), "({lang:?}) single={single}");
            assert!(single.contains("1/1"), "({lang:?}) single={single}");

            // Virtual / demo mode (regardless of connected count)
            let virt = refresh_done_fmt(lang, 2, 2, true);
            assert_eq!(virt, tr(lang, TextKey::ToastRefreshDoneVirtual));
            assert_eq!(
                refresh_done_fmt(lang, 0, 1, true),
                tr(lang, TextKey::ToastRefreshDoneVirtual)
            );

            // None connected (non-virtual)
            let none = refresh_done_fmt(lang, 0, 0, false);
            assert_eq!(none, tr(lang, TextKey::ToastRefreshDoneNone));
            assert_eq!(
                refresh_done_fmt(lang, 0, 2, false),
                tr(lang, TextKey::ToastRefreshDoneNone)
            );
        }

        // Exact English pluralization check
        assert_eq!(
            refresh_done_fmt(ResolvedLang::EnUs, 2, 2, false),
            "Refresh complete: 2/2 devices ready"
        );
        assert_eq!(
            refresh_done_fmt(ResolvedLang::EnUs, 1, 1, false),
            "Refresh complete: 1/1 device ready"
        );
        assert_eq!(
            refresh_done_fmt(ResolvedLang::ZhCn, 2, 2, false),
            "刷新完成：2/2 台设备已就绪"
        );
        assert_eq!(
            refresh_done_fmt(ResolvedLang::ZhTw, 2, 2, false),
            "重新整理完成：2/2 台裝置已就緒"
        );
        assert_eq!(
            refresh_done_fmt(ResolvedLang::JaJp, 2, 2, false),
            "更新完了：2/2 台のデバイスが準備完了"
        );
    }

    #[test]
    fn pawnio_keys_are_registered_and_localized_across_all_languages() {
        const PAWNIO_KEYS: &[TextKey] = &[
            TextKey::SwitchPawnIo,
            TextKey::DescPawnIo,
            TextKey::PawnIoStatusDisabled,
            TextKey::PawnIoStatusConnected,
            TextKey::PawnIoStatusDriverMissing,
            TextKey::PawnIoStatusModulesMissing,
            TextKey::PawnIoStatusError,
            TextKey::PawnIoStageDownloadingDriver,
            TextKey::PawnIoStageInstallingDriver,
            TextKey::PawnIoStageDownloadingModules,
            TextKey::PawnIoStageUninstalling,
            TextKey::BtnInstallPawnIo,
            TextKey::BtnRetryInstall,
            TextKey::BtnUninstallPawnIo,
            TextKey::ToastPawnIoEnabled,
            TextKey::ToastPawnIoDisabled,
            TextKey::ToastPawnIoInstallSuccess,
            TextKey::ToastPawnIoInstallCancelled,
            TextKey::ToastPawnIoInstallFailed,
            TextKey::ToastPawnIoUninstallDone,
            TextKey::TelemetryPawnIoDriverMissingHint,
            TextKey::TelemetryPawnIoModulesMissingHint,
            TextKey::TelemetryPawnIoErrorHint,
        ];
        for &key in PAWNIO_KEYS {
            assert!(
                TextKey::ALL.contains(&key),
                "PawnIO TextKey missing from TextKey::ALL: {key:?}"
            );
            for &lang in ResolvedLang::ALL {
                assert!(
                    !tr(lang, key).trim().is_empty(),
                    "Empty translation for ({lang:?}, {key:?})"
                );
            }
        }
    }

    #[test]
    fn bios_fan_curve_keys_are_registered_and_localized_across_all_languages() {
        const BIOS_KEYS: &[TextKey] = &[
            TextKey::SectionBiosFanCurves,
            TextKey::BiosFanSourceLabel,
            TextKey::BiosFanLowLimitLabel,
            TextKey::BiosFanPresetManagedHint,
            TextKey::BiosFanReadOnlyBadge,
            TextKey::BiosFanSuperIoBadge,
            TextKey::TelemetryIdleHeadersLabel,
            TextKey::TelemetryPumpBadge,
        ];
        for &key in BIOS_KEYS {
            assert!(
                TextKey::ALL.contains(&key),
                "BIOS Fan Curve TextKey missing from TextKey::ALL: {key:?}"
            );
            for &lang in ResolvedLang::ALL {
                assert!(
                    !tr(lang, key).trim().is_empty(),
                    "Empty translation for ({lang:?}, {key:?})"
                );
            }
        }
    }

    #[test]
    fn about_showcase_keys_are_registered_and_localized_across_all_languages() {
        const ABOUT_KEYS: &[TextKey] = &[
            TextKey::NavAbout,
            TextKey::AboutDescription,
            TextKey::AboutPageSubtitle,
            TextKey::AboutVersion,
            TextKey::AboutTagline,
            TextKey::AboutOpenSourceBadge,
            TextKey::AboutBadgeMitLicense,
            TextKey::AboutBtnGitHub,
            TextKey::AboutBtnReleases,
            TextKey::AboutBtnIssues,
            TextKey::AboutBtnCopyUrl,
            TextKey::AboutLabelAuthor,
            TextKey::AboutLabelRepository,
            TextKey::AboutLabelLicense,
            TextKey::AboutLabelRuntime,
            TextKey::AboutLabelTelemetry,
            TextKey::AboutLabelConfigPath,
            TextKey::AboutArchUserMode,
            TextKey::AboutArchPawnIo,
            TextKey::AboutSectionCapabilities,
            TextKey::AboutHighlightEngineTitle,
            TextKey::AboutHighlightEngineBody,
            TextKey::AboutHighlightSyncTitle,
            TextKey::AboutHighlightSyncBody,
            TextKey::AboutHighlight3dTitle,
            TextKey::AboutHighlight3dBody,
            TextKey::AboutHighlightPresetsTitle,
            TextKey::AboutHighlightPresetsBody,
            TextKey::AboutHighlightCurvesTitle,
            TextKey::AboutHighlightCurvesBody,
            TextKey::AboutHighlightSafeTitle,
            TextKey::AboutHighlightSafeBody,
            TextKey::AboutSectionCompatibility,
            TextKey::AboutCompatMbLabel,
            TextKey::AboutCompatMbValue,
            TextKey::AboutCompatGpuLabel,
            TextKey::AboutCompatGpuValue,
            TextKey::AboutCompatFanLabel,
            TextKey::AboutCompatFanValue,
            TextKey::AboutCompatSysLabel,
            TextKey::AboutCompatSysValue,
            TextKey::AboutSectionProject,
            TextKey::AboutSectionTips,
            TextKey::AboutTipHotkeyTitle,
            TextKey::AboutTipHotkeyBody,
            TextKey::AboutTipOrbitTitle,
            TextKey::AboutTipOrbitBody,
            TextKey::AboutTipSandboxTitle,
            TextKey::AboutTipSandboxBody,
            TextKey::AboutCommunityTitle,
            TextKey::AboutCommunityBody,
            TextKey::ToastRepoUrlCopied,
        ];
        assert_eq!(tr(ResolvedLang::ZhCn, TextKey::NavAbout), "关于应用");
        assert_eq!(tr(ResolvedLang::EnUs, TextKey::NavAbout), "About");
        assert_eq!(tr(ResolvedLang::ZhTw, TextKey::NavAbout), "關於應用");
        assert_eq!(tr(ResolvedLang::JaJp, TextKey::NavAbout), "このアプリについて");

        for &key in ABOUT_KEYS {
            assert!(
                TextKey::ALL.contains(&key),
                "About showcase TextKey missing from TextKey::ALL: {key:?}"
            );
            for &lang in ResolvedLang::ALL {
                let value = tr(lang, key);
                assert!(
                    !value.trim().is_empty(),
                    "Empty translation for ({lang:?}, {key:?})"
                );
            }
        }
        for &lang in ResolvedLang::ALL {
            assert!(
                tr(lang, TextKey::AboutHighlightSyncBody).contains("128"),
                "AboutHighlightSyncBody should mention 128 presets for {lang:?}"
            );
            assert!(
                !tr(lang, TextKey::AboutHighlightEngineBody).contains("0%"),
                "AboutHighlightEngineBody must not claim 0% metrics for {lang:?}"
            );
        }
    }

    #[test]
    fn typography_keys_are_registered_and_localized_across_all_languages() {
        const TYPOGRAPHY_KEYS: &[TextKey] = &[
            TextKey::SettingsGroupTypography,
            TextKey::LabelFontPreset,
            TextKey::LabelFontScale,
            TextKey::LabelCustomFont,
            TextKey::BadgeRecommended,
            TextKey::FontPresetModernSansTitle,
            TextKey::FontPresetModernSansDesc,
            TextKey::FontPresetNotoSansTitle,
            TextKey::FontPresetNotoSansDesc,
            TextKey::FontPresetTechGeometricTitle,
            TextKey::FontPresetTechGeometricDesc,
            TextKey::FontPresetDevMonoTitle,
            TextKey::FontPresetDevMonoDesc,
            TextKey::FontPresetEditorialSerifTitle,
            TextKey::FontPresetEditorialSerifDesc,
            TextKey::FontScaleCompact,
            TextKey::FontScaleStandard,
            TextKey::FontScaleComfortable,
            TextKey::FontScaleLarge,
            TextKey::BtnImportFontFile,
            TextKey::BtnBrowseSystemFonts,
            TextKey::BtnHideSystemFonts,
            TextKey::BtnResetFontDefault,
            TextKey::PlaceholderSearchFonts,
            TextKey::FontSpecimenLabel,
            TextKey::FontSpecimenHeadline,
            TextKey::FontSpecimenBody,
            TextKey::FontNoMatches,
            TextKey::FontActiveCustomLabel,
            TextKey::ToastFontUpdated,
            TextKey::ToastFontReset,
            TextKey::ToastFontImportFailed,
        ];
        for &key in TYPOGRAPHY_KEYS {
            assert!(
                TextKey::ALL.contains(&key),
                "Typography TextKey missing from TextKey::ALL: {key:?}"
            );
            for &lang in ResolvedLang::ALL {
                let value = tr(lang, key);
                assert!(
                    !value.trim().is_empty(),
                    "Empty translation for ({lang:?}, {key:?})"
                );
            }
        }
    }

    #[test]
    fn orbit_view_keys_and_click_hint_localized_across_all_languages() {
        const ORBIT_KEYS: &[TextKey] = &[
            TextKey::BtnResetView,
            TextKey::BtnAutoOrbit,
            TextKey::BtnStopOrbit,
            TextKey::PreviewClickHint,
        ];
        for &key in ORBIT_KEYS {
            assert!(
                TextKey::ALL.contains(&key),
                "Orbit TextKey missing from TextKey::ALL: {key:?}"
            );
            for &lang in ResolvedLang::ALL {
                let value = tr(lang, key);
                assert!(
                    !value.trim().is_empty(),
                    "Empty translation for ({lang:?}, {key:?})"
                );
            }
        }

        assert_eq!(
            tr(ResolvedLang::ZhCn, TextKey::PreviewClickHint),
            "拖拽 360° 旋转视角 · 点击配件直接调光"
        );
        assert_eq!(
            tr(ResolvedLang::EnUs, TextKey::PreviewClickHint),
            "Drag to orbit 360° · Click any component to edit lighting"
        );
        assert_eq!(
            tr(ResolvedLang::ZhTw, TextKey::PreviewClickHint),
            "拖曳 360° 旋轉視角 · 點擊配件直接調光"
        );
        assert_eq!(
            tr(ResolvedLang::JaJp, TextKey::PreviewClickHint),
            "ドラッグで360°回転 · パーツをクリックして調光"
        );

        assert_eq!(tr(ResolvedLang::ZhCn, TextKey::BtnResetView), "复位视角");
        assert_eq!(tr(ResolvedLang::EnUs, TextKey::BtnResetView), "Reset View");
        assert_eq!(tr(ResolvedLang::ZhTw, TextKey::BtnResetView), "重設視角");
        assert_eq!(tr(ResolvedLang::JaJp, TextKey::BtnResetView), "視点リセット");

        assert_eq!(tr(ResolvedLang::ZhCn, TextKey::BtnAutoOrbit), "自动旋转");
        assert_eq!(tr(ResolvedLang::EnUs, TextKey::BtnAutoOrbit), "Auto-Orbit");
        assert_eq!(tr(ResolvedLang::ZhTw, TextKey::BtnAutoOrbit), "自動旋轉");
        assert_eq!(tr(ResolvedLang::JaJp, TextKey::BtnAutoOrbit), "自動回転");

        assert_eq!(tr(ResolvedLang::ZhCn, TextKey::BtnStopOrbit), "停止旋转");
        assert_eq!(tr(ResolvedLang::EnUs, TextKey::BtnStopOrbit), "Pause Orbit");
        assert_eq!(tr(ResolvedLang::ZhTw, TextKey::BtnStopOrbit), "停止旋轉");
        assert_eq!(tr(ResolvedLang::JaJp, TextKey::BtnStopOrbit), "回転停止");
    }

    #[test]
    fn global_hotkey_keys_are_registered_and_localized_across_all_languages() {
        const HOTKEY_KEYS: &[TextKey] = &[
            TextKey::LabelGlobalHotkey,
            TextKey::HintGlobalHotkey,
            TextKey::HotkeyRecordingPrompt,
            TextKey::HotkeyRecordingHint,
            TextKey::HotkeyDisabledLabel,
            TextKey::HotkeyConflictHint,
            TextKey::HotkeyNeedsModifierToast,
            TextKey::ToastHotkeyUpdated,
            TextKey::ToastHotkeyDisabled,
            TextKey::ToastHotkeyConflict,
            TextKey::BtnClearHotkey,
            TextKey::BtnResetHotkey,
            TextKey::TooltipClickToEditHotkey,
        ];
        for &key in HOTKEY_KEYS {
            assert!(
                TextKey::ALL.contains(&key),
                "Hotkey TextKey missing from TextKey::ALL: {key:?}"
            );
            for &lang in ResolvedLang::ALL {
                let value = tr(lang, key);
                assert!(
                    !value.trim().is_empty(),
                    "Empty translation for ({lang:?}, {key:?})"
                );
            }
        }
    }

    #[test]
    fn custom_preset_rename_keys_are_registered_and_localized_across_all_languages() {
        const RENAME_KEYS: &[TextKey] = &[
            TextKey::ToastPresetRenamed,
            TextKey::ToastPresetNameEmpty,
            TextKey::PlaceholderRenamePreset,
            TextKey::TooltipRenamePreset,
            TextKey::TooltipDeletePreset,
            TextKey::TooltipConfirmRename,
            TextKey::TooltipCancelRename,
        ];
        for &key in RENAME_KEYS {
            assert!(
                TextKey::ALL.contains(&key),
                "Rename TextKey missing from TextKey::ALL: {key:?}"
            );
            for &lang in ResolvedLang::ALL {
                let value = tr(lang, key);
                assert!(
                    !value.trim().is_empty(),
                    "Empty translation for ({lang:?}, {key:?})"
                );
            }
        }
    }
}
