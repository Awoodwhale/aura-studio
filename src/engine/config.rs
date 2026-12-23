//! Persistent application configuration, dynamic multi-controller topology reconciliation,
//! studio effect settings, built-in preset catalog refresh, and lossless legacy config migration.

use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::hal::{DeviceTopology, ZoneCapability};
use crate::i18n::Language;

pub use crate::hal::ZoneKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    pub const BLACK: Self = Self::new(0, 0, 0);

    pub fn to_array(self) -> [u8; 3] {
        [self.r, self.g, self.b]
    }

    pub fn to_hex(self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }

    pub fn from_hex(s: &str) -> Option<Self> {
        let hex = s.trim().trim_start_matches('#');
        if hex.len() != 6 {
            return None;
        }
        let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
        let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
        let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
        Some(Self { r, g, b })
    }

    pub fn scale(self, factor: f32) -> Self {
        let f = factor.clamp(0.0, 1.0);
        Self {
            r: ((self.r as f32) * f).round().clamp(0.0, 255.0) as u8,
            g: ((self.g as f32) * f).round().clamp(0.0, 255.0) as u8,
            b: ((self.b as f32) * f).round().clamp(0.0, 255.0) as u8,
        }
    }
}

/// UI category grouping for the 14 studio effect modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum EffectCategory {
    #[default]
    All,
    Essential,
    Ambient,
    Dynamic,
    Reactive,
}

impl EffectCategory {
    pub const ALL: &'static [EffectCategory] = &[
        EffectCategory::All,
        EffectCategory::Essential,
        EffectCategory::Ambient,
        EffectCategory::Dynamic,
        EffectCategory::Reactive,
    ];
}

/// All 14 studio lighting effects supported by Aura Studio.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EffectMode {
    // Essential
    Static,
    Breathing,
    ColorCycle,
    Off,
    // Ambient
    AuroraSilk,
    GradientFlow,
    PlasmaFlow,
    Starlight,
    // Dynamic
    RainbowWave,
    NeonPulse,
    Comet,
    CyberFire,
    // Reactive
    TemperatureSync,
    AudioReactive,
}

impl EffectMode {
    pub const ALL: &'static [EffectMode] = &[
        EffectMode::Static,
        EffectMode::Breathing,
        EffectMode::ColorCycle,
        EffectMode::Off,
        EffectMode::AuroraSilk,
        EffectMode::GradientFlow,
        EffectMode::PlasmaFlow,
        EffectMode::Starlight,
        EffectMode::RainbowWave,
        EffectMode::NeonPulse,
        EffectMode::Comet,
        EffectMode::CyberFire,
        EffectMode::TemperatureSync,
        EffectMode::AudioReactive,
    ];

    pub fn id(self) -> &'static str {
        match self {
            EffectMode::Static => "static",
            EffectMode::Breathing => "breathing",
            EffectMode::ColorCycle => "color-cycle",
            EffectMode::Off => "off",
            EffectMode::AuroraSilk => "aurora-silk",
            EffectMode::GradientFlow => "gradient-flow",
            EffectMode::PlasmaFlow => "plasma-flow",
            EffectMode::Starlight => "starlight",
            EffectMode::RainbowWave => "rainbow-wave",
            EffectMode::NeonPulse => "neon-pulse",
            EffectMode::Comet => "comet",
            EffectMode::CyberFire => "cyber-fire",
            EffectMode::TemperatureSync => "temperature-sync",
            EffectMode::AudioReactive => "audio-reactive",
        }
    }

    pub fn category(self) -> EffectCategory {
        match self {
            EffectMode::Static
            | EffectMode::Breathing
            | EffectMode::ColorCycle
            | EffectMode::Off => EffectCategory::Essential,
            EffectMode::AuroraSilk
            | EffectMode::GradientFlow
            | EffectMode::PlasmaFlow
            | EffectMode::Starlight => EffectCategory::Ambient,
            EffectMode::RainbowWave
            | EffectMode::NeonPulse
            | EffectMode::Comet
            | EffectMode::CyberFire => EffectCategory::Dynamic,
            EffectMode::TemperatureSync | EffectMode::AudioReactive => EffectCategory::Reactive,
        }
    }

    pub fn is_animated(self) -> bool {
        !matches!(self, EffectMode::Static | EffectMode::Off)
    }

    pub fn uses_primary_color(self) -> bool {
        !matches!(
            self,
            EffectMode::RainbowWave | EffectMode::ColorCycle | EffectMode::Off
        )
    }

    pub fn uses_secondary_color(self) -> bool {
        !matches!(
            self,
            EffectMode::Static
                | EffectMode::RainbowWave
                | EffectMode::ColorCycle
                | EffectMode::Off
        )
    }

    pub fn uses_tertiary_color(self) -> bool {
        matches!(
            self,
            EffectMode::AuroraSilk
                | EffectMode::GradientFlow
                | EffectMode::PlasmaFlow
                | EffectMode::Starlight
                | EffectMode::NeonPulse
                | EffectMode::Comet
                | EffectMode::CyberFire
                | EffectMode::TemperatureSync
                | EffectMode::AudioReactive
        )
    }
}

/// Telemetry sensor driving `EffectMode::TemperatureSync`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum TempSource {
    #[default]
    Gpu,
    CpuLoad,
}

fn default_tertiary() -> Rgb {
    Rgb::new(0x1E, 0x1B, 0x4B) // #1E1B4B
}
fn default_scale() -> u8 {
    100
}
fn default_zone_phase() -> u8 {
    18
}
fn default_smoothness() -> u8 {
    65
}
fn default_cool_c() -> u8 {
    38
}
fn default_hot_c() -> u8 {
    82
}
fn default_audio_sensitivity() -> u8 {
    100
}
fn default_true() -> bool {
    true
}
fn default_max_leds() -> u16 {
    120
}

/// Per-effect lighting configuration. Optional fields use `#[serde(default)]`
/// for lossless deserialization of older config files.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EffectConfig {
    pub mode: EffectMode,
    pub primary: Rgb,
    pub secondary: Rgb,
    #[serde(default = "default_tertiary")]
    pub tertiary: Rgb,
    /// 0..=100
    pub brightness: u8,
    /// 1..=100
    pub speed: u8,
    #[serde(default)]
    pub reverse: bool,
    /// Spatial wave density: 20..=200 (default 100 = 1.0x)
    #[serde(default = "default_scale")]
    pub scale: u8,
    /// Per-zone phase stagger: 0..=100 (default 18)
    #[serde(default = "default_zone_phase")]
    pub zone_phase: u8,
    /// Curve easing / softness: 0..=100 (default 65)
    #[serde(default = "default_smoothness")]
    pub smoothness: u8,
    #[serde(default)]
    pub temp_source: TempSource,
    /// Cool threshold in deg C (default 38)
    #[serde(default = "default_cool_c")]
    pub cool_c: u8,
    /// Hot threshold in deg C (default 82)
    #[serde(default = "default_hot_c")]
    pub hot_c: u8,
    /// Audio gain multiplier: 20..=200 (default 100 = 1.0x)
    #[serde(default = "default_audio_sensitivity")]
    pub audio_sensitivity: u8,
}

impl Default for EffectConfig {
    fn default() -> Self {
        Self {
            mode: EffectMode::AuroraSilk,
            primary: Rgb::new(0x00, 0xF5, 0xD4),
            secondary: Rgb::new(0x00, 0xBB, 0xF9),
            tertiary: Rgb::new(0x7B, 0x2C, 0xBF),
            brightness: 85,
            speed: 32,
            reverse: false,
            scale: 90,
            zone_phase: 20,
            smoothness: 80,
            temp_source: TempSource::Gpu,
            cool_c: 38,
            hot_c: 82,
            audio_sensitivity: 100,
        }
    }
}

/// Visual mounting orientation inside the interactive 3D PC chassis preview.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum ChassisMount {
    #[default]
    Auto,
    Rear,
    Top,
    Side,
    Bottom,
    Front,
    GpuHorizontal,
    GpuVertical,
}

