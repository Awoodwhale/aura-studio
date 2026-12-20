//! Persistent configuration, channel topology, effect settings, and presets.

use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::i18n::Language;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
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

    pub fn scale(self, factor: f32) -> Self {
        let f = factor.clamp(0.0, 1.0);
        Self {
            r: ((self.r as f32) * f).round().clamp(0.0, 255.0) as u8,
            g: ((self.g as f32) * f).round().clamp(0.0, 255.0) as u8,
            b: ((self.b as f32) * f).round().clamp(0.0, 255.0) as u8,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EffectMode {
    Static,
    RainbowWave,
    GradientFlow,
    Breathing,
    Comet,
    Starlight,
    ColorCycle,
    Off,
}

impl EffectMode {
    pub const ALL: &'static [EffectMode] = &[
        EffectMode::Static,
        EffectMode::RainbowWave,
        EffectMode::GradientFlow,
        EffectMode::Breathing,
        EffectMode::Comet,
        EffectMode::Starlight,
        EffectMode::ColorCycle,
        EffectMode::Off,
    ];

    pub fn label(self) -> &'static str {
        match self {
            EffectMode::Static => "纯色常亮",
            EffectMode::RainbowWave => "彩虹流光",
            EffectMode::GradientFlow => "双色流光",
            EffectMode::Breathing => "呼吸渐变",
            EffectMode::Comet => "彗星追逐",
            EffectMode::Starlight => "星空闪烁",
            EffectMode::ColorCycle => "全彩循环",
            EffectMode::Off => "关闭灯光",
        }
    }

    pub fn is_animated(self) -> bool {
        !matches!(self, EffectMode::Static | EffectMode::Off)
    }

    pub fn uses_primary_color(self) -> bool {
        matches!(
            self,
            EffectMode::Static
                | EffectMode::GradientFlow
                | EffectMode::Breathing
                | EffectMode::Comet
                | EffectMode::Starlight
        )
    }

    pub fn uses_secondary_color(self) -> bool {
        matches!(
            self,
            EffectMode::GradientFlow
                | EffectMode::Breathing
                | EffectMode::Comet
                | EffectMode::Starlight
        )
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EffectConfig {
    pub mode: EffectMode,
    pub primary: Rgb,
    pub secondary: Rgb,
    /// 0..=100
    pub brightness: u8,
    /// 1..=100
    pub speed: u8,
    pub reverse: bool,
}

impl Default for EffectConfig {
    fn default() -> Self {
        Self {
            mode: EffectMode::GradientFlow,
            primary: Rgb::new(0, 229, 255),
            secondary: Rgb::new(139, 92, 246),
            brightness: 85,
            speed: 45,
            reverse: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChannelConfig {
    pub direct_channel: u8,
    pub name: String,
    pub enabled: bool,
    /// Number of physical fans driven by this header (used by the live visualizer).
    pub fan_count: u8,
    /// Number of addressable LEDs per fan (or daisy-chained strip).
    pub led_count: u16,
    /// True if multiple fans on this header mirror the same LED indices (parallel hub/splitter).
    pub parallel_fans: bool,
    pub effect: EffectConfig,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Preset {
    pub id: String,
    pub name: String,
    pub sync_all: bool,
    pub global_effect: EffectConfig,
    pub channel_effects: [EffectConfig; 3],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum CloseBehavior {
    #[default]
    MinimizeToTray,
    QuitApp,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AppConfig {
    pub master_power: bool,
    pub sync_all: bool,
    pub global_effect: EffectConfig,
    pub channels: [ChannelConfig; 3],
    pub active_preset_id: Option<String>,
    pub presets: Vec<Preset>,
    pub launch_minimized: bool,
    #[serde(default)]
    pub close_behavior: CloseBehavior,
    #[serde(default)]
    pub language: Language,
}

impl Default for AppConfig {
    fn default() -> Self {
        let default_eff = EffectConfig::default();
        let presets = builtin_presets();
        Self {
            master_power: true,
            sync_all: true,
            global_effect: default_eff.clone(),
            channels: [
                ChannelConfig {
                    direct_channel: 0,
                    name: "ARGB 1 (空口)".to_string(),
                    enabled: false,
                    fan_count: 0,
                    led_count: 20,
                    parallel_fans: true,
                    effect: EffectConfig {
                        mode: EffectMode::Off,
                        ..default_eff.clone()
                    },
                },
                ChannelConfig {
                    direct_channel: 1,
                    name: "ARGB 2 (单风扇 ×1)".to_string(),
                    enabled: true,
                    fan_count: 1,
                    led_count: 20,
                    parallel_fans: true,
                    effect: default_eff.clone(),
                },
                ChannelConfig {
                    direct_channel: 2,
                    name: "ARGB 3 (主风扇组 ×5)".to_string(),
                    enabled: true,
                    fan_count: 5,
                    led_count: 20,
                    parallel_fans: true,
                    effect: default_eff,
                },
            ],
            active_preset_id: Some("aurora".to_string()),
            presets,
            launch_minimized: true,
            close_behavior: CloseBehavior::MinimizeToTray,
            language: Language::Auto,
        }
    }
}

pub fn builtin_presets() -> Vec<Preset> {
    let mk = |id: &str, name: &str, eff: EffectConfig| Preset {
        id: id.to_string(),
        name: name.to_string(),
        sync_all: true,
        global_effect: eff.clone(),
        channel_effects: [eff.clone(), eff.clone(), eff],
    };

    vec![
        mk(
            "aurora",
            "极光流光",
            EffectConfig {
                mode: EffectMode::GradientFlow,
                primary: Rgb::new(0, 229, 255),
                secondary: Rgb::new(139, 92, 246),
                brightness: 85,
                speed: 45,
                reverse: false,
            },
        ),
        mk(
            "rainbow",
            "经典彩虹",
            EffectConfig {
                mode: EffectMode::RainbowWave,
                primary: Rgb::new(255, 0, 128),
                secondary: Rgb::new(0, 229, 255),
                brightness: 85,
                speed: 40,
                reverse: false,
            },
        ),
        mk(
            "cyber-cyan",
            "冰川青蓝",
            EffectConfig {
                mode: EffectMode::Static,
                primary: Rgb::new(0, 212, 255),
                secondary: Rgb::new(0, 96, 255),
                brightness: 80,
                speed: 40,
                reverse: false,
            },
        ),
        mk(
            "crimson-comet",
            "赤焰彗星",
            EffectConfig {
                mode: EffectMode::Comet,
                primary: Rgb::new(255, 38, 68),
                secondary: Rgb::new(255, 140, 0),
                brightness: 90,
                speed: 55,
                reverse: false,
            },
        ),
        mk(
            "warm-desk",
            "暖白护眼",
            EffectConfig {
                mode: EffectMode::Static,
                primary: Rgb::new(255, 224, 178),
                secondary: Rgb::new(255, 190, 120),
                brightness: 50,
                speed: 30,
                reverse: false,
            },
        ),
        mk(
            "starlight",
            "深空星尘",
            EffectConfig {
                mode: EffectMode::Starlight,
                primary: Rgb::new(160, 210, 255),
                secondary: Rgb::new(18, 28, 64),
                brightness: 80,
                speed: 40,
                reverse: false,
            },
        ),
        mk(
            "night-off",
            "夜间熄灯",
            EffectConfig {
                mode: EffectMode::Off,
                primary: Rgb::BLACK,
                secondary: Rgb::BLACK,
                brightness: 0,
                speed: 30,
                reverse: false,
            },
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

    pub fn load() -> Self {
        let path = Self::config_path();
        if let Ok(raw) = fs::read_to_string(&path) {
            if let Ok(cfg) = serde_json::from_str::<AppConfig>(&raw) {
                return cfg;
            }
        }
        Self::default()
    }

    pub fn save(&self) -> Result<(), String> {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("创建配置目录失败: {e}"))?;
        }
        let json =
            serde_json::to_string_pretty(self).map_err(|e| format!("序列化配置失败: {e}"))?;
        fs::write(&path, json).map_err(|e| format!("写入配置失败: {e}"))
    }

    pub fn effective_effect(&self, ch_idx: usize) -> EffectConfig {
        if !self.master_power || !self.channels[ch_idx].enabled {
            return EffectConfig {
                mode: EffectMode::Off,
                ..self.global_effect.clone()
            };
        }
        if self.sync_all {
            self.global_effect.clone()
        } else {
            self.channels[ch_idx].effect.clone()
        }
    }

    pub fn needs_animation(&self) -> bool {
        if !self.master_power {
            return false;
        }
        (0..3).any(|i| self.channels[i].enabled && self.effective_effect(i).mode.is_animated())
    }
}
