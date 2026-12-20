//! Persistent v2 configuration, dynamic multi-zone topology reconciliation,
//! studio effect settings, 12 curated designer presets, and lossless v1 migration.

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

    pub fn to_u32(self) -> u32 {
        ((self.r as u32) << 16) | ((self.g as u32) << 8) | (self.b as u32)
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

/// All 14 studio lighting effects supported by Aura Studio v2.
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

    pub fn label(self) -> &'static str {
        match self {
            EffectMode::Static => "纯色常亮",
            EffectMode::Breathing => "呼吸渐变",
            EffectMode::ColorCycle => "全彩循环",
            EffectMode::Off => "关闭灯光",
            EffectMode::AuroraSilk => "极光丝绸",
            EffectMode::GradientFlow => "三色流光",
            EffectMode::PlasmaFlow => "液态等离子",
            EffectMode::Starlight => "星空闪烁",
            EffectMode::RainbowWave => "彩虹流光",
            EffectMode::NeonPulse => "霓虹脉冲",
            EffectMode::Comet => "彗星追逐",
            EffectMode::CyberFire => "赛博余烬",
            EffectMode::TemperatureSync => "温控光谱",
            EffectMode::AudioReactive => "声波律动",
        }
    }

    pub fn is_animated(self) -> bool {
        !matches!(self, EffectMode::Static | EffectMode::Off)
    }

    pub fn is_reactive(self) -> bool {
        matches!(self, EffectMode::TemperatureSync | EffectMode::AudioReactive)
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

    pub fn uses_speed(self) -> bool {
        !matches!(self, EffectMode::Static | EffectMode::Off)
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

/// Per-effect studio configuration (v2). Every new v2 field uses `#[serde(default)]`
/// for lossless deserialization of v1 configs.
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

/// User-editable lighting zone bound dynamically to a controller's `ZoneDescriptor`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ZoneConfig {
    pub id: String,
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
}

/// Aesthetic lighting preset supporting both global sync and per-zone overrides.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Preset {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub vibe_tags: Vec<String>,
    pub sync_all: bool,
    pub global_effect: EffectConfig,
    #[serde(default)]
    pub zone_effects: Vec<(String, EffectConfig)>,
    /// Legacy v1 field retained solely for lossless deserialization of v1 configs.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub channel_effects: Vec<EffectConfig>,
}