impl ChassisMount {
    pub const FAN_MOUNTS: &'static [ChassisMount] = &[
        ChassisMount::Auto,
        ChassisMount::Rear,
        ChassisMount::Top,
        ChassisMount::Side,
        ChassisMount::Bottom,
        ChassisMount::Front,
    ];

    pub const GPU_MOUNTS: &'static [ChassisMount] = &[
        ChassisMount::GpuHorizontal,
        ChassisMount::GpuVertical,
    ];
}

/// User-adjustable 3D chassis visual width & height proportions (persisted in `config.json`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ChassisProportions {
    /// Width scale factor (`0.58..=1.35`, default `0.64` ≈ compact MATX panoramic ratio).
    #[serde(default = "default_chassis_width")]
    pub width: f32,
    /// Height scale factor (`0.78..=1.32`, default `0.88`).
    #[serde(default = "default_chassis_height")]
    pub height: f32,
}

fn default_chassis_width() -> f32 {
    0.64
}

fn default_chassis_height() -> f32 {
    0.88
}

impl Default for ChassisProportions {
    fn default() -> Self {
        Self {
            width: default_chassis_width(),
            height: default_chassis_height(),
        }
    }
}

impl ChassisProportions {
    pub const COMPACT: Self = Self {
        width: 0.64,
        height: 0.88,
    };
    pub const MID_TOWER: Self = Self {
        width: 0.82,
        height: 1.05,
    };
    pub const WIDE_SHOWCASE: Self = Self {
        width: 1.16,
        height: 1.08,
    };

    pub fn clamped(width: f32, height: f32) -> Self {
        Self {
            width: if width.is_finite() {
                width.clamp(0.58, 1.35)
            } else {
                default_chassis_width()
            },
            height: if height.is_finite() {
                height.clamp(0.78, 1.32)
            } else {
                default_chassis_height()
            },
        }
    }
}

/// Persisted 3D chassis position & mounting style for a lighting zone.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ChassisSlotLayout {
    /// Normalized X position inside the 3D chassis interior (`0.08..=0.92`).
    pub x: f32,
    /// Normalized Y position inside the 3D chassis interior (`0.10..=0.90`).
    pub y: f32,
    #[serde(default)]
    pub mount: ChassisMount,
}

impl ChassisSlotLayout {
    pub fn clamped(x: f32, y: f32, mount: ChassisMount) -> Self {
        Self {
            x: if x.is_finite() {
                x.clamp(0.08, 0.92)
            } else {
                0.50
            },
            y: if y.is_finite() {
                y.clamp(0.10, 0.90)
            } else {
                0.50
            },
            mount,
        }
    }
}

/// User-editable lighting zone bound dynamically to a controller's `ZoneDescriptor`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ZoneConfig {
    pub id: String,
    #[serde(default)]
    pub controller_id: String,
    pub hw_channel: u8,
    pub name: String,
    #[serde(default)]
    pub kind: ZoneKind,
    pub enabled: bool,
    /// Visual units (fans / rings / pumps) shown in live preview: 0..=8
    pub device_count: u8,
    /// Active LEDs rendered on this zone
    pub led_count: u16,
    /// Maximum hardware LEDs supported on this zone
    #[serde(default = "default_max_leds")]
    pub max_leds: u16,
    /// True when multiple units on a splitter/hub mirror identical LED indices
    #[serde(default = "default_true")]
    pub parallel_units: bool,
    pub effect: EffectConfig,
    /// Optional custom 3D chassis position & mount orientation edited by the user.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layout: Option<ChassisSlotLayout>,
}

/// Aesthetic lighting preset supporting global sync, dual-zone fan+GPU contrast,
/// and GPU-exclusive single-zone presets.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Preset {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub vibe_tags: Vec<String>,
    pub sync_all: bool,
    pub global_effect: EffectConfig,
    /// When `true`, applying this preset targets `ZoneKind::Gpu` zones without disturbing case fans.
    #[serde(default)]
    pub gpu_only: bool,
    /// Optional dedicated GPU effect for dual-zone Fan+GPU contrasting whole-rig presets.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gpu_effect: Option<EffectConfig>,
    #[serde(default)]
    pub zone_effects: Vec<(String, EffectConfig)>,
    /// Legacy v1 field retained solely for lossless deserialization of v1 configs.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub channel_effects: Vec<EffectConfig>,
}

impl Preset {
    pub fn is_builtin(&self) -> bool {
        crate::engine::presets_catalog::is_builtin_preset_id(&self.id)
            || BUILTIN_V1_PRESET_IDS.contains(&self.id.as_str())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum CloseBehavior {
    #[default]
    MinimizeToTray,
    QuitApp,
}

/// Application visual color scheme preference persisted in `config.json`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum AppTheme {
    System,
    #[default]
    Dark,
    Light,
}

impl AppTheme {
    pub const ALL: &'static [AppTheme] = &[AppTheme::System, AppTheme::Dark, AppTheme::Light];
}

/// Curated UI typography presets persisted in `config.json`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum FontPreset {
    #[default]
    ModernSans,
    NotoSans,
    TechGeometric,
    DevMono,
    EditorialSerif,
    Custom,
}

impl FontPreset {
    pub const BUILTIN: &'static [FontPreset] = &[
        FontPreset::ModernSans,
        FontPreset::NotoSans,
        FontPreset::TechGeometric,
        FontPreset::DevMono,
        FontPreset::EditorialSerif,
    ];

    pub const ALL: &'static [FontPreset] = &[
        FontPreset::ModernSans,
        FontPreset::NotoSans,
        FontPreset::TechGeometric,
        FontPreset::DevMono,
        FontPreset::EditorialSerif,
        FontPreset::Custom,
    ];
}

/// Default system-wide lighting toggle shortcut in canonical NSH format.
pub const DEFAULT_GLOBAL_HOTKEY: &str = "ctrl+alt+l";

fn default_global_hotkey() -> String {
    DEFAULT_GLOBAL_HOTKEY.to_string()
}

/// Result of inspecting a keyboard press while recording a custom global hotkey.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HotkeyCaptureOutcome {
    /// Modifier-only press (Ctrl / Alt / Shift / Win) — keep waiting for the primary key.
    IgnoreModifierOnly,
    /// Bare Escape — cancel recording without modifying the saved shortcut.
    Cancel,
    /// Bare Backspace / Delete — clear and disable the global shortcut.
    Clear,
    /// Key requires a modifier (Ctrl / Alt / Shift / Win) unless it is F1–F24.
    NeedsModifier,
    /// Valid canonical NSH keystroke ready to persist and register (e.g. `"ctrl+shift+k"`).
    Captured(String),
}

fn canonical_key_token(key: nsh_core::desktop::Key) -> String {
    use nsh_core::desktop::Key;
    match key {
        Key::Char('=') => "=".to_string(),
        Key::Char(c) => c.to_ascii_lowercase().to_string(),
        Key::Space => "space".to_string(),
        Key::Enter => "enter".to_string(),
        Key::Escape => "escape".to_string(),
        Key::Tab => "tab".to_string(),
        Key::Backspace => "backspace".to_string(),
        Key::Delete => "delete".to_string(),
        Key::Insert => "insert".to_string(),
        Key::Up => "up".to_string(),
        Key::Down => "down".to_string(),
        Key::Left => "left".to_string(),
        Key::Right => "right".to_string(),
        Key::Home => "home".to_string(),
        Key::End => "end".to_string(),
        Key::PageUp => "pageup".to_string(),
        Key::PageDown => "pagedown".to_string(),
        Key::PrintScreen => "printscreen".to_string(),
        Key::F(n) => format!("f{n}"),
    }
}

/// Validate and normalize a user-configured global hotkey string into canonical NSH format.
///
/// - Empty / whitespace returns `Ok("")` (global hotkey disabled).
/// - Non-empty strings must parse via [`nsh_core::desktop::Shortcut::parse`] and include at least
///   one modifier (`ctrl`/`alt`/`shift`/`win`) or be an `F1`–`F24` function key.
pub fn normalize_global_hotkey(raw: &str) -> Result<String, &'static str> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(String::new());
    }
    let sc = nsh_core::desktop::Shortcut::parse(trimmed, false)
        .map_err(|_| "invalid shortcut syntax")?;
    let has_mod = sc.ctrl || sc.alt || sc.shift || sc.meta;
    let is_fn_key = matches!(sc.key, nsh_core::desktop::Key::F(1..=24));
    if !has_mod && !is_fn_key {
        return Err("modifier required");
    }
    let mut parts: Vec<String> = Vec::with_capacity(5);
    if sc.ctrl {
        parts.push("ctrl".to_string());
    }
    if sc.alt {
        parts.push("alt".to_string());
    }
    if sc.shift {
        parts.push("shift".to_string());
    }
    if sc.meta {
        parts.push("win".to_string());
    }
    parts.push(canonical_key_token(sc.key));
    Ok(parts.join("+"))
}

fn format_global_hotkey_joined(raw: &str, sep: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let sc = nsh_core::desktop::Shortcut::parse(trimmed, false).ok()?;
    let mut parts: Vec<String> = Vec::with_capacity(5);
    if sc.ctrl {
        parts.push("Ctrl".to_string());
    }
    if sc.alt {
        parts.push("Alt".to_string());
    }
    if sc.shift {
        parts.push("Shift".to_string());
    }
    if sc.meta {
        parts.push("Win".to_string());
    }
    parts.push(sc.key.label());
    Some(parts.join(sep))
}

/// Format a configured global hotkey for spacious UI keycap chips (e.g. `"Ctrl + Alt + L"`).
/// Returns `None` when disabled or invalid.
pub fn format_global_hotkey_display(raw: &str) -> Option<String> {
    format_global_hotkey_joined(raw, " + ")
}

/// Format a configured global hotkey compactly for native Win32 menus (e.g. `"Ctrl+Alt+L"`).
pub fn format_global_hotkey_compact(raw: &str) -> Option<String> {
    format_global_hotkey_joined(raw, "+")
}

fn dom_code_to_key_token(code: &str) -> Option<String> {
    if let Some(rest) = code.strip_prefix("Key") {
        if rest.len() == 1 && rest.as_bytes()[0].is_ascii_alphabetic() {
            return Some(rest.to_ascii_lowercase());
        }
    }
    if let Some(rest) = code.strip_prefix("Digit") {
        if rest.len() == 1 && rest.as_bytes()[0].is_ascii_digit() {
            return Some(rest.to_string());
        }
    }
    if let Some(rest) = code.strip_prefix('F') {
        if let Ok(n) = rest.parse::<u8>() {
            if (1..=24).contains(&n) {
                return Some(format!("f{n}"));
            }
        }
    }
    match code {
        "Space" => Some("space".to_string()),
        "Enter" | "NumpadEnter" => Some("enter".to_string()),
        "Tab" => Some("tab".to_string()),
        "Escape" => Some("escape".to_string()),
        "Backspace" => Some("backspace".to_string()),
        "Delete" => Some("delete".to_string()),
        "Insert" => Some("insert".to_string()),
        "ArrowUp" => Some("up".to_string()),
        "ArrowDown" => Some("down".to_string()),
        "ArrowLeft" => Some("left".to_string()),
        "ArrowRight" => Some("right".to_string()),
        "Home" => Some("home".to_string()),
        "End" => Some("end".to_string()),
        "PageUp" => Some("pageup".to_string()),
        "PageDown" => Some("pagedown".to_string()),
        "PrintScreen" => Some("printscreen".to_string()),
        "Minus" => Some("minus".to_string()),
        "Equal" => Some("plus".to_string()),
        "BracketLeft" => Some("[".to_string()),
        "BracketRight" => Some("]".to_string()),
        "Backslash" => Some("\\".to_string()),
        "Semicolon" => Some(";".to_string()),
        "Quote" => Some("'".to_string()),
        "Comma" => Some(",".to_string()),
        "Period" => Some(".".to_string()),
        "Slash" => Some("/".to_string()),
        "Backquote" => Some("`".to_string()),
        _ => None,
    }
}

fn dom_key_to_key_token(key: &str) -> Option<String> {
    let trimmed = key.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("unidentified") {
        return None;
    }
    if trimmed == " " {
        return Some("space".to_string());
    }
    if trimmed.len() == 1 {
        let c = trimmed.as_bytes()[0] as char;
        if let Some(unshifted) = match c {
            '~' => Some("`"),
            '!' => Some("1"),
            '@' => Some("2"),
            '#' => Some("3"),
            '$' => Some("4"),
            '%' => Some("5"),
            '^' => Some("6"),
            '&' => Some("7"),
            '*' => Some("8"),
            '(' => Some("9"),
            ')' => Some("0"),
            '_' => Some("minus"),
            '+' => Some("plus"),
            '{' => Some("["),
            '}' => Some("]"),
            '|' => Some("\\"),
            ':' => Some(";"),
            '"' => Some("'"),
            '<' => Some(","),
            '>' => Some("."),
            '?' => Some("/"),
            _ => None,
        } {
            return Some(unshifted.to_string());
        }
        if c.is_ascii_graphic() {
            return Some(trimmed.to_ascii_lowercase());
        }
        return None;
    }
    let lower = trimmed.to_ascii_lowercase();
    if let Some(rest) = lower.strip_prefix('f') {
        if let Ok(n) = rest.parse::<u8>() {
            if (1..=24).contains(&n) {
                return Some(format!("f{n}"));
            }
        }
    }
    match lower.as_str() {
        "space" | "spacebar" => Some("space".to_string()),
        "enter" | "return" => Some("enter".to_string()),
        "tab" => Some("tab".to_string()),
        "escape" | "esc" => Some("escape".to_string()),
        "backspace" => Some("backspace".to_string()),
        "delete" | "del" => Some("delete".to_string()),
        "insert" => Some("insert".to_string()),
        "arrowup" | "up" => Some("up".to_string()),
        "arrowdown" | "down" => Some("down".to_string()),
        "arrowleft" | "left" => Some("left".to_string()),
        "arrowright" | "right" => Some("right".to_string()),
        "home" => Some("home".to_string()),
        "end" => Some("end".to_string()),
        "pageup" => Some("pageup".to_string()),
        "pagedown" => Some("pagedown".to_string()),
        "printscreen" => Some("printscreen".to_string()),
        _ => None,
    }
}

fn is_modifier_only_key(key: &str, code: &str) -> bool {
    matches!(
        code,
        "ControlLeft"
            | "ControlRight"
            | "AltLeft"
            | "AltRight"
            | "ShiftLeft"
            | "ShiftRight"
            | "MetaLeft"
            | "MetaRight"
            | "OSLeft"
            | "OSRight"
    ) || matches!(
        key.to_ascii_lowercase().as_str(),
        "control" | "ctrl" | "alt" | "altgraph" | "shift" | "meta" | "os" | "super"
    )
}