impl Preset {
    pub fn is_builtin(&self) -> bool {
        BUILTIN_V2_PRESET_IDS.contains(&self.id.as_str())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum CloseBehavior {
    #[default]
    MinimizeToTray,
    QuitApp,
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

pub const BUILTIN_V2_PRESET_IDS: &[&str] = &[
    "aurora-borealis",
    "neon-tokyo",
    "vaporwave-sunset",
    "nordic-glacier",
    "kyoto-warm-desk",
    "candlelight-hearth",
    "obsidian-stealth",
    "emerald-abyss",
    "solar-flare",
    "midnight-starlight",
    "thermal-pulse",
    "pulse-visualizer",
];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AppConfig {
    pub master_power: bool,
    pub sync_all: bool,
    pub global_effect: EffectConfig,
    #[serde(default)]
    pub zones: Vec<ZoneConfig>,
    pub active_preset_id: Option<String>,
    #[serde(default = "builtin_presets")]
    pub presets: Vec<Preset>,
    #[serde(default = "default_true")]
    pub launch_minimized: bool,
    #[serde(default)]
    pub close_behavior: CloseBehavior,
    #[serde(default)]
    pub language: Language,
    #[serde(default = "default_true")]
    pub gamma_correction: bool,
    #[serde(default)]
    pub demo_mode: bool,
    #[serde(default)]
    pub preview_collapsed: bool,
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
            presets,
            launch_minimized: true,
            close_behavior: CloseBehavior::MinimizeToTray,
            language: Language::Auto,
            gamma_correction: true,
            demo_mode: false,
            preview_collapsed: false,
            saved_zone_profiles: Vec::new(),
        }
    }
}

/// Returns all 12 curated designer presets specified for Aura Studio v2.
pub fn builtin_presets() -> Vec<Preset> {
    #[allow(clippy::too_many_arguments)]
    fn mk(
        id: &str,
        name: &str,
        vibe_tags: &[&str],
        mode: EffectMode,
        p: (u8, u8, u8),
        s: (u8, u8, u8),
        t: (u8, u8, u8),
        brightness: u8,
        speed: u8,
        scale: u8,
        zone_phase: u8,
        smoothness: u8,
    ) -> Preset {
        Preset {
            id: id.to_string(),
            name: name.to_string(),
            vibe_tags: vibe_tags.iter().map(|v| (*v).to_string()).collect(),
            sync_all: true,
            global_effect: EffectConfig {
                mode,
                primary: Rgb::new(p.0, p.1, p.2),
                secondary: Rgb::new(s.0, s.1, s.2),
                tertiary: Rgb::new(t.0, t.1, t.2),
                brightness,
                speed,
                reverse: false,
                scale,
                zone_phase,
                smoothness,
                temp_source: TempSource::Gpu,
                cool_c: 38,
                hot_c: 82,
                audio_sensitivity: 100,
            },
            zone_effects: Vec::new(),
            channel_effects: Vec::new(),
        }
    }

    vec![
        mk(
            "aurora-borealis",
            "Aurora Borealis",
            &["Nordic", "Nature"],
            EffectMode::AuroraSilk,
            (0x00, 0xF5, 0xD4),
            (0x00, 0xBB, 0xF9),
            (0x7B, 0x2C, 0xBF),
            85,
            32,
            90,
            20,
            80,
        ),
        mk(
            "neon-tokyo",
            "Neon Tokyo",
            &["Cyberpunk"],
            EffectMode::NeonPulse,
            (0x00, 0xF0, 0xFF),
            (0xFF, 0x2A, 0x85),
            (0x1B, 0x0B, 0x2E),
            92,
            55,
            110,
            25,
            55,
        ),
        mk(
            "vaporwave-sunset",
            "Vaporwave Sunset",
            &["Vaporwave"],
            EffectMode::GradientFlow,
            (0xFF, 0x71, 0xCE),
            (0xB9, 0x67, 0xFF),
            (0x01, 0xCD, 0xFE),
            85,
            38,
            100,
            18,
            75,
        ),
        mk(
            "nordic-glacier",
            "Nordic Glacier",
            &["Nordic", "Minimal"],
            EffectMode::PlasmaFlow,
            (0xE0, 0xF7, 0xFF),
            (0x38, 0xBD, 0xF8),
            (0x1E, 0x3A, 0x8A),
            75,
            24,
            80,
            15,
            85,
        ),
        mk(
            "kyoto-warm-desk",
            "Kyoto Warm Desk",
            &["Cozy Desk", "Minimal"],
            EffectMode::Static,
            (0xFF, 0xD2, 0x9D),
            (0xFF, 0xB0, 0x67),
            (0x8C, 0x4A, 0x1C),
            48,
            20,
            100,
            0,
            90,
        ),
        mk(
            "candlelight-hearth",
            "Candlelight Hearth",
            &["Cozy Desk"],
            EffectMode::CyberFire,
            (0xFF, 0xF1, 0xC1),
            (0xFF, 0x6B, 0x1A),
            (0x4A, 0x0E, 0x02),
            78,
            42,
            115,
            22,
            70,
        ),
        mk(
            "obsidian-stealth",
            "Obsidian Stealth",
            &["Stealth"],
            EffectMode::Breathing,
            (0x94, 0xA3, 0xB8),
            (0x1E, 0x29, 0x3B),
            (0x09, 0x0D, 0x16),
            28,
            18,
            100,
            10,
            95,
        ),
        mk(
            "emerald-abyss",
            "Emerald Abyss",
            &["Nature"],
            EffectMode::PlasmaFlow,
            (0x34, 0xD3, 0x99),
            (0x06, 0xB6, 0xD4),
            (0x0F, 0x17, 0x2A),
            80,
            30,
            95,
            20,
            80,
        ),
        mk(
            "solar-flare",
            "Solar Flare",
            &["Cyberpunk"],
            EffectMode::Comet,
            (0xFF, 0xE0, 0x66),
            (0xFF, 0x4D, 0x00),
            (0x3B, 0x07, 0x12),
            90,
            58,
            105,
            30,
            50,
        ),
        mk(
            "midnight-starlight",
            "Midnight Starlight",
            &["Minimal", "Stealth"],
            EffectMode::Starlight,
            (0xE2, 0xEE, 0xFF),
            (0x60, 0xA5, 0xFA),
            (0x0C, 0x14, 0x2B),
            68,
            34,
            100,
            15,
            75,
        ),
        mk(
            "thermal-pulse",
            "Thermal Pulse",
            &["Reactive"],
            EffectMode::TemperatureSync,
            (0x00, 0xE5, 0xFF),
            (0xF5, 0x9E, 0x0B),
            (0xFF, 0x2E, 0x54),
            82,
            35,
            100,
            0,
            80,
        ),
        mk(
            "pulse-visualizer",
            "Pulse Visualizer",
            &["Reactive", "Cyberpunk"],
            EffectMode::AudioReactive,
            (0x00, 0xF5, 0xFF),
            (0xA8, 0x55, 0xF7),
            (0xEC, 0x48, 0x99),
            90,
            60,
            100,
            12,
            65,
        ),
    ]
}

impl AppConfig {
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
        } else if id.starts_with("argb-") {
            format!("ARGB {}", hw_channel + 1)
        } else {
            id.to_string()
        }
    }

    /// Deserialize a v2 OR legacy v1 `config.json` string with lossless automatic migration.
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
                            hw_channel: ch.direct_channel,
                            name: clean_name,
                            kind: ZoneKind::CaseFan,
                            enabled: ch.enabled,
                            device_count: ch.fan_count.min(8),
                            led_count: ch.led_count.clamp(1, 120),
                            max_leds: 120,
                            parallel_units: ch.parallel_fans,
                            effect: ch.effect,
                        }
                    })
                    .collect();

                // Refresh v1 built-in presets to the 12 curated v2 presets while keeping all custom presets.
                let mut custom_presets: Vec<Preset> = cfg
                    .presets
                    .into_iter()
                    .filter(|p| !BUILTIN_V1_PRESET_IDS.contains(&p.id.as_str()))
                    .map(|mut p| {
                        if p.zone_effects.is_empty() && !p.channel_effects.is_empty() {
                            p.zone_effects = p
                                .channel_effects
                                .iter()
                                .enumerate()
                                .map(|(i, eff)| (format!("argb-{i}"), eff.clone()))
                                .collect();
                        }
                        p.channel_effects.clear();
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

        if cfg.presets.is_empty() {
            cfg.presets = builtin_presets();
        }

        // Heal any corrupted mojibake names on already-migrated v2 zones & saved profiles
        for zone in &mut cfg.zones {
            zone.name = Self::sanitize_zone_name(&zone.id, zone.hw_channel, &zone.name);
        }
        for prof in &mut cfg.saved_zone_profiles {
            prof.name = Self::sanitize_zone_name(&prof.id, prof.hw_channel, &prof.name);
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

    /// Merge dynamically discovered controller zones with saved user preferences by `zone.id`.
    ///
    /// Preserves custom names, LED counts, unit counts, `ZoneKind`, enabled flags, and per-zone
    /// effects across restarts and Demo Mode toggles while automatically provisioning clean
    /// defaults for newly discovered headers on any motherboard.
    pub fn reconcile_with_topology(&mut self, topo: &DeviceTopology) {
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

        let mut next_zones = Vec::with_capacity(topo.zones.len());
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
                user_zone.hw_channel = desc.hw_channel;
                user_zone.max_leds = cap_max_leds;
                user_zone.led_count = user_zone.led_count.clamp(1, cap_max_leds);
                user_zone.device_count = user_zone.device_count.min(8);
                next_zones.push(user_zone);
            } else {
                let default_units = if desc.id == "demo-fans" { 3 } else { 1 };
                next_zones.push(ZoneConfig {
                    id: desc.id.clone(),
                    hw_channel: desc.hw_channel,
                    name: desc.default_name.clone(),
                    kind: desc.kind,
                    enabled: true,
                    device_count: default_units,
                    led_count: cap_default_leds,
                    max_leds: cap_max_leds,
                    parallel_units: !is_fixed && matches!(desc.kind, ZoneKind::CaseFan),
                    effect: self.global_effect.clone(),
                });
            }
        }

        self.zones = next_zones;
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

    pub fn effective_effect_by_id(&self, zone_id: &str) -> EffectConfig {
        match self.zones.iter().position(|z| z.id == zone_id) {
            Some(idx) => self.effective_effect(idx),
            None => self.global_effect.clone(),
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