/// Convert a hardware `KeyEvent` into a [`HotkeyCaptureOutcome`] while recording in Settings.
///
/// Prefers physical DOM `code` (`"KeyL"`, `"Digit1"`, `"F9"`) over logical `key` so holding
/// `Ctrl+Alt` or `Shift` still resolves the exact unshifted base key on Windows.
pub fn capture_hotkey_from_key_event(
    key: &str,
    code: &str,
    ctrl: bool,
    alt: bool,
    shift: bool,
    meta: bool,
) -> HotkeyCaptureOutcome {
    if is_modifier_only_key(key, code) {
        return HotkeyCaptureOutcome::IgnoreModifierOnly;
    }

    let token = dom_code_to_key_token(code).or_else(|| dom_key_to_key_token(key));
    let Some(token) = token else {
        return HotkeyCaptureOutcome::IgnoreModifierOnly;
    };

    let has_mod = ctrl || alt || shift || meta;
    if !has_mod && token == "escape" {
        return HotkeyCaptureOutcome::Cancel;
    }
    if !has_mod && (token == "backspace" || token == "delete") {
        return HotkeyCaptureOutcome::Clear;
    }

    let mut parts: Vec<String> = Vec::with_capacity(5);
    if ctrl {
        parts.push("ctrl".to_string());
    }
    if alt {
        parts.push("alt".to_string());
    }
    if shift {
        parts.push("shift".to_string());
    }
    if meta {
        parts.push("win".to_string());
    }
    parts.push(token);
    let candidate = parts.join("+");

    match normalize_global_hotkey(&candidate) {
        Ok(canonical) if !canonical.is_empty() => HotkeyCaptureOutcome::Captured(canonical),
        Err("modifier required") => HotkeyCaptureOutcome::NeedsModifier,
        _ => HotkeyCaptureOutcome::IgnoreModifierOnly,
    }
}

/// Minimum global UI font scale percentage supported by the continuous slider.
pub const FONT_SCALE_MIN_PCT: u16 = 80;
/// Default global UI font scale percentage.
pub const FONT_SCALE_DEFAULT_PCT: u16 = 100;
/// Maximum global UI font scale percentage supported by the continuous slider.
pub const FONT_SCALE_MAX_PCT: u16 = 135;

/// Global UI font-scale quick preset persisted in `config.json`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum FontScalePreset {
    Compact,
    #[default]
    Standard,
    Comfortable,
    Large,
}

impl FontScalePreset {
    pub const ALL: &'static [FontScalePreset] = &[
        FontScalePreset::Compact,
        FontScalePreset::Standard,
        FontScalePreset::Comfortable,
        FontScalePreset::Large,
    ];

    pub const fn factor(self) -> f32 {
        match self {
            FontScalePreset::Compact => 0.92,
            FontScalePreset::Standard => 1.00,
            FontScalePreset::Comfortable => 1.08,
            FontScalePreset::Large => 1.15,
        }
    }

    pub const fn percent(self) -> u16 {
        match self {
            FontScalePreset::Compact => 92,
            FontScalePreset::Standard => 100,
            FontScalePreset::Comfortable => 108,
            FontScalePreset::Large => 115,
        }
    }

    /// Match an integer scale percentage back to its exact quick preset, if any.
    pub const fn from_percent(pct: u16) -> Option<Self> {
        match pct {
            92 => Some(FontScalePreset::Compact),
            100 => Some(FontScalePreset::Standard),
            108 => Some(FontScalePreset::Comfortable),
            115 => Some(FontScalePreset::Large),
            _ => None,
        }
    }
}

/// Legacy v1 channel schema used exclusively when migrating v1 `config.json`.
#[derive(Debug, Clone, Deserialize)]
struct LegacyChannelConfig {
    direct_channel: u8,
    name: String,
    enabled: bool,
    fan_count: u8,
    led_count: u16,
    parallel_fans: bool,
    effect: EffectConfig,
}

const BUILTIN_V1_PRESET_IDS: &[&str] = &[
    "aurora",
    "rainbow",
    "cyber-cyan",
    "crimson-comet",
    "warm-desk",
    "starlight",
    "night-off",
];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AppConfig {
    pub master_power: bool,
    pub sync_all: bool,
    pub global_effect: EffectConfig,
    #[serde(default)]
    pub zones: Vec<ZoneConfig>,
    pub active_preset_id: Option<String>,
    #[serde(default)]
    pub active_gpu_preset_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_preset_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_gpu_preset_id: Option<String>,
    #[serde(default = "builtin_presets")]
    pub presets: Vec<Preset>,
    #[serde(default = "default_true")]
    pub launch_minimized: bool,
    #[serde(default)]
    pub close_behavior: CloseBehavior,
    /// User-configurable system-wide toggle shortcut in canonical NSH format (e.g. `"ctrl+alt+l"`),
    /// or `""` when disabled.
    #[serde(default = "default_global_hotkey")]
    pub global_hotkey: String,
    #[serde(default)]
    pub language: Language,
    #[serde(default)]
    pub theme: AppTheme,
    #[serde(default)]
    pub font_preset: FontPreset,
    #[serde(default)]
    pub font_scale: FontScalePreset,
    /// Optional exact UI font scale percentage (`80..=135`); takes precedence over `font_scale` when set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub font_scale_pct: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_font_family: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_font_path: Option<String>,
    #[serde(default = "default_true")]
    pub gamma_correction: bool,
    #[serde(default)]
    pub demo_mode: bool,
    /// Optional signed PawnIO hardware telemetry backend (OFF by default for anti-cheat safety).
    #[serde(default)]
    pub pawnio_enabled: bool,
    #[serde(default)]
    pub preview_collapsed: bool,
    #[serde(default)]
    pub sidebar_collapsed: bool,
    /// User-resizable 3D chassis width & height proportions.
    #[serde(default)]
    pub chassis_proportions: ChassisProportions,
    /// Persisted zone preference cache across controller swaps and Demo Mode toggles.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub saved_zone_profiles: Vec<ZoneConfig>,
}

impl Default for AppConfig {
    fn default() -> Self {
        let presets = builtin_presets();
        let default_eff = presets
            .first()
            .map(|p| p.global_effect.clone())
            .unwrap_or_default();
        Self {
            master_power: true,
            sync_all: true,
            global_effect: default_eff,
            zones: Vec::new(),
            active_preset_id: Some("aurora-borealis".to_string()),
            active_gpu_preset_id: None,
            last_preset_id: Some("aurora-borealis".to_string()),
            last_gpu_preset_id: None,
            presets,
            launch_minimized: true,
            close_behavior: CloseBehavior::MinimizeToTray,
            global_hotkey: default_global_hotkey(),
            language: Language::Auto,
            theme: AppTheme::Dark,
            font_preset: FontPreset::ModernSans,
            font_scale: FontScalePreset::Standard,
            font_scale_pct: None,
            custom_font_family: None,
            custom_font_path: None,
            gamma_correction: true,
            demo_mode: false,
            pawnio_enabled: false,
            preview_collapsed: false,
            sidebar_collapsed: false,
            chassis_proportions: ChassisProportions::default(),
            saved_zone_profiles: Vec::new(),
        }
    }
}

/// Returns all canonical built-in presets from [`crate::engine::presets_catalog`].
pub fn builtin_presets() -> Vec<Preset> {
    crate::engine::presets_catalog::all_builtin_presets()
}

impl AppConfig {
    /// Effective clamped global UI font scale percentage (`80..=135`).
    pub fn effective_font_scale_pct(&self) -> u16 {
        self.font_scale_pct
            .unwrap_or_else(|| self.font_scale.percent())
            .clamp(FONT_SCALE_MIN_PCT, FONT_SCALE_MAX_PCT)
    }

    /// Effective global UI font scale multiplier (`0.80..=1.35`).
    pub fn effective_font_scale_factor(&self) -> f32 {
        (self.effective_font_scale_pct() as f32) / 100.0
    }

    pub fn config_path() -> PathBuf {
        let base = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        base.join("AuraStudio").join("config.json")
    }

    /// Heals empty or GBK/UTF-8 mojibake zone names (e.g. from legacy configs) into clean universal labels.
    fn sanitize_zone_name(id: &str, hw_channel: u8, name: &str) -> String {
        let trimmed = name.trim();
        let looks_garbled = trimmed.is_empty()
            || trimmed.contains('\u{FFFD}')
            || trimmed.contains('?')
            || trimmed.chars().any(|c| {
                ('\u{E000}'..='\u{F8FF}').contains(&c)
                    || matches!(c, '鍗' | '绌' | '涓' | '脳' | '' | '鎵' | '粍' | '哄' | '彛')
            });
        if !looks_garbled {
            return trimmed.to_string();
        }
        if id == "mb-fixed" || hw_channel == 0x04 {
            "Motherboard".to_string()
        } else if id.starts_with("gpu-") || id == "demo-gpu-rgb" {
            "GPU RGB".to_string()
        } else if id.starts_with("argb-") {
            format!("ARGB {}", hw_channel + 1)
        } else {
            id.to_string()
        }
    }

    /// Deserialize a current or legacy `config.json` string with lossless automatic migration
    /// and idempotent built-in preset catalog refresh.
    pub fn from_json_str(raw: &str) -> Result<Self, serde_json::Error> {
        let clean_raw = raw.trim_start_matches('\u{FEFF}');
        let mut value: serde_json::Value = serde_json::from_str(clean_raw)?;
        let legacy_channels: Option<Vec<LegacyChannelConfig>> = value
            .as_object_mut()
            .and_then(|obj| obj.remove("channels"))
            .and_then(|ch_val| serde_json::from_value(ch_val).ok());

        let mut cfg: AppConfig = serde_json::from_value(value)?;

        // Migrate v1 `channels: [ChannelConfig; 3]` -> v2 `zones: Vec<ZoneConfig>`
        if cfg.zones.is_empty() {
            if let Some(channels) = legacy_channels {
                cfg.zones = channels
                    .into_iter()
                    .map(|ch| {
                        let id = format!("argb-{}", ch.direct_channel);
                        let clean_name = Self::sanitize_zone_name(&id, ch.direct_channel, &ch.name);
                        ZoneConfig {
                            id,
                            controller_id: String::new(),
                            hw_channel: ch.direct_channel,
                            name: clean_name,
                            kind: ZoneKind::CaseFan,
                            enabled: ch.enabled,
                            device_count: ch.fan_count.min(8),
                            led_count: ch.led_count.clamp(1, 120),
                            max_leds: 120,
                            parallel_units: ch.parallel_fans,
                            effect: ch.effect,
                            layout: None,
                        }
                    })
                    .collect();
            }
        }

        // Normalize any leftover legacy `channel_effects` on loaded presets
        for preset in &mut cfg.presets {
            if preset.zone_effects.is_empty() && !preset.channel_effects.is_empty() {
                preset.zone_effects = preset
                    .channel_effects
                    .iter()
                    .enumerate()
                    .map(|(i, eff)| (format!("argb-{i}"), eff.clone()))
                    .collect();
            }
            preset.channel_effects.clear();
        }

        // Idempotent built-in preset refresh: guarantee every canonical built-in preset
        // while preserving every user custom preset and keeping `active_preset_id` valid.
        let mut custom_presets: Vec<Preset> = cfg
            .presets
            .into_iter()
            .filter(|p| !p.is_builtin())
            .map(|mut p| {
                if p.vibe_tags.is_empty() {
                    p.vibe_tags.push("Custom".to_string());
                }
                p
            })
            .collect();

        let mut merged = builtin_presets();
        merged.append(&mut custom_presets);
        cfg.presets = merged;

        if let Some(ref active_id) = cfg.active_preset_id {
            if !cfg.presets.iter().any(|p| p.id == *active_id) {
                cfg.active_preset_id = None;
            }
        }
        if let Some(ref active_gpu_id) = cfg.active_gpu_preset_id {
            if !cfg.presets.iter().any(|p| p.id == *active_gpu_id) {
                cfg.active_gpu_preset_id = None;
            }
        }
        if let Some(ref last_id) = cfg.last_preset_id {
            if !cfg.presets.iter().any(|p| p.id == *last_id) {
                cfg.last_preset_id = None;
            }
        }
        if let Some(ref last_gpu_id) = cfg.last_gpu_preset_id {
            if !cfg.presets.iter().any(|p| p.id == *last_gpu_id) {
                cfg.last_gpu_preset_id = None;
            }
        }
        if cfg.last_preset_id.is_none() && cfg.active_preset_id.is_some() {
            cfg.last_preset_id = cfg.active_preset_id.clone();
        }
        if cfg.last_gpu_preset_id.is_none() && cfg.active_gpu_preset_id.is_some() {
            cfg.last_gpu_preset_id = cfg.active_gpu_preset_id.clone();
        }

        // Normalize global hotkey (invalid/bare non-Fn keys fall back to default; empty stays disabled),
        // and clamp numeric UI scaling & 3D chassis bounds against hand-edited or corrupted JSON.
        cfg.global_hotkey = match normalize_global_hotkey(&cfg.global_hotkey) {
            Ok(canonical) => canonical,
            Err(_) => default_global_hotkey(),
        };
        cfg.font_scale_pct = cfg
            .font_scale_pct
            .map(|p| p.clamp(FONT_SCALE_MIN_PCT, FONT_SCALE_MAX_PCT));
        cfg.chassis_proportions =
            ChassisProportions::clamped(cfg.chassis_proportions.width, cfg.chassis_proportions.height);

        // Heal any corrupted mojibake names & enforce GPU kind on physical/demo GPU zones
        for zone in &mut cfg.zones {
            zone.name = Self::sanitize_zone_name(&zone.id, zone.hw_channel, &zone.name);
            if zone.id.starts_with("gpu-") || zone.id == "demo-gpu-rgb" {
                zone.kind = ZoneKind::Gpu;
            }
            zone.layout = zone
                .layout
                .map(|l| ChassisSlotLayout::clamped(l.x, l.y, l.mount));
        }
        for prof in &mut cfg.saved_zone_profiles {
            prof.name = Self::sanitize_zone_name(&prof.id, prof.hw_channel, &prof.name);
            if prof.id.starts_with("gpu-") || prof.id == "demo-gpu-rgb" {
                prof.kind = ZoneKind::Gpu;
            }
            prof.layout = prof
                .layout
                .map(|l| ChassisSlotLayout::clamped(l.x, l.y, l.mount));
        }

        Ok(cfg)
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        if let Ok(raw) = fs::read_to_string(&path) {
            if let Ok(cfg) = Self::from_json_str(&raw) {
                return cfg;
            }
        }
        Self::default()
    }

    pub fn save(&self) -> Result<(), String> {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("Failed to create config dir: {e}"))?;
        }
        let json =
            serde_json::to_string_pretty(self).map_err(|e| format!("Failed to serialize config: {e}"))?;
        fs::write(&path, json).map_err(|e| format!("Failed to write config: {e}"))
    }

    /// Merge dynamically discovered zones across one or more controllers with saved user
    /// preferences by `zone.id`.
    ///
    /// Flattens every controller's zones in order, stamps `zone.controller_id`, preserves custom
    /// names, LED counts, unit counts, `ZoneKind`, enabled flags, and per-zone effects across
    /// restarts and Demo Mode toggles, and provisions clean defaults for newly discovered zones
    /// (including `ZoneKind::Gpu`).
    pub fn reconcile_with_topologies(&mut self, topologies: &[&DeviceTopology]) {
        // Snapshot current active zones into the saved preference cache so toggling Demo Mode
        // or swapping controllers never discards user customization.
        for existing in &self.zones {
            if let Some(slot) = self
                .saved_zone_profiles
                .iter_mut()
                .find(|z| z.id == existing.id)
            {
                *slot = existing.clone();
            } else {
                self.saved_zone_profiles.push(existing.clone());
            }
        }

        let total_zones: usize = topologies.iter().map(|t| t.zones.len()).sum();
        let mut next_zones = Vec::with_capacity(total_zones);

        for topo in topologies {
            for desc in &topo.zones {
                let (cap_max_leds, cap_default_leds, is_fixed) = match desc.capability {
                    ZoneCapability::Addressable {
                        max_leds,
                        default_leds,
                    } => (max_leds.max(1), default_leds.clamp(1, max_leds.max(1)), false),
                    ZoneCapability::FixedMultiLed { led_count, .. } => {
                        let n = led_count.max(1);
                        (n, n, true)
                    }
                };

                let saved = self
                    .zones
                    .iter()
                    .find(|z| z.id == desc.id)
                    .or_else(|| self.saved_zone_profiles.iter().find(|z| z.id == desc.id))
                    .cloned();

                if let Some(mut user_zone) = saved {
                    user_zone.controller_id = topo.controller_id.clone();
                    user_zone.hw_channel = desc.hw_channel;
                    user_zone.max_leds = cap_max_leds;
                    user_zone.led_count = user_zone.led_count.clamp(1, cap_max_leds);
                    user_zone.device_count = user_zone.device_count.min(8);
                    if desc.kind == ZoneKind::Gpu {
                        user_zone.kind = ZoneKind::Gpu;
                        user_zone.device_count = 1;
                        user_zone.parallel_units = false;
                    }
                    user_zone.name =
                        Self::sanitize_zone_name(&user_zone.id, user_zone.hw_channel, &user_zone.name);
                    next_zones.push(user_zone);
                } else if desc.kind == ZoneKind::Gpu {
                    next_zones.push(ZoneConfig {
                        id: desc.id.clone(),
                        controller_id: topo.controller_id.clone(),
                        hw_channel: desc.hw_channel,
                        name: Self::sanitize_zone_name(&desc.id, desc.hw_channel, &desc.default_name),
                        kind: ZoneKind::Gpu,
                        enabled: true,
                        device_count: 1,
                        led_count: cap_default_leds,
                        max_leds: cap_max_leds,
                        parallel_units: false,
                        effect: self.global_effect.clone(),
                        layout: None,
                    });
                } else {
                    let default_units = if desc.id == "demo-fans" { 3 } else { 1 };
                    next_zones.push(ZoneConfig {
                        id: desc.id.clone(),
                        controller_id: topo.controller_id.clone(),
                        hw_channel: desc.hw_channel,
                        name: Self::sanitize_zone_name(&desc.id, desc.hw_channel, &desc.default_name),
                        kind: desc.kind,
                        enabled: true,
                        device_count: default_units,
                        led_count: cap_default_leds,
                        max_leds: cap_max_leds,
                        parallel_units: !is_fixed && matches!(desc.kind, ZoneKind::CaseFan),
                        effect: self.global_effect.clone(),
                        layout: None,
                    });
                }
            }
        }

        self.zones = next_zones;
    }

    /// Merge dynamically discovered single-controller zones (delegates to [`reconcile_with_topologies`]).
    pub fn reconcile_with_topology(&mut self, topo: &DeviceTopology) {
        self.reconcile_with_topologies(&[topo]);
    }

    pub fn effective_effect(&self, zone_idx: usize) -> EffectConfig {
        let Some(zone) = self.zones.get(zone_idx) else {
            return EffectConfig {
                mode: EffectMode::Off,
                ..self.global_effect.clone()
            };
        };
        if !self.master_power || !zone.enabled {
            return EffectConfig {
                mode: EffectMode::Off,
                ..self.global_effect.clone()
            };
        }
        if self.sync_all {
            self.global_effect.clone()
        } else {
            zone.effect.clone()
        }
    }

    pub fn needs_animation(&self) -> bool {
        if !self.master_power {
            return false;
        }
        if self.zones.is_empty() {
            return self.global_effect.mode.is_animated();
        }
        (0..self.zones.len())
            .any(|i| self.zones[i].enabled && self.effective_effect(i).mode.is_animated())
    }

    pub fn uses_temperature_sync(&self) -> bool {
        if !self.master_power {
            return false;
        }
        (0..self.zones.len()).any(|i| {
            self.zones[i].enabled && self.effective_effect(i).mode == EffectMode::TemperatureSync
        })
    }

    pub fn uses_audio_reactive(&self) -> bool {
        if !self.master_power {
            return false;
        }
        (0..self.zones.len()).any(|i| {
            self.zones[i].enabled && self.effective_effect(i).mode == EffectMode::AudioReactive
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::presets_catalog::{LEGACY_V2_PRESET_IDS, PRESET_CATALOG};
    use crate::hal::{
        DeviceDiagnostics, DeviceTopology, RgbController, VirtualDemoController,
        VirtualDemoGpuController, ZoneCapability, ZoneDescriptor,
    };

    #[test]
    fn migrate_legacy_12_presets_to_canonical_catalog_idempotently() {
        // Construct a legacy config snapshot containing only the original 12 built-ins
        // plus one user custom preset.
        let mut old_cfg = AppConfig::default();
        old_cfg.presets = builtin_presets()
            .into_iter()
            .filter(|p| LEGACY_V2_PRESET_IDS.contains(&p.id.as_str()))
            .collect();
        assert_eq!(old_cfg.presets.len(), 12);

        old_cfg.presets.push(Preset {
            id: "custom-user-777".to_string(),
            name: "My Custom Desk".to_string(),
            vibe_tags: vec!["Custom".to_string()],
            sync_all: true,
            global_effect: EffectConfig::default(),
            gpu_only: false,
            gpu_effect: None,
            zone_effects: Vec::new(),
            channel_effects: Vec::new(),
        });
        old_cfg.active_preset_id = Some("neon-tokyo".to_string());

        let json_legacy = serde_json::to_string(&old_cfg).unwrap();
        let migrated = AppConfig::from_json_str(&json_legacy).expect("legacy preset migration succeeds");

        // All canonical built-ins + 1 preserved custom preset
        assert_eq!(migrated.presets.len(), PRESET_CATALOG.len() + 1);
        for (idx, meta) in PRESET_CATALOG.iter().enumerate() {
            assert_eq!(migrated.presets[idx].id, meta.id);
            assert!(migrated.presets[idx].is_builtin());
        }
        let custom = migrated.presets.last().unwrap();
        assert_eq!(custom.id, "custom-user-777");
        assert_eq!(custom.name, "My Custom Desk");
        assert!(!custom.is_builtin());
        assert_eq!(migrated.active_preset_id.as_deref(), Some("neon-tokyo"));

        // Verify custom active_preset_id stays valid, while invalid/obsolete IDs reset to None
        let mut custom_active = migrated.clone();
        custom_active.active_preset_id = Some("custom-user-777".to_string());
        let roundtrip_custom =
            AppConfig::from_json_str(&serde_json::to_string(&custom_active).unwrap()).unwrap();
        assert_eq!(roundtrip_custom.presets, migrated.presets); // idempotent!
        assert_eq!(
            roundtrip_custom.active_preset_id.as_deref(),
            Some("custom-user-777")
        );

        let mut stale_active = migrated.clone();
        stale_active.active_preset_id = Some("aurora".to_string()); // obsolete v1 built-in ID
        let roundtrip_stale =
            AppConfig::from_json_str(&serde_json::to_string(&stale_active).unwrap()).unwrap();
        assert_eq!(roundtrip_stale.active_preset_id, None);
    }

    #[test]
    fn reconcile_with_multiple_topologies_stamps_controller_ids_and_gpu_defaults() {
        let mb_topo = DeviceTopology {
            controller_id: "asus-aura-1bed".to_string(),
            display_name: "ASUS TUF GAMING B850M-PLUS".to_string(),
            vendor: "ASUS".to_string(),
            is_virtual: false,
            diagnostics: DeviceDiagnostics::default(),
            zones: vec![
                ZoneDescriptor {
                    id: "argb-0".to_string(),
                    hw_channel: 0,
                    default_name: "ARGB 1".to_string(),
                    kind: ZoneKind::CaseFan,
                    capability: ZoneCapability::Addressable {
                        max_leds: 120,
                        default_leds: 20,
                    },
                },
                ZoneDescriptor {
                    id: "mb-fixed".to_string(),
                    hw_channel: 0x04,
                    default_name: "Motherboard".to_string(),
                    kind: ZoneKind::Motherboard,
                    capability: ZoneCapability::FixedMultiLed {
                        led_count: 5,
                        rgb_12v_headers: 1,
                    },
                },
            ],
        };

        let gpu_topo = DeviceTopology {
            controller_id: "nvapi-gpu-0".to_string(),
            display_name: "Gainward GeForce RTX 5070 Ti".to_string(),
            vendor: "Gainward".to_string(),
            is_virtual: false,
            diagnostics: DeviceDiagnostics::default(),
            zones: vec![ZoneDescriptor {
                id: "gpu-0-rgb".to_string(),
                hw_channel: 0,
                default_name: "RTX 5070 Ti".to_string(),
                kind: ZoneKind::Gpu,
                capability: ZoneCapability::FixedMultiLed {
                    led_count: 1,
                    rgb_12v_headers: 0,
                },
            }],
        };

        let mut cfg = AppConfig::default();
        cfg.reconcile_with_topologies(&[&mb_topo, &gpu_topo]);

        assert_eq!(cfg.zones.len(), 3);
        assert_eq!(cfg.zones[0].id, "argb-0");
        assert_eq!(cfg.zones[0].controller_id, "asus-aura-1bed");
        assert_eq!(cfg.zones[1].id, "mb-fixed");
        assert_eq!(cfg.zones[1].controller_id, "asus-aura-1bed");

        let gpu_zone = &cfg.zones[2];
        assert_eq!(gpu_zone.id, "gpu-0-rgb");
        assert_eq!(gpu_zone.controller_id, "nvapi-gpu-0");
        assert_eq!(gpu_zone.name, "RTX 5070 Ti");
        assert_eq!(gpu_zone.kind, ZoneKind::Gpu);
        assert!(gpu_zone.enabled);
        assert_eq!(gpu_zone.device_count, 1);
        assert_eq!(gpu_zone.led_count, 1);
        assert_eq!(gpu_zone.max_leds, 1);
        assert!(!gpu_zone.parallel_units);
        assert_eq!(gpu_zone.effect, cfg.global_effect);

        // Customize GPU zone name & swap to virtual demo (2 controllers), then back
        cfg.zones[2].name = "RTX 5070 Ti Phantom".to_string();
        let demo_mb = VirtualDemoController::new();
        let demo_gpu = VirtualDemoGpuController::new();
        cfg.reconcile_with_topologies(&[demo_mb.topology(), demo_gpu.topology()]);
        assert_eq!(cfg.zones.len(), 4);
        assert_eq!(cfg.zones[0].controller_id, "virtual-demo-studio");
        assert_eq!(cfg.zones[3].id, "demo-gpu-rgb");
        assert_eq!(cfg.zones[3].controller_id, "virtual-demo-gpu");
        assert_eq!(cfg.zones[3].name, "RTX 5070 Ti");
        assert_eq!(cfg.zones[3].kind, ZoneKind::Gpu);

        // Swap back to physical topologies — custom GPU zone name is restored!
        cfg.reconcile_with_topologies(&[&mb_topo, &gpu_topo]);
        assert_eq!(cfg.zones[2].name, "RTX 5070 Ti Phantom");
        assert_eq!(cfg.zones[2].controller_id, "nvapi-gpu-0");
    }

    #[test]
    fn theme_and_3d_chassis_layout_roundtrip_and_default_cleanly() {
        let mut cfg = AppConfig::default();
        assert_eq!(cfg.theme, AppTheme::Dark);
        assert!(!cfg.sidebar_collapsed);
        assert_eq!(cfg.chassis_proportions, ChassisProportions::COMPACT);
        assert_eq!(cfg.last_preset_id.as_deref(), Some("aurora-borealis"));
        assert_eq!(cfg.last_gpu_preset_id, None);
        cfg.theme = AppTheme::Light;
        cfg.sidebar_collapsed = true;
        cfg.chassis_proportions = ChassisProportions::clamped(0.82, 1.05);
        let demo = VirtualDemoController::new();
        cfg.reconcile_with_topology(demo.topology());
        cfg.zones[0].layout = Some(ChassisSlotLayout::clamped(0.24, 0.72, ChassisMount::Side));

        let json = serde_json::to_string(&cfg).unwrap();
        let loaded = AppConfig::from_json_str(&json).unwrap();
        assert_eq!(loaded.theme, AppTheme::Light);
        assert!(loaded.sidebar_collapsed);
        assert_eq!(
            loaded.chassis_proportions,
            ChassisProportions {
                width: 0.82,
                height: 1.05
            }
        );
        assert_eq!(
            loaded.zones[0].layout,
            Some(ChassisSlotLayout {
                x: 0.24,
                y: 0.72,
                mount: ChassisMount::Side,
            })
        );

        // Bounds clamping & NaN safety
        let clamped = ChassisSlotLayout::clamped(-0.5, 2.0, ChassisMount::GpuVertical);
        assert_eq!(clamped.x, 0.08);
        assert_eq!(clamped.y, 0.90);
        assert_eq!(clamped.mount, ChassisMount::GpuVertical);

        let nan_layout = ChassisSlotLayout::clamped(f32::NAN, f32::INFINITY, ChassisMount::Auto);
        assert_eq!(nan_layout.x, 0.50);
        assert_eq!(nan_layout.y, 0.50);
        let nan_props = ChassisProportions::clamped(f32::NAN, f32::NEG_INFINITY);
        assert_eq!(nan_props, ChassisProportions::default());
    }

    #[test]
    fn pawnio_enabled_defaults_false_and_roundtrips() {
        let default_cfg = AppConfig::default();
        assert!(!default_cfg.pawnio_enabled);

        // Legacy JSON missing `pawnio_enabled` must default to false (100% opt-in).
        let legacy_json = serde_json::json!({
            "master_power": true,
            "sync_all": true,
            "global_effect": EffectConfig::default(),
            "active_preset_id": "aurora-borealis"
        })
        .to_string();
        let from_legacy = AppConfig::from_json_str(&legacy_json).expect("legacy config parses");
        assert!(!from_legacy.pawnio_enabled);

        // Explicit `true` and `false` values round-trip faithfully.
        let mut enabled_cfg = AppConfig::default();
        enabled_cfg.pawnio_enabled = true;
        let loaded_on =
            AppConfig::from_json_str(&serde_json::to_string(&enabled_cfg).unwrap()).unwrap();
        assert!(loaded_on.pawnio_enabled);

        let mut disabled_cfg = loaded_on;
        disabled_cfg.pawnio_enabled = false;
        let loaded_off =
            AppConfig::from_json_str(&serde_json::to_string(&disabled_cfg).unwrap()).unwrap();
        assert!(!loaded_off.pawnio_enabled);
    }

    #[test]
    fn font_settings_default_cleanly_from_legacy_json_and_roundtrip() {
        let default_cfg = AppConfig::default();
        assert_eq!(default_cfg.font_preset, FontPreset::ModernSans);
        assert_eq!(default_cfg.font_scale, FontScalePreset::Standard);
        assert_eq!(default_cfg.custom_font_family, None);
        assert_eq!(default_cfg.custom_font_path, None);

        assert_eq!(FontPreset::BUILTIN.len(), 5);
        assert!(!FontPreset::BUILTIN.contains(&FontPreset::Custom));
        assert_eq!(FontPreset::ALL.len(), 6);
        assert_eq!(FontPreset::ALL.last(), Some(&FontPreset::Custom));

        assert_eq!(FontScalePreset::ALL.len(), 4);
        assert_eq!(FontScalePreset::Compact.percent(), 92);
        assert_eq!(FontScalePreset::Standard.percent(), 100);
        assert_eq!(FontScalePreset::Comfortable.percent(), 108);
        assert_eq!(FontScalePreset::Large.percent(), 115);
        assert!((FontScalePreset::Compact.factor() - 0.92).abs() < 1e-6);
        assert!((FontScalePreset::Standard.factor() - 1.00).abs() < 1e-6);
        assert!((FontScalePreset::Comfortable.factor() - 1.08).abs() < 1e-6);
        assert!((FontScalePreset::Large.factor() - 1.15).abs() < 1e-6);

        // Legacy JSON missing all typography fields must deserialize cleanly to defaults.
        let legacy_json = serde_json::json!({
            "master_power": true,
            "sync_all": true,
            "global_effect": EffectConfig::default(),
            "active_preset_id": "aurora-borealis"
        })
        .to_string();
        let from_legacy = AppConfig::from_json_str(&legacy_json).expect("legacy config parses");
        assert_eq!(from_legacy.font_preset, FontPreset::ModernSans);
        assert_eq!(from_legacy.font_scale, FontScalePreset::Standard);
        assert_eq!(from_legacy.custom_font_family, None);
        assert_eq!(from_legacy.custom_font_path, None);

        // Optional custom font fields should be omitted when None.
        let default_json = serde_json::to_string(&default_cfg).unwrap();
        assert!(!default_json.contains("custom_font_family"));
        assert!(!default_json.contains("custom_font_path"));

        // Explicit custom font settings round-trip faithfully.
        let mut custom_cfg = AppConfig::default();
        custom_cfg.font_preset = FontPreset::Custom;
        custom_cfg.font_scale = FontScalePreset::Comfortable;
        custom_cfg.custom_font_family = Some("Inter".to_string());
        custom_cfg.custom_font_path = Some(r"C:\Fonts\Inter-Variable.ttf".to_string());

        let custom_json = serde_json::to_string(&custom_cfg).unwrap();
        let loaded = AppConfig::from_json_str(&custom_json).expect("custom font config parses");
        assert_eq!(loaded.font_preset, FontPreset::Custom);
        assert_eq!(loaded.font_scale, FontScalePreset::Comfortable);
        assert_eq!(loaded.effective_font_scale_pct(), 108);
        assert!((loaded.effective_font_scale_factor() - 1.08).abs() < 1e-6);
        assert_eq!(loaded.custom_font_family.as_deref(), Some("Inter"));
        assert_eq!(
            loaded.custom_font_path.as_deref(),
            Some(r"C:\Fonts\Inter-Variable.ttf")
        );

        // Continuous slider scale percentage overrides preset and clamps cleanly to 80..=135.
        let mut slider_cfg = AppConfig::default();
        slider_cfg.font_scale_pct = Some(124);
        let slider_loaded =
            AppConfig::from_json_str(&serde_json::to_string(&slider_cfg).unwrap()).unwrap();
        assert_eq!(slider_loaded.effective_font_scale_pct(), 124);
        assert!((slider_loaded.effective_font_scale_factor() - 1.24).abs() < 1e-6);
        slider_cfg.font_scale_pct = Some(200);
        assert_eq!(slider_cfg.effective_font_scale_pct(), FONT_SCALE_MAX_PCT);
        slider_cfg.font_scale_pct = Some(40);
        assert_eq!(slider_cfg.effective_font_scale_pct(), FONT_SCALE_MIN_PCT);
        assert_eq!(FontScalePreset::from_percent(108), Some(FontScalePreset::Comfortable));
        assert_eq!(FontScalePreset::from_percent(124), None);
    }

    #[test]
    fn global_hotkey_normalizes_formats_captures_and_roundtrips() {
        assert_eq!(AppConfig::default().global_hotkey, DEFAULT_GLOBAL_HOTKEY);
        assert_eq!(
            normalize_global_hotkey("Ctrl+Alt+L").unwrap(),
            "ctrl+alt+l"
        );
        assert_eq!(
            normalize_global_hotkey("  shift+ctrl+F9 ").unwrap(),
            "ctrl+shift+f9"
        );
        assert_eq!(normalize_global_hotkey("F10").unwrap(), "f10");
        assert_eq!(normalize_global_hotkey("   ").unwrap(), "");
        assert!(normalize_global_hotkey("l").is_err());
        assert!(normalize_global_hotkey("space").is_err());
        assert!(normalize_global_hotkey("ctrl+notakey").is_err());

        assert_eq!(
            format_global_hotkey_display("ctrl+alt+l").as_deref(),
            Some("Ctrl + Alt + L")
        );
        assert_eq!(
            format_global_hotkey_display("ctrl+shift+f9").as_deref(),
            Some("Ctrl + Shift + F9")
        );
        assert_eq!(format_global_hotkey_display(""), None);
        assert_eq!(
            format_global_hotkey_compact("ctrl+alt+l").as_deref(),
            Some("Ctrl+Alt+L")
        );
        assert_eq!(
            format_global_hotkey_compact("win+shift+l").as_deref(),
            Some("Shift+Win+L")
        );
        assert_eq!(normalize_global_hotkey("ctrl+=").unwrap(), "ctrl+=");

        assert_eq!(
            capture_hotkey_from_key_event("Control", "ControlLeft", true, false, false, false),
            HotkeyCaptureOutcome::IgnoreModifierOnly
        );
        assert_eq!(
            capture_hotkey_from_key_event("Escape", "Escape", false, false, false, false),
            HotkeyCaptureOutcome::Cancel
        );
        assert_eq!(
            capture_hotkey_from_key_event("Backspace", "Backspace", false, false, false, false),
            HotkeyCaptureOutcome::Clear
        );
        assert_eq!(
            capture_hotkey_from_key_event("l", "KeyL", false, false, false, false),
            HotkeyCaptureOutcome::NeedsModifier
        );
        assert_eq!(
            capture_hotkey_from_key_event("\u{000c}", "KeyL", true, true, false, false),
            HotkeyCaptureOutcome::Captured("ctrl+alt+l".to_string())
        );
        assert_eq!(
            capture_hotkey_from_key_event("F8", "F8", false, true, false, false),
            HotkeyCaptureOutcome::Captured("alt+f8".to_string())
        );
        assert_eq!(
            capture_hotkey_from_key_event("F11", "F11", false, false, false, false),
            HotkeyCaptureOutcome::Captured("f11".to_string())
        );
        assert_eq!(
            capture_hotkey_from_key_event("F13", "F13", false, false, false, false),
            HotkeyCaptureOutcome::Captured("f13".to_string())
        );
        assert_eq!(
            capture_hotkey_from_key_event("=", "Equal", true, false, false, false),
            HotkeyCaptureOutcome::Captured("ctrl+=".to_string())
        );
        assert_eq!(
            capture_hotkey_from_key_event("-", "Minus", true, false, false, false),
            HotkeyCaptureOutcome::Captured("ctrl+-".to_string())
        );
        // Shifted logical key fallback when DOM code is unavailable resolves to base key
        assert_eq!(
            capture_hotkey_from_key_event("!", "", true, false, true, false),
            HotkeyCaptureOutcome::Captured("ctrl+shift+1".to_string())
        );

        // Legacy JSON missing `global_hotkey` defaults cleanly to `ctrl+alt+l`.
        let legacy_json = serde_json::json!({
            "master_power": true,
            "sync_all": true,
            "global_effect": EffectConfig::default(),
            "active_preset_id": "aurora-borealis"
        })
        .to_string();
        let from_legacy = AppConfig::from_json_str(&legacy_json).unwrap();
        assert_eq!(from_legacy.global_hotkey, "ctrl+alt+l");

        // Hand-edited unnormalized hotkeys normalize on load; invalid bare keys fall back safely.
        let mut custom_cfg = AppConfig::default();
        custom_cfg.global_hotkey = "  Shift+Ctrl+F9 ".to_string();
        custom_cfg.font_scale_pct = Some(250);
        let normalized =
            AppConfig::from_json_str(&serde_json::to_string(&custom_cfg).unwrap()).unwrap();
        assert_eq!(normalized.global_hotkey, "ctrl+shift+f9");
        assert_eq!(normalized.font_scale_pct, Some(FONT_SCALE_MAX_PCT));

        custom_cfg.global_hotkey = "l".to_string();
        let recovered =
            AppConfig::from_json_str(&serde_json::to_string(&custom_cfg).unwrap()).unwrap();
        assert_eq!(recovered.global_hotkey, DEFAULT_GLOBAL_HOTKEY);

        // Disabled empty hotkey round-trips cleanly.
        custom_cfg.global_hotkey = String::new();
        let loaded =
            AppConfig::from_json_str(&serde_json::to_string(&custom_cfg).unwrap()).unwrap();
        assert_eq!(loaded.global_hotkey, "");
    }
}
