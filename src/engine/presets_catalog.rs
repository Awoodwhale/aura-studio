//! Curated Presets Catalog (86 commercial-grade designer scenes: 20 preserved v2 classics,
//! 6 whole-rig & dual-zone fan+GPU presets, 24 original GPU-Exclusive lightbar presets, plus
//! 36 community-inspired WLED/FastLED/SignalRGB/iCUE/Nanoleaf, GPU-exclusive, and dual-zone
//! presets) & Interactive Lighting Configuration Guide (8 one-click setup recipes + 5 jargon-free
//! parameter tips) for Aura Studio v3.
//!
//! All 50 original built-in preset IDs (including the 12 legacy v2 IDs) are preserved in exact
//! order with identical palettes and motion defaults so existing `config.json` files stay 100%
//! compatible.
//! Every user-facing string is statically localized across all 4 supported display languages
//! (`zh-CN`, `en-US`, `zh-TW`, `ja-JP`).

use crate::engine::config::{EffectConfig, EffectMode, Preset, Rgb, TempSource};
use crate::i18n::ResolvedLang;

/// Static 4-language localized copy bundle (`zh-CN`, `en-US`, `zh-TW`, `ja-JP`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LocalizedText {
    pub zh_cn: &'static str,
    pub en_us: &'static str,
    pub zh_tw: &'static str,
    pub ja_jp: &'static str,
}

impl LocalizedText {
    pub const fn new(
        zh_cn: &'static str,
        en_us: &'static str,
        zh_tw: &'static str,
        ja_jp: &'static str,
    ) -> Self {
        Self {
            zh_cn,
            en_us,
            zh_tw,
            ja_jp,
        }
    }

    pub const fn get(self, lang: ResolvedLang) -> &'static str {
        match lang {
            ResolvedLang::ZhCn => self.zh_cn,
            ResolvedLang::EnUs => self.en_us,
            ResolvedLang::ZhTw => self.zh_tw,
            ResolvedLang::JaJp => self.ja_jp,
        }
    }
}

/// Real-world usage scenario for filtering curated presets and setup recipes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PresetScenario {
    Gpu,
    Gaming,
    WorkFocus,
    Cinema,
    Ambient,
    Minimal,
    Reactive,
}

impl PresetScenario {
    pub const ALL: &'static [PresetScenario] = &[
        PresetScenario::Gpu,
        PresetScenario::Gaming,
        PresetScenario::WorkFocus,
        PresetScenario::Cinema,
        PresetScenario::Ambient,
        PresetScenario::Minimal,
        PresetScenario::Reactive,
    ];

    pub const fn id(self) -> &'static str {
        match self {
            PresetScenario::Gpu => "gpu",
            PresetScenario::Gaming => "gaming",
            PresetScenario::WorkFocus => "work-focus",
            PresetScenario::Cinema => "cinema",
            PresetScenario::Ambient => "ambient",
            PresetScenario::Minimal => "minimal",
            PresetScenario::Reactive => "reactive",
        }
    }

    pub fn from_id(raw: &str) -> Option<Self> {
        let s = raw.trim();
        if s.eq_ignore_ascii_case("gpu")
            || s.eq_ignore_ascii_case("graphics")
            || s.eq_ignore_ascii_case("rtx")
            || s.eq_ignore_ascii_case("gpu-only")
            || s.eq_ignore_ascii_case("gpu_only")
        {
            Some(PresetScenario::Gpu)
        } else if s.eq_ignore_ascii_case("gaming") {
            Some(PresetScenario::Gaming)
        } else if s.eq_ignore_ascii_case("work-focus")
            || s.eq_ignore_ascii_case("work_focus")
            || s.eq_ignore_ascii_case("workfocus")
            || s.eq_ignore_ascii_case("work")
            || s.eq_ignore_ascii_case("focus")
        {
            Some(PresetScenario::WorkFocus)
        } else if s.eq_ignore_ascii_case("cinema") || s.eq_ignore_ascii_case("movie") {
            Some(PresetScenario::Cinema)
        } else if s.eq_ignore_ascii_case("ambient") {
            Some(PresetScenario::Ambient)
        } else if s.eq_ignore_ascii_case("minimal") || s.eq_ignore_ascii_case("stealth") {
            Some(PresetScenario::Minimal)
        } else if s.eq_ignore_ascii_case("reactive") {
            Some(PresetScenario::Reactive)
        } else {
            None
        }
    }

    pub const fn label(self, lang: ResolvedLang) -> &'static str {
        use PresetScenario::*;
        use ResolvedLang::*;
        match (lang, self) {
            (ZhCn, Gpu) => "显卡专属",
            (EnUs, Gpu) => "GPU Exclusives",
            (ZhTw, Gpu) => "顯示卡專屬",
            (JaJp, Gpu) => "GPU 専用",

            (ZhCn, Gaming) => "电竞沉浸",
            (EnUs, Gaming) => "Gaming",
            (ZhTw, Gaming) => "電競沉浸",
            (JaJp, Gaming) => "ゲーミング",

            (ZhCn, WorkFocus) => "专注办公",
            (EnUs, WorkFocus) => "Work & Focus",
            (ZhTw, WorkFocus) => "專注辦公",
            (JaJp, WorkFocus) => "仕事・集中",

            (ZhCn, Cinema) => "观影氛围",
            (EnUs, Cinema) => "Cinema",
            (ZhTw, Cinema) => "觀影氛圍",
            (JaJp, Cinema) => "シネマ",

            (ZhCn, Ambient) => "桌面氛围",
            (EnUs, Ambient) => "Ambient",
            (ZhTw, Ambient) => "桌面氛圍",
            (JaJp, Ambient) => "アンビエント",

            (ZhCn, Minimal) => "极简隐匿",
            (EnUs, Minimal) => "Minimal",
            (ZhTw, Minimal) => "極簡隱匿",
            (JaJp, Minimal) => "ミニマル",

            (ZhCn, Reactive) => "智能联动",
            (EnUs, Reactive) => "Reactive",
            (ZhTw, Reactive) => "智慧聯動",
            (JaJp, Reactive) => "リアクティブ",
        }
    }

    pub const fn description(self, lang: ResolvedLang) -> &'static str {
        use PresetScenario::*;
        use ResolvedLang::*;
        match (lang, self) {
            (ZhCn, Gpu) => "专为显卡灯条精调的独立灯效，点击仅换显卡风格（保留机箱风扇），亦可一键同步全机",
            (EnUs, Gpu) => "Tuned specifically for GPU lightbars—click to style your GPU alone while keeping case fans intact, or sync all zones with one click",
            (ZhTw, Gpu) => "專為顯示卡燈條精調的獨立燈效，點擊僅換顯示卡風格（保留機殼風扇），亦可一鍵同步全機",
            (JaJp, Gpu) => "GPU ライトバー向けに最適化した専用シーン。クリックでケースファンを保ったまま GPU のみ演出でき、ワンクリック全同期にも対応",

            (ZhCn, Gaming) => "高对比动感脉冲与彗星光轨，点燃沉浸式电竞桌面",
            (EnUs, Gaming) => "High-contrast pulses and kinetic trails built for immersive gaming rigs",
            (ZhTw, Gaming) => "高對比動感脈衝與彗星光軌，點燃沉浸式電競桌面",
            (JaJp, Gaming) => "高コントラストなパルスと軌跡で没入感あふれるゲーミング空間を演出",

            (ZhCn, WorkFocus) => "低眩光、无干扰的舒适照度，适合长时间办公与编程",
            (EnUs, WorkFocus) => "Low-glare, distraction-free illumination tuned for deep work and coding",
            (ZhTw, WorkFocus) => "低眩光、無干擾的舒適照度，適合長時間辦公與開發",
            (JaJp, WorkFocus) => "低グレアで目に優しい光量設計。長時間の作業や開発に最適",

            (ZhCn, Cinema) => "暗房偏置微光与暖调落日，观影与沉浸剧情零反光干扰",
            (EnUs, Cinema) => "Soft dark-room bias lighting and cinematic warmth without screen glare",
            (ZhTw, Cinema) => "暗房偏置微光與暖調落日，觀影與沉浸劇情零反光干擾",
            (JaJp, Cinema) => "暗室バイアス光と暖色トーンで映画鑑賞や物語没入を妨げません",

            (ZhCn, Ambient) => "柔滑三色丝绸与自然流光，为日常桌面注入高级感氛围",
            (EnUs, Ambient) => "Silky 3-stop gradients and organic flow that elevate everyday desk aesthetics",
            (ZhTw, Ambient) => "柔滑三色絲綢與自然流光，為日常桌面注入高級感氛圍",
            (JaJp, Ambient) => "なめらかな 3 色グラデーションと自然な流れで日常デスクを格上げ",

            (ZhCn, Minimal) => "克制内敛的低亮度深色美学，低调质感不喧宾夺主",
            (EnUs, Minimal) => "Understated low-luminance palettes for clean, stealthy desk builds",
            (ZhTw, Minimal) => "克制內斂的低亮度深色美學，低調質感不喧賓奪主",
            (JaJp, Minimal) => "控えめな輝度と静かな陰影で魅せる、洗練されたステルス美学",

            (ZhCn, Reactive) => "随显卡温度或系统声波实时律动，让机箱成为直观状态仪",
            (EnUs, Reactive) => "Live GPU thermal spectrum and WASAPI audio response in real time",
            (ZhTw, Reactive) => "隨顯示卡溫度或系統聲波即時律動，讓機殼成為直覺狀態儀",
            (JaJp, Reactive) => "GPU 温度やシステム音声にリアルタイム連動し、状態を直感的に可視化",
        }
    }
}

/// Static GPU-zone effect override used by dual-zone Fan+GPU contrasting presets and recipes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GpuEffectOverride {
    pub mode: EffectMode,
    pub primary: Rgb,
    pub secondary: Rgb,
    pub tertiary: Rgb,
    pub brightness: u8,
    pub speed: u8,
    pub scale: u8,
    pub zone_phase: u8,
    pub smoothness: u8,
    pub reverse: bool,
    pub temp_source: TempSource,
    pub cool_c: u8,
    pub hot_c: u8,
    pub audio_sensitivity: u8,
}

impl GpuEffectOverride {
    /// Convert this static override into a runtime `EffectConfig`.
    pub fn to_effect_config(&self) -> EffectConfig {
        EffectConfig {
            mode: self.mode,
            primary: self.primary,
            secondary: self.secondary,
            tertiary: self.tertiary,
            brightness: self.brightness,
            speed: self.speed,
            reverse: self.reverse,
            scale: self.scale,
            zone_phase: self.zone_phase,
            smoothness: self.smoothness,
            temp_source: self.temp_source,
            cool_c: self.cool_c,
            hot_c: self.hot_c,
            audio_sensitivity: self.audio_sensitivity,
        }
    }
}

/// Rich catalog metadata for a curated built-in lighting preset.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PresetMeta {
    pub id: &'static str,
    pub scenario: PresetScenario,
    pub name_i18n: LocalizedText,
    pub recommended_for_i18n: LocalizedText,
    pub tuning_tip_i18n: LocalizedText,
    pub vibe_tags: &'static [&'static str],
    pub mode: EffectMode,
    pub primary_hex: &'static str,
    pub secondary_hex: &'static str,
    pub tertiary_hex: &'static str,
    pub primary: Rgb,
    pub secondary: Rgb,
    pub tertiary: Rgb,
    pub brightness: u8,
    pub speed: u8,
    pub scale: u8,
    pub zone_phase: u8,
    pub smoothness: u8,
    pub reverse: bool,
    pub temp_source: TempSource,
    pub cool_c: u8,
    pub hot_c: u8,
    pub audio_sensitivity: u8,
    pub gpu_only: bool,
    pub gpu_effect_override: Option<GpuEffectOverride>,
}

impl PresetMeta {
    /// Localized preset display name across all 4 languages.
    pub const fn name(&self, lang: ResolvedLang) -> &'static str {
        self.name_i18n.get(lang)
    }

    /// Concise 1-line real-world scene recommendation across all 4 languages.
    pub const fn recommended_for(&self, lang: ResolvedLang) -> &'static str {
        self.recommended_for_i18n.get(lang)
    }

    /// Practical pro tip explaining how to fine-tune this preset for best physical LED look.
    pub const fn tuning_tip(&self, lang: ResolvedLang) -> &'static str {
        self.tuning_tip_i18n.get(lang)
    }

    /// 3-stop palette (`[primary, secondary, tertiary]`).
    pub const fn palette(&self) -> [Rgb; 3] {
        [self.primary, self.secondary, self.tertiary]
    }

    /// Build the tuned `EffectConfig` for this preset.
    pub fn effect_config(&self) -> EffectConfig {
        EffectConfig {
            mode: self.mode,
            primary: self.primary,
            secondary: self.secondary,
            tertiary: self.tertiary,
            brightness: self.brightness,
            speed: self.speed,
            reverse: self.reverse,
            scale: self.scale,
            zone_phase: self.zone_phase,
            smoothness: self.smoothness,
            temp_source: self.temp_source,
            cool_c: self.cool_c,
            hot_c: self.hot_c,
            audio_sensitivity: self.audio_sensitivity,
        }
    }

    /// Build the optional dedicated GPU `EffectConfig` for dual-zone presets.
    pub fn gpu_effect_config(&self) -> Option<EffectConfig> {
        self.gpu_effect_override.map(|o| o.to_effect_config())
    }

    /// Materialize this catalog entry as a persistent `Preset` compatible with `AppConfig`.
    pub fn preset(&self) -> Preset {
        Preset {
            id: self.id.to_string(),
            name: self.name(ResolvedLang::EnUs).to_string(),
            vibe_tags: self.vibe_tags.iter().map(|t| (*t).to_string()).collect(),
            sync_all: !self.gpu_only && self.gpu_effect_override.is_none(),
            global_effect: self.effect_config(),
            gpu_only: self.gpu_only,
            gpu_effect: self.gpu_effect_override.map(|o| o.to_effect_config()),
            zone_effects: Vec::new(),
            channel_effects: Vec::new(),
        }
    }
}

/// Original 12 Aura Studio v2 preset IDs (guaranteed backward compatibility).
pub const LEGACY_V2_PRESET_IDS: &[&str] = &[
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

/// All 86 built-in curated preset IDs in canonical display order.
pub const BUILTIN_PRESET_IDS: &[&str] = &[
    // 1..=12: preserved legacy v2 built-in presets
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
    // 13..=20: preserved v2 commercial-grade designer scenes
    "sakura-breeze",
    "esports-crimson",
    "focus-daylight",
    "matrix-terminal",
    "deep-cinema",
    "electric-blue",
    "golden-hour",
    "prism-studio",
    // 21..=26: whole-rig & dual-zone fan+GPU contrasting presets
    "cyber-ice-fire",
    "stealth-gpu-accent",
    "aurora-thermal-hybrid",
    "cotton-candy-cloud",
    "crimson-velvet-cinema",
    "bioluminescent-reef",
    // 27..=50: 24 original GPU-Exclusive lightbar presets
    "gpu-geforce-emerald",
    "gpu-founders-titanium",
    "gpu-blackwell-core",
    "gpu-overclock-crimson",
    "gpu-thermal-sentinel",
    "gpu-silent-ice-guard",
    "gpu-lava-load-meter",
    "gpu-bass-reactor",
    "gpu-cyber-katana",
    "gpu-plasma-arc",
    "gpu-hyper-violet",
    "gpu-acid-venom",
    "gpu-crimson-samurai",
    "gpu-neon-outrun",
    "gpu-quantum-prism",
    "gpu-holo-cycle",
    "gpu-champagne-gold",
    "gpu-frost-diamond",
    "gpu-rose-quartz",
    "gpu-midnight-obsidian",
    "gpu-amber-forge",
    "gpu-deep-ocean",
    "gpu-matcha-zen",
    "gpu-stealth-off",
    // 51..=72: 22 Whole-Rig WLED / FastLED / SignalRGB / iCUE / Nanoleaf classics
    "wled-pacifica",
    "wled-lava",
    "wled-forest",
    "wled-pastel-dream",
    "wled-cloud-sky",
    "wled-sakura-breeze",
    "wled-ocean-coral",
    "wled-party-neon",
    "wled-c9-holiday",
    "signal-synthwave-84",
    "signal-cyber-ice",
    "signal-matcha-milk",
    "signal-sunset-drive",
    "signal-abyss-purple",
    "icue-visor-red",
    "icue-emerald-pulse",
    "icue-cotton-candy",
    "icue-solar-eclipse",
    "nanoleaf-northern",
    "nanoleaf-hearth",
    "nanoleaf-cyber-mint",
    "desk-warm-studio",
    // 73..=80: 8 additional GPU-Exclusive lightbar presets
    "gpu-glacier-white",
    "gpu-emerald-core",
    "gpu-vapor-prism",
    "gpu-solar-flare",
    "gpu-ocean-pulse",
    "gpu-sakura-glow",
    "gpu-royal-amethyst",
    "gpu-audio-beat",
    // 81..=86: 6 additional Dual-Zone Fan+GPU contrasting presets
    "dual-ice-and-fire",
    "dual-mint-violet",
    "dual-sakura-sky",
    "dual-stealth-emerald",
    "dual-sunset-cyber",
    "dual-white-gold",
];

/// Curated 8-item quick-pick strip of flagship GPU-Exclusive presets.
pub const QUICK_GPU_PRESET_IDS: &[&str] = &[
    "gpu-geforce-emerald",
    "gpu-founders-titanium",
    "gpu-blackwell-core",
    "gpu-thermal-sentinel",
    "gpu-cyber-katana",
    "gpu-plasma-arc",
    "gpu-champagne-gold",
    "gpu-stealth-off",
];

/// All 86 curated designer presets for Aura Studio v3.
pub const PRESET_CATALOG: &[PresetMeta] = &[
    // -----------------------------------------------------------------------
    // 1..=12: Original v2 Built-In Presets (exact palettes & parameters preserved)
    // -----------------------------------------------------------------------
    PresetMeta {
        id: "aurora-borealis",
        scenario: PresetScenario::Ambient,
        name_i18n: LocalizedText::new(
            "极地极光",
            "Aurora Borealis",
            "極地極光",
            "オーロラ・ボレアリス",
        ),
        recommended_for_i18n: LocalizedText::new(
            "日常桌面主力氛围，清透青蓝紫三色丝绸缓慢流淌",
            "All-day signature desk ambience with silky cyan, sky, and violet waves",
            "日常桌面主力氛圍，清透青藍紫三色絲綢緩慢流淌",
            "日常デスクの定番アンビエント。透き通るシアンと紫が絹のように揺らめきます",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "夜间可将亮度降至 45–55%，保持柔和度 80% 以上以维持丝绸渐变质感",
            "Dim brightness to 45–55% at night while keeping Smoothness ≥ 80% for silky blends",
            "夜間可將亮度降至 45–55%，保持柔和度 80% 以上以維持絲綢漸層質感",
            "夜間は輝度を 45–55% に落とし、なめらかさ 80% 以上を保つと上質な光沢が続きます",
        ),
        vibe_tags: &["Nordic", "Nature"],
        mode: EffectMode::AuroraSilk,
        primary_hex: "#00F5D4",
        secondary_hex: "#00BBF9",
        tertiary_hex: "#7B2CBF",
        primary: Rgb::new(0x00, 0xF5, 0xD4),
        secondary: Rgb::new(0x00, 0xBB, 0xF9),
        tertiary: Rgb::new(0x7B, 0x2C, 0xBF),
        brightness: 85,
        speed: 32,
        scale: 90,
        zone_phase: 20,
        smoothness: 80,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: false,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "neon-tokyo",
        scenario: PresetScenario::Gaming,
        name_i18n: LocalizedText::new("赛博东京", "Neon Tokyo", "賽博東京", "ネオン東京"),
        recommended_for_i18n: LocalizedText::new(
            "深夜游戏/赛博风桌面，高对比青品双色脉冲对撞",
            "Late-night cyberpunk & esports rigs with high-contrast cyan/magenta colliding pulses",
            "深夜遊戲/賽博風桌面，高對比青品雙色脈衝對撞",
            "深夜ゲームやサイバー風デスクに。高コントラストなシアンとマゼンタが交差します",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "出厂区域相位差 0% 让风扇与显卡同步闪烁起落；如需错峰波浪感可手动调至 22–28%，柔和度越低光束越锐利",
            "Defaults to 0% Zone Phase so fans and GPU flash in lockstep; raise to 22–28% for staggered relays, or lower Smoothness for sharper pulses",
            "出廠區域相位差 0% 讓風扇與顯示卡同步閃爍起落；如需錯峰波浪感可手動調至 22–28%，柔和度越低光束越銳利",
            "初期値の位相差 0% でファンと GPU が完全同期発光します。ずらしたい時は 22–28%、鋭くするならなめらかさを下げてください",
        ),
        vibe_tags: &["Cyberpunk"],
        mode: EffectMode::NeonPulse,
        primary_hex: "#00F0FF",
        secondary_hex: "#FF2A85",
        tertiary_hex: "#1B0B2E",
        primary: Rgb::new(0x00, 0xF0, 0xFF),
        secondary: Rgb::new(0xFF, 0x2A, 0x85),
        tertiary: Rgb::new(0x1B, 0x0B, 0x2E),
        brightness: 92,
        speed: 55,
        scale: 110,
        zone_phase: 0,
        smoothness: 55,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: false,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "vaporwave-sunset",
        scenario: PresetScenario::Ambient,
        name_i18n: LocalizedText::new(
            "蒸汽波日落",
            "Vaporwave Sunset",
            "蒸汽波日落",
            "ヴェイパーサンセット",
        ),
        recommended_for_i18n: LocalizedText::new(
            "复古潮流与音乐休闲桌面，霓虹粉紫青三段霓彩流光",
            "Retro-aesthetic and chill music setups with dreamy pink, lavender, and cyan flow",
            "復古潮流與音樂休閒桌面，霓虹粉紫青三段霓彩流光",
            "レトロ・音楽鑑賞デスクに最適。ピンク・紫・シアンの夢幻的な 3 色フロー",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "波纹密度设为 85–115% 时每把风扇恰好呈现完整三色过渡，开启反转可改变视觉流向",
            "Keep Wave Scale at 85–115% so each fan displays the full 3-color arc; toggle Reverse to flip flow",
            "波紋密度設為 85–115% 時每顆風扇恰好呈現完整三色過渡，開啟反轉可改變視覺流向",
            "波形スケール 85–115% で各ファンに 3 色が綺麗に収まります。流れ反転で印象も自在です",
        ),
        vibe_tags: &["Vaporwave"],
        mode: EffectMode::GradientFlow,
        primary_hex: "#FF71CE",
        secondary_hex: "#B967FF",
        tertiary_hex: "#01CDFE",
        primary: Rgb::new(0xFF, 0x71, 0xCE),
        secondary: Rgb::new(0xB9, 0x67, 0xFF),
        tertiary: Rgb::new(0x01, 0xCD, 0xFE),
        brightness: 85,
        speed: 38,
        scale: 100,
        zone_phase: 18,
        smoothness: 75,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: false,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "nordic-glacier",
        scenario: PresetScenario::WorkFocus,
        name_i18n: LocalizedText::new(
            "北欧冰川",
            "Nordic Glacier",
            "北歐冰川",
            "ノルディック氷河",
        ),
        recommended_for_i18n: LocalizedText::new(
            "白色海景房与日间高效办公，清爽冰蓝液态缓慢流动",
            "White showcase builds and daytime deep work with calm glacial liquid blue motion",
            "白色海景房與日間高效辦公，清爽冰藍液態緩慢流動",
            "ホワイト筐体や日中の集中作業に。透き通る氷青が穏やかに揺らぎます",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "白色机箱建议保持 65–75% 亮度，过亮会削弱冰蓝到深海蓝的层次纵深感",
            "On white cases, stay around 65–75% brightness to preserve the icy-to-deep-blue depth",
            "白色機殼建議保持 65–75% 亮度，過亮會削弱冰藍到深海藍的層次縱深感",
            "ホワイトケースでは輝度 65–75% に抑えると氷青から深藍への立体感が際立ちます",
        ),
        vibe_tags: &["Nordic", "Minimal"],
        mode: EffectMode::PlasmaFlow,
        primary_hex: "#E0F7FF",
        secondary_hex: "#38BDF8",
        tertiary_hex: "#1E3A8A",
        primary: Rgb::new(0xE0, 0xF7, 0xFF),
        secondary: Rgb::new(0x38, 0xBD, 0xF8),
        tertiary: Rgb::new(0x1E, 0x3A, 0x8A),
        brightness: 75,
        speed: 24,
        scale: 80,
        zone_phase: 15,
        smoothness: 85,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: false,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "kyoto-warm-desk",
        scenario: PresetScenario::WorkFocus,
        name_i18n: LocalizedText::new(
            "暖木书桌",
            "Kyoto Warm Desk",
            "暖木書桌",
            "京都ウォームデスク",
        ),
        recommended_for_i18n: LocalizedText::new(
            "夜间护眼阅读与专注码字，48% 温润木质暖白零闪烁",
            "Nighttime reading and focused writing with flicker-free 48% warm tungsten glow",
            "夜間護眼閱讀與專注碼字，48% 溫潤木質暖白零閃爍",
            "夜間の読書や執筆に。ちらつきゼロの 48% 暖色光が目を優しく包みます",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "配合 Gamma 2.2 开启效果最佳，暗房下可微调至 35–45% 且静态模式零 CPU 占用",
            "Best with Gamma 2.2 enabled; trim to 35–45% in dark rooms—Static mode uses 0% CPU",
            "搭配 Gamma 2.2 開啟效果最佳，暗房下可微調至 35–45% 且靜態模式零 CPU 佔用",
            "ガンマ 2.2 オンと好相性。暗室では 35–45% が快適で、単色モードは CPU 負荷 0% です",
        ),
        vibe_tags: &["Cozy Desk", "Minimal"],
        mode: EffectMode::Static,
        primary_hex: "#FFD29D",
        secondary_hex: "#FFB067",
        tertiary_hex: "#8C4A1C",
        primary: Rgb::new(0xFF, 0xD2, 0x9D),
        secondary: Rgb::new(0xFF, 0xB0, 0x67),
        tertiary: Rgb::new(0x8C, 0x4A, 0x1C),
        brightness: 48,
        speed: 20,
        scale: 100,
        zone_phase: 0,
        smoothness: 90,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: false,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "candlelight-hearth",
        scenario: PresetScenario::Cinema,
        name_i18n: LocalizedText::new(
            "炉火微醺",
            "Candlelight Hearth",
            "爐火微醺",
            "暖炉キャンドル",
        ),
        recommended_for_i18n: LocalizedText::new(
            "晚间放松、播客或温馨桌面，拟真壁炉余烬轻柔跃动",
            "Cozy evening lounge, podcasts, and warm wooden desks with organic flickering embers",
            "晚間放鬆、Podcast 或溫馨桌面，擬真壁爐餘燼輕柔躍動",
            "夜のリラックスタイムや温もりあるデスクに。暖炉の炎が心地よく揺らぎます",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "速度降至 28–35%、亮度调至 50–60% 可变成更克制的深夜烛火氛围",
            "Lower Speed to 28–35% and Brightness to 50–60% for a gentler late-night candle glow",
            "速度降至 28–35%、亮度調至 50–60% 可變成更克制的深夜燭火氛圍",
            "速度 28–35%・輝度 50–60% に抑えると、深夜向けの落ち着いたキャンドル調になります",
        ),
        vibe_tags: &["Cozy Desk"],
        mode: EffectMode::CyberFire,
        primary_hex: "#FFF1C1",
        secondary_hex: "#FF6B1A",
        tertiary_hex: "#4A0E02",
        primary: Rgb::new(0xFF, 0xF1, 0xC1),
        secondary: Rgb::new(0xFF, 0x6B, 0x1A),
        tertiary: Rgb::new(0x4A, 0x0E, 0x02),
        brightness: 78,
        speed: 42,
        scale: 115,
        zone_phase: 22,
        smoothness: 70,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: false,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "obsidian-stealth",
        scenario: PresetScenario::Minimal,
        name_i18n: LocalizedText::new(
            "黑曜隐匿",
            "Obsidian Stealth",
            "黑曜隱匿",
            "オブシディアン隠密",
        ),
        recommended_for_i18n: LocalizedText::new(
            "全黑静音主机与深夜无打扰使用，28% 银灰微光缓息",
            "Blackout stealth builds and distraction-free nights with subtle 28% slate breathing",
            "全黑靜音主機與深夜無打擾使用，28% 銀灰微光緩息",
            "ブラックアウト構成や深夜作業に。28% の静かなスレート光がほのかに呼吸します",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "请务必开启 Gamma 2.2，否则低亮度灰蓝灯珠易发白；柔和度 95% 让明暗起伏几乎无感",
            "Keep Gamma 2.2 on so dim slate LEDs stay rich; 95% Smoothness makes each breath seamless",
            "請務必開啟 Gamma 2.2，否則低亮度灰藍燈珠易發白；柔和度 95% 讓明暗起伏幾乎無感",
            "低輝度時の白飛びを防ぐためガンマ 2.2 オン推奨。なめらかさ 95% で極上の静けさに",
        ),
        vibe_tags: &["Stealth"],
        mode: EffectMode::Breathing,
        primary_hex: "#94A3B8",
        secondary_hex: "#1E293B",
        tertiary_hex: "#090D16",
        primary: Rgb::new(0x94, 0xA3, 0xB8),
        secondary: Rgb::new(0x1E, 0x29, 0x3B),
        tertiary: Rgb::new(0x09, 0x0D, 0x16),
        brightness: 28,
        speed: 18,
        scale: 100,
        zone_phase: 0,
        smoothness: 95,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: false,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "emerald-abyss",
        scenario: PresetScenario::Ambient,
        name_i18n: LocalizedText::new("翡翠深海", "Emerald Abyss", "翡翠深海", "エメラルド深海"),
        recommended_for_i18n: LocalizedText::new(
            "绿植桌面与自然治愈风格，翡翠绿与深海青液态交融",
            "Botanical desk setups and calming ambience blending emerald teal with abyssal navy",
            "綠植桌面與自然治癒風格，翡翠綠與深海青液態交融",
            "観葉植物のあるデスクに映える癒やし系。翡翠と深海ブルーが溶け合います",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "波纹密度微调至 75–95% 可呈现更宽广的深海涌动感，搭配深色玻璃侧板高级感十足",
            "Dial Wave Scale to 75–95% for broader ocean swells—especially lush behind tinted glass",
            "波紋密度微調至 75–95% 可呈現更寬廣的深海湧動感，搭配深色玻璃側板高級感十足",
            "波形スケール 75–95% で深海のうねり感が向上。スモークガラス越しに格別な深みが出ます",
        ),
        vibe_tags: &["Nature"],
        mode: EffectMode::PlasmaFlow,
        primary_hex: "#34D399",
        secondary_hex: "#06B6D4",
        tertiary_hex: "#0F172A",
        primary: Rgb::new(0x34, 0xD3, 0x99),
        secondary: Rgb::new(0x06, 0xB6, 0xD4),
        tertiary: Rgb::new(0x0F, 0x17, 0x2A),
        brightness: 80,
        speed: 30,
        scale: 95,
        zone_phase: 20,
        smoothness: 80,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: false,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "solar-flare",
        scenario: PresetScenario::Gaming,
        name_i18n: LocalizedText::new("日冕耀斑", "Solar Flare", "日冕耀斑", "ソーラーフレア"),
        recommended_for_i18n: LocalizedText::new(
            "动作/竞速游戏热血氛围，炽金烈橙彗星高速环绕拖尾",
            "Action and racing sessions with blazing gold-to-amber comet streaks racing around fans",
            "動作/競速遊戲熱血氛圍，熾金烈橙彗星高速環繞拖尾",
            "アクション・レースゲーム向け。灼熱のゴールドとオレンジの彗星が駆け抜けます",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "出厂 0% 相位差让风扇与显卡同步起落；想拉长拖尾可将柔和度提升至 65–75%，也可按需调高相位差实现错峰追逐",
            "0% Zone Phase locks GPU and fan comet surges together; raise Smoothness to 65–75% for longer tails or add Zone Phase for staggered chases",
            "出廠 0% 相位差讓風扇與顯示卡同步起落；想拉長拖尾可將柔和度提升至 65–75%，也可按需調高相位差實現錯峰追逐",
            "初期値の位相差 0% で GPU とファンの閃光を完全同期。尾を伸ばすならなめらかさ 65–75%、ずらす時は位相差を調整してください",
        ),
        vibe_tags: &["Cyberpunk"],
        mode: EffectMode::Comet,
        primary_hex: "#FFE066",
        secondary_hex: "#FF4D00",
        tertiary_hex: "#3B0712",
        primary: Rgb::new(0xFF, 0xE0, 0x66),
        secondary: Rgb::new(0xFF, 0x4D, 0x00),
        tertiary: Rgb::new(0x3B, 0x07, 0x12),
        brightness: 90,
        speed: 58,
        scale: 105,
        zone_phase: 0,
        smoothness: 50,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: false,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "midnight-starlight",
        scenario: PresetScenario::Minimal,
        name_i18n: LocalizedText::new(
            "午夜星尘",
            "Midnight Starlight",
            "午夜星塵",
            "ミッドナイト星屑",
        ),
        recommended_for_i18n: LocalizedText::new(
            "静谧夜空与极简暗色桌搭，深蓝底色上随机点缀星芒",
            "Quiet night desks and minimal dark setups with delicate star glints over deep midnight",
            "靜謐夜空與極簡暗色桌搭，深藍底色上隨機點綴星芒",
            "静かな夜のミニマルデスクに。深い夜空ベースに繊細な星屑が瞬きます",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "调低柔和度至 45–55% 可让星光更像针尖闪烁，调高至 80% 则呈现朦胧萤火质感",
            "Lower Smoothness (45–55%) for crisp pinpoint twinkles, or raise to 80% for soft fireflies",
            "調低柔和度至 45–55% 可讓星光更像針尖閃爍，調高至 80% 則呈現朦朧螢火質感",
            "なめらかさ 45–55% で鋭い星瞬き、80% 付近では淡いホタルのような揺らめきになります",
        ),
        vibe_tags: &["Minimal", "Stealth"],
        mode: EffectMode::Starlight,
        primary_hex: "#E2EEFF",
        secondary_hex: "#60A5FA",
        tertiary_hex: "#0C142B",
        primary: Rgb::new(0xE2, 0xEE, 0xFF),
        secondary: Rgb::new(0x60, 0xA5, 0xFA),
        tertiary: Rgb::new(0x0C, 0x14, 0x2B),
        brightness: 68,
        speed: 34,
        scale: 100,
        zone_phase: 0,
        smoothness: 75,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: false,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "thermal-pulse",
        scenario: PresetScenario::Reactive,
        name_i18n: LocalizedText::new("温控光谱", "Thermal Pulse", "溫控光譜", "サーマルパルス"),
        recommended_for_i18n: LocalizedText::new(
            "3A 大作与渲染烤机监控，38°C 冰蓝至 82°C 赤红直显显卡温度",
            "AAA gaming & rendering telemetry—smoothly maps 38°C ice cyan to 82°C crimson alert",
            "3A 大作與渲染烤機監控，38°C 冰藍至 82°C 赤紅直顯顯示卡溫度",
            "3A ゲームや負荷監視に最適。38°C 氷青から 82°C 警戒レッドまで GPU 温度を直感表示",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "可根据机箱风道微调高低温阈值（如水冷设 35–75°C），超出上限时自动柔和脉冲提醒",
            "Tailor Cool/Hot thresholds to your cooling loop (e.g. 35–75°C for AIO); pulses above Hot",
            "可依機殼風道微調高低溫閾值（如水冷設 35–75°C），超出上限時自動柔和脈衝提醒",
            "冷却構成に合わせて上下限（水冷なら 35–75°C 等）を調整可能。上限超過で警告パルスします",
        ),
        vibe_tags: &["Reactive"],
        mode: EffectMode::TemperatureSync,
        primary_hex: "#00E5FF",
        secondary_hex: "#F59E0B",
        tertiary_hex: "#FF2E54",
        primary: Rgb::new(0x00, 0xE5, 0xFF),
        secondary: Rgb::new(0xF5, 0x9E, 0x0B),
        tertiary: Rgb::new(0xFF, 0x2E, 0x54),
        brightness: 82,
        speed: 35,
        scale: 100,
        zone_phase: 0,
        smoothness: 80,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: false,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "pulse-visualizer",
        scenario: PresetScenario::Reactive,
        name_i18n: LocalizedText::new(
            "声波律动",
            "Pulse Visualizer",
            "聲波律動",
            "パルスビジュアライザ",
        ),
        recommended_for_i18n: LocalizedText::new(
            "音乐播放、派对与节奏游戏，随系统音量中心向外实时扩散",
            "Music listening, rhythm games, and lively desks—expands outward with live WASAPI audio",
            "音樂播放、派對與節奏遊戲，隨系統音量中心向外即時擴散",
            "音楽再生や音ゲーに。WASAPI 音声ピークに合わせて中心から光波が広がります",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "日常中小音量听歌建议将声波灵敏度调至 110–130%，开启反转可改为由外向内汇聚",
            "Boost Audio Sensitivity to 110–130% for casual listening volumes; Reverse pulls energy inward",
            "日常中小音量聽歌建議將聲波靈敏度調至 110–130%，開啟反轉可改為由外向內匯聚",
            "通常音量での音楽鑑賞は感度 110–130% が目安。流れ反転で外側から中央へ収束します",
        ),
        vibe_tags: &["Reactive", "Cyberpunk"],
        mode: EffectMode::AudioReactive,
        primary_hex: "#00F5FF",
        secondary_hex: "#A855F7",
        tertiary_hex: "#EC4899",
        primary: Rgb::new(0x00, 0xF5, 0xFF),
        secondary: Rgb::new(0xA8, 0x55, 0xF7),
        tertiary: Rgb::new(0xEC, 0x48, 0x99),
        brightness: 90,
        speed: 60,
        scale: 100,
        zone_phase: 0,
        smoothness: 65,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: false,
        gpu_effect_override: None,
    },

    // -----------------------------------------------------------------------
    // 13..=20: 8 New High-Taste Designer Presets
    // -----------------------------------------------------------------------
    PresetMeta {
        id: "sakura-breeze",
        scenario: PresetScenario::Ambient,
        name_i18n: LocalizedText::new("樱花微风", "Sakura Breeze", "櫻花微風", "桜ブリーズ"),
        recommended_for_i18n: LocalizedText::new(
            "浅色/二次元与温柔氛围桌搭，淡粉绯樱配深紫丝绸微拂",
            "Pastel & light-colored desk builds with dreamy sakura petal pink over velvet plum",
            "淺色/溫柔系氛圍桌搭，淡粉緋櫻配深紫絲綢微拂",
            "パステル・白基調デスクに。淡い桜ピンクと深紫が春のそよ風のように揺らめきます",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "粉嫩色系亮度保持在 65–75% 最显通透粉感，避免拉满 100% 导致淡粉发白失去层次",
            "Keep Brightness at 65–75% so pastel pink stays luscious instead of clipping toward white",
            "粉嫩色系亮度保持在 65–75% 最顯通透粉感，避免拉滿 100% 導致淡粉發白失去層次",
            "パステル系は輝度 65–75% が最も繊細に発色します。100% にすると白っぽくなりやすいです",
        ),
        vibe_tags: &["Nature", "Cozy Desk"],
        mode: EffectMode::AuroraSilk,
        primary_hex: "#FFB7C5",
        secondary_hex: "#F472B6",
        tertiary_hex: "#3B0764",
        primary: Rgb::new(0xFF, 0xB7, 0xC5),
        secondary: Rgb::new(0xF4, 0x72, 0xB6),
        tertiary: Rgb::new(0x3B, 0x07, 0x64),
        brightness: 72,
        speed: 26,
        scale: 88,
        zone_phase: 20,
        smoothness: 88,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: false,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "esports-crimson",
        scenario: PresetScenario::Gaming,
        name_i18n: LocalizedText::new(
            "电竞赤焰",
            "Esports Crimson",
            "電競赤焰",
            "eスポーツ紅蓮",
        ),
        recommended_for_i18n: LocalizedText::new(
            "FPS 竞技与黑红性能主机，锐利绯红烈焰彗星高速掠过",
            "Competitive FPS & black-red gaming rigs with razor-sharp crimson-ember comet sweeps",
            "FPS 競技與黑紅效能主機，銳利緋紅烈焰彗星高速掠過",
            "FPS 対戦や黒赤ゲーミング PC に。鋭い深紅と炎オレンジの彗星が疾走します",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "出厂 0% 区域相位差让风扇与显卡同频爆发赤焰；想更激进可把速度提至 70%，或调高相位差实现前后接力",
            "0% Zone Phase fires crimson comet surges across fans and GPU in lockstep; push Speed to 70% for peak intensity or add Zone Phase for relays",
            "出廠 0% 區域相位差讓風扇與顯示卡同頻爆發赤焰；想更激進可把速度提至 70%，或調高相位差實現前後接力",
            "初期値の位相差 0% でファンと GPU が同時に紅蓮発光。さらに攻めるなら速度 70%、リレー感を出したい時は位相差を上げてください",
        ),
        vibe_tags: &["Cyberpunk"],
        mode: EffectMode::Comet,
        primary_hex: "#FF2E54",
        secondary_hex: "#FF7A00",
        tertiary_hex: "#1A050A",
        primary: Rgb::new(0xFF, 0x2E, 0x54),
        secondary: Rgb::new(0xFF, 0x7A, 0x00),
        tertiary: Rgb::new(0x1A, 0x05, 0x0A),
        brightness: 92,
        speed: 64,
        scale: 112,
        zone_phase: 0,
        smoothness: 42,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: false,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "focus-daylight",
        scenario: PresetScenario::WorkFocus,
        name_i18n: LocalizedText::new(
            "清澈白昼",
            "Focus Daylight",
            "清澈白晝",
            "クリアデイライト",
        ),
        recommended_for_i18n: LocalizedText::new(
            "编程、修图与高效专注工作，42% 护眼清冽冷白均匀打光",
            "Coding, photo editing, and crisp productivity with eye-friendly 42% cool daylight",
            "開發、修圖與高效專注工作，42% 護眼清冽冷白均勻打光",
            "開発・写真編集・集中作業に。目に優しい 42% の澄んだクールホワイト常時点灯",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "静态常亮模式下渲染线程自动休眠（0% CPU）；白天强光环境可将亮度提升至 55–65%",
            "Static mode puts the render loop to sleep (0% CPU); bump Brightness to 55–65% in bright rooms",
            "靜態恆亮模式下渲染執行緒自動休眠（0% CPU）；白天強光環境可將亮度提升至 55–65%",
            "単色モードは描画スレッドが完全休止（CPU 0%）。明るい昼間は輝度 55–65% も快適です",
        ),
        vibe_tags: &["Minimal", "Nordic"],
        mode: EffectMode::Static,
        primary_hex: "#E6F0FF",
        secondary_hex: "#93C5FD",
        tertiary_hex: "#1E293B",
        primary: Rgb::new(0xE6, 0xF0, 0xFF),
        secondary: Rgb::new(0x93, 0xC5, 0xFD),
        tertiary: Rgb::new(0x1E, 0x29, 0x3B),
        brightness: 42,
        speed: 15,
        scale: 100,
        zone_phase: 0,
        smoothness: 90,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: false,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "matrix-terminal",
        scenario: PresetScenario::Gaming,
        name_i18n: LocalizedText::new(
            "黑客矩阵",
            "Matrix Terminal",
            "駭客矩陣",
            "マトリックス端末",
        ),
        recommended_for_i18n: LocalizedText::new(
            "极客桌面与科幻游戏主题，幽绿数字代码雨星点高频闪烁",
            "Hacker desks & sci-fi gaming builds with glowing emerald digital code-rain sparkles",
            "極客桌面與科幻遊戲主題，幽綠數字代碼雨星點高頻閃爍",
            "ギーク系・SF ゲーム環境に。深緑にエメラルドのデジタルコード雨が瞬きます",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "提高波纹密度至 125–150% 会让绿光脉冲更密集跳跃，降低柔和度至 35–45% 更有像素数字感",
            "Raise Wave Scale to 125–150% for denser code rain; lower Smoothness (35–45%) for crisp glints",
            "提高波紋密度至 125–150% 會讓綠光脈衝更密集跳躍，降低柔和度至 35–45% 更有像素數位感",
            "波形スケール 125–150% でコード雨の密度がアップ。なめらかさ 35–45% でデジタル感が際立ちます",
        ),
        vibe_tags: &["Cyberpunk", "Stealth"],
        mode: EffectMode::Starlight,
        primary_hex: "#22C55E",
        secondary_hex: "#10B981",
        tertiary_hex: "#022C22",
        primary: Rgb::new(0x22, 0xC5, 0x5E),
        secondary: Rgb::new(0x10, 0xB9, 0x81),
        tertiary: Rgb::new(0x02, 0x2C, 0x22),
        brightness: 78,
        speed: 46,
        scale: 125,
        zone_phase: 0,
        smoothness: 48,
        reverse: true,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: false,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "deep-cinema",
        scenario: PresetScenario::Cinema,
        name_i18n: LocalizedText::new("影院暗幕", "Deep Cinema", "影院暗幕", "ディープシネマ"),
        recommended_for_i18n: LocalizedText::new(
            "关灯观影与 OLED 沉浸单机，24% 超低眩光深靛蓝偏置微光",
            "Lights-off movies & OLED gaming with 24% ultra-low-glare indigo bias lighting",
            "關燈觀影與 OLED 沉浸單機，24% 超低眩光深靛藍偏置微光",
            "暗室での映画鑑賞や OLED ゲームに。視界を邪魔しない 24% 深藍バイアス微光",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "亮度严格控制在 20–28% 并开启 Gamma 2.2，既消除全黑屏前眼疲劳又绝不反光抢戏",
            "Keep Brightness within 20–28% with Gamma 2.2 on to ease dark-room eye strain with zero glare",
            "亮度嚴格控制在 20–28% 並開啟 Gamma 2.2，既消除全黑屏前眼疲勞又絕不反光搶戲",
            "輝度 20–28%＋ガンマ 2.2 オンを保つと、暗室の眼精疲労を和らげつつ映り込みを防ぎます",
        ),
        vibe_tags: &["Stealth", "Minimal"],
        mode: EffectMode::Breathing,
        primary_hex: "#6366F1",
        secondary_hex: "#312E81",
        tertiary_hex: "#070914",
        primary: Rgb::new(0x63, 0x66, 0xF1),
        secondary: Rgb::new(0x31, 0x2E, 0x81),
        tertiary: Rgb::new(0x07, 0x09, 0x14),
        brightness: 24,
        speed: 14,
        scale: 100,
        zone_phase: 0,
        smoothness: 92,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: false,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "electric-blue",
        scenario: PresetScenario::Gaming,
        name_i18n: LocalizedText::new(
            "雷霆冰蓝",
            "Electric Blue",
            "雷霆冰藍",
            "エレクトリックブルー",
        ),
        recommended_for_i18n: LocalizedText::new(
            "硬核电竞与科技蓝主机，锐利天蓝宝蓝双束脉冲疾驰",
            "High-energy esports & sapphire rigs with sharp icy-cyan and cobalt energy pulses",
            "硬核電競與科技藍主機，銳利天藍寶藍雙束脈衝疾馳",
            "クールな e スポーツ・ブルー構成に。鋭い氷青とコバルトのエネルギーパルスが交差",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "出厂 0% 相位差让电弧在风扇与显卡间同频点亮；柔和度降至 35% 脉冲更凌厉，也可调高相位差体验前后扫掠",
            "0% Zone Phase synchronizes electric pulses across fans and GPU; drop Smoothness to 35% for razor-tight beams or raise Zone Phase to stagger",
            "出廠 0% 相位差讓電弧在風扇與顯示卡間同頻點亮；柔和度降至 35% 脈衝更凌厲，也可調高相位差體驗前後掃掠",
            "初期値の位相差 0% でファンと GPU の電撃パルスが完全一致。なめらかさ 35% でさらに鋭く引き締まります",
        ),
        vibe_tags: &["Cyberpunk", "Nordic"],
        mode: EffectMode::NeonPulse,
        primary_hex: "#38BDF8",
        secondary_hex: "#2563EB",
        tertiary_hex: "#0B1120",
        primary: Rgb::new(0x38, 0xBD, 0xF8),
        secondary: Rgb::new(0x25, 0x63, 0xEB),
        tertiary: Rgb::new(0x0B, 0x11, 0x20),
        brightness: 88,
        speed: 54,
        scale: 115,
        zone_phase: 0,
        smoothness: 48,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: false,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "golden-hour",
        scenario: PresetScenario::Cinema,
        name_i18n: LocalizedText::new("落日余晖", "Golden Hour", "落日餘暉", "ゴールデンアワー"),
        recommended_for_i18n: LocalizedText::new(
            "傍晚观影、剪辑与氛围桌搭，琥珀暖金与落日珊瑚宽幅流光",
            "Evening cinema, video editing, and warm desks with sweeping amber-to-coral sunset flow",
            "傍晚觀影、剪輯與氛圍桌搭，琥珀暖金與落日珊瑚寬幅流光",
            "夕暮れの映画鑑賞や映像制作デスクに。琥珀と夕焼けサンゴ色がゆったり流れます",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "波纹密度保持在 70–85% 呈现电影级大色块缓流，观影时将亮度微调至 45% 更显温润",
            "Keep Wave Scale at 70–85% for wide cinematic sweeps; dim to 45% while watching films",
            "波紋密度保持在 70–85% 呈現電影級大色塊緩流，觀影時將亮度微調至 45% 更顯溫潤",
            "波形スケール 70–85% で映画のような大きな色帯に。鑑賞中は輝度 45% 付近が心地よいです",
        ),
        vibe_tags: &["Cozy Desk", "Nature"],
        mode: EffectMode::GradientFlow,
        primary_hex: "#FDE68A",
        secondary_hex: "#F97316",
        tertiary_hex: "#7C2D12",
        primary: Rgb::new(0xFD, 0xE6, 0x8A),
        secondary: Rgb::new(0xF9, 0x73, 0x16),
        tertiary: Rgb::new(0x7C, 0x2D, 0x12),
        brightness: 66,
        speed: 24,
        scale: 82,
        zone_phase: 16,
        smoothness: 86,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: false,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "prism-studio",
        scenario: PresetScenario::Ambient,
        name_i18n: LocalizedText::new("全彩棱镜", "Prism Studio", "全彩稜鏡", "プリズムスタジオ"),
        recommended_for_i18n: LocalizedText::new(
            "旗舰展示与高质感全彩方案，78% 亮度与 34% 慢速告别廉价跑马灯",
            "Flagship showcase rainbow—refined at 78% brightness & 34% speed so it looks studio-grade",
            "旗艦展示與高質感全彩方案，78% 亮度與 34% 慢速告別廉價跑馬燈",
            "洗練されたショーケース向けレインボー。輝度 78%・速度 34% で上質なプリズム表現に",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "全彩高级感的秘诀在于降速与拉宽波纹（密度 75–90%），避免高饱和高转速造成的杂乱感",
            "Refined rainbow lighting comes from slower speeds and wider waves (Scale 75–90%)—never frantic",
            "全彩高級感的秘訣在於降速與拉寬波紋（密度 75–90%），避免高飽和高轉速造成的雜亂感",
            "上質なレインボーのコツは控えめな速度と広めの波形（スケール 75–90%）で落ち着かせることです",
        ),
        vibe_tags: &["Vaporwave"],
        mode: EffectMode::RainbowWave,
        primary_hex: "#00E5FF",
        secondary_hex: "#A855F7",
        tertiary_hex: "#EC4899",
        primary: Rgb::new(0x00, 0xE5, 0xFF),
        secondary: Rgb::new(0xA8, 0x55, 0xF7),
        tertiary: Rgb::new(0xEC, 0x48, 0x99),
        brightness: 78,
        speed: 34,
        scale: 85,
        zone_phase: 22,
        smoothness: 82,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: false,
        gpu_effect_override: None,
    },

    // -----------------------------------------------------------------------
    // 21..=26: 6 Whole-Rig & Dual-Zone Fan+GPU Contrasting Presets
    // -----------------------------------------------------------------------
    PresetMeta {
        id: "cyber-ice-fire",
        scenario: PresetScenario::Gaming,
        name_i18n: LocalizedText::new("冰火对撞", "Cyber Ice & Fire", "冰火對撞", "サイバー氷炎"),
        recommended_for_i18n: LocalizedText::new(
            "风扇冰青极光配显卡炽焰熔火，一冷一热打造视觉中心反差",
            "Dual-zone spectacle pairing icy cyan Aurora Silk fans with a molten Cyber Fire GPU",
            "風扇冰青極光配顯示卡熾焰熔火，一冷一熱打造視覺中心反差",
            "氷青オーロラのケースファンと灼熱の溶岩 GPU を組み合わせたデュアルゾーン対比演出",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "应用后自动解锁双区独立控制：风扇维持清冷极光，显卡灯条以 90% 炽焰熔火突出焦点",
            "Automatically activates dual-zone styling: keep fans cool cyan while the GPU blazes at 90%",
            "套用後自動解鎖雙區獨立控制：風扇維持清冷極光，顯示卡燈條以 90% 熾焰熔火突出焦點",
            "適用するとデュアルゾーンが自動有効化。冷徹なファンと 90% 輝度の灼熱 GPU が際立ちます",
        ),
        vibe_tags: &["Cyberpunk", "GPU"],
        mode: EffectMode::AuroraSilk,
        primary_hex: "#00F0FF",
        secondary_hex: "#38BDF8",
        tertiary_hex: "#1E3A8A",
        primary: Rgb::new(0x00, 0xF0, 0xFF),
        secondary: Rgb::new(0x38, 0xBD, 0xF8),
        tertiary: Rgb::new(0x1E, 0x3A, 0x8A),
        brightness: 82,
        speed: 32,
        scale: 92,
        zone_phase: 22,
        smoothness: 82,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: false,
        gpu_effect_override: Some(GpuEffectOverride {
            mode: EffectMode::CyberFire,
            primary: Rgb::new(0xFF, 0xE0, 0x66),
            secondary: Rgb::new(0xFF, 0x4D, 0x00),
            tertiary: Rgb::new(0x3B, 0x07, 0x12),
            brightness: 90,
            speed: 46,
            scale: 110,
            zone_phase: 15,
            smoothness: 64,
            reverse: false,
            temp_source: TempSource::Gpu,
            cool_c: 38,
            hot_c: 82,
            audio_sensitivity: 100,
        }),
    },
    PresetMeta {
        id: "stealth-gpu-accent",
        scenario: PresetScenario::Minimal,
        name_i18n: LocalizedText::new(
            "暗影显卡焦点",
            "Stealth GPU Accent",
            "暗影顯示卡焦點",
            "ステルス GPU 焦点",
        ),
        recommended_for_i18n: LocalizedText::new(
            "风扇 22% 暗岩微息退隐背景，让 88% 钛金冰青显卡成为全场主角",
            "22% stealth slate fans recede into shadow so an 88% titanium-cyan GPU steals the spotlight",
            "風扇 22% 暗岩微息退隱背景，讓 88% 鈦金冰青顯示卡成為全場主角",
            "ケースファンを 22% 暗岩呼吸に抑え、88% チタンシアンの GPU を主役に据える構成",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "非常适合熏黑玻璃与全黑海景房：保持风扇亮度 ≤ 25%，显卡主体立体感瞬间翻倍",
            "Ideal behind tinted glass and blackout builds—keeping fans ≤ 25% makes the GPU float in depth",
            "非常適合燻黑玻璃與全黑海景房：保持風扇亮度 ≤ 25%，顯示卡主體立體感瞬間翻倍",
            "スモークガラスや黒筐体に最適。ファン輝度 25% 以下で GPU の存在感が劇的に際立ちます",
        ),
        vibe_tags: &["Stealth", "Minimal", "GPU"],
        mode: EffectMode::Breathing,
        primary_hex: "#64748B",
        secondary_hex: "#1E293B",
        tertiary_hex: "#090D16",
        primary: Rgb::new(0x64, 0x74, 0x8B),
        secondary: Rgb::new(0x1E, 0x29, 0x3B),
        tertiary: Rgb::new(0x09, 0x0D, 0x16),
        brightness: 22,
        speed: 20,
        scale: 100,
        zone_phase: 0,
        smoothness: 95,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: false,
        gpu_effect_override: Some(GpuEffectOverride {
            mode: EffectMode::AuroraSilk,
            primary: Rgb::new(0xE0, 0xF7, 0xFF),
            secondary: Rgb::new(0x00, 0xE5, 0xFF),
            tertiary: Rgb::new(0x1E, 0x3A, 0x8A),
            brightness: 88,
            speed: 20,
            scale: 90,
            zone_phase: 0,
            smoothness: 84,
            reverse: false,
            temp_source: TempSource::Gpu,
            cool_c: 38,
            hot_c: 82,
            audio_sensitivity: 100,
        }),
    },
    PresetMeta {
        id: "aurora-thermal-hybrid",
        scenario: PresetScenario::Reactive,
        name_i18n: LocalizedText::new(
            "极光温控混搭",
            "Aurora Thermal Hybrid",
            "極光溫控混搭",
            "オーロラ温度ハイブリッド",
        ),
        recommended_for_i18n: LocalizedText::new(
            "风扇保持静谧极光丝绸，显卡灯条独立化身 38–82°C 实时温度计",
            "Calm Aurora Silk case fans paired with a dedicated 38–82°C live GPU thermal gauge",
            "風扇保持靜謐極光絲綢，顯示卡燈條獨立化身 38–82°C 即時溫度計",
            "静かなオーロラファンを保ちつつ、GPU バーのみを 38–82°C リアルタイム温度計として連動",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "兼顾氛围审美与硬核监控：整机颜值不受温度波动打扰，余光扫一眼显卡即知核心温升",
            "Best of both worlds—case aesthetics stay serene while your GPU bar reports live thermals",
            "兼顧氛圍審美與硬核監控：整機顏值不受溫度波動打擾，餘光掃一眼顯示卡即知核心溫升",
            "美観と監視を両立。ケース全体の雰囲気を崩さず、GPU バーの色変化だけで温度変化を把握",
        ),
        vibe_tags: &["Reactive", "Nordic", "GPU"],
        mode: EffectMode::AuroraSilk,
        primary_hex: "#00F5D4",
        secondary_hex: "#00BBF9",
        tertiary_hex: "#7B2CBF",
        primary: Rgb::new(0x00, 0xF5, 0xD4),
        secondary: Rgb::new(0x00, 0xBB, 0xF9),
        tertiary: Rgb::new(0x7B, 0x2C, 0xBF),
        brightness: 64,
        speed: 26,
        scale: 88,
        zone_phase: 20,
        smoothness: 86,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: false,
        gpu_effect_override: Some(GpuEffectOverride {
            mode: EffectMode::TemperatureSync,
            primary: Rgb::new(0x00, 0xE5, 0xFF),
            secondary: Rgb::new(0xF5, 0x9E, 0x0B),
            tertiary: Rgb::new(0xFF, 0x2E, 0x54),
            brightness: 86,
            speed: 35,
            scale: 100,
            zone_phase: 0,
            smoothness: 82,
            reverse: false,
            temp_source: TempSource::Gpu,
            cool_c: 38,
            hot_c: 82,
            audio_sensitivity: 100,
        }),
    },
    PresetMeta {
        id: "cotton-candy-cloud",
        scenario: PresetScenario::Ambient,
        name_i18n: LocalizedText::new(
            "云端棉花糖",
            "Cotton Candy Cloud",
            "雲端棉花糖",
            "コットンキャンディ雲",
        ),
        recommended_for_i18n: LocalizedText::new(
            "白色海景房与奶油系桌搭，晴空浅蓝、丁香紫与柔粉云朵交融",
            "Dreamy white showcase builds blending pastel sky blue, soft lilac, and cotton-candy pink",
            "白色海景房與奶油系桌搭，晴空淺藍、丁香紫與柔粉雲朵交融",
            "ホワイト筐体やパステル系デスクに。空色・ライラック・淡いピンクが雲のように溶け合います",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "马卡龙浅色调亮度维持在 62–72% 最显梦幻通透，避免过亮导致三色融成纯白",
            "Keep pastel brightness around 62–72% so sky, lilac, and pink stay distinct instead of washing white",
            "馬卡龍淺色調亮度維持在 62–72% 最顯夢幻通透，避免過亮導致三色融成純白",
            "パステル調は輝度 62–72% が絶妙。明るすぎると白飛びしやすいため控えめが上品です",
        ),
        vibe_tags: &["Cozy Desk", "Vaporwave"],
        mode: EffectMode::PlasmaFlow,
        primary_hex: "#A5F3FC",
        secondary_hex: "#C4B5FD",
        tertiary_hex: "#FBCFE8",
        primary: Rgb::new(0xA5, 0xF3, 0xFC),
        secondary: Rgb::new(0xC4, 0xB5, 0xFD),
        tertiary: Rgb::new(0xFB, 0xCF, 0xE8),
        brightness: 70,
        speed: 24,
        scale: 86,
        zone_phase: 18,
        smoothness: 88,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: false,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "crimson-velvet-cinema",
        scenario: PresetScenario::Cinema,
        name_i18n: LocalizedText::new(
            "红绒影院",
            "Crimson Velvet Cinema",
            "紅絨影院",
            "深紅ベルベットシネマ",
        ),
        recommended_for_i18n: LocalizedText::new(
            "关灯看大片与古典红幕氛围，28% 低眩光勃艮第酒红深呼吸",
            "Classic movie-house ambience with 28% low-glare burgundy velvet slow breathing",
            "關燈看大片與古典紅幕氛圍，28% 低眩光勃艮第酒紅深呼吸",
            "暗室の映画鑑賞や重厚なシアター空間に。28% 低グレアの深紅ベルベットが静かに呼吸します",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "红光波长对暗视力干扰极低，开启 Gamma 2.2 并保持 24–30% 亮度呈现天鹅绒般深邃酒红",
            "Deep red preserves night vision—enable Gamma 2.2 at 24–30% for rich velvet burgundy depth",
            "紅光波長對暗視力干擾極低，開啟 Gamma 2.2 並保持 24–30% 亮度呈現天鵝絨般深邃酒紅",
            "赤色光は暗所視力を妨げません。ガンマ 2.2＋輝度 24–30% で気品あるボルドーに仕上がります",
        ),
        vibe_tags: &["Stealth", "Cozy Desk"],
        mode: EffectMode::Breathing,
        primary_hex: "#E11D48",
        secondary_hex: "#881337",
        tertiary_hex: "#1C040B",
        primary: Rgb::new(0xE1, 0x1D, 0x48),
        secondary: Rgb::new(0x88, 0x13, 0x37),
        tertiary: Rgb::new(0x1C, 0x04, 0x0B),
        brightness: 28,
        speed: 16,
        scale: 100,
        zone_phase: 0,
        smoothness: 92,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: false,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "bioluminescent-reef",
        scenario: PresetScenario::Ambient,
        name_i18n: LocalizedText::new(
            "荧光珊瑚礁",
            "Bioluminescent Reef",
            "螢光珊瑚礁",
            "発光サンゴ礁",
        ),
        recommended_for_i18n: LocalizedText::new(
            "深海奇境与多彩质感桌搭，松石青、深紫罗兰与珊瑚粉三色涌动",
            "Vibrant tropical reef flow weaving luminous turquoise, violet, and living coral hues",
            "深海奇境與多彩質感桌搭，松石青、深紫羅蘭與珊瑚粉三色湧動",
            "神秘的な深海リゾート気分に。ターコイズ・バイオレット・コーラルが豊かに流れます",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "波纹密度 90–105% 可让青紫粉三色在每把风扇交替浮现，搭配 20% 相位差立体层次拉满",
            "Set Wave Scale to 90–105% with 20% Zone Phase so turquoise, violet, and coral ripple organically",
            "波紋密度 90–105% 可讓青紫粉三色在每顆風扇交替浮現，搭配 20% 相位差立體層次拉滿",
            "波形スケール 90–105%・位相差 20% で 3 色が波打つように連なり奥行きが増します",
        ),
        vibe_tags: &["Nature", "Vaporwave"],
        mode: EffectMode::GradientFlow,
        primary_hex: "#2DD4BF",
        secondary_hex: "#8B5CF6",
        tertiary_hex: "#FB7185",
        primary: Rgb::new(0x2D, 0xD4, 0xBF),
        secondary: Rgb::new(0x8B, 0x5C, 0xF6),
        tertiary: Rgb::new(0xFB, 0x71, 0x85),
        brightness: 78,
        speed: 28,
        scale: 94,
        zone_phase: 20,
        smoothness: 84,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: false,
        gpu_effect_override: None,
    },

    // -----------------------------------------------------------------------
    // 27..=50: 24 Brand-New GPU-Exclusive Lightbar Presets (`gpu_only: true`)
    // -----------------------------------------------------------------------
    PresetMeta {
        id: "gpu-geforce-emerald",
        scenario: PresetScenario::Gpu,
        name_i18n: LocalizedText::new(
            "GeForce 信仰绿",
            "GeForce Emerald",
            "GeForce 信仰綠",
            "GeForce エメラルド",
        ),
        recommended_for_i18n: LocalizedText::new(
            "经典 GeForce 标识绿灯条，82% 饱满鲜绿沉稳呼吸致敬旗舰基因",
            "Iconic signature GeForce emerald breathing glow tuned for flagship GPU logo lightbars",
            "經典 GeForce 標識綠燈條，82% 飽滿鮮綠沉穩呼吸致敬旗艦基因",
            "象徴的な GeForce エメラルドグリーン。旗艦 GPU ロゴバーに映える重厚な呼吸発光",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "仅作用于显卡不改动机箱风扇；偏好经典常亮标牌可一键切换为「纯色常亮」模式",
            "Styles only your GPU while keeping case fans intact; switch mode to Static for a classic logo badge",
            "僅作用於顯示卡不更動機殼風扇；偏好經典恆亮標牌可一鍵切換為「純色恆亮」模式",
            "ケースファンを変えず GPU のみに適用。定番ロゴ常時点灯にしたい時は単色モードへ切替可能",
        ),
        vibe_tags: &["GPU", "Nature"],
        mode: EffectMode::Breathing,
        primary_hex: "#76B900",
        secondary_hex: "#2E5900",
        tertiary_hex: "#081400",
        primary: Rgb::new(0x76, 0xB9, 0x00),
        secondary: Rgb::new(0x2E, 0x59, 0x00),
        tertiary: Rgb::new(0x08, 0x14, 0x00),
        brightness: 82,
        speed: 24,
        scale: 100,
        zone_phase: 0,
        smoothness: 88,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: true,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "gpu-founders-titanium",
        scenario: PresetScenario::Gpu,
        name_i18n: LocalizedText::new(
            "钛金公版白",
            "Founders Titanium",
            "鈦金公版白",
            "ファウンダーズ・チタン",
        ),
        recommended_for_i18n: LocalizedText::new(
            "致敬公版 FE 极简工业美学，62% 纯净冷钛白常亮百搭任意风扇配色",
            "Clean Founders Edition industrial aesthetic—crisp 62% titanium white pairs with any fan theme",
            "致敬公版 FE 極簡工業美學，62% 純淨冷鈦白恆亮百搭任意風扇配色",
            "FE 公版モデルの工業美に敬意を表した 62% チタンホワイト単色。どんなファン色とも好相性",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "显卡灯条静态常亮零 CPU 占用；深色机箱可提至 70%，暗房使用可压至 40–50%",
            "Static GPU lighting uses 0% CPU—raise to 70% in dark cases or dim to 40–50% at night",
            "顯示卡燈條靜態恆亮零 CPU 佔用；深色機殼可提至 70%，暗房使用可壓至 40–50%",
            "静止点灯で CPU 負荷 0%。暗色ケースは 70%、夜間は 40–50% に調整すると上品です",
        ),
        vibe_tags: &["GPU", "Minimal", "Nordic"],
        mode: EffectMode::Static,
        primary_hex: "#EEF4FF",
        secondary_hex: "#94A3B8",
        tertiary_hex: "#1E293B",
        primary: Rgb::new(0xEE, 0xF4, 0xFF),
        secondary: Rgb::new(0x94, 0xA3, 0xB8),
        tertiary: Rgb::new(0x1E, 0x29, 0x3B),
        brightness: 62,
        speed: 15,
        scale: 100,
        zone_phase: 0,
        smoothness: 90,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: true,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "gpu-blackwell-core",
        scenario: PresetScenario::Gpu,
        name_i18n: LocalizedText::new(
            "Blackwell 算力核",
            "Blackwell Core",
            "Blackwell 算力核",
            "Blackwell コア",
        ),
        recommended_for_i18n: LocalizedText::new(
            "次世代旗舰显卡专属流光，翡翠青绿与量子天蓝在灯条上如丝绸涌动",
            "Next-gen flagship GPU signature blending luminous emerald mint and quantum cyan silk",
            "次世代旗艦顯示卡專屬流光，翡翠青綠與量子天藍在燈條上如絲綢湧動",
            "次世代フラッグシップ GPU 向けの象徴フロー。エメラルドミントと量子シアンが滑らかに巡ります",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "速度保持 26–34% 展现强劲而克制的算力脉冲感；也可点击一键同步全机形成统一旗舰主题",
            "Keep Speed at 26–34% for refined flagship energy, or click Sync All to unify the entire rig",
            "速度保持 26–34% 展現強勁而克制的算力脈衝感；也可點擊一鍵同步全機形成統一旗艦主題",
            "速度 26–34% で洗練された演算コアの脈動を演出。全同期で筐体全体の統一テーマにも最適",
        ),
        vibe_tags: &["GPU", "Cyberpunk", "Nordic"],
        mode: EffectMode::AuroraSilk,
        primary_hex: "#00F5A0",
        secondary_hex: "#00D9F5",
        tertiary_hex: "#0B132B",
        primary: Rgb::new(0x00, 0xF5, 0xA0),
        secondary: Rgb::new(0x00, 0xD9, 0xF5),
        tertiary: Rgb::new(0x0B, 0x13, 0x2B),
        brightness: 82,
        speed: 30,
        scale: 92,
        zone_phase: 16,
        smoothness: 84,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: true,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "gpu-overclock-crimson",
        scenario: PresetScenario::Gpu,
        name_i18n: LocalizedText::new(
            "超频红警",
            "Overclock Crimson",
            "超頻紅警",
            "オーバークロック紅蓮",
        ),
        recommended_for_i18n: LocalizedText::new(
            "高频超频与极限竞技状态，92% 炽烈绯红与熔橙脉冲释放显卡战力",
            "High-voltage overclock energy—92% crimson and molten-orange pulses ignite your GPU bar",
            "高頻超頻與極限競技狀態，92% 熾烈緋紅與熔橙脈衝釋放顯示卡戰力",
            "極限オーバークロック演出。92% の鮮烈な深紅と溶岩オレンジのパルスが戦闘力を主張します",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "搭配暗色静音风扇时视觉冲击力最强；觉得节奏过猛可将速度微调至 38–44%",
            "Pops dramatically against stealth case fans; trim Speed to 38–44% for a heavier pulse cadence",
            "搭配暗色靜音風扇時視覺衝擊力最強；覺得節奏過猛可將速度微調至 38–44%",
            "暗めのケースファンと組むと迫力抜群。強すぎると感じたら速度 38–44% に緩めてください",
        ),
        vibe_tags: &["GPU", "Cyberpunk"],
        mode: EffectMode::NeonPulse,
        primary_hex: "#FF1E42",
        secondary_hex: "#FF6B00",
        tertiary_hex: "#24040A",
        primary: Rgb::new(0xFF, 0x1E, 0x42),
        secondary: Rgb::new(0xFF, 0x6B, 0x00),
        tertiary: Rgb::new(0x24, 0x04, 0x0A),
        brightness: 92,
        speed: 52,
        scale: 112,
        zone_phase: 0,
        smoothness: 48,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: true,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "gpu-thermal-sentinel",
        scenario: PresetScenario::Gpu,
        name_i18n: LocalizedText::new(
            "显卡温控哨兵",
            "GPU Thermal Sentinel",
            "顯示卡溫控哨兵",
            "GPU サーマル監視",
        ),
        recommended_for_i18n: LocalizedText::new(
            "专为显卡本体打造的实时温度指示灯：38°C 冰青 → 59°C 琥珀 → 80°C 赤红",
            "Turns your GPU lightbar into a live NVML thermal gauge: 38°C ice cyan → 59°C amber → 80°C red",
            "專為顯示卡本體打造的即時溫度指示燈：38°C 冰青 → 59°C 琥珀 → 80°C 赤紅",
            "GPU ライトバー自体をリアルタイム温度計に。38°C 氷青 → 59°C 琥珀 → 80°C 深紅へ直感変化",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "无需改动机箱风扇灯效，单看显卡侧标即可实时掌控 3A 游戏与渲染时的核心温度",
            "Leaves your case fans untouched while giving instant peripheral readouts of GPU core thermals",
            "無需更動機殼風扇燈效，單看顯示卡側標即可即時掌控 3A 遊戲與渲染時的核心溫度",
            "ケースファンの色を崩さず、GPU 側面ロゴの色だけで 3A ゲーム中の発熱を瞬時に把握できます",
        ),
        vibe_tags: &["GPU", "Reactive"],
        mode: EffectMode::TemperatureSync,
        primary_hex: "#00E5FF",
        secondary_hex: "#F59E0B",
        tertiary_hex: "#FF2E54",
        primary: Rgb::new(0x00, 0xE5, 0xFF),
        secondary: Rgb::new(0xF5, 0x9E, 0x0B),
        tertiary: Rgb::new(0xFF, 0x2E, 0x54),
        brightness: 84,
        speed: 34,
        scale: 100,
        zone_phase: 0,
        smoothness: 82,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 80,
        audio_sensitivity: 100,
        gpu_only: true,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "gpu-silent-ice-guard",
        scenario: PresetScenario::Gpu,
        name_i18n: LocalizedText::new(
            "低温静音守卫",
            "Silent Ice Guard",
            "低溫靜音守衛",
            "静音アイスガード",
        ),
        recommended_for_i18n: LocalizedText::new(
            "水冷与大散热旗舰显卡优选，32–75°C 精细冰白转蔚蓝并在高载时红警提示",
            "Calibrated for water-cooled & triple-fan GPUs (32–75°C): frost white → sky blue → crimson alert",
            "水冷與大散熱旗艦顯示卡優選，32–75°C 精細冰白轉蔚藍並在高載時紅警提示",
            "水冷・大型クーラー搭載 GPU 向けの 32–75°C 精密レンジ。氷白→空青→高負荷時のみ紅警告",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "日常低载保持淡雅冰白毫不刺眼，仅当显卡接近 75°C 警戒线时转为醒目绯红提醒",
            "Stays serene frost-white during quiet browsing and only shifts to crimson near the 75°C ceiling",
            "日常低載保持淡雅冰白毫不刺眼，僅當顯示卡接近 75°C 警戒線時轉為醒目緋紅提醒",
            "普段の静音稼働時は穏やかな氷白を保ち、75°C 付近に迫った時だけ鮮やかに警告します",
        ),
        vibe_tags: &["GPU", "Reactive", "Nordic"],
        mode: EffectMode::TemperatureSync,
        primary_hex: "#E0F7FF",
        secondary_hex: "#38BDF8",
        tertiary_hex: "#FF2E54",
        primary: Rgb::new(0xE0, 0xF7, 0xFF),
        secondary: Rgb::new(0x38, 0xBD, 0xF8),
        tertiary: Rgb::new(0xFF, 0x2E, 0x54),
        brightness: 72,
        speed: 28,
        scale: 100,
        zone_phase: 0,
        smoothness: 86,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 32,
        hot_c: 75,
        audio_sensitivity: 100,
        gpu_only: true,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "gpu-lava-load-meter",
        scenario: PresetScenario::Gpu,
        name_i18n: LocalizedText::new(
            "算力负载熔炉",
            "Compute Load Forge",
            "算力負載熔爐",
            "演算ロード・フォージ",
        ),
        recommended_for_i18n: LocalizedText::new(
            "编译、AI 推理与视频导出监控，随 30–90% 系统算力负载由靛紫渐变为熔金",
            "Maps 30–90% compute load onto your GPU bar—shifting smoothly from indigo through violet to amber",
            "編譯、AI 推理與影片匯出監控，隨 30–90% 系統算力負載由靛紫漸變為熔金",
            "ビルドや AI 推論、書き出し作業に。30–90% の演算負荷に応じて藍紫から溶岩ゴールドへ変貌",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "采用系统负载曲线驱动，即使散热极佳温度不高也能直观感知后台高并发运算进度",
            "Driven by live load utilization so you can spot heavy background workloads even on cool loops",
            "採用系統負載曲線驅動，即使散熱極佳溫度不高也能直覺感知後台高併發運算進度",
            "温度ではなく負荷率で駆動するため、冷却性能が高く温度が上がらない環境でも稼働状況が一目瞭然",
        ),
        vibe_tags: &["GPU", "Reactive", "Cyberpunk"],
        mode: EffectMode::TemperatureSync,
        primary_hex: "#6366F1",
        secondary_hex: "#A855F7",
        tertiary_hex: "#F59E0B",
        primary: Rgb::new(0x63, 0x66, 0xF1),
        secondary: Rgb::new(0xA8, 0x55, 0xF7),
        tertiary: Rgb::new(0xF5, 0x9E, 0x0B),
        brightness: 85,
        speed: 36,
        scale: 100,
        zone_phase: 0,
        smoothness: 78,
        reverse: false,
        temp_source: TempSource::CpuLoad,
        cool_c: 30,
        hot_c: 90,
        audio_sensitivity: 100,
        gpu_only: true,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "gpu-bass-reactor",
        scenario: PresetScenario::Gpu,
        name_i18n: LocalizedText::new(
            "显卡声波反应堆",
            "GPU Bass Reactor",
            "顯示卡聲波反應堆",
            "GPU ベース・リアクター",
        ),
        recommended_for_i18n: LocalizedText::new(
            "听歌与影音律动神器，仅让显卡灯条随系统鼓点节奏实时呼吸跃动",
            "Turns your GPU lightbar into a crisp WASAPI beat reactor (115% gain) while fans stay calm",
            "聽歌與影音律動神器，僅讓顯示卡燈條隨系統鼓點節奏即時呼吸躍動",
            "音楽再生や MV 鑑賞に。ケースファンは落ち着いたまま GPU バーだけが低音ビートに連動します",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "115% 灵敏度专为显卡短灯条优化；若播放器音量偏小可进一步上调至 135–150%",
            "115% audio gain is tuned for punchy GPU lightbar response—raise to 135–150% for low volume",
            "115% 靈敏度專為顯示卡短燈條優化；若播放器音量偏小可進一步上調至 135–150%",
            "感度 115% は GPU バーで弾む絶妙値。小音量再生時は 135–150% まで上げると反応が増します",
        ),
        vibe_tags: &["GPU", "Reactive", "Cyberpunk"],
        mode: EffectMode::AudioReactive,
        primary_hex: "#00F5FF",
        secondary_hex: "#A855F7",
        tertiary_hex: "#EC4899",
        primary: Rgb::new(0x00, 0xF5, 0xFF),
        secondary: Rgb::new(0xA8, 0x55, 0xF7),
        tertiary: Rgb::new(0xEC, 0x48, 0x99),
        brightness: 90,
        speed: 58,
        scale: 100,
        zone_phase: 0,
        smoothness: 64,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 115,
        gpu_only: true,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "gpu-cyber-katana",
        scenario: PresetScenario::Gpu,
        name_i18n: LocalizedText::new("赛博武士刃", "Cyber Katana", "賽博武士刃", "サイバー刀"),
        recommended_for_i18n: LocalizedText::new(
            "霓虹赛博机箱点睛之笔，激光洋红与电光青蓝在显卡刃口凌厉交替",
            "Laser-magenta and electric-cyan blade pulses engineered for cybernetic GPU showcases",
            "霓虹賽博機殼點睛之筆，雷射洋紅與電光青藍在顯示卡刃口凌厲交替",
            "サイバーパンク筐体の主役に。レーザーマゼンタと電撃シアンが刃のように鋭く交差します",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "52% 柔和度保留利落刀锋对比，将柔和度调低至 35% 会呈现更具侵略性的霓虹闪切感",
            "52% Smoothness preserves crisp edge contrast; lower to 35% for razor-sharp neon flashes",
            "52% 柔和度保留俐落刀鋒對比，將柔和度調低至 35% 會呈現更具侵略性的霓虹閃切感",
            "なめらかさ 52% でシャープな刃先を維持。35% 付近にするとさらに鋭いフラッシュ感になります",
        ),
        vibe_tags: &["GPU", "Cyberpunk"],
        mode: EffectMode::NeonPulse,
        primary_hex: "#FF007F",
        secondary_hex: "#00F0FF",
        tertiary_hex: "#160826",
        primary: Rgb::new(0xFF, 0x00, 0x7F),
        secondary: Rgb::new(0x00, 0xF0, 0xFF),
        tertiary: Rgb::new(0x16, 0x08, 0x26),
        brightness: 90,
        speed: 48,
        scale: 110,
        zone_phase: 0,
        smoothness: 52,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: true,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "gpu-plasma-arc",
        scenario: PresetScenario::Gpu,
        name_i18n: LocalizedText::new(
            "电弧核聚变",
            "Arc Reactor",
            "電弧核融合",
            "アーク・リアクター",
        ),
        recommended_for_i18n: LocalizedText::new(
            "科幻反应堆视觉核心，冰白电弧与深钴等离子体在显卡中央蓄能涌动",
            "Sci-fi core aesthetic—luminous arc white and cobalt plasma surging across the GPU bar",
            "科幻反應堆視覺核心，冰白電弧與深鈷電漿體在顯示卡中央蓄能湧動",
            "SF リアクター風のエネルギー核。白熱アークと深海コバルトのプラズマが GPU 中央で脈打ちます",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "配黑灰/银白金属显卡装甲极具机械感，开启 Gamma 2.2 让深蓝暗部层次更加立体",
            "Looks unmistakable on gunmetal or silver shrouds; Gamma 2.2 deepens the cobalt core contrast",
            "配黑灰/銀白金屬顯示卡裝甲極具機械感，開啟 Gamma 2.2 讓深藍暗部層次更加立體",
            "ガンメタやシルバー筐体の GPU に抜群の重厚感。ガンマ 2.2 で深藍の陰影が引き締まります",
        ),
        vibe_tags: &["GPU", "Cyberpunk", "Nordic"],
        mode: EffectMode::PlasmaFlow,
        primary_hex: "#E0F7FF",
        secondary_hex: "#00C2FF",
        tertiary_hex: "#0A2463",
        primary: Rgb::new(0xE0, 0xF7, 0xFF),
        secondary: Rgb::new(0x00, 0xC2, 0xFF),
        tertiary: Rgb::new(0x0A, 0x24, 0x63),
        brightness: 86,
        speed: 34,
        scale: 94,
        zone_phase: 14,
        smoothness: 80,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: true,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "gpu-hyper-violet",
        scenario: PresetScenario::Gpu,
        name_i18n: LocalizedText::new(
            "超维紫电",
            "Hyper Violet",
            "超維紫電",
            "ハイパーバイオレット",
        ),
        recommended_for_i18n: LocalizedText::new(
            "紫黑高能主机专属灯效，电光薰衣草与深渊紫彗星沿显卡灯带疾驰",
            "High-energy purple-black rigs—electric lavender and deep amethyst comets streak across your GPU",
            "紫黑高能主機專屬燈效，電光薰衣草與深淵紫彗星沿顯示卡燈帶疾馳",
            "黒紫ゲーミング構成に。鮮やかなラベンダーと深紫の彗星が GPU ライトバーを疾走します",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "长条形显卡灯带效果尤为惊艳；开启反转可自由切换紫电从左向右或从右向左划过",
            "Shines on full-length GPU lightbars; toggle Reverse to flip the violet comet direction",
            "長條形顯示卡燈帶效果尤為驚豔；開啟反轉可自由切換紫電從左向右或從右向左劃過",
            "横長ライトバー搭載 GPU で真価を発揮。流れ反転で彗星の進行方向を自在に切り替えられます",
        ),
        vibe_tags: &["GPU", "Cyberpunk", "Vaporwave"],
        mode: EffectMode::Comet,
        primary_hex: "#C084FC",
        secondary_hex: "#7C3AED",
        tertiary_hex: "#1E103C",
        primary: Rgb::new(0xC0, 0x84, 0xFC),
        secondary: Rgb::new(0x7C, 0x3A, 0xED),
        tertiary: Rgb::new(0x1E, 0x10, 0x3C),
        brightness: 88,
        speed: 46,
        scale: 108,
        zone_phase: 0,
        smoothness: 54,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: true,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "gpu-acid-venom",
        scenario: PresetScenario::Gpu,
        name_i18n: LocalizedText::new("毒液酸绿", "Acid Venom", "毒液酸綠", "アシッドヴェノム"),
        recommended_for_i18n: LocalizedText::new(
            "生化机甲与暗黑绿装主机，高饱和荧光酸绿与翡翠毒液流光奔涌",
            "Bio-mech & dark-green showcase builds with toxic acid-lime and emerald gradient flow",
            "生化機甲與暗黑綠裝主機，高飽和螢光酸綠與翡翠毒液流光奔湧",
            "バイオメカ・黒緑ビルドに。鮮烈なアシッドライムとエメラルドが脈打つように流れます",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "深森绿底色（#052E16）让亮酸绿更具通透立体感，搭配黑曜隐匿风扇反差极佳",
            "The deep forest base (#052E16) makes acid lime pop—pairs sharply with dark stealth fans",
            "深森綠底色（#052E16）讓亮酸綠更具通透立體感，搭配黑曜隱匿風扇反差極佳",
            "深緑ベース（#052E16）が鮮やかなライムを際立たせます。暗いステルスファンと相性抜群",
        ),
        vibe_tags: &["GPU", "Cyberpunk", "Nature"],
        mode: EffectMode::GradientFlow,
        primary_hex: "#A3FF12",
        secondary_hex: "#10B981",
        tertiary_hex: "#052E16",
        primary: Rgb::new(0xA3, 0xFF, 0x12),
        secondary: Rgb::new(0x10, 0xB9, 0x81),
        tertiary: Rgb::new(0x05, 0x2E, 0x16),
        brightness: 85,
        speed: 38,
        scale: 100,
        zone_phase: 16,
        smoothness: 74,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: true,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "gpu-crimson-samurai",
        scenario: PresetScenario::Gpu,
        name_i18n: LocalizedText::new(
            "绯红浪人",
            "Crimson Samurai",
            "緋紅浪人",
            "緋紅の浪人",
        ),
        recommended_for_i18n: LocalizedText::new(
            "黑红硬朗风格显卡灯效，沉稳绯红与深赤暗影缓慢吐纳不张扬",
            "Brooding black-and-red GPU style—refined crimson breathing with deep obsidian shadows",
            "黑紅硬朗風格顯示卡燈效，沉穩緋紅與深赤暗影緩慢吐納不張揚",
            "重厚な黒赤構成向けの GPU 演出。気品ある深紅と漆黒の陰影が落ち着いて呼吸します",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "78% 亮度兼顾红光质感与护眼平衡，夜间玩单机大作时可将亮度降至 55% 更显沉稳",
            "78% balances rich crimson punch without harshness; lower to 55% for late-night story games",
            "78% 亮度兼顧紅光質感與護眼平衡，夜間玩單機大作時可將亮度降至 55% 更顯沉穩",
            "輝度 78% で重厚さと見やすさを両立。深夜のソロゲームでは 55% に落とすとさらに渋く映えます",
        ),
        vibe_tags: &["GPU", "Stealth"],
        mode: EffectMode::Breathing,
        primary_hex: "#FF2E54",
        secondary_hex: "#B91C1C",
        tertiary_hex: "#18050A",
        primary: Rgb::new(0xFF, 0x2E, 0x54),
        secondary: Rgb::new(0xB9, 0x1C, 0x1C),
        tertiary: Rgb::new(0x18, 0x05, 0x0A),
        brightness: 78,
        speed: 26,
        scale: 100,
        zone_phase: 0,
        smoothness: 86,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: true,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "gpu-neon-outrun",
        scenario: PresetScenario::Gpu,
        name_i18n: LocalizedText::new("落日飙车 84", "Outrun '84", "落日飆車 84", "アウトラン '84"),
        recommended_for_i18n: LocalizedText::new(
            "80 年代合成波与复古霓虹公路主题，落日粉、琥珀橙与霓紫顺滑流淌",
            "Retro 80s synthwave GPU glow blending neon magenta, sunset amber, and royal ultraviolet",
            "80 年代合成波與復古霓虹公路主題，落日粉、琥珀橙與霓紫順滑流淌",
            "80 年代シンセウェーブ気分に。ネオンピンク・夕陽オレンジ・深い紫が滑らかに流れます",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "单点 LED 显卡也会完整循环三色复古色调；与「蒸汽波日落」风扇组合尤为协调",
            "Cycles smoothly across all 3 synthwave stops even on 1-LED GPUs—pairs naturally with Vaporwave fans",
            "單點 LED 顯示卡也會完整循環三色復古色調；與「蒸汽波日落」風扇組合尤為協調",
            "単灯 GPU でも 3 色が綺麗に循環。ケースファンを「ヴェイパーサンセット」にすると統一感抜群",
        ),
        vibe_tags: &["GPU", "Vaporwave"],
        mode: EffectMode::GradientFlow,
        primary_hex: "#FF4ECD",
        secondary_hex: "#FF9F1C",
        tertiary_hex: "#3A0CA3",
        primary: Rgb::new(0xFF, 0x4E, 0xCD),
        secondary: Rgb::new(0xFF, 0x9F, 0x1C),
        tertiary: Rgb::new(0x3A, 0x0C, 0xA3),
        brightness: 86,
        speed: 36,
        scale: 98,
        zone_phase: 16,
        smoothness: 76,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: true,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "gpu-quantum-prism",
        scenario: PresetScenario::Gpu,
        name_i18n: LocalizedText::new(
            "量子光谱",
            "Quantum Prism",
            "量子光譜",
            "クォンタムプリズム",
        ),
        recommended_for_i18n: LocalizedText::new(
            "高级感显卡彩虹方案，80% 亮度配 28% 从容流速呈现光学棱镜折射质感",
            "Studio-refined GPU rainbow wave at 80% brightness and calm 28% speed—sleek optical prism sheen",
            "高級感顯示卡彩虹方案，80% 亮度配 28% 從容流速呈現光學稜鏡折射質感",
            "上品な GPU レインボー。輝度 80%・速度 28% の落ち着いた流れで光学プリズムのような輝きに",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "刻意压低转速告别刺眼跑马灯；若想更快展示全色谱可将速度调至 40–48%",
            "Intentionally paced slow to avoid cheap rainbow flicker; bump Speed to 40–48% for brisker sweeps",
            "刻意壓低轉速告別刺眼跑馬燈；若想更快展示全色譜可將速度調至 40–48%",
            "あえて低速に抑えて安っぽい点滅感を排除。もう少し動きを出したい時は速度 40–48% が目安",
        ),
        vibe_tags: &["GPU", "Vaporwave"],
        mode: EffectMode::RainbowWave,
        primary_hex: "#00E5FF",
        secondary_hex: "#A855F7",
        tertiary_hex: "#EC4899",
        primary: Rgb::new(0x00, 0xE5, 0xFF),
        secondary: Rgb::new(0xA8, 0x55, 0xF7),
        tertiary: Rgb::new(0xEC, 0x48, 0x99),
        brightness: 80,
        speed: 28,
        scale: 88,
        zone_phase: 16,
        smoothness: 84,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: true,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "gpu-holo-cycle",
        scenario: PresetScenario::Gpu,
        name_i18n: LocalizedText::new(
            "全息幻彩环",
            "Hologram Cycle",
            "全息幻彩環",
            "ホログラムサイクル",
        ),
        recommended_for_i18n: LocalizedText::new(
            "专为单区/整条同步显卡灯效优化，丝滑遍历全色环如全息镀膜般温润流转",
            "Tailored for single-zone & logo GPU LEDs—glides smoothly through the full holographic spectrum",
            "專為單區/整條同步顯示卡燈效優化，絲滑遍歷全色環如全息鍍膜般溫潤流轉",
            "単ゾーン・ロゴ LED 搭載 GPU に最適化。ホログラム塗装のように滑らかに全色相を巡ります",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "Color Cycle 让整块显卡灯牌同步匀变无断层，30% 速度配合 88% 柔和度极具质感",
            "Color Cycle shifts the entire GPU emblem seamlessly—30% Speed and 88% Smoothness stay effortless",
            "Color Cycle 讓整塊顯示卡燈牌同步勻變無斷層，30% 速度配合 88% 柔和度極具質感",
            "色相循環は GPU ロゴ全体がムラなく美しく移り変わります。速度 30%・なめらかさ 88% が王道",
        ),
        vibe_tags: &["GPU", "Vaporwave"],
        mode: EffectMode::ColorCycle,
        primary_hex: "#38BDF8",
        secondary_hex: "#F472B6",
        tertiary_hex: "#34D399",
        primary: Rgb::new(0x38, 0xBD, 0xF8),
        secondary: Rgb::new(0xF4, 0x72, 0xB6),
        tertiary: Rgb::new(0x34, 0xD3, 0x99),
        brightness: 78,
        speed: 30,
        scale: 100,
        zone_phase: 0,
        smoothness: 88,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: true,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "gpu-champagne-gold",
        scenario: PresetScenario::Gpu,
        name_i18n: LocalizedText::new(
            "香槟鎏金",
            "Champagne Gold",
            "香檳鎏金",
            "シャンパンゴールド",
        ),
        recommended_for_i18n: LocalizedText::new(
            "黑金奢华主机与胡桃木桌面点睛，68% 香槟暖金配古铜暗底轻奢呼吸",
            "Luxury black-and-gold or walnut builds—68% champagne gold breathing gently over bronze shadow",
            "黑金奢華主機與胡桃木桌面點睛，68% 香檳暖金配古銅暗底輕奢呼吸",
            "黒金ラグジュアリーやウォールナットデスクに。68% のシャンパンゴールドが優雅に呼吸します",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "金色系高度依赖 Gamma 2.2 校正以避免偏黄偏绿；开启后呈现纯正高级香槟鎏金",
            "Gold tones rely on Gamma 2.2 to avoid looking greenish—keep Gamma enabled for true champagne warmth",
            "金色系高度依賴 Gamma 2.2 校正以避免偏黃偏綠；開啟後呈現純正高級香檳鎏金",
            "ゴールド発色はガンマ 2.2 オンが鍵。緑みを抑え、気品あるシャンパンの輝きを忠実に再現します",
        ),
        vibe_tags: &["GPU", "Cozy Desk", "Minimal"],
        mode: EffectMode::Breathing,
        primary_hex: "#FFE8A3",
        secondary_hex: "#D4AF37",
        tertiary_hex: "#3D2B07",
        primary: Rgb::new(0xFF, 0xE8, 0xA3),
        secondary: Rgb::new(0xD4, 0xAF, 0x37),
        tertiary: Rgb::new(0x3D, 0x2B, 0x07),
        brightness: 68,
        speed: 22,
        scale: 100,
        zone_phase: 0,
        smoothness: 90,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: true,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "gpu-frost-diamond",
        scenario: PresetScenario::Gpu,
        name_i18n: LocalizedText::new("冰晶钻白", "Frost Diamond", "冰晶鑽白", "フロストダイヤ"),
        recommended_for_i18n: LocalizedText::new(
            "白色旗舰显卡与水钻风灯条，纯白与冰蓝星芒细碎闪烁如切面水晶",
            "Crystal-cut white & silver GPU shrouds with pure diamond and frost-blue starlight glints",
            "白色旗艦顯示卡與水鑽風燈條，純白與冰藍星芒細碎閃爍如切面水晶",
            "ホワイト旗艦 GPU やクリスタル調バーに。純白と氷青の星屑がカットダイヤのように煌めきます",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "调低柔和度至 50% 可强化钻石切面的清脆微闪感；搭配白色机箱清透不发黄",
            "Lower Smoothness to 50% for sharper crystal facets; stays crisp ice-white inside white builds",
            "調低柔和度至 50% 可強化鑽石切面的清脆微閃感；搭配白色機殼清透不發黃",
            "なめらかさ 50% 付近でより繊細なクリスタルの煌めきに。白筐体でも黄ばみのない透明感です",
        ),
        vibe_tags: &["GPU", "Nordic", "Minimal"],
        mode: EffectMode::Starlight,
        primary_hex: "#FFFFFF",
        secondary_hex: "#BAE6FD",
        tertiary_hex: "#0F172A",
        primary: Rgb::new(0xFF, 0xFF, 0xFF),
        secondary: Rgb::new(0xBA, 0xE6, 0xFD),
        tertiary: Rgb::new(0x0F, 0x17, 0x2A),
        brightness: 74,
        speed: 30,
        scale: 102,
        zone_phase: 0,
        smoothness: 72,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: true,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "gpu-rose-quartz",
        scenario: PresetScenario::Gpu,
        name_i18n: LocalizedText::new("玫瑰石英", "Rose Quartz", "玫瑰石英", "ローズクォーツ"),
        recommended_for_i18n: LocalizedText::new(
            "粉色与浅色主题装机优选，樱粉与蔷薇玫瑰在深莓底色上如玉石丝滑流转",
            "Pastel & white-pink GPU builds with silky petal pink and rose quartz over deep berry velvet",
            "粉色與淺色主題裝機優選，櫻粉與薔薇玫瑰在深莓底色上如玉石絲滑流轉",
            "ピンク・ホワイト系ビルドの GPU に。桜ピンクとローズクォーツが宝石のように滑らかに揺らぎます",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "70% 亮度保留柔粉的温润饱和度，配合 88% 高柔和度呈现天然玫瑰石英的温润光泽",
            "70% Brightness and 88% Smoothness preserve creamy rose saturation without clipping into white",
            "70% 亮度保留柔粉的溫潤飽和度，配合 88% 高柔和度呈現天然玫瑰石英的溫潤光澤",
            "輝度 70%・なめらかさ 88% が最も上品。白飛びを防ぎ天然ローズクォーツの艶を再現します",
        ),
        vibe_tags: &["GPU", "Cozy Desk", "Nature"],
        mode: EffectMode::AuroraSilk,
        primary_hex: "#FFC8DD",
        secondary_hex: "#FF8FAB",
        tertiary_hex: "#590D22",
        primary: Rgb::new(0xFF, 0xC8, 0xDD),
        secondary: Rgb::new(0xFF, 0x8F, 0xAB),
        tertiary: Rgb::new(0x59, 0x0D, 0x22),
        brightness: 70,
        speed: 24,
        scale: 90,
        zone_phase: 14,
        smoothness: 88,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: true,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "gpu-midnight-obsidian",
        scenario: PresetScenario::Gpu,
        name_i18n: LocalizedText::new("暗影潜行", "Shadow Stealth", "暗影潛行", "シャドウステルス"),
        recommended_for_i18n: LocalizedText::new(
            "极致低调与夜间观影专享，仅保留 22% 灰蓝微光勾勒显卡轮廓绝不抢镜",
            "Ultra-stealth GPU silhouette—22% slate breathing subtly outlines your card with zero glare",
            "極致低調與夜間觀影專享，僅保留 22% 灰藍微光勾勒顯示卡輪廓絕不搶鏡",
            "究極の控えめ美学・夜間視聴に。22% のスレート微光が GPU 輪郭だけを静かに浮かび上がらせます",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "95% 柔和度配合 16% 超缓速呼吸几乎无存在感，是既想保留一点质感又怕刺眼时的理想选择",
            "95% Smoothness at 16% Speed feels whisper-quiet—ideal when you want subtle presence without glare",
            "95% 柔和度配合 16% 超緩速呼吸幾乎無存在感，是既想保留一點質感又怕刺眼時的理想選擇",
            "なめらかさ 95%・速度 16% でほとんど意識させない静謐さ。完全消灯より少しだけ質感を残したい時に",
        ),
        vibe_tags: &["GPU", "Stealth", "Minimal"],
        mode: EffectMode::Breathing,
        primary_hex: "#64748B",
        secondary_hex: "#1E293B",
        tertiary_hex: "#090D16",
        primary: Rgb::new(0x64, 0x74, 0x8B),
        secondary: Rgb::new(0x1E, 0x29, 0x3B),
        tertiary: Rgb::new(0x09, 0x0D, 0x16),
        brightness: 22,
        speed: 16,
        scale: 100,
        zone_phase: 0,
        smoothness: 95,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: true,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "gpu-amber-forge",
        scenario: PresetScenario::Gpu,
        name_i18n: LocalizedText::new("熔岩余烬", "Molten Ember", "熔岩餘燼", "モルテン・エンバー"),
        recommended_for_i18n: LocalizedText::new(
            "暖橙工业风与黑橙主机显卡焦点，金黄炉火与深褐余烬在散热装甲间轻柔摇曳",
            "Forged amber-and-ember firelight flickering warmly across matte-black GPU armor",
            "暖橙工業風與黑橙主機顯示卡焦點，金黃爐火與深褐餘燼在散熱裝甲間輕柔搖曳",
            "黒橙ビルドやインダストリアル系に。黄金の炎と深い熾火が GPU クーラー間で温かく揺らめきます",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "与「暖木书桌」或「炉火微醺」风扇绝配；想更温和可将亮度微降至 65%",
            "Pairs effortlessly with Kyoto Warm Desk or Hearth fans; dim to 65% for gentler evening warmth",
            "與「暖木書桌」或「爐火微醺」風扇絕配；想更溫和可將亮度微降至 65%",
            "暖木デスクや暖炉ファンと好相性。夜間に落ち着かせたい時は輝度 65% 付近が心地よいです",
        ),
        vibe_tags: &["GPU", "Cozy Desk"],
        mode: EffectMode::CyberFire,
        primary_hex: "#FFD166",
        secondary_hex: "#F95700",
        tertiary_hex: "#3D0C02",
        primary: Rgb::new(0xFF, 0xD1, 0x66),
        secondary: Rgb::new(0xF9, 0x57, 0x00),
        tertiary: Rgb::new(0x3D, 0x0C, 0x02),
        brightness: 82,
        speed: 36,
        scale: 112,
        zone_phase: 16,
        smoothness: 68,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: true,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "gpu-deep-ocean",
        scenario: PresetScenario::Gpu,
        name_i18n: LocalizedText::new(
            "深海幽蓝",
            "Abyssal Sapphire",
            "深海幽藍",
            "アビサルサファイア",
        ),
        recommended_for_i18n: LocalizedText::new(
            "冷静沉稳的深海蓝宝石流光，天蓝、宝蓝与午夜深蓝如暗流静谧涌动",
            "Calm abyssal sapphire plasma flow weaving sky blue, royal cobalt, and deep ocean midnight",
            "冷靜沉穩的深海藍寶石流光，天藍、寶藍與午夜深藍如暗流靜謐湧動",
            "静謐な深海サファイアの液態フロー。空青とロイヤルブルーが深い群青に溶け合います",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "24% 舒缓流速久看不累，适合长时间编程、建模或全天候常驻显卡灯效",
            "24% flow speed stays effortless to live with all day—ideal for coding, 3D work, and clean builds",
            "24% 舒緩流速久看不累，適合長時間開發、建模或全天候常駐顯示卡燈效",
            "速度 24% の穏やかな揺らぎで長時間見ても疲れず、開発・制作環境の常駐 GPU 光に最適です",
        ),
        vibe_tags: &["GPU", "Nature", "Nordic"],
        mode: EffectMode::PlasmaFlow,
        primary_hex: "#38BDF8",
        secondary_hex: "#1D4ED8",
        tertiary_hex: "#091029",
        primary: Rgb::new(0x38, 0xBD, 0xF8),
        secondary: Rgb::new(0x1D, 0x4E, 0xD8),
        tertiary: Rgb::new(0x09, 0x10, 0x29),
        brightness: 74,
        speed: 24,
        scale: 88,
        zone_phase: 14,
        smoothness: 86,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: true,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "gpu-matcha-zen",
        scenario: PresetScenario::Gpu,
        name_i18n: LocalizedText::new("京都抹茶", "Matcha Zen", "京都抹茶", "京都抹茶"),
        recommended_for_i18n: LocalizedText::new(
            "绿植与原木治愈桌面专属，嫩叶抹茶与森绿丝绸为显卡注入清新禅意",
            "Organic botanical desk accent—soft matcha mist and forest green silk flowing calmly across your GPU",
            "綠植與原木治癒桌面專屬，嫩葉抹茶與森綠絲綢為顯示卡注入清新禪意",
            "観葉植物や木目デスクに寄り添う癒やし系。若葉の抹茶色と深森グリーンが静かに揺らぎます",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "64% 柔和亮度还原自然叶绿质感，不会像荧光绿那样刺眼，白天夜间同样舒适",
            "64% Brightness keeps matcha organic and soothing rather than neon—comfortable day or night",
            "64% 柔和亮度還原自然葉綠質感，不會像螢光綠那樣刺眼，白天夜間同樣舒適",
            "輝度 64% でネオン感を抑えた自然な抹茶発色に。昼夜を問わず目に優しい落ち着きです",
        ),
        vibe_tags: &["GPU", "Nature", "Cozy Desk"],
        mode: EffectMode::AuroraSilk,
        primary_hex: "#BBF7D0",
        secondary_hex: "#4ADE80",
        tertiary_hex: "#14532D",
        primary: Rgb::new(0xBB, 0xF7, 0xD0),
        secondary: Rgb::new(0x4A, 0xDE, 0x80),
        tertiary: Rgb::new(0x14, 0x53, 0x2D),
        brightness: 64,
        speed: 22,
        scale: 88,
        zone_phase: 14,
        smoothness: 88,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: true,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "gpu-stealth-off",
        scenario: PresetScenario::Gpu,
        name_i18n: LocalizedText::new(
            "显卡纯黑熄灯",
            "GPU Blackout",
            "顯示卡純黑熄燈",
            "GPU ブラックアウト",
        ),
        recommended_for_i18n: LocalizedText::new(
            "一键仅关闭显卡 LED（完全保留机箱风扇灯效），彻底消除显卡标牌反光",
            "Turns off ONLY your GPU LED while keeping case fans lit—zero badge glare on OLED screens",
            "一鍵僅關閉顯示卡 LED（完全保留機殼風扇燈效），徹底消除顯示卡標牌反光",
            "ケースファンの光を保ったまま GPU LED のみを完全消灯。画面へのロゴ映り込みをゼロにします",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "纯黑关闭后显卡灯区进入 0% CPU 休眠，随时点击任意显卡专属方案即可瞬间唤醒点亮",
            "Puts GPU RGB into 0% CPU sleep; click any other GPU Exclusive preset anytime to relight instantly",
            "純黑關閉後顯示卡燈區進入 0% CPU 休眠，隨時點擊任意顯示卡專屬方案即可瞬間喚醒點亮",
            "消灯中は GPU ゾーンが CPU 0% で完全休止。他の GPU 専用プリセットを押せば即座に再点灯します",
        ),
        vibe_tags: &["GPU", "Stealth", "Minimal"],
        mode: EffectMode::Off,
        primary_hex: "#1E293B",
        secondary_hex: "#0F172A",
        tertiary_hex: "#020617",
        primary: Rgb::new(0x1E, 0x29, 0x3B),
        secondary: Rgb::new(0x0F, 0x17, 0x2A),
        tertiary: Rgb::new(0x02, 0x06, 0x17),
        brightness: 0,
        speed: 15,
        scale: 100,
        zone_phase: 0,
        smoothness: 90,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: true,
        gpu_effect_override: None,
    },

    // -----------------------------------------------------------------------
    // 51..=72: 22 Whole-Rig WLED / FastLED / SignalRGB / iCUE / Nanoleaf Classics
    // -----------------------------------------------------------------------
    PresetMeta {
        id: "wled-pacifica",
        scenario: PresetScenario::Ambient,
        name_i18n: LocalizedText::new(
            "太平洋浪涌",
            "Pacifica Waves",
            "太平洋浪湧",
            "パシフィカ・ウェーブ",
        ),
        recommended_for_i18n: LocalizedText::new(
            "致敬经典 WLED Pacifica 海浪，深海碧青与水漾蓝在午夜潮汐中层叠涌动",
            "Inspired by classic WLED Pacifica—layered deep ocean teal and aqua swells over midnight navy",
            "致敬經典 WLED Pacifica 海浪，深海碧青與水漾藍在午夜潮汐中層疊湧動",
            "名作 WLED Pacifica 着想。深いオーシャンティールとアクアの波が夜の海のように重なり合います",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "柔和度 85% 以上配 20% 区域相位差，能让多把风扇呈现连绵起伏的潮汐波浪感",
            "Keep Smoothness ≥ 85% with 20% Zone Phase so ocean swells roll smoothly across every fan",
            "柔和度 85% 以上配 20% 區域相位差，能讓多顆風扇呈現連綿起伏的潮汐波浪感",
            "なめらかさ 85% 以上・位相差 20% で、全ファンを横断する穏やかな潮のうねりを再現します",
        ),
        vibe_tags: &["Nature", "Nordic"],
        mode: EffectMode::PlasmaFlow,
        primary_hex: "#006B8F",
        secondary_hex: "#00E5CC",
        tertiary_hex: "#03182B",
        primary: Rgb::new(0x00, 0x6B, 0x8F),
        secondary: Rgb::new(0x00, 0xE5, 0xCC),
        tertiary: Rgb::new(0x03, 0x18, 0x2B),
        brightness: 80,
        speed: 28,
        scale: 92,
        zone_phase: 20,
        smoothness: 86,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: false,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "wled-lava",
        scenario: PresetScenario::Gaming,
        name_i18n: LocalizedText::new("火山熔岩", "Molten Lava", "火山熔岩", "モルテン・ラバ"),
        recommended_for_i18n: LocalizedText::new(
            "经典 FastLED/WLED 熔岩调色，炽红岩浆与流金火星在玄武炭黑中翻涌",
            "Classic WLED/FastLED magma palette—searing ember red and molten gold over charcoal rock",
            "經典 FastLED/WLED 熔岩調色，熾紅岩漿與流金火星在玄武炭黑中翻湧",
            "定番 WLED/FastLED 溶岩パレット。灼熱の赤と溶融ゴールドが黒曜の闇に脈打ちます",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "提高波纹密度至 110–125% 可增强岩浆裂缝对比，夜间可将亮度调降至 60%",
            "Raise Wave Scale to 110–125% for sharper magma fissures; trim Brightness to 60% at night",
            "提高波紋密度至 110–125% 可增強岩漿裂縫對比，夜間可將亮度調降至 60%",
            "波形スケール 110–125% で溶岩の亀裂感が際立ちます。夜間は輝度 60% 前後が快適です",
        ),
        vibe_tags: &["Cyberpunk", "Cozy Desk"],
        mode: EffectMode::CyberFire,
        primary_hex: "#FF3B00",
        secondary_hex: "#FF9900",
        tertiary_hex: "#260700",
        primary: Rgb::new(0xFF, 0x3B, 0x00),
        secondary: Rgb::new(0xFF, 0x99, 0x00),
        tertiary: Rgb::new(0x26, 0x07, 0x00),
        brightness: 86,
        speed: 44,
        scale: 110,
        zone_phase: 22,
        smoothness: 68,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: false,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "wled-forest",
        scenario: PresetScenario::Ambient,
        name_i18n: LocalizedText::new(
            "幽林苔藓",
            "Mystic Forest",
            "幽林苔蘚",
            "ミスティックフォレスト",
        ),
        recommended_for_i18n: LocalizedText::new(
            "原木绿植与自然系桌搭，翡翠绿与嫩芽青柠在幽深松林间轻缓漫射",
            "Botanical and wood-accent desks—emerald foliage and lime leaf drifting over deep pine",
            "原木綠植與自然系桌搭，翡翠綠與嫩芽青檸在幽深松林間輕緩漫射",
            "観葉植物や木製デスクに調和。エメラルドと若葉ライムが深い松林のように揺らめきます",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "开启 Gamma 2.2 并保持 68–76% 亮度，可保留森林深松暗部的通透层次",
            "Keep Gamma 2.2 on at 68–76% brightness to preserve lush emerald-to-pine shadow depth",
            "開啟 Gamma 2.2 並保持 68–76% 亮度，可保留森林深松暗部的通透層次",
            "ガンマ 2.2 オン＋輝度 68–76% で、森の深い陰影と瑞々しい葉緑のコントラストが活きます",
        ),
        vibe_tags: &["Nature", "Cozy Desk"],
        mode: EffectMode::AuroraSilk,
        primary_hex: "#10B981",
        secondary_hex: "#84CC16",
        tertiary_hex: "#06281E",
        primary: Rgb::new(0x10, 0xB9, 0x81),
        secondary: Rgb::new(0x84, 0xCC, 0x16),
        tertiary: Rgb::new(0x06, 0x28, 0x1E),
        brightness: 74,
        speed: 26,
        scale: 88,
        zone_phase: 18,
        smoothness: 86,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: false,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "wled-pastel-dream",
        scenario: PresetScenario::Ambient,
        name_i18n: LocalizedText::new(
            "马卡龙柔彩",
            "Pastel Macaron",
            "馬卡龍柔彩",
            "パステルマカロン",
        ),
        recommended_for_i18n: LocalizedText::new(
            "白色海景房与奶油风桌搭，薄荷青、薰衣草紫与蜜桃粉柔和流转",
            "White showcase builds and soft pastel desks—mint, lavender, and peach flowing effortlessly",
            "白色海景房與奶油風桌搭，薄荷青、薰衣草紫與蜜桃粉柔和流轉",
            "ホワイト筐体や淡色デスクに最適。ミント・ラベンダー・ピーチが優しく溶け合います",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "浅粉马卡龙系建议亮度维持 65–72%，避免拉满过曝导致三色融为惨白",
            "Stay around 65–72% brightness so soft mint, lilac, and peach remain clearly distinct",
            "淺粉馬卡龍系建議亮度維持 65–72%，避免拉滿過曝導致三色融為慘白",
            "パステル系は輝度 65–72% に抑えると白飛びせず、3 色の繊細な甘さが保たれます",
        ),
        vibe_tags: &["Cozy Desk", "Vaporwave"],
        mode: EffectMode::GradientFlow,
        primary_hex: "#7BF1A8",
        secondary_hex: "#C8B6FF",
        tertiary_hex: "#FFCAD4",
        primary: Rgb::new(0x7B, 0xF1, 0xA8),
        secondary: Rgb::new(0xC8, 0xB6, 0xFF),
        tertiary: Rgb::new(0xFF, 0xCA, 0xD4),
        brightness: 70,
        speed: 28,
        scale: 95,
        zone_phase: 18,
        smoothness: 86,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: false,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "wled-cloud-sky",
        scenario: PresetScenario::WorkFocus,
        name_i18n: LocalizedText::new("晴空云海", "Sky Clouds", "晴空雲海", "スカイクラウド"),
        recommended_for_i18n: LocalizedText::new(
            "日间清爽办公与北欧白机箱，晴空天蓝、卷云柔白与湛蓝苍穹缓流",
            "Bright daytime work and white builds—crisp sky blue, cloud white, and azure silk",
            "日間清爽辦公與北歐白機殼，晴空天藍、卷雲柔白與湛藍蒼穹緩流",
            "日中の作業や白基調 PC に。澄んだ空色と雲の白、深い青空が穏やかに流れます",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "将速度保持在 20–26% 如云卷云舒，工作时毫无视觉干扰",
            "Keep Speed at 20–26% for tranquil cloud drift that never distracts during focus work",
            "將速度保持在 20–26% 如雲捲雲舒，工作時毫無視覺干擾",
            "速度 20–26% で雲がゆっくり流れるような静けさになり、集中作業を妨げません",
        ),
        vibe_tags: &["Nordic", "Nature"],
        mode: EffectMode::AuroraSilk,
        primary_hex: "#38BDF8",
        secondary_hex: "#E0F2FE",
        tertiary_hex: "#1D4ED8",
        primary: Rgb::new(0x38, 0xBD, 0xF8),
        secondary: Rgb::new(0xE0, 0xF2, 0xFE),
        tertiary: Rgb::new(0x1D, 0x4E, 0xD8),
        brightness: 72,
        speed: 22,
        scale: 84,
        zone_phase: 16,
        smoothness: 88,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: false,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "wled-sakura-breeze",
        scenario: PresetScenario::Ambient,
        name_i18n: LocalizedText::new("樱花微风", "Sakura Breeze", "櫻花微風", "桜ブリーズ"),
        recommended_for_i18n: LocalizedText::new(
            "夜樱星芒落瓣氛围，柔粉花瓣与淡绯星光在暮紫夜色中轻盈闪烁",
            "Evening sakura starlight—blossom pink and pale petal glints twinkling over dusk plum",
            "夜櫻星芒落瓣氛圍，柔粉花瓣與淡緋星光在暮紫夜色中輕盈閃爍",
            "夜桜の花びらのような星屑演出。淡い桜色の煌めきが暮れ紫の背景に舞います",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "微调柔和度在 60–75% 之间可自由切换落瓣闪烁锐度，夜间 55% 亮度最显温柔",
            "Adjust Smoothness between 60–75% to tune petal sparkle crispness; 55% feels dreamy at night",
            "微調柔和度在 60–75% 之間可自由切換落瓣閃爍銳度，夜間 55% 亮度最顯溫柔",
            "なめらかさ 60–75% で瞬きの繊細さを自在に調整。夜間は輝度 55% が優美です",
        ),
        vibe_tags: &["Nature", "Cozy Desk"],
        mode: EffectMode::Starlight,
        primary_hex: "#FF8FAB",
        secondary_hex: "#FFE5EC",
        tertiary_hex: "#4A153B",
        primary: Rgb::new(0xFF, 0x8F, 0xAB),
        secondary: Rgb::new(0xFF, 0xE5, 0xEC),
        tertiary: Rgb::new(0x4A, 0x15, 0x3B),
        brightness: 68,
        speed: 30,
        scale: 96,
        zone_phase: 0,
        smoothness: 68,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: false,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "wled-ocean-coral",
        scenario: PresetScenario::Ambient,
        name_i18n: LocalizedText::new("深海珊瑚", "Coral Reef", "深海珊瑚", "コーラルリーフ"),
        recommended_for_i18n: LocalizedText::new(
            "热带珊瑚礁明快撞色，活力珊瑚红与松石青在深海碧蓝间轻快流淌",
            "Vibrant tropical reef palette—warm coral and turquoise gliding across abyssal teal",
            "熱帶珊瑚礁明快撞色，活力珊瑚紅與松石青在深海碧藍間輕快流淌",
            "南国のサンゴ礁を思わせる彩り。鮮やかなコーラルとターコイズが深海に映えます",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "波纹密度 90–105% 配 20% 区域相位差，红青互补色在每组风扇上自然交替",
            "Set Wave Scale to 90–105% with 20% Zone Phase for balanced coral-and-turquoise ripples",
            "波紋密度 90–105% 配 20% 區域相位差，紅青互補色在每組風扇上自然交替",
            "波形スケール 90–105%・位相差 20% で、珊瑚色とターコイズがリズミカルに交差します",
        ),
        vibe_tags: &["Nature", "Vaporwave"],
        mode: EffectMode::GradientFlow,
        primary_hex: "#FF6B6B",
        secondary_hex: "#06D6A0",
        tertiary_hex: "#073B4C",
        primary: Rgb::new(0xFF, 0x6B, 0x6B),
        secondary: Rgb::new(0x06, 0xD6, 0xA0),
        tertiary: Rgb::new(0x07, 0x3B, 0x4C),
        brightness: 82,
        speed: 32,
        scale: 96,
        zone_phase: 20,
        smoothness: 80,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: false,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "wled-party-neon",
        scenario: PresetScenario::Gaming,
        name_i18n: LocalizedText::new("霓虹派对", "Neon Party", "霓虹派對", "ネオンパーティー"),
        recommended_for_i18n: LocalizedText::new(
            "高能电竞与夜间派对灯效，品红、电光蓝与紫外光脉冲节拍炸裂",
            "High-energy esports and party vibes—hot magenta, electric blue, and UV neon pulses",
            "高能電競與夜間派對燈效，品紅、電光藍與紫外光脈衝節拍炸裂",
            "高揚感あふれるゲーミング＆パーティー演出。マゼンタ・電光ブルー・UV が弾けます",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "将柔和度保持在 50–60% 凸显脉冲锐度，开启反转可切换机箱光束行进方向",
            "Keep Smoothness around 50–60% for punchy neon hits; toggle Reverse to flip travel direction",
            "將柔和度保持在 50–60% 凸顯脈衝銳度，開啟反轉可切換機殼光束行進方向",
            "なめらかさ 50–60% でキレのあるパルスに。反転トグルで光の進行方向も切り替え可能です",
        ),
        vibe_tags: &["Cyberpunk", "Vaporwave"],
        mode: EffectMode::NeonPulse,
        primary_hex: "#FF007F",
        secondary_hex: "#00D4FF",
        tertiary_hex: "#6D28D9",
        primary: Rgb::new(0xFF, 0x00, 0x7F),
        secondary: Rgb::new(0x00, 0xD4, 0xFF),
        tertiary: Rgb::new(0x6D, 0x28, 0xD9),
        brightness: 90,
        speed: 56,
        scale: 112,
        zone_phase: 0,
        smoothness: 56,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: false,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "wled-c9-holiday",
        scenario: PresetScenario::Ambient,
        name_i18n: LocalizedText::new("复古彩灯", "Vintage C9", "復古彩燈", "ヴィンテージ C9"),
        recommended_for_i18n: LocalizedText::new(
            "经典 WLED C9 复古玻璃灯串质感，暖红、琥珀金与松绿柔和轮转",
            "Classic WLED C9 vintage bulb glow—warm red, golden amber, and festive emerald cycling",
            "經典 WLED C9 復古玻璃燈串質感，暖紅、琥珀金與松綠柔和輪轉",
            "懐かしの C9 電球カラーを着想。温かな赤・ゴールド・エメラルドが穏やかに巡ります",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "26–32% 缓速轮转保留复古灯串温暖氛围，不会变成刺眼跑马灯",
            "Keep Speed at 26–32% for cozy vintage bulb warmth without frantic strobe flashes",
            "26–32% 緩速輪轉保留復古燈串溫暖氛圍，不會變成刺眼跑馬燈",
            "速度 26–32% の穏やかな循環で、レトロ電球ならではの温かみを上品に楽しめます",
        ),
        vibe_tags: &["Cozy Desk", "Vaporwave"],
        mode: EffectMode::ColorCycle,
        primary_hex: "#EF4444",
        secondary_hex: "#FACC15",
        tertiary_hex: "#10B981",
        primary: Rgb::new(0xEF, 0x44, 0x44),
        secondary: Rgb::new(0xFA, 0xCC, 0x15),
        tertiary: Rgb::new(0x10, 0xB9, 0x81),
        brightness: 76,
        speed: 28,
        scale: 100,
        zone_phase: 18,
        smoothness: 82,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: false,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "signal-synthwave-84",
        scenario: PresetScenario::Gaming,
        name_i18n: LocalizedText::new(
            "合成波 84",
            "Synthwave '84",
            "合成波 84",
            "シンセウェーブ '84",
        ),
        recommended_for_i18n: LocalizedText::new(
            "致敬 SignalRGB 与经典 80s 合成波美学，霓虹粉、激光青与复古深紫交织",
            "Iconic 80s retro-future synthwave—neon pink, laser cyan, and deep arcade purple flow",
            "致敬 SignalRGB 與經典 80s 合成波美學，霓虹粉、雷射青與復古深紫交織",
            "80 年代シンセウェーブの王道配色。ネオンピンク・レーザーシアン・深紫が流麗に交差します",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "搭配深色玻璃侧板与 85–90% 亮度，复古霓虹网格层次感立现",
            "Shines behind tinted glass at 85–90% brightness with 20% Zone Phase for arcade depth",
            "搭配深色玻璃側板與 85–90% 亮度，復古霓虹網格層次感立現",
            "スモークガラス筐体に輝度 85–90% で映える配色。位相差 20% でレトロな立体感が増します",
        ),
        vibe_tags: &["Cyberpunk", "Vaporwave"],
        mode: EffectMode::GradientFlow,
        primary_hex: "#FF2A85",
        secondary_hex: "#00F0FF",
        tertiary_hex: "#2E1065",
        primary: Rgb::new(0xFF, 0x2A, 0x85),
        secondary: Rgb::new(0x00, 0xF0, 0xFF),
        tertiary: Rgb::new(0x2E, 0x10, 0x65),
        brightness: 88,
        speed: 42,
        scale: 102,
        zone_phase: 20,
        smoothness: 72,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: false,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "signal-cyber-ice",
        scenario: PresetScenario::Gaming,
        name_i18n: LocalizedText::new("赛博寒冰", "Cyber Ice", "賽博寒冰", "サイバーアイス"),
        recommended_for_i18n: LocalizedText::new(
            "极寒科幻风彗星流光，冰晶白与极地青光束在深钴蓝底色上疾驰",
            "Cryogenic sci-fi comet trails—glacier white and ice cyan streaking over deep cobalt",
            "極寒科幻風彗星流光，冰晶白與極地青光束在深鈷藍底色上疾馳",
            "極寒 SF スタイルの彗星トレイル。氷晶ホワイトと氷青が深いコバルトブルーを駆け抜けます",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "出厂 0% 相位差让风扇与显卡同步触发冰蓝彗星，调高柔和度可延长冷光尾焰，也可按需调高相位差错峰接力",
            "0% Zone Phase synchronizes ice comet bursts across fans and GPU; raise Smoothness for longer trails or add Zone Phase for staggered relays",
            "出廠 0% 相位差讓風扇與顯示卡同步觸發冰藍彗星，調高柔和度可延長冷光尾焰，也可按需調高相位差錯峰接力",
            "初期値の位相差 0% でファンと GPU の氷彗星が完全同期。なめらかさを上げると氷の残光が伸びます",
        ),
        vibe_tags: &["Cyberpunk", "Nordic"],
        mode: EffectMode::Comet,
        primary_hex: "#E0FBFC",
        secondary_hex: "#00B4D8",
        tertiary_hex: "#03045E",
        primary: Rgb::new(0xE0, 0xFB, 0xFC),
        secondary: Rgb::new(0x00, 0xB4, 0xD8),
        tertiary: Rgb::new(0x03, 0x04, 0x5E),
        brightness: 86,
        speed: 52,
        scale: 104,
        zone_phase: 0,
        smoothness: 58,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: false,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "signal-matcha-milk",
        scenario: PresetScenario::WorkFocus,
        name_i18n: LocalizedText::new("抹茶拿铁", "Matcha Latte", "抹茶拿鐵", "抹茶ラテ"),
        recommended_for_i18n: LocalizedText::new(
            "文艺咖啡馆与日系原木桌面，清甜抹茶绿与奶泡米白温柔缓息",
            "Calm Japanese cafe desk aesthetic—fresh matcha green and warm cream slow breathing",
            "文藝咖啡館與日系原木桌面，清甜抹茶綠與奶泡米白溫柔緩息",
            "和モダン・木目デスクに寄り添う抹茶ラテ。若葉グリーンとクリーム色が穏やかに呼吸します",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "55–62% 低眩光亮度配合 90% 柔和度，长时间码字或阅读清新护眼",
            "55–62% brightness with 90% Smoothness stays gentle on eyes during long coding sessions",
            "55–62% 低眩光亮度配合 90% 柔和度，長時間碼字或閱讀清新護眼",
            "輝度 55–62%・なめらかさ 90% で目に優しく、長時間の読書や開発作業を心地よく支えます",
        ),
        vibe_tags: &["Nature", "Cozy Desk"],
        mode: EffectMode::Breathing,
        primary_hex: "#84CC16",
        secondary_hex: "#FEF3C7",
        tertiary_hex: "#14532D",
        primary: Rgb::new(0x84, 0xCC, 0x16),
        secondary: Rgb::new(0xFE, 0xF3, 0xC7),
        tertiary: Rgb::new(0x14, 0x53, 0x2D),
        brightness: 58,
        speed: 20,
        scale: 95,
        zone_phase: 0,
        smoothness: 90,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: false,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "signal-sunset-drive",
        scenario: PresetScenario::Cinema,
        name_i18n: LocalizedText::new(
            "落日飞车",
            "Sunset Drive",
            "落日飛車",
            "サンセットドライブ",
        ),
        recommended_for_i18n: LocalizedText::new(
            "黄昏海岸公路与观影放松氛围，柑橘夕阳、玫瑰晚霞与暮紫丝绸漫游",
            "Coastal twilight cruising and evening chill—tangerine sun, rose dusk, and violet silk",
            "黃昏海岸公路與觀影放鬆氛圍，柑橘夕陽、玫瑰晚霞與暮紫絲綢漫遊",
            "黄昏の海辺ドライブと映画の夜に。夕焼けオレンジ・ローズ・暮れ紫が絹のように流れます",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "关灯观影时将亮度微调至 45–55%，暖橙过渡至深紫营造高级电影感",
            "Dim to 45–55% for movie nights to turn tangerine and twilight plum into warm cinema bias light",
            "關燈觀影時將亮度微調至 45–55%，暖橙過渡至深紫營造高級電影感",
            "映画鑑賞時は輝度 45–55% に落とすと、夕焼けから夜紫への上質なシアター光になります",
        ),
        vibe_tags: &["Vaporwave", "Cozy Desk"],
        mode: EffectMode::AuroraSilk,
        primary_hex: "#FB923C",
        secondary_hex: "#F43F5E",
        tertiary_hex: "#3B0764",
        primary: Rgb::new(0xFB, 0x92, 0x3C),
        secondary: Rgb::new(0xF4, 0x3F, 0x5E),
        tertiary: Rgb::new(0x3B, 0x07, 0x64),
        brightness: 74,
        speed: 30,
        scale: 92,
        zone_phase: 20,
        smoothness: 84,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: false,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "signal-abyss-purple",
        scenario: PresetScenario::Cinema,
        name_i18n: LocalizedText::new("深渊紫电", "Abyssal Volt", "深淵紫電", "アビサルボルト"),
        recommended_for_i18n: LocalizedText::new(
            "暗黑深邃与神秘紫电桌面，幻影紫与靛蓝液态能量在暗虚空中流转",
            "Deep dark-room ambiance—phantom violet and indigo plasma flowing through void darkness",
            "暗黑深邃與神秘紫電桌面，幻影紫與靛藍液態能量在暗虛空中流轉",
            "ダーク空間に映える深淵バイオレット。紫とインディゴのプラズマが闇の中に揺らぎます",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "开启 Gamma 2.2 可让暗虚空底色更纯净深邃，搭配黑化硬件质感绝佳",
            "Enable Gamma 2.2 so the #120624 void shadows stay ink-deep behind stealth black components",
            "開啟 Gamma 2.2 可讓暗虛空底色更純淨深邃，搭配黑化硬體質感絕佳",
            "ガンマ 2.2 オンで深紫の暗部が引き締まり、ブラック基調パーツと抜群の調和を見せます",
        ),
        vibe_tags: &["Cyberpunk", "Stealth"],
        mode: EffectMode::PlasmaFlow,
        primary_hex: "#A855F7",
        secondary_hex: "#6366F1",
        tertiary_hex: "#120624",
        primary: Rgb::new(0xA8, 0x55, 0xF7),
        secondary: Rgb::new(0x63, 0x66, 0xF1),
        tertiary: Rgb::new(0x12, 0x06, 0x24),
        brightness: 72,
        speed: 34,
        scale: 96,
        zone_phase: 22,
        smoothness: 78,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: false,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "icue-visor-red",
        scenario: PresetScenario::Gaming,
        name_i18n: LocalizedText::new(
            "骑士扫描红",
            "Crimson Visor",
            "騎士掃描紅",
            "クリムゾンバイザー",
        ),
        recommended_for_i18n: LocalizedText::new(
            "致敬 Corsair iCUE 经典 Visor 扫描光轨，激光猩红在黑曜装甲间凌厉穿梭",
            "Inspired by classic iCUE Visor—laser crimson comet sweeping sharply across obsidian",
            "致敬 Corsair iCUE 經典 Visor 掃描光軌，雷射猩紅在黑曜裝甲間凌厲穿梭",
            "名作 iCUE Visor 着想。レーザー深紅の走査光が漆黒の筐体をシャープに駆け巡ります",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "保持低柔和度 45–55% 呈现利落扫描光头，0% 相位差让风扇与显卡同步闪耀，也可按需调高相位差形成接力巡航",
            "Keep Smoothness at 45–55% for a crisp visor head; 0% Zone Phase locks GPU and fans in unison (raise Zone Phase for staggered patrols)",
            "保持低柔和度 45–55% 呈現俐落掃描光頭，0% 相位差讓風扇與顯示卡同步閃耀，也可按需調高相位差形成接力巡航",
            "なめらかさ 45–55% で鋭い走査ヘッドを維持。位相差 0% で GPU とファンが同時発光します",
        ),
        vibe_tags: &["Cyberpunk", "Stealth"],
        mode: EffectMode::Comet,
        primary_hex: "#FF1744",
        secondary_hex: "#B91C1C",
        tertiary_hex: "#1A0308",
        primary: Rgb::new(0xFF, 0x17, 0x44),
        secondary: Rgb::new(0xB9, 0x1C, 0x1C),
        tertiary: Rgb::new(0x1A, 0x03, 0x08),
        brightness: 88,
        speed: 56,
        scale: 108,
        zone_phase: 0,
        smoothness: 52,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: false,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "icue-emerald-pulse",
        scenario: PresetScenario::Gaming,
        name_i18n: LocalizedText::new(
            "翡翠脉冲",
            "Emerald Pulse",
            "翡翠脈衝",
            "エメラルドパルス",
        ),
        recommended_for_i18n: LocalizedText::new(
            "赛博绿洲与 GeForce 信仰主机，高亮翡翠绿与湖青脉动穿透玻璃侧板",
            "Vibrant green gaming rigs—electric emerald and teal pulses surging over deep moss",
            "賽博綠洲與 GeForce 信仰主機，高亮翡翠綠與湖青脈動穿透玻璃側板",
            "グリーン系ゲーミング構成に。鮮やかなエメラルドとティールの鼓動が力強く響きます",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "速度 45–55% 与 0% 同步相位差让风扇与显卡同频跃动，夜间可降至 65% 亮度",
            "45–55% Speed with 0% lockstep Zone Phase keeps fans and GPU pulsing together; dim to 65% for late sessions",
            "速度 45–55% 與 0% 同步相位差讓風扇與顯示卡同頻躍動，夜間可降至 65% 亮度",
            "速度 45–55%・位相差 0% でファンと GPU が揃って躍動。深夜は輝度 65% が快適です",
        ),
        vibe_tags: &["Cyberpunk", "Nature"],
        mode: EffectMode::NeonPulse,
        primary_hex: "#00E676",
        secondary_hex: "#00BFA5",
        tertiary_hex: "#052E16",
        primary: Rgb::new(0x00, 0xE6, 0x76),
        secondary: Rgb::new(0x00, 0xBF, 0xA5),
        tertiary: Rgb::new(0x05, 0x2E, 0x16),
        brightness: 86,
        speed: 48,
        scale: 105,
        zone_phase: 0,
        smoothness: 60,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: false,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "icue-cotton-candy",
        scenario: PresetScenario::Ambient,
        name_i18n: LocalizedText::new(
            "棉花糖梦境",
            "Cotton Candy",
            "棉花糖夢境",
            "コットンキャンディ",
        ),
        recommended_for_i18n: LocalizedText::new(
            "人气粉蓝治愈系桌搭，甜粉与晴空淡蓝在柔和紫影中轻缓呼吸",
            "Fan-favorite pastel pink and baby blue breathing softly against velvet violet",
            "人氣粉藍治癒系桌搭，甜粉與晴空淡藍在柔和紫影中輕緩呼吸",
            "定番人気のピンク＆ベビーブルー。柔らかな紫を添えて甘く穏やかに呼吸します",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "90% 柔和度让粉蓝呼吸过渡如云朵般绵密，适合浅色桌面全天开启",
            "90% Smoothness melts pink into baby blue seamlessly—an effortless all-day pastel glow",
            "90% 柔和度讓粉藍呼吸過渡如雲朵般綿密，適合淺色桌面全天開啟",
            "なめらかさ 90% でピンクと水色が雲のように溶け合い、白系デスクの常時演出に最適です",
        ),
        vibe_tags: &["Vaporwave", "Cozy Desk"],
        mode: EffectMode::Breathing,
        primary_hex: "#F472B6",
        secondary_hex: "#60A5FA",
        tertiary_hex: "#4C1D95",
        primary: Rgb::new(0xF4, 0x72, 0xB6),
        secondary: Rgb::new(0x60, 0xA5, 0xFA),
        tertiary: Rgb::new(0x4C, 0x1D, 0x95),
        brightness: 68,
        speed: 22,
        scale: 96,
        zone_phase: 0,
        smoothness: 90,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: false,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "icue-solar-eclipse",
        scenario: PresetScenario::Cinema,
        name_i18n: LocalizedText::new(
            "日蚀金环",
            "Solar Eclipse",
            "日蝕金環",
            "ソーラーエクリプス",
        ),
        recommended_for_i18n: LocalizedText::new(
            "黑金奢华主机与暗室沉浸氛围，日冕琥珀金环在暗褐天幕中缓缓晕染",
            "Black-and-gold luxury builds—corona gold and amber silk emerging from eclipse shadow",
            "黑金奢華主機與暗室沉浸氛圍，日冕琥珀金環在暗褐天幕中緩緩暈染",
            "黒×ゴールド構成に極上の品格を。コロナゴールドと琥珀が日食の闇から静かに滲み出ます",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "60–68% 亮度配 Gamma 2.2 能呈现厚重金属琥珀金，避免过亮偏黄",
            "60–68% brightness with Gamma 2.2 gives rich metallic gold instead of pale yellow",
            "60–68% 亮度配 Gamma 2.2 能呈現厚重金屬琥珀金，避免過亮偏黃",
            "輝度 60–68%＋ガンマ 2.2 で、白浮きしない重厚なメタリックゴールドに仕上がります",
        ),
        vibe_tags: &["Cozy Desk", "Stealth"],
        mode: EffectMode::AuroraSilk,
        primary_hex: "#F59E0B",
        secondary_hex: "#D97706",
        tertiary_hex: "#1C1004",
        primary: Rgb::new(0xF5, 0x9E, 0x0B),
        secondary: Rgb::new(0xD9, 0x77, 0x06),
        tertiary: Rgb::new(0x1C, 0x10, 0x04),
        brightness: 66,
        speed: 24,
        scale: 88,
        zone_phase: 18,
        smoothness: 86,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: false,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "nanoleaf-northern",
        scenario: PresetScenario::Ambient,
        name_i18n: LocalizedText::new(
            "纳米北境",
            "Nanoleaf Borealis",
            "奈米北境",
            "ナノリーフ極光",
        ),
        recommended_for_i18n: LocalizedText::new(
            "致敬 Nanoleaf Northern Lights 氛围墙，极地青、翡翠绿与极夜靛紫液态流动",
            "Inspired by Nanoleaf Northern Lights—aurora cyan, emerald, and polar indigo plasma",
            "致敬 Nanoleaf Northern Lights 氛圍牆，極地青、翡翠綠與極夜靛紫液態流動",
            "Nanoleaf Northern Lights 着想。オーロラシアン・翡翠・極夜インディゴが優雅に揺らぎます",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "波纹密度 85–95% 让每把风扇清晰展现青绿紫三段极光过渡",
            "Keep Wave Scale at 85–95% so cyan, emerald, and polar violet blend organically on every ring",
            "波紋密度 85–95% 讓每顆風扇清晰展現青綠紫三段極光過渡",
            "波形スケール 85–95% で各ファンにシアン・緑・紫の 3 色オーロラが美しく映えます",
        ),
        vibe_tags: &["Nordic", "Nature"],
        mode: EffectMode::PlasmaFlow,
        primary_hex: "#22D3EE",
        secondary_hex: "#34D399",
        tertiary_hex: "#4338CA",
        primary: Rgb::new(0x22, 0xD3, 0xEE),
        secondary: Rgb::new(0x34, 0xD3, 0x99),
        tertiary: Rgb::new(0x43, 0x38, 0xCA),
        brightness: 80,
        speed: 28,
        scale: 90,
        zone_phase: 20,
        smoothness: 84,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: false,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "nanoleaf-hearth",
        scenario: PresetScenario::Cinema,
        name_i18n: LocalizedText::new("暖炉壁火", "Amber Hearth", "暖爐壁火", "アンバー暖炉"),
        recommended_for_i18n: LocalizedText::new(
            "秋冬季温馨书房与原木机箱，暖橘炉火与琥珀烛光在深橡木底色上摇曳",
            "Warm autumn lounge and wood-front cases—amber flame and candlelight over deep oak",
            "秋冬季溫馨書房與原木機殼，暖橘爐火與琥珀燭光在深橡木底色上搖曳",
            "ウッドパネル筐体や冬の書斎に。温かなオレンジと燭光の琥珀が心地よく揺らめきます",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "速度 34–40% 最接近真实柴火呼吸节奏，深夜伴读可把亮度调至 50%",
            "Speed 34–40% mimics natural fireplace embers; dim to 50% for cozy late-night reading",
            "速度 34–40% 最接近真實柴火呼吸節奏，深夜伴讀可把亮度調至 50%",
            "速度 34–40% で本物の暖炉に近い揺らぎに。深夜の読書時は輝度 50% がおすすめです",
        ),
        vibe_tags: &["Cozy Desk"],
        mode: EffectMode::CyberFire,
        primary_hex: "#FF7B00",
        secondary_hex: "#FFB703",
        tertiary_hex: "#2B1204",
        primary: Rgb::new(0xFF, 0x7B, 0x00),
        secondary: Rgb::new(0xFF, 0xB7, 0x03),
        tertiary: Rgb::new(0x2B, 0x12, 0x04),
        brightness: 72,
        speed: 38,
        scale: 112,
        zone_phase: 20,
        smoothness: 72,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: false,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "nanoleaf-cyber-mint",
        scenario: PresetScenario::WorkFocus,
        name_i18n: LocalizedText::new("赛博薄荷", "Cyber Mint", "賽博薄荷", "サイバーミント"),
        recommended_for_i18n: LocalizedText::new(
            "极简科技感与现代洁净桌面，清冽薄荷绿、冰青与深岩青干净流动",
            "Clean modern tech desks—crisp mint, ice cyan, and deep slate gliding effortlessly",
            "極簡科技感與現代潔淨桌面，清冽薄荷綠、冰青與深岩青乾淨流動",
            "モダンで清潔感あるデスクに。爽やかなミントと氷シアンが深みあるスレートに映えます",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "70% 亮度与 28% 慢速流光既具科技辨识度，又能维持全天清爽不刺眼",
            "70% brightness at 28% speed keeps your setup crisp and modern without harsh glare",
            "70% 亮度與 28% 慢速流光既具科技辨識度，又能維持全天清爽不刺眼",
            "輝度 70%・速度 28% で爽やかなテック感を保ちつつ、長時間の作業でも目が疲れません",
        ),
        vibe_tags: &["Nordic", "Minimal"],
        mode: EffectMode::GradientFlow,
        primary_hex: "#2DD4BF",
        secondary_hex: "#67E8F9",
        tertiary_hex: "#0F292E",
        primary: Rgb::new(0x2D, 0xD4, 0xBF),
        secondary: Rgb::new(0x67, 0xE8, 0xF9),
        tertiary: Rgb::new(0x0F, 0x29, 0x2E),
        brightness: 70,
        speed: 28,
        scale: 94,
        zone_phase: 18,
        smoothness: 84,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: false,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "desk-warm-studio",
        scenario: PresetScenario::WorkFocus,
        name_i18n: LocalizedText::new(
            "建筑师暖白",
            "Studio 3200K",
            "建築師暖白",
            "スタジオ 3200K",
        ),
        recommended_for_i18n: LocalizedText::new(
            "极简建筑师桌搭与夜间护眼，3200K 温润常亮暖白零闪烁、零 CPU 占用",
            "Architect desk minimalism—flicker-free 3200K warm studio white using 0% CPU",
            "極簡建築師桌搭與夜間護眼，3200K 溫潤恆亮暖白零閃爍、零 CPU 佔用",
            "建築家デスク向けの 3200K 電球色ホワイト。ちらつき無し・CPU 負荷 0% で穏やかに点灯",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "开启 Gamma 2.2 可精准还原 3200K 暖白质感，搭配木质/铝制桌面极具设计感",
            "Enable Gamma 2.2 for true 3200K tungsten warmth—pairs effortlessly with wood and aluminum",
            "開啟 Gamma 2.2 可精準還原 3200K 暖白質感，搭配木質/鋁製桌面極具設計感",
            "ガンマ 2.2 オンで上質な 3200K 暖白色を忠実再現。木材やアルミ素材と好相性です",
        ),
        vibe_tags: &["Cozy Desk", "Minimal"],
        mode: EffectMode::Static,
        primary_hex: "#FFD9A0",
        secondary_hex: "#FFF3DC",
        tertiary_hex: "#784414",
        primary: Rgb::new(0xFF, 0xD9, 0xA0),
        secondary: Rgb::new(0xFF, 0xF3, 0xDC),
        tertiary: Rgb::new(0x78, 0x44, 0x14),
        brightness: 46,
        speed: 20,
        scale: 100,
        zone_phase: 0,
        smoothness: 92,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: false,
        gpu_effect_override: None,
    },

    // -----------------------------------------------------------------------
    // 73..=80: 8 Additional GPU-Exclusive Lightbar Presets (`gpu_only: true`)
    // -----------------------------------------------------------------------
    PresetMeta {
        id: "gpu-glacier-white",
        scenario: PresetScenario::Gpu,
        name_i18n: LocalizedText::new(
            "显卡雪域白",
            "GPU Glacier White",
            "顯示卡雪域白",
            "GPU 氷河ホワイト",
        ),
        recommended_for_i18n: LocalizedText::new(
            "白色与银灰旗舰显卡专属，纯净冰川雪白常亮勾勒散热装甲线条",
            "Crisp icy glacier white static illumination tailored for white and silver GPU shrouds",
            "白色與銀灰旗艦顯示卡專屬，純淨冰川雪白恆亮勾勒散熱裝甲線條",
            "白・シルバー系 GPU 向けの澄んだ氷河ホワイト単色点灯。シュラウドの造形美を引き立てます",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "62% 纯白既通透又不刺眼，且纯色常亮不占用任何后台渲染资源",
            "62% brightness keeps glacier white crisp without blowing out badges—0% render overhead",
            "62% 純白既通透又不刺眼，且純色恆亮不佔用任何背景渲染資源",
            "輝度 62% でロゴの白飛びを防ぎつつ透明感を演出。単色点灯のため負荷は 0% です",
        ),
        vibe_tags: &["GPU", "Nordic", "Minimal"],
        mode: EffectMode::Static,
        primary_hex: "#EEF6FF",
        secondary_hex: "#CBD5E1",
        tertiary_hex: "#334155",
        primary: Rgb::new(0xEE, 0xF6, 0xFF),
        secondary: Rgb::new(0xCB, 0xD5, 0xE1),
        tertiary: Rgb::new(0x33, 0x41, 0x55),
        brightness: 62,
        speed: 20,
        scale: 100,
        zone_phase: 0,
        smoothness: 92,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: true,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "gpu-emerald-core",
        scenario: PresetScenario::Gpu,
        name_i18n: LocalizedText::new(
            "显卡翡翠核心",
            "GPU Emerald Core",
            "顯示卡翡翠核心",
            "GPU エメラルドコア",
        ),
        recommended_for_i18n: LocalizedText::new(
            "黑绿与信仰显卡灯条专属，高饱和翡翠绿核在深松影中沉稳呼吸",
            "Rich emerald reactor glow breathing calmly across your GPU shroud and lightbar",
            "黑綠與信仰顯示卡燈條專屬，高飽和翡翠綠核在深松影中沉穩呼吸",
            "漆黒の GPU に映える鮮やかなエメラルドの鼓動。深い森の陰影で力強く呼吸します",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "点击仅切换显卡灯光，如需将整机风扇一同同步为翡翠风，请点击「同步全机」",
            "Styles only your GPU by default—use Sync All anytime to match your whole case",
            "點擊僅切換顯示卡燈光，如需將整機風扇一同同步為翡翠風，請點擊「同步全機」",
            "クリックで GPU のみ適用。ケース全体も揃えたい時は「全同期」ボタンを押してください",
        ),
        vibe_tags: &["GPU", "Nature"],
        mode: EffectMode::Breathing,
        primary_hex: "#00E676",
        secondary_hex: "#047857",
        tertiary_hex: "#022C22",
        primary: Rgb::new(0x00, 0xE6, 0x76),
        secondary: Rgb::new(0x04, 0x78, 0x57),
        tertiary: Rgb::new(0x02, 0x2C, 0x22),
        brightness: 82,
        speed: 26,
        scale: 100,
        zone_phase: 0,
        smoothness: 88,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: true,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "gpu-vapor-prism",
        scenario: PresetScenario::Gpu,
        name_i18n: LocalizedText::new(
            "显卡蒸汽棱镜",
            "GPU Vapor Prism",
            "顯示卡蒸汽稜鏡",
            "GPU ヴェイパープリズム",
        ),
        recommended_for_i18n: LocalizedText::new(
            "霓虹粉、激光青与电光紫三色棱镜流光，赋予显卡侧标高辨识度焦点",
            "Neon pink, laser cyan, and electric violet prism flowing seamlessly across the GPU bar",
            "霓虹粉、雷射青與電光紫三色稜鏡流光，賦予顯示卡側標高辨識度焦點",
            "ネオンピンク・シアン・紫が流れるプリズム演出。GPU サイドバーを華やかに彩ります",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "波纹密度 100% 恰好让单根显卡灯条同时呈现粉青紫三色霓虹梯度",
            "100% Wave Scale displays the full pink-cyan-violet spectrum cleanly along your GPU strip",
            "波紋密度 100% 恰好讓單根顯示卡燈條同時呈現粉青紫三色霓虹梯度",
            "波形スケール 100% で GPU バー 1 本に 3 色のネオングラデーションが綺麗に収まります",
        ),
        vibe_tags: &["GPU", "Vaporwave"],
        mode: EffectMode::GradientFlow,
        primary_hex: "#FF4D94",
        secondary_hex: "#00F0FF",
        tertiary_hex: "#7C3AED",
        primary: Rgb::new(0xFF, 0x4D, 0x94),
        secondary: Rgb::new(0x00, 0xF0, 0xFF),
        tertiary: Rgb::new(0x7C, 0x3A, 0xED),
        brightness: 86,
        speed: 38,
        scale: 100,
        zone_phase: 16,
        smoothness: 78,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: true,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "gpu-solar-flare",
        scenario: PresetScenario::Gpu,
        name_i18n: LocalizedText::new(
            "显卡日冕金焰",
            "GPU Solar Flare",
            "顯示卡日冕金焰",
            "GPU ソーラーフレア",
        ),
        recommended_for_i18n: LocalizedText::new(
            "黑金与性能怪兽显卡专属，炽金与日冕琥珀丝绸在灯条间缓缓流动",
            "Radiant solar gold and molten amber Aurora Silk tailored for flagship GPU lightbars",
            "黑金與性能怪獸顯示卡專屬，熾金與日冕琥珀絲綢在燈條間緩緩流動",
            "ハイエンド GPU の風格を高める太陽ゴールド。琥珀色の光帯が滑らかに流れます",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "与冷白或暗岩机箱风扇混搭，能瞬间打造黑金对比视觉中心",
            "Pair with cool white or stealth dark fans to make this golden GPU flare the centerpiece",
            "與冷白或暗岩機殼風扇混搭，能瞬間打造黑金對比視覺中心",
            "白系や暗めのケースファンと合わせると、黄金に輝く GPU が主役として引き立ちます",
        ),
        vibe_tags: &["GPU", "Cozy Desk"],
        mode: EffectMode::AuroraSilk,
        primary_hex: "#FFB703",
        secondary_hex: "#FB8500",
        tertiary_hex: "#5C1900",
        primary: Rgb::new(0xFF, 0xB7, 0x03),
        secondary: Rgb::new(0xFB, 0x85, 0x00),
        tertiary: Rgb::new(0x5C, 0x19, 0x00),
        brightness: 86,
        speed: 32,
        scale: 92,
        zone_phase: 14,
        smoothness: 82,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: true,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "gpu-ocean-pulse",
        scenario: PresetScenario::Gpu,
        name_i18n: LocalizedText::new(
            "显卡深海脉动",
            "GPU Ocean Pulse",
            "顯示卡深海脈動",
            "GPU オーシャンパルス",
        ),
        recommended_for_i18n: LocalizedText::new(
            "清冽电青与蔚蓝双色脉动，为显卡注入水冷般的冷静科技感",
            "Cool aquatic cyan and ocean blue pulses giving your GPU a liquid-cooled tech look",
            "清冽電青與蔚藍雙色脈動，為顯示卡注入水冷般的冷靜科技感",
            "水冷マシンのような冷却美。鮮やかなシアンとオーシャンブルーがリズミカルに脈打ちます",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "44% 脉动节奏利落不急躁，调高柔和度至 80% 可变为舒缓深海呼吸",
            "44% speed gives a crisp pulse; raise Smoothness to 80% for a gentler oceanic swell",
            "44% 脈動節奏俐落不急躁，調高柔和度至 80% 可變為舒緩深海呼吸",
            "速度 44% で歯切れよい鼓動に。なめらかさ 80% に上げると穏やかな波打ちになります",
        ),
        vibe_tags: &["GPU", "Nordic"],
        mode: EffectMode::NeonPulse,
        primary_hex: "#00E5FF",
        secondary_hex: "#0284C7",
        tertiary_hex: "#082F49",
        primary: Rgb::new(0x00, 0xE5, 0xFF),
        secondary: Rgb::new(0x02, 0x84, 0xC7),
        tertiary: Rgb::new(0x08, 0x2F, 0x49),
        brightness: 84,
        speed: 44,
        scale: 104,
        zone_phase: 0,
        smoothness: 64,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: true,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "gpu-sakura-glow",
        scenario: PresetScenario::Gpu,
        name_i18n: LocalizedText::new(
            "显卡樱粉柔光",
            "GPU Sakura Glow",
            "顯示卡櫻粉柔光",
            "GPU 桜グロウ",
        ),
        recommended_for_i18n: LocalizedText::new(
            "白粉与二次元装机显卡专属，樱花粉与蔷薇柔光如花瓣般轻缓吐息",
            "Delicate cherry-blossom pink breathing tuned specifically for white and pastel GPU builds",
            "白粉與柔和系裝機顯示卡專屬，櫻花粉與薔薇柔光如花瓣般輕緩吐息",
            "白・パステル構成の GPU に映える桜ピンクの優しい呼吸光。繊細な透明感を保ちます",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "68% 柔和亮度配 90% 柔和度，避免樱粉在显卡导光条上过曝发白",
            "68% brightness with 90% Smoothness keeps petal pink luminous without turning pale",
            "68% 柔和亮度配 90% 柔和度，避免櫻粉在顯示卡導光條上過曝發白",
            "輝度 68%・なめらかさ 90% で、導光バーでも白飛びしない澄んだ桜色を実現します",
        ),
        vibe_tags: &["GPU", "Cozy Desk"],
        mode: EffectMode::Breathing,
        primary_hex: "#FF8FAB",
        secondary_hex: "#FB6F92",
        tertiary_hex: "#3B0D1D",
        primary: Rgb::new(0xFF, 0x8F, 0xAB),
        secondary: Rgb::new(0xFB, 0x6F, 0x92),
        tertiary: Rgb::new(0x3B, 0x0D, 0x1D),
        brightness: 68,
        speed: 22,
        scale: 96,
        zone_phase: 0,
        smoothness: 90,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: true,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "gpu-royal-amethyst",
        scenario: PresetScenario::Gpu,
        name_i18n: LocalizedText::new(
            "显卡皇家紫晶",
            "GPU Royal Amethyst",
            "顯示卡皇家紫晶",
            "GPU ロイヤルアメジスト",
        ),
        recommended_for_i18n: LocalizedText::new(
            "高贵紫晶与深邃紫罗兰丝绸渐变，为全黑旗舰显卡增添沉稳神秘气质",
            "Regal amethyst and deep violet silk gliding smoothly across matte-black GPU armor",
            "高貴紫晶與深邃紫羅蘭絲綢漸層，為全黑旗艦顯示卡增添沉穩神秘氣質",
            "気品あるアメジストと深紫のオーロラ演出。ブラック筐体の GPU に静かな存在感を添えます",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "开启 Gamma 2.2 可让皇家紫在低亮度区间依然晶莹饱满不偏蓝",
            "Keep Gamma 2.2 on so royal amethyst stays rich violet rather than shifting bluish",
            "開啟 Gamma 2.2 可讓皇家紫在低亮度區間依然晶瑩飽滿不偏藍",
            "ガンマ 2.2 オンにより青転びを防ぎ、宝石のように深い紫晶カラーを忠実に再現します",
        ),
        vibe_tags: &["GPU", "Cyberpunk"],
        mode: EffectMode::AuroraSilk,
        primary_hex: "#C084FC",
        secondary_hex: "#7E22CE",
        tertiary_hex: "#1E0B36",
        primary: Rgb::new(0xC0, 0x84, 0xFC),
        secondary: Rgb::new(0x7E, 0x22, 0xCE),
        tertiary: Rgb::new(0x1E, 0x0B, 0x36),
        brightness: 78,
        speed: 28,
        scale: 90,
        zone_phase: 16,
        smoothness: 86,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: true,
        gpu_effect_override: None,
    },
    PresetMeta {
        id: "gpu-audio-beat",
        scenario: PresetScenario::Gpu,
        name_i18n: LocalizedText::new(
            "显卡声浪节拍",
            "GPU Audio Beat",
            "顯示卡聲浪節拍",
            "GPU オーディオビート",
        ),
        recommended_for_i18n: LocalizedText::new(
            "风扇保持静谧背景，仅让显卡灯条随系统音乐节拍实时迸发青粉声浪",
            "Turns your GPU lightbar alone into a live cyan-and-magenta WASAPI beat equalizer",
            "風扇保持靜謐背景，僅讓顯示卡燈條隨系統音樂節拍即時迸發青粉聲浪",
            "ケースファンをそのままに、GPU バーだけをシステム音声連動のビートメーター化します",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "内置 115% 音频灵敏度适配日常听歌音量，听节奏电音时可在工作室按需微调",
            "Pre-tuned to 115% audio sensitivity for everyday music—fine-tune gain in Studio anytime",
            "內建 115% 音訊靈敏度適配日常聽歌音量，聽節奏電音時可在工作室按需微調",
            "普段の音量に合う感度 115% 設計。スタジオ画面でジャンルに合わせて微調整できます",
        ),
        vibe_tags: &["GPU", "Reactive", "Cyberpunk"],
        mode: EffectMode::AudioReactive,
        primary_hex: "#00F0FF",
        secondary_hex: "#EC4899",
        tertiary_hex: "#1E1B4B",
        primary: Rgb::new(0x00, 0xF0, 0xFF),
        secondary: Rgb::new(0xEC, 0x48, 0x99),
        tertiary: Rgb::new(0x1E, 0x1B, 0x4B),
        brightness: 90,
        speed: 60,
        scale: 100,
        zone_phase: 0,
        smoothness: 64,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 115,
        gpu_only: true,
        gpu_effect_override: None,
    },

    // -----------------------------------------------------------------------
    // 81..=86: 6 Additional Dual-Zone Contrasting Presets (`gpu_effect: Some`)
    // -----------------------------------------------------------------------
    PresetMeta {
        id: "dual-ice-and-fire",
        scenario: PresetScenario::Gaming,
        name_i18n: LocalizedText::new(
            "冰火双擎",
            "Ice & Fire Dual",
            "冰火雙擎",
            "アイス＆ファイア双極",
        ),
        recommended_for_i18n: LocalizedText::new(
            "机箱风扇冰川蓝流光配显卡炽焰熔岩，双区冷暖能量剧烈碰撞",
            "Glacier blue gradient fans contrasted against a blazing molten-lava GPU lightbar",
            "機殼風扇冰川藍流光配顯示卡熾焰熔岩，雙區冷暖能量劇烈碰撞",
            "氷河ブルーのケースファンと灼熱ラバの GPU を対比させた高コントラスト双極構成",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "一键自动拆分风扇与显卡双区灯效，进入工作室即可分别精调冷区与热区亮度",
            "Automatically splits fans and GPU into dual zones—fine-tune cool and hot sides in Studio",
            "一鍵自動拆分風扇與顯示卡雙區燈效，進入工作室即可分別精調冷區與熱區亮度",
            "ファンと GPU を自動で独立制御。スタジオ画面で氷側・炎側それぞれの輝度を微調整できます",
        ),
        vibe_tags: &["Cyberpunk", "Nordic", "GPU"],
        mode: EffectMode::GradientFlow,
        primary_hex: "#00E5FF",
        secondary_hex: "#3B82F6",
        tertiary_hex: "#0F172A",
        primary: Rgb::new(0x00, 0xE5, 0xFF),
        secondary: Rgb::new(0x3B, 0x82, 0xF6),
        tertiary: Rgb::new(0x0F, 0x17, 0x2A),
        brightness: 80,
        speed: 34,
        scale: 95,
        zone_phase: 20,
        smoothness: 80,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: false,
        gpu_effect_override: Some(GpuEffectOverride {
            mode: EffectMode::CyberFire,
            primary: Rgb::new(0xFF, 0x45, 0x00),
            secondary: Rgb::new(0xF5, 0x9E, 0x0B),
            tertiary: Rgb::new(0x2A, 0x08, 0x00),
            brightness: 90,
            speed: 46,
            scale: 108,
            zone_phase: 14,
            smoothness: 64,
            reverse: false,
            temp_source: TempSource::Gpu,
            cool_c: 38,
            hot_c: 82,
            audio_sensitivity: 100,
        }),
    },
    PresetMeta {
        id: "dual-mint-violet",
        scenario: PresetScenario::Ambient,
        name_i18n: LocalizedText::new(
            "薄荷紫影",
            "Mint & Violet Dual",
            "薄荷紫影",
            "ミント＆バイオレット",
        ),
        recommended_for_i18n: LocalizedText::new(
            "机箱薄荷青丝绸环绕，显卡以霓虹紫品脉冲跃动成为视觉焦点",
            "Fresh mint-cyan Aurora Silk fans framing a vivid neon violet & magenta GPU accent",
            "機殼薄荷青絲綢環繞，顯示卡以霓虹紫品脈衝躍動成為視覺焦點",
            "爽やかなミントシアンのファンに、鮮やかなネオン紫の GPU アクセントを重ねた配色",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "薄荷青与紫罗兰互补高级感十足，白色与黑色海景房机箱均能轻松驾驭",
            "Complementary mint and neon violet looks designer-grade inside both white and black cases",
            "薄荷青與紫羅蘭互補高級感十足，白色與黑色海景房機殼均能輕鬆駕馭",
            "ミントと紫の補色コントラストが美しく、白筐体・黒筐体のどちらにも映えます",
        ),
        vibe_tags: &["Vaporwave", "Nordic", "GPU"],
        mode: EffectMode::AuroraSilk,
        primary_hex: "#2DD4BF",
        secondary_hex: "#06B6D4",
        tertiary_hex: "#0A262E",
        primary: Rgb::new(0x2D, 0xD4, 0xBF),
        secondary: Rgb::new(0x06, 0xB6, 0xD4),
        tertiary: Rgb::new(0x0A, 0x26, 0x2E),
        brightness: 76,
        speed: 36,
        scale: 90,
        zone_phase: 0,
        smoothness: 84,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: false,
        gpu_effect_override: Some(GpuEffectOverride {
            mode: EffectMode::NeonPulse,
            primary: Rgb::new(0xA8, 0x55, 0xF7),
            secondary: Rgb::new(0xEC, 0x48, 0x99),
            tertiary: Rgb::new(0x1E, 0x09, 0x36),
            brightness: 88,
            speed: 36,
            scale: 104,
            zone_phase: 0,
            smoothness: 68,
            reverse: false,
            temp_source: TempSource::Gpu,
            cool_c: 38,
            hot_c: 82,
            audio_sensitivity: 100,
        }),
    },
    PresetMeta {
        id: "dual-sakura-sky",
        scenario: PresetScenario::Ambient,
        name_i18n: LocalizedText::new(
            "樱空物语",
            "Sakura & Sky Dual",
            "櫻空物語",
            "桜と空の物語",
        ),
        recommended_for_i18n: LocalizedText::new(
            "晴空蓝风扇衬托樱花粉显卡灯条，日系二次元与浅色海景房人气双拼",
            "Clear sky-blue Aurora Silk fans paired with a soft cherry-blossom pink breathing GPU",
            "晴空藍風扇襯托櫻花粉顯示卡燈條，清新淺色海景房人氣雙拼",
            "澄んだ空色のファンと桜ピンクの GPU が響き合う、白系・パステル構成の定番デュアル配色",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "保持双区 70–80% 柔和亮度，蓝粉撞色清爽通透宛如春日晴空樱树",
            "70–80% brightness keeps the sky-blue and sakura-pink pairing airy and pastel-clean",
            "保持雙區 70–80% 柔和亮度，藍粉撞色清爽通透宛如春日晴空櫻樹",
            "両ゾーン 70–80% の程よい輝度で、青空と桜の透明感あふれるコントラストを楽しめます",
        ),
        vibe_tags: &["Cozy Desk", "Nature", "GPU"],
        mode: EffectMode::AuroraSilk,
        primary_hex: "#38BDF8",
        secondary_hex: "#60A5FA",
        tertiary_hex: "#172554",
        primary: Rgb::new(0x38, 0xBD, 0xF8),
        secondary: Rgb::new(0x60, 0xA5, 0xFA),
        tertiary: Rgb::new(0x17, 0x25, 0x54),
        brightness: 72,
        speed: 24,
        scale: 88,
        zone_phase: 0,
        smoothness: 88,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: false,
        gpu_effect_override: Some(GpuEffectOverride {
            mode: EffectMode::Breathing,
            primary: Rgb::new(0xFF, 0x75, 0x8F),
            secondary: Rgb::new(0xFF, 0xB3, 0xC6),
            tertiary: Rgb::new(0x3D, 0x0E, 0x1E),
            brightness: 80,
            speed: 24,
            scale: 96,
            zone_phase: 0,
            smoothness: 90,
            reverse: false,
            temp_source: TempSource::Gpu,
            cool_c: 38,
            hot_c: 82,
            audio_sensitivity: 100,
        }),
    },
    PresetMeta {
        id: "dual-stealth-emerald",
        scenario: PresetScenario::Minimal,
        name_i18n: LocalizedText::new(
            "暗夜翡翠",
            "Stealth & GeForce Dual",
            "暗夜翡翠",
            "ステルス＆GeForce",
        ),
        recommended_for_i18n: LocalizedText::new(
            "风扇 24% 哑光暗青隐匿退场，只让经典 GeForce 翡翠绿显卡在机箱正中绽放",
            "24% matte stealth slate fans letting crisp signature GeForce green (#76B900) shine on the GPU",
            "風扇 24% 啞光暗青隱匿退場，只讓經典 GeForce 翡翠綠顯示卡在機殼正中綻放",
            "ファンを 24% のマットな暗青に抑え、象徴的な GeForce グリーン（#76B900）の GPU を際立たせます",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "全黑静音机箱与 RTX 旗舰卡的绝配方案，夜间观影与游戏均无多余光污染",
            "Built for blackout RTX builds—zero peripheral glare while spotlighting your graphics card",
            "全黑靜音機殼與 RTX 旗艦卡的絕配方案，夜間觀影與遊戲均無多餘光污染",
            "ブラック RTX 構成の理想解。余計な光を抑えつつ GPU の存在感を鮮やかに演出します",
        ),
        vibe_tags: &["Stealth", "Minimal", "GPU"],
        mode: EffectMode::Breathing,
        primary_hex: "#334155",
        secondary_hex: "#0F2933",
        tertiary_hex: "#060B12",
        primary: Rgb::new(0x33, 0x41, 0x55),
        secondary: Rgb::new(0x0F, 0x29, 0x33),
        tertiary: Rgb::new(0x06, 0x0B, 0x12),
        brightness: 24,
        speed: 22,
        scale: 100,
        zone_phase: 0,
        smoothness: 94,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: false,
        gpu_effect_override: Some(GpuEffectOverride {
            mode: EffectMode::AuroraSilk,
            primary: Rgb::new(0x76, 0xB9, 0x00),
            secondary: Rgb::new(0x22, 0xC5, 0x5E),
            tertiary: Rgb::new(0x06, 0x24, 0x0B),
            brightness: 86,
            speed: 22,
            scale: 92,
            zone_phase: 0,
            smoothness: 84,
            reverse: false,
            temp_source: TempSource::Gpu,
            cool_c: 38,
            hot_c: 82,
            audio_sensitivity: 100,
        }),
    },
    PresetMeta {
        id: "dual-sunset-cyber",
        scenario: PresetScenario::Gaming,
        name_i18n: LocalizedText::new(
            "落日赛博",
            "Sunset & Cyber Dual",
            "落日賽博",
            "サンセット＆サイバー",
        ),
        recommended_for_i18n: LocalizedText::new(
            "风扇暖橘玫红落日流光，显卡则以激光电青脉冲破冰，复刻迈阿密赛博夜色",
            "Warm tangerine-rose sunset fans cut through by a laser-cyan & electric-blue GPU pulse",
            "風扇暖橘玫紅落日流光，顯示卡則以雷射電青脈衝破冰，復刻邁阿密賽博夜色",
            "夕焼けオレンジ＆ローズのファンに、レーザーシアンの GPU パルスが切り込むサイバー配色",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "经典电影橙青色调双区实装，在工作室点击显卡区域可单独调整电青脉冲速度",
            "Classic cinema teal-and-orange split across your rig—select GPU in Studio to tune pulse pace",
            "經典電影橙青色調雙區實裝，在工作室點擊顯示卡區域可單獨調整電青脈衝速度",
            "映画定番のティール＆オレンジを筐体内で再現。スタジオで GPU 側パルス速度を自在に調整可",
        ),
        vibe_tags: &["Cyberpunk", "Vaporwave", "GPU"],
        mode: EffectMode::GradientFlow,
        primary_hex: "#FB923C",
        secondary_hex: "#F43F5E",
        tertiary_hex: "#3B071C",
        primary: Rgb::new(0xFB, 0x92, 0x3C),
        secondary: Rgb::new(0xF4, 0x3F, 0x5E),
        tertiary: Rgb::new(0x3B, 0x07, 0x1C),
        brightness: 78,
        speed: 40,
        scale: 96,
        zone_phase: 0,
        smoothness: 78,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: false,
        gpu_effect_override: Some(GpuEffectOverride {
            mode: EffectMode::NeonPulse,
            primary: Rgb::new(0x00, 0xF0, 0xFF),
            secondary: Rgb::new(0x3B, 0x82, 0xF6),
            tertiary: Rgb::new(0x09, 0x13, 0x30),
            brightness: 90,
            speed: 40,
            scale: 106,
            zone_phase: 0,
            smoothness: 62,
            reverse: false,
            temp_source: TempSource::Gpu,
            cool_c: 38,
            hot_c: 82,
            audio_sensitivity: 100,
        }),
    },
    PresetMeta {
        id: "dual-white-gold",
        scenario: PresetScenario::WorkFocus,
        name_i18n: LocalizedText::new(
            "极简白金",
            "Porcelain & Gold Dual",
            "極簡白金",
            "ポーセリン＆ゴールド",
        ),
        recommended_for_i18n: LocalizedText::new(
            "高定白金工业设计美学，风扇 48% 冰瓷纯白常亮配显卡香槟流金缓息",
            "Haute-minimalist build—48% pure porcelain white static fans with champagne-gold GPU glow",
            "高訂白金工業設計美學，風扇 48% 冰瓷純白恆亮配顯示卡香檳流金緩息",
            "洗練された白×金の造形美。48% の純白単色ファンにシャンパンゴールドの GPU が静かに息づきます",
        ),
        tuning_tip_i18n: LocalizedText::new(
            "专为白色/银铝创作者主机调校：风扇静态柔和衬托，显卡香槟金低调点睛",
            "Crafted for white and silver creator builds—serene static fans accented by warm gold GPU",
            "專為白色/銀鋁創作者主機調校：風扇靜態柔和襯托，顯示卡香檳金低調點睛",
            "白・アルミ筐体のクリエイター PC 向け。静かな白ファンと上品なゴールド GPU が調和します",
        ),
        vibe_tags: &["Minimal", "Cozy Desk", "GPU"],
        mode: EffectMode::Static,
        primary_hex: "#F1F5F9",
        secondary_hex: "#CBD5E1",
        tertiary_hex: "#475569",
        primary: Rgb::new(0xF1, 0xF5, 0xF9),
        secondary: Rgb::new(0xCB, 0xD5, 0xE1),
        tertiary: Rgb::new(0x47, 0x55, 0x69),
        brightness: 48,
        speed: 22,
        scale: 100,
        zone_phase: 0,
        smoothness: 92,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_only: false,
        gpu_effect_override: Some(GpuEffectOverride {
            mode: EffectMode::Breathing,
            primary: Rgb::new(0xF5, 0xB7, 0x59),
            secondary: Rgb::new(0xD9, 0x77, 0x06),
            tertiary: Rgb::new(0x2E, 0x19, 0x04),
            brightness: 76,
            speed: 22,
            scale: 96,
            zone_phase: 0,
            smoothness: 90,
            reverse: false,
            temp_source: TempSource::Gpu,
            cool_c: 38,
            hot_c: 82,
            audio_sensitivity: 100,
        }),
    },
];

// ===========================================================================
// Interactive Lighting Configuration Guide: 8 One-Click Setup Recipes
// ===========================================================================

/// One-click scenario recipe teaching users why specific RGB settings look great
/// in real-world rooms and letting them apply the tuned configuration immediately.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SetupRecipe {
    pub id: &'static str,
    pub scenario: PresetScenario,
    pub preset_id: &'static str,
    pub recommend_gamma: bool,
    pub title_i18n: LocalizedText,
    pub badge_i18n: LocalizedText,
    pub why_it_works_i18n: LocalizedText,
    pub recommended_params_summary_i18n: LocalizedText,
    pub preview_colors: [Rgb; 3],
    pub mode: EffectMode,
    pub brightness: u8,
    pub speed: u8,
    pub scale: u8,
    pub zone_phase: u8,
    pub smoothness: u8,
    pub reverse: bool,
    pub temp_source: TempSource,
    pub cool_c: u8,
    pub hot_c: u8,
    pub audio_sensitivity: u8,
    pub gpu_effect_override: Option<GpuEffectOverride>,
}

impl SetupRecipe {
    pub const fn title(&self, lang: ResolvedLang) -> &'static str {
        self.title_i18n.get(lang)
    }

    pub const fn badge(&self, lang: ResolvedLang) -> &'static str {
        self.badge_i18n.get(lang)
    }

    pub const fn why_it_works(&self, lang: ResolvedLang) -> &'static str {
        self.why_it_works_i18n.get(lang)
    }

    pub const fn recommended_params_summary(&self, lang: ResolvedLang) -> &'static str {
        self.recommended_params_summary_i18n.get(lang)
    }

    /// Build the directly applicable `EffectConfig` for one-click recipe activation.
    pub fn effect_config(&self) -> EffectConfig {
        EffectConfig {
            mode: self.mode,
            primary: self.preview_colors[0],
            secondary: self.preview_colors[1],
            tertiary: self.preview_colors[2],
            brightness: self.brightness,
            speed: self.speed,
            reverse: self.reverse,
            scale: self.scale,
            zone_phase: self.zone_phase,
            smoothness: self.smoothness,
            temp_source: self.temp_source,
            cool_c: self.cool_c,
            hot_c: self.hot_c,
            audio_sensitivity: self.audio_sensitivity,
        }
    }

    /// Build the optional dedicated GPU `EffectConfig` for dual-zone GPU-pairing recipes.
    pub fn gpu_effect_config(&self) -> Option<EffectConfig> {
        self.gpu_effect_override.map(|o| o.to_effect_config())
    }

    /// Look up the companion preset metadata referenced by `self.preset_id`.
    pub fn linked_preset(&self) -> Option<&'static PresetMeta> {
        find_preset_meta(self.preset_id)
    }
}

/// 8 practical scenario-based one-click setup recipes for the Interactive Lighting Guide
/// (6 preserved classic recipes + 2 GPU-pairing dual-zone recipes).
pub const SETUP_RECIPES: &[SetupRecipe] = &[
    SetupRecipe {
        id: "night-eye-care",
        scenario: PresetScenario::WorkFocus,
        preset_id: "kyoto-warm-desk",
        recommend_gamma: true,
        title_i18n: LocalizedText::new(
            "夜间护眼 / 专注办公",
            "Night Eye-Care & Deep Focus",
            "夜間護眼 / 專注辦公",
            "夜間アイケア・集中作業",
        ),
        badge_i18n: LocalizedText::new(
            "低眩光 · 零闪烁",
            "Low-Glare · 0% CPU",
            "低眩光 · 零閃爍",
            "低グレア · CPU 0%",
        ),
        why_it_works_i18n: LocalizedText::new(
            "夜间将静态暖木/清白微光控制在 35–45% 亮度，既能柔和衬托机箱轮廓又不刺眼、不反光；开启 Gamma 2.2 可避免低亮度发白，静态模式同时让渲染引擎以 0% CPU 休眠。",
            "Keeping static warm or cool-white desk light at 35–45% outlines your build without harsh glass glare. Gamma 2.2 preserves warm tone depth at low brightness while Static mode sleeps at 0% CPU.",
            "夜間將靜態暖木/清白微光控制在 35–45% 亮度，既能柔和襯托機殼輪廓又不刺眼、不反光；開啟 Gamma 2.2 可避免低亮度發白，靜態模式同時讓渲染引擎以 0% CPU 休眠。",
            "単色ウォーム光を輝度 35–45% に抑えることでガラスの反射やまぶしさを防ぎつつ、ガンマ 2.2 で低輝度でも豊かな暖色を維持。静止モードは CPU 負荷 0% で待機します。",
        ),
        recommended_params_summary_i18n: LocalizedText::new(
            "纯色常亮 · 亮度 35–45%（一键 42%）· 开启 Gamma 2.2",
            "Static · Brightness 35–45% (42% preset) · Gamma 2.2 On",
            "純色恆亮 · 亮度 35–45%（一鍵 42%）· 開啟 Gamma 2.2",
            "単色点灯 · 輝度 35–45%（適用値 42%）· ガンマ 2.2 オン",
        ),
        preview_colors: [
            Rgb::new(0xFF, 0xD2, 0x9D),
            Rgb::new(0xFF, 0xB0, 0x67),
            Rgb::new(0x8C, 0x4A, 0x1C),
        ],
        mode: EffectMode::Static,
        brightness: 42,
        speed: 20,
        scale: 100,
        zone_phase: 0,
        smoothness: 90,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_effect_override: None,
    },
    SetupRecipe {
        id: "esports-relay",
        scenario: PresetScenario::Gaming,
        preset_id: "neon-tokyo",
        recommend_gamma: true,
        title_i18n: LocalizedText::new(
            "电竞沉浸波浪联动",
            "Esports Immersion Relay",
            "電競沉浸波浪聯動",
            "eスポーツ没入リレー",
        ),
        badge_i18n: LocalizedText::new(
            "高对比 · 全机同步脉冲",
            "High Contrast · Lockstep Pulse",
            "高對比 · 全機同步脈衝",
            "高コントラスト · 同期パルス",
        ),
        why_it_works_i18n: LocalizedText::new(
            "80–90% 亮度的高对比青粉/赤焰双色脉冲可穿透深色熏黑钢化玻璃；默认将「区域相位差」设为 0%，让所有风扇与显卡同一时间点亮、同频收尾，展示观感更整齐震撼（也可按需调高相位差体验错峰接力）。",
            "80–90% high-contrast cyan/magenta pulses punch cleanly through tinted tempered glass. Defaulting Zone Phase to 0% fires every fan and GPU bar in crisp visual lockstep (raise Zone Phase anytime if you prefer staggered relay waves).",
            "80–90% 亮度的高對比青粉/赤焰雙色脈衝可穿透深色燻黑強化玻璃；預設將「區域相位差」設為 0%，讓所有風扇與顯示卡同一時間點亮、同頻收尾，展示觀感更整齊震撼（也可按需調高相位差體驗錯峰接力）。",
            "輝度 80–90% の高コントラストなシアン×マゼンタがスモークガラス越しに鮮烈に映えます。ゾーン位相差 0% で全ファンと GPU が同時に点灯・減衰し、圧巻の統一感を生み出します。",
        ),
        recommended_params_summary_i18n: LocalizedText::new(
            "霓虹脉冲 · 亮度 80–90%（一键 88%）· 相位差 0% 同步 · 柔和度 55%",
            "Neon Pulse · Brightness 80–90% (88%) · Zone Phase 0% Sync · Smoothness 55%",
            "霓虹脈衝 · 亮度 80–90%（一鍵 88%）· 相位差 0% 同步 · 柔和度 55%",
            "ネオンパルス · 輝度 80–90%（適用値 88%）· 位相差 0% 同期 · なめらかさ 55%",
        ),
        preview_colors: [
            Rgb::new(0x00, 0xF0, 0xFF),
            Rgb::new(0xFF, 0x2A, 0x85),
            Rgb::new(0x1B, 0x0B, 0x2E),
        ],
        mode: EffectMode::NeonPulse,
        brightness: 88,
        speed: 55,
        scale: 110,
        zone_phase: 0,
        smoothness: 55,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_effect_override: None,
    },
    SetupRecipe {
        id: "cinema-zero-glare",
        scenario: PresetScenario::Cinema,
        preset_id: "deep-cinema",
        recommend_gamma: true,
        title_i18n: LocalizedText::new(
            "观影零干扰氛围",
            "Zero-Glare Cinema Bias",
            "觀影零干擾氛圍",
            "映画鑑賞ゼロ干渉バイアス",
        ),
        badge_i18n: LocalizedText::new(
            "暗房偏置 · 柔和 92%",
            "Dark Room · 92% Soft",
            "暗房偏置 · 柔和 92%",
            "暗室バイアス · 92% 柔軟",
        ),
        why_it_works_i18n: LocalizedText::new(
            "20–28% 超低亮度深靛蓝配 90%+ 柔和缓慢呼吸，在全黑房间提供恰到好处的环境偏置光，缓解高亮屏幕带来的视觉疲劳，同时绝不在显示器或侧板上形成刺眼反光。",
            "20–28% deep indigo breathing at 90%+ smoothness acts as gentle dark-room bias lighting—reducing eye strain from bright HDR scenes without ever distracting peripheral vision or glaring on screens.",
            "20–28% 超低亮度深靛藍配 90%+ 柔和緩慢呼吸，在全黑房間提供恰到好處的環境偏置光，緩解高亮螢幕帶來的視覺疲勞，同時絕不在顯示器或側板上形成刺眼反光。",
            "輝度 20–28% の深藍をなめらかさ 90% 以上でゆったり呼吸させることで、暗室での HDR 視聴による眼精疲労を軽減しつつ、視界や画面への映り込みを一切起こしません。",
        ),
        recommended_params_summary_i18n: LocalizedText::new(
            "呼吸渐变 · 亮度 20–28%（一键 24%）· 速度 14% · 柔和度 92%",
            "Breathing · Brightness 20–28% (24%) · Speed 14% · Smoothness 92%",
            "呼吸漸層 · 亮度 20–28%（一鍵 24%）· 速度 14% · 柔和度 92%",
            "ブリージング · 輝度 20–28%（適用値 24%）· 速度 14% · なめらかさ 92%",
        ),
        preview_colors: [
            Rgb::new(0x63, 0x66, 0xF1),
            Rgb::new(0x31, 0x2E, 0x81),
            Rgb::new(0x07, 0x09, 0x14),
        ],
        mode: EffectMode::Breathing,
        brightness: 24,
        speed: 14,
        scale: 100,
        zone_phase: 0,
        smoothness: 92,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_effect_override: None,
    },
    SetupRecipe {
        id: "studio-minimal-silk",
        scenario: PresetScenario::Minimal,
        preset_id: "aurora-borealis",
        recommend_gamma: true,
        title_i18n: LocalizedText::new(
            "高级感极简桌面",
            "Refined Minimal Studio",
            "高級感極簡桌面",
            "上質ミニマルスタジオ",
        ),
        badge_i18n: LocalizedText::new(
            "同色系 · 极光丝绸",
            "Analogous · Aurora Silk",
            "同色系 · 極光絲綢",
            "同系色 · オーロラシルク",
        ),
        why_it_works_i18n: LocalizedText::new(
            "真正显高级的桌搭往往克制亮度与速度：采用邻近同色系三段渐变，搭配 30–50% 亮度与 24–30% 慢速极光丝绸，彻底告别杂乱炫目，呈现建筑光影般的质感。",
            "High-taste setups stay restrained: pairing an analogous 3-stop palette with 30–50% brightness and slow 24–30% Aurora Silk motion avoids noisy RGB clutter and creates serene studio-grade depth.",
            "真正顯高級的桌搭往往克制亮度與速度：採用鄰近同色系三段漸層，搭配 30–50% 亮度與 24–30% 慢速極光絲綢，徹底告別雜亂炫目，呈現建築光影般的質感。",
            "洗練されたデスクの秘訣は「控えめな輝度と緩やかな動き」。同系 3 色グラデーションを輝度 30–50%・速度 24–30% のオーロラシルクで流すと、建築照明のような高級感が生まれます。",
        ),
        recommended_params_summary_i18n: LocalizedText::new(
            "极光丝绸 · 亮度 30–50%（一键 45%）· 速度 26% · 柔和度 86%",
            "Aurora Silk · Brightness 30–50% (45%) · Speed 26% · Smoothness 86%",
            "極光絲綢 · 亮度 30–50%（一鍵 45%）· 速度 26% · 柔和度 86%",
            "オーロラシルク · 輝度 30–50%（適用値 45%）· 速度 26% · なめらかさ 86%",
        ),
        preview_colors: [
            Rgb::new(0x00, 0xF5, 0xD4),
            Rgb::new(0x00, 0xBB, 0xF9),
            Rgb::new(0x7B, 0x2C, 0xBF),
        ],
        mode: EffectMode::AuroraSilk,
        brightness: 45,
        speed: 26,
        scale: 88,
        zone_phase: 20,
        smoothness: 86,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_effect_override: None,
    },
    SetupRecipe {
        id: "gpu-thermal-radar",
        scenario: PresetScenario::Reactive,
        preset_id: "thermal-pulse",
        recommend_gamma: true,
        title_i18n: LocalizedText::new(
            "显卡温度可视化",
            "Live GPU Thermal Spectrum",
            "顯示卡溫度視覺化",
            "GPU 温度ビジュアライズ",
        ),
        badge_i18n: LocalizedText::new(
            "NVML 温控 · 38–82°C",
            "NVML Thermal · 38–82°C",
            "NVML 溫控 · 38–82°C",
            "NVML 温度 · 38–82°C",
        ),
        why_it_works_i18n: LocalizedText::new(
            "通过官方安全用户态 NVML 实时读取显卡温度，将 38°C 待机冰蓝 → 60°C 中载琥珀 → 82°C 满载赤红平滑映射到机箱灯效；无需开屏显浮窗，余光一眼即知散热状态。",
            "Reads real-time GPU thermals safely via user-mode NVML, mapping 38°C idle cyan → 60°C load amber → 82°C hot crimson smoothly across your case—instant thermal awareness with zero on-screen overlays.",
            "透過官方安全使用者態 NVML 即時讀取顯示卡溫度，將 38°C 待機冰藍 → 60°C 中載琥珀 → 82°C 滿載赤紅平滑映射到機殼燈效；無需開螢幕浮窗，餘光一眼即知散熱狀態。",
            "安全なユーザーモード NVML で GPU 温度をリアルタイム取得し、38°C 氷青 → 60°C 琥珀 → 82°C 深紅へシームレスに連動。画面オーバーレイ無しで冷却状況を一目で把握できます。",
        ),
        recommended_params_summary_i18n: LocalizedText::new(
            "温控光谱 · 38°C 冰蓝 → 60°C 琥珀 → 82°C 赤红 · 亮度 80%",
            "Thermal Sync · 38°C Ice → 60°C Amber → 82°C Crimson · Brightness 80%",
            "溫控光譜 · 38°C 冰藍 → 60°C 琥珀 → 82°C 赤紅 · 亮度 80%",
            "温度シンク · 38°C 氷青 → 60°C 琥珀 → 82°C 深紅 · 輝度 80%",
        ),
        preview_colors: [
            Rgb::new(0x00, 0xE5, 0xFF),
            Rgb::new(0xF5, 0x9E, 0x0B),
            Rgb::new(0xFF, 0x2E, 0x54),
        ],
        mode: EffectMode::TemperatureSync,
        brightness: 80,
        speed: 35,
        scale: 100,
        zone_phase: 0,
        smoothness: 80,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_effect_override: None,
    },
    SetupRecipe {
        id: "audio-beat-desk",
        scenario: PresetScenario::Reactive,
        preset_id: "pulse-visualizer",
        recommend_gamma: true,
        title_i18n: LocalizedText::new(
            "音乐律动桌面",
            "Live Audio Beat Desk",
            "音樂律動桌面",
            "ミュージックビート連動",
        ),
        badge_i18n: LocalizedText::new(
            "WASAPI 声波 · 灵敏度 110%",
            "WASAPI Audio · 110% Gain",
            "WASAPI 聲波 · 靈敏度 110%",
            "WASAPI 音声 · 感度 110%",
        ),
        why_it_works_i18n: LocalizedText::new(
            "利用 Windows WASAPI 系统回环实时捕捉人声与鼓点峰值，光浪从灯环中心向外呼吸爆发；110% 灵敏度在日常中等音量下反馈最灵动，静音时自动退守柔和底光不黑屏。",
            "Captures live system audio peaks via Windows WASAPI loopback, expanding neon waves from the center of each zone. 110% sensitivity makes beats pop at everyday volumes while holding a soft ambient idle glow.",
            "利用 Windows WASAPI 系統迴環即時捕捉人聲與鼓點峰值，光浪從燈環中心向外呼吸爆發；110% 靈敏度在日常中等音量下回饋最靈動，靜音時自動退守柔和底光不熄滅。",
            "Windows WASAPI ループバックでボーカルや低音ビートをリアルタイム検出し、中心から光波を展開。感度 110% は普段の音量で最も弾み、無音時も控えめな待機光を保ちます。",
        ),
        recommended_params_summary_i18n: LocalizedText::new(
            "声波律动 · 灵敏度 110% · 亮度 88% · 柔和度 65%",
            "Audio Pulse · Sensitivity 110% · Brightness 88% · Smoothness 65%",
            "聲波律動 · 靈敏度 110% · 亮度 88% · 柔和度 65%",
            "オーディオ連動 · 感度 110% · 輝度 88% · なめらかさ 65%",
        ),
        preview_colors: [
            Rgb::new(0x00, 0xF5, 0xFF),
            Rgb::new(0xA8, 0x55, 0xF7),
            Rgb::new(0xEC, 0x48, 0x99),
        ],
        mode: EffectMode::AudioReactive,
        brightness: 88,
        speed: 60,
        scale: 100,
        zone_phase: 0,
        smoothness: 65,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 110,
        gpu_effect_override: None,
    },
    SetupRecipe {
        id: "gpu-hero-contrast",
        scenario: PresetScenario::Gpu,
        preset_id: "stealth-gpu-accent",
        recommend_gamma: true,
        title_i18n: LocalizedText::new(
            "暗影风扇 + 显卡主角焦点",
            "Stealth Fans + GPU Hero Spotlight",
            "暗影風扇 + 顯示卡主角焦點",
            "ステルスファン＋GPU 主役スポットライト",
        ),
        badge_i18n: LocalizedText::new(
            "双区反差 · 显卡 88% 主角光",
            "Dual-Zone · 88% GPU Hero",
            "雙區反差 · 顯示卡 88% 主角光",
            "デュアルゾーン · GPU 主役 88%",
        ),
        why_it_works_i18n: LocalizedText::new(
            "全机亮成一片反而淹没硬件细节：把机箱风扇压暗至 22% 暗岩微息，同时让显卡灯条以 88% 钛金冰青极光丝绸独立绽放，瞬间营造展厅级视觉焦点与景深层次。",
            "When every fan blasts at 100%, your flagship GPU blends into the noise. Dimming case fans to 22% stealth slate while illuminating the GPU at 88% titanium-cyan Aurora Silk creates instant showroom depth.",
            "全機亮成一片反而淹沒硬體細節：把機殼風扇壓暗至 22% 暗岩微息，同時讓顯示卡燈條以 88% 鈦金冰青極光絲綢獨立綻放，瞬間營造展廳級視覺焦點與景深層次。",
            "全ファンを最大発光させると主役の GPU が埋もれてしまいます。ケースファンを 22% の暗岩呼吸に抑え、GPU だけを 88% チタンシアンで輝かせることで展示機のような立体感が生まれます。",
        ),
        recommended_params_summary_i18n: LocalizedText::new(
            "风扇 22% 暗岩呼吸 · 显卡 88% 钛金冰青极光丝绸 · 自动双区控制",
            "Fans 22% Slate Breathing · GPU 88% Titanium-Cyan Aurora Silk · Dual-Zone",
            "風扇 22% 暗岩呼吸 · 顯示卡 88% 鈦金冰青極光絲綢 · 自動雙區控制",
            "ファン 22% 暗岩呼吸 · GPU 88% チタンシアンオーロラ · デュアルゾーン",
        ),
        preview_colors: [
            Rgb::new(0x64, 0x74, 0x8B),
            Rgb::new(0x1E, 0x29, 0x3B),
            Rgb::new(0x09, 0x0D, 0x16),
        ],
        mode: EffectMode::Breathing,
        brightness: 22,
        speed: 20,
        scale: 100,
        zone_phase: 0,
        smoothness: 95,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_effect_override: Some(GpuEffectOverride {
            mode: EffectMode::AuroraSilk,
            primary: Rgb::new(0xE0, 0xF7, 0xFF),
            secondary: Rgb::new(0x00, 0xE5, 0xFF),
            tertiary: Rgb::new(0x1E, 0x3A, 0x8A),
            brightness: 88,
            speed: 20,
            scale: 90,
            zone_phase: 0,
            smoothness: 84,
            reverse: false,
            temp_source: TempSource::Gpu,
            cool_c: 38,
            hot_c: 82,
            audio_sensitivity: 100,
        }),
    },
    SetupRecipe {
        id: "gpu-thermal-hybrid",
        scenario: PresetScenario::Gpu,
        preset_id: "aurora-thermal-hybrid",
        recommend_gamma: true,
        title_i18n: LocalizedText::new(
            "风扇极光氛围 + 显卡独立温控表",
            "Aurora Fans + Live GPU Thermal Bar",
            "風扇極光氛圍 + 顯示卡獨立溫控表",
            "オーロラファン＋GPU 独立温度計",
        ),
        badge_i18n: LocalizedText::new(
            "颜值监控兼得 · 38–82°C",
            "Style + Telemetry · 38–82°C",
            "顏值監控兼得 · 38–82°C",
            "美観×監視 · 38–82°C",
        ),
        why_it_works_i18n: LocalizedText::new(
            "不想为了看温度牺牲整机桌搭颜值？此方案让机箱风扇常驻 64% 柔滑极光丝绸，仅把显卡灯条独立绑定 NVML 38–82°C 实时温度色阶——高载升温时只有显卡亮起暖琥珀与警示赤红。",
            "No need to sacrifice desk aesthetics for thermals: your case fans stay serene in 64% Aurora Silk while the GPU bar independently tracks live NVML thermals from 38°C ice cyan to 82°C crimson.",
            "不想為了看溫度犧牲整機桌搭顏值？此方案讓機殼風扇常駐 64% 柔滑極光絲綢，僅把顯示卡燈條獨立綁定 NVML 38–82°C 即時溫度色階——高載升溫時只有顯示卡亮起暖琥珀與警示赤紅。",
            "温度監視のためにケース全体の美観を妥協する必要はありません。ファンは穏やかな 64% オーロラシルクを維持し、GPU バーのみを 38–82°C の NVML リアルタイム温度計として連動させます。",
        ),
        recommended_params_summary_i18n: LocalizedText::new(
            "风扇 64% 极光丝绸 · 显卡 38–82°C 温控光谱（86% 亮度）· 自动双区控制",
            "Fans 64% Aurora Silk · GPU 38–82°C Thermal Sync (86%) · Dual-Zone",
            "風扇 64% 極光絲綢 · 顯示卡 38–82°C 溫控光譜（86% 亮度）· 自動雙區控制",
            "ファン 64% オーロラシルク · GPU 38–82°C 温度シンク（輝度 86%）· デュアルゾーン",
        ),
        preview_colors: [
            Rgb::new(0x00, 0xF5, 0xD4),
            Rgb::new(0x00, 0xBB, 0xF9),
            Rgb::new(0x7B, 0x2C, 0xBF),
        ],
        mode: EffectMode::AuroraSilk,
        brightness: 64,
        speed: 26,
        scale: 88,
        zone_phase: 20,
        smoothness: 86,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
        gpu_effect_override: Some(GpuEffectOverride {
            mode: EffectMode::TemperatureSync,
            primary: Rgb::new(0x00, 0xE5, 0xFF),
            secondary: Rgb::new(0xF5, 0x9E, 0x0B),
            tertiary: Rgb::new(0xFF, 0x2E, 0x54),
            brightness: 86,
            speed: 35,
            scale: 100,
            zone_phase: 0,
            smoothness: 82,
            reverse: false,
            temp_source: TempSource::Gpu,
            cool_c: 38,
            hot_c: 82,
            audio_sensitivity: 100,
        }),
    },
];

// ===========================================================================
// Interactive Lighting Configuration Guide: 5 Parameter Explanations
// ===========================================================================

/// Jargon-free, 4-language parameter guide teaching users what each studio slider
/// physically changes and which sweet-spot ranges deliver the best look.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParameterTip {
    pub key: &'static str,
    pub name_i18n: LocalizedText,
    pub sweet_spot_i18n: LocalizedText,
    pub summary_i18n: LocalizedText,
    pub detail_i18n: LocalizedText,
}

impl ParameterTip {
    pub const fn name(&self, lang: ResolvedLang) -> &'static str {
        self.name_i18n.get(lang)
    }

    pub const fn sweet_spot(&self, lang: ResolvedLang) -> &'static str {
        self.sweet_spot_i18n.get(lang)
    }

    pub const fn summary(&self, lang: ResolvedLang) -> &'static str {
        self.summary_i18n.get(lang)
    }

    pub const fn detail(&self, lang: ResolvedLang) -> &'static str {
        self.detail_i18n.get(lang)
    }
}

/// 5 core parameter explanations shown in the Interactive Lighting Configuration Guide.
pub const PARAMETER_TIPS: &[ParameterTip] = &[
    ParameterTip {
        key: "brightness",
        name_i18n: LocalizedText::new("亮度", "Brightness", "亮度", "輝度"),
        sweet_spot_i18n: LocalizedText::new(
            "日间 75–90% · 夜间 25–48%",
            "Day 75–90% · Night 25–48%",
            "日間 75–90% · 夜間 25–48%",
            "日中 75–90% · 夜間 25–48%",
        ),
        summary_i18n: LocalizedText::new(
            "决定灯珠整体发光强度，按环境光线调节远比全程 100% 更显高级",
            "Controls overall LED output—matching room light looks far cleaner than locking at 100%",
            "決定燈珠整體發光強度，依環境光線調節遠比全程 100% 更顯高級",
            "LED 全体の発光量を調整。周囲の明るさに合わせると 100% 固定より格段に上質です",
        ),
        detail_i18n: LocalizedText::new(
            "白天明亮环境设 75–90% 色彩最饱满通透；夜间或关灯暗房建议降至 25–48%，既保护眼睛、避免玻璃侧板刺眼反光，也能让柔和色调保留更多层次感。",
            "In bright daytime rooms, 75–90% delivers rich saturation. In dim or dark rooms, lowering brightness to 25–48% protects your eyes, prevents glass glare, and preserves subtle pastel gradients.",
            "白天明亮環境設 75–90% 色彩最飽滿通透；夜間或關燈暗房建議降至 25–48%，既保護眼睛、避免玻璃側板刺眼反光，也能讓柔和色調保留更多層次感。",
            "明るい日中は 75–90% で色鮮やかに発色。夜間や暗室では 25–48% に下げると目の負担とガラス反射を抑え、淡い階調の美しさも保てます。",
        ),
    },
    ParameterTip {
        key: "scale",
        name_i18n: LocalizedText::new(
            "波纹密度",
            "Wave Density (Scale)",
            "波紋密度",
            "波形スケール",
        ),
        sweet_spot_i18n: LocalizedText::new(
            "< 70% 柔和大渐变 · 100–130% 经典流光 · > 150% 密集霓虹",
            "< 70% Wide Silk · 100–130% Classic Flow · > 150% Dense Neon",
            "< 70% 柔和大漸層 · 100–130% 經典流光 · > 150% 密集霓虹",
            "< 70% 広帯域 · 100–130% 王道フロー · > 150% 高密度ネオン",
        ),
        summary_i18n: LocalizedText::new(
            "控制单个风扇或灯带上同时容纳多少段色彩波浪，决定氛围是舒展还是紧凑",
            "Stretches or compresses how many color waves fit along each fan ring or LED strip",
            "控制單顆風扇或燈條上同時容納多少段色彩波浪，決定氛圍是舒展還是緊湊",
            "1 基のファンやストリップに収まる色波の密度を調整し、伸びやかさと躍動感を切り替えます",
        ),
        detail_i18n: LocalizedText::new(
            "低于 70% 时整片区域呈现宽广柔和的大面积渐变；100–130% 是最百搭的经典双色/三色流光比例；高于 150% 则会压缩出紧凑动感的密集霓虹条纹。",
            "Below 70% produces wide, tranquil ambient washes. 100–130% is the classic sweet spot for balanced dual/tri-color flow. Above 150% packs tight, high-energy neon bands along every ring.",
            "低於 70% 時整片區域呈現寬廣柔和的大面積漸層；100–130% 是最百搭的經典雙色/三色流光比例；高於 150% 則會壓縮出緊湊動感的密集霓虹條紋。",
            "70% 未満で大きく穏やかなグラデーション、100–130% が最も万能な王道フロー比率、150% 超ではエッジの効いた高密度ネオンストライプになります。",
        ),
    },
    ParameterTip {
        key: "zone_phase",
        name_i18n: LocalizedText::new(
            "区域相位差",
            "Zone Phase",
            "區域相位差",
            "ゾーン位相差",
        ),
        sweet_spot_i18n: LocalizedText::new(
            "0% 全机同步 · 18–30% 机箱接力波浪感",
            "0% Lockstep Sync · 18–30% Chassis Relay Wave",
            "0% 全機同步 · 18–30% 機殼接力波浪感",
            "0% 完全同期 · 18–30% 筐体リレーウェーブ",
        ),
        summary_i18n: LocalizedText::new(
            "错开不同灯光区域的动画节拍，让多组风扇与灯带之间产生连贯流动感",
            "Offsets animation timing between zones so color travels smoothly across your whole case",
            "錯開不同燈光區域的動畫節拍，讓多組風扇與燈條之間產生連貫流動感",
            "ゾーン間のアニメーション位相をずらし、筐体全体へ光が受け渡される流れを作ります",
        ),
        detail_i18n: LocalizedText::new(
            "设为 0% 时所有风扇、灯带与主板灯区完全同频变化；调至 18–30% 时，后置风扇与主风扇组依次错峰接力，让整台机箱呈现极具立体感的「流动接力波浪」。",
            "At 0%, every fan, strip, and header animates in lockstep. At 18–30%, rear fans, main fan banks, and strips trigger sequentially—creating a seamless wave sweeping across the entire chassis.",
            "設為 0% 時所有風扇、燈條與主機板燈區完全同頻變化；調至 18–30% 時，後置風扇與主風扇組依序錯峰接力，讓整台機殼呈現極具立體感的「流動接力波浪」。",
            "0% で全ファン・ストリップが完全同時変化。18–30% に設定するとリアファンとメインファン群が順にバトンタッチし、立体的なウェーブ連動が生まれます。",
        ),
    },
    ParameterTip {
        key: "smoothness",
        name_i18n: LocalizedText::new(
            "过渡柔和度",
            "Smoothness",
            "過渡柔和度",
            "なめらかさ",
        ),
        sweet_spot_i18n: LocalizedText::new(
            "75–95% 丝绸柔和 · 20–45% 锐利脉冲",
            "75–95% Silky Blend · 20–45% Crisp Pulse",
            "75–95% 絲綢柔和 · 20–45% 銳利脈衝",
            "75–95% シルク調 · 20–45% シャープパルス",
        ),
        summary_i18n: LocalizedText::new(
            "控制颜色切换与光束边缘的缓动曲线，决定灯光更偏向柔滑氛围还是凌厉张力",
            "Shapes the easing curve between colors and beam edges—from silky washes to crisp pulses",
            "控制顏色切換與光束邊緣的緩動曲線，決定燈光更偏向柔滑氛圍還是凌厲張力",
            "色遷移やビーム輪郭のカーブを制御し、柔らかな雰囲気か鋭いキレかを調整します",
        ),
        detail_i18n: LocalizedText::new(
            "调高至 75–95% 时色彩衔接如丝绸般顺滑自然，适合氛围、办公与观影；调低至 20–45% 时边界收紧锐利、拖尾更干脆，非常适合赛博霓虹脉冲与电竞彗星。",
            "High Smoothness (75–95%) blends shades like silk for ambient, focus, and cinema scenes. Low Smoothness (20–45%) tightens beam edges and contrast for punchy cyberpunk pulses and esports comets.",
            "調高至 75–95% 時色彩銜接如絲綢般順滑自然，適合氛圍、辦公與觀影；調低至 20–45% 時邊界收緊銳利、拖尾更乾脆，非常適合賽博霓虹脈衝與電競彗星。",
            "75–95% では色と色が絹のように溶け合い、アンビエントや映画に最適。20–45% に下げると輪郭が引き締まり、サイバーパルスや彗星がキレよく際立ちます。",
        ),
    },
    ParameterTip {
        key: "gamma_correction",
        name_i18n: LocalizedText::new(
            "Gamma 2.2 感知校正",
            "Perceptual Gamma 2.2",
            "Gamma 2.2 感知校正",
            "ガンマ 2.2 知覚色補正",
        ),
        sweet_spot_i18n: LocalizedText::new(
            "建议常开（仅硬件端生效）",
            "Recommended On (Hardware Output)",
            "建議常開（僅硬體端生效）",
            "常時オン推奨（実機出力のみ）",
        ),
        summary_i18n: LocalizedText::new(
            "校正物理 ARGB 灯珠的线性亮度偏差，让低亮度与暖色精准还原屏幕预览",
            "Corrects physical LED linearity so dim shades and warm hues faithfully match the preview",
            "校正實體 ARGB 燈珠的線性亮度偏差，讓低亮度與暖色精準還原螢幕預覽",
            "物理 ARGB LED の直線的な輝度特性を補正し、低輝度や暖色をプレビュー通りに再現",
        ),
        detail_i18n: LocalizedText::new(
            "物理 WS2812B/ARGB 灯珠默认在低亮度下极易发白、偏色。开启 Gamma 2.2 后，仅在发往硬件的帧上套用人眼感知映射，低亮度依然深邃通透且与屏幕预览高度一致。",
            "Physical WS2812B/ARGB LEDs look washed-out and overly pale at low PWM levels. Gamma 2.2 applies perceptual mapping exclusively to hardware HID frames, keeping dim tones rich and true to screen.",
            "實體 WS2812B/ARGB 燈珠預設在低亮度下極易發白、偏色。開啟 Gamma 2.2 後，僅在發往硬體的影格套用人眼感知映射，低亮度依然深邃通透且與螢幕預覽高度一致。",
            "物理 WS2812B LED は低輝度で白飛び・色ズレしやすい特性があります。ガンマ 2.2 を有効にすると実機 HID 出力のみに知覚補正を適用し、暗めでも深く美しい発色を保ちます。",
        ),
    },
];

// ===========================================================================
// Catalog Lookup & Conversion Helpers
// ===========================================================================

/// Materialize all 86 curated built-in presets for `AppConfig`.
pub fn all_builtin_presets() -> Vec<Preset> {
    PRESET_CATALOG.iter().map(PresetMeta::preset).collect()
}

/// Look up a curated built-in preset's metadata by its stable ID.
pub fn find_preset_meta(id: &str) -> Option<&'static PresetMeta> {
    PRESET_CATALOG.iter().find(|meta| meta.id == id)
}

/// Return all curated presets belonging to a given real-world `PresetScenario`.
pub fn presets_for_scenario(scenario: PresetScenario) -> Vec<&'static PresetMeta> {
    PRESET_CATALOG
        .iter()
        .filter(|meta| meta.scenario == scenario)
        .collect()
}

/// Return all 32 curated GPU-Exclusive presets (`gpu_only == true`).
pub fn gpu_presets() -> Vec<&'static PresetMeta> {
    PRESET_CATALOG.iter().filter(|meta| meta.gpu_only).collect()
}

/// Returns `true` if `id` is one of the 86 curated built-in catalog preset IDs.
pub fn is_builtin_preset_id(id: &str) -> bool {
    BUILTIN_PRESET_IDS.contains(&id)
}

/// Resolve the localized display name for any of the 86 built-in catalog presets,
/// falling back to `fallback` for user-created custom or legacy presets.
pub fn localized_preset_name<'a>(
    lang: ResolvedLang,
    preset_id: &str,
    fallback: &'a str,
) -> &'a str {
    find_preset_meta(preset_id)
        .map(|meta| meta.name(lang))
        .unwrap_or(fallback)
}

/// Look up a one-click `SetupRecipe` by ID.
pub fn find_setup_recipe(id: &str) -> Option<&'static SetupRecipe> {
    SETUP_RECIPES.iter().find(|recipe| recipe.id == id)
}

/// Return all one-click setup recipes matching a given `PresetScenario`.
pub fn recipes_for_scenario(scenario: PresetScenario) -> Vec<&'static SetupRecipe> {
    SETUP_RECIPES
        .iter()
        .filter(|recipe| recipe.scenario == scenario)
        .collect()
}

/// Look up a `ParameterTip` by its stable parameter key (e.g. `"brightness"`, `"zone_phase"`).
pub fn find_parameter_tip(key: &str) -> Option<&'static ParameterTip> {
    PARAMETER_TIPS.iter().find(|tip| tip.key == key)
}

// ===========================================================================
// Unit Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    fn assert_clean_copy(text: &str, context: &str) {
        let trimmed = text.trim();
        assert!(!trimmed.is_empty(), "Empty localized string for {context}");
        assert_eq!(
            text, trimmed,
            "Leading or trailing whitespace found for {context}: {text:?}"
        );
        let upper = trimmed.to_ascii_uppercase();
        assert!(
            !upper.contains("ZERO BLOAT"),
            "Forbidden copy found in {context}: {text}"
        );
        assert!(
            !upper.contains("GAMEPP")
                && !upper.contains("GPP64")
                && !trimmed.contains("游戏加加")
                && !trimmed.contains("遊戲加加"),
            "Forbidden third-party overlay reference found in {context}: {text}"
        );
    }

    fn assert_valid_effect_config(eff: &EffectConfig, context: &str) {
        if eff.mode == EffectMode::Off {
            assert_eq!(
                eff.brightness, 0,
                "Off mode must have brightness 0 in {context}, found {}",
                eff.brightness
            );
        } else {
            assert!(
                (1..=100).contains(&eff.brightness),
                "Invalid brightness {} in {context}",
                eff.brightness
            );
        }
        assert!(
            (1..=100).contains(&eff.speed),
            "Invalid speed {} in {context}",
            eff.speed
        );
        assert!(
            (20..=200).contains(&eff.scale),
            "Invalid scale {} in {context}",
            eff.scale
        );
        assert!(
            eff.zone_phase <= 100,
            "Invalid zone_phase {} in {context}",
            eff.zone_phase
        );
        assert!(
            eff.smoothness <= 100,
            "Invalid smoothness {} in {context}",
            eff.smoothness
        );
        assert!(
            eff.cool_c < eff.hot_c,
            "cool_c ({}) must be < hot_c ({}) in {context}",
            eff.cool_c,
            eff.hot_c
        );
        assert!(
            (20..=200).contains(&eff.audio_sensitivity),
            "Invalid audio_sensitivity {} in {context}",
            eff.audio_sensitivity
        );
    }

    #[test]
    fn catalog_has_86_unique_presets_and_preserves_all_50_original_ids() {
        assert_eq!(PRESET_CATALOG.len(), 86);
        assert_eq!(BUILTIN_PRESET_IDS.len(), 86);
        assert_eq!(LEGACY_V2_PRESET_IDS.len(), 12);

        let mut seen = HashSet::new();
        for (idx, meta) in PRESET_CATALOG.iter().enumerate() {
            assert!(
                seen.insert(meta.id),
                "Duplicate preset ID in PRESET_CATALOG: {}",
                meta.id
            );
            assert_eq!(
                BUILTIN_PRESET_IDS[idx], meta.id,
                "BUILTIN_PRESET_IDS out of sync at index {idx}"
            );
            assert!(is_builtin_preset_id(meta.id));
            assert_eq!(find_preset_meta(meta.id), Some(meta));
        }
        assert!(!is_builtin_preset_id("custom-12345"));
        assert!(find_preset_meta("non-existent-preset").is_none());

        // All 12 original v2 preset IDs are intact at indices 0..12
        for (idx, &legacy_id) in LEGACY_V2_PRESET_IDS.iter().enumerate() {
            assert_eq!(PRESET_CATALOG[idx].id, legacy_id);
            assert!(!PRESET_CATALOG[idx].gpu_only);
            assert!(PRESET_CATALOG[idx].gpu_effect_override.is_none());
        }

        // Preserved v2 designer scenes 13..=20 remain untouched
        let preserved_20_tail: &[(&str, PresetScenario, EffectMode, [&str; 3])] = &[
            (
                "sakura-breeze",
                PresetScenario::Ambient,
                EffectMode::AuroraSilk,
                ["#FFB7C5", "#F472B6", "#3B0764"],
            ),
            (
                "esports-crimson",
                PresetScenario::Gaming,
                EffectMode::Comet,
                ["#FF2E54", "#FF7A00", "#1A050A"],
            ),
            (
                "focus-daylight",
                PresetScenario::WorkFocus,
                EffectMode::Static,
                ["#E6F0FF", "#93C5FD", "#1E293B"],
            ),
            (
                "matrix-terminal",
                PresetScenario::Gaming,
                EffectMode::Starlight,
                ["#22C55E", "#10B981", "#022C22"],
            ),
            (
                "deep-cinema",
                PresetScenario::Cinema,
                EffectMode::Breathing,
                ["#6366F1", "#312E81", "#070914"],
            ),
            (
                "electric-blue",
                PresetScenario::Gaming,
                EffectMode::NeonPulse,
                ["#38BDF8", "#2563EB", "#0B1120"],
            ),
            (
                "golden-hour",
                PresetScenario::Cinema,
                EffectMode::GradientFlow,
                ["#FDE68A", "#F97316", "#7C2D12"],
            ),
            (
                "prism-studio",
                PresetScenario::Ambient,
                EffectMode::RainbowWave,
                ["#00E5FF", "#A855F7", "#EC4899"],
            ),
        ];

        for (offset, &(id, scenario, mode, hexes)) in preserved_20_tail.iter().enumerate() {
            let meta = &PRESET_CATALOG[12 + offset];
            assert_eq!(meta.id, id);
            assert_eq!(meta.scenario, scenario, "Scenario mismatch for {id}");
            assert_eq!(meta.mode, mode, "EffectMode mismatch for {id}");
            assert_eq!(
                [meta.primary_hex, meta.secondary_hex, meta.tertiary_hex],
                hexes,
                "Hex palette mismatch for {id}"
            );
            assert!(!meta.gpu_only);
            assert!(meta.gpu_effect_override.is_none());
        }

        // Key signature parameter checks on preserved presets
        assert_eq!(find_preset_meta("focus-daylight").unwrap().brightness, 42);
        assert_eq!(find_preset_meta("deep-cinema").unwrap().brightness, 24);
        let prism = find_preset_meta("prism-studio").unwrap();
        assert_eq!(prism.brightness, 78);
        assert_eq!(prism.speed, 34);

        // 6 new whole-rig & dual-zone presets (`PRESET_CATALOG[20..26]`)
        let cyber = find_preset_meta("cyber-ice-fire").unwrap();
        assert_eq!(cyber.scenario, PresetScenario::Gaming);
        assert!(!cyber.gpu_only);
        assert_eq!(cyber.mode, EffectMode::AuroraSilk);
        let cyber_gpu = cyber.gpu_effect_override.expect("cyber-ice-fire dual-zone GPU override");
        assert_eq!(cyber_gpu.mode, EffectMode::CyberFire);
        assert_eq!(cyber_gpu.primary.to_hex(), "#FFE066");
        assert_eq!(cyber_gpu.secondary.to_hex(), "#FF4D00");
        assert_eq!(cyber_gpu.tertiary.to_hex(), "#3B0712");

        let stealth = find_preset_meta("stealth-gpu-accent").unwrap();
        assert_eq!(stealth.scenario, PresetScenario::Minimal);
        assert!(!stealth.gpu_only);
        assert_eq!(stealth.mode, EffectMode::Breathing);
        assert_eq!(stealth.brightness, 22);
        let stealth_gpu = stealth
            .gpu_effect_override
            .expect("stealth-gpu-accent dual-zone GPU override");
        assert_eq!(stealth_gpu.mode, EffectMode::AuroraSilk);
        assert_eq!(stealth_gpu.brightness, 88);
        assert_eq!(stealth_gpu.primary.to_hex(), "#E0F7FF");
        assert_eq!(stealth_gpu.secondary.to_hex(), "#00E5FF");
        assert_eq!(stealth_gpu.tertiary.to_hex(), "#1E3A8A");

        let hybrid = find_preset_meta("aurora-thermal-hybrid").unwrap();
        assert_eq!(hybrid.scenario, PresetScenario::Reactive);
        assert!(!hybrid.gpu_only);
        assert_eq!(hybrid.mode, EffectMode::AuroraSilk);
        let hybrid_gpu = hybrid
            .gpu_effect_override
            .expect("aurora-thermal-hybrid dual-zone GPU override");
        assert_eq!(hybrid_gpu.mode, EffectMode::TemperatureSync);
        assert_eq!(hybrid_gpu.temp_source, TempSource::Gpu);
        assert_eq!(hybrid_gpu.cool_c, 38);
        assert_eq!(hybrid_gpu.hot_c, 82);

        let cotton = find_preset_meta("cotton-candy-cloud").unwrap();
        assert_eq!(cotton.scenario, PresetScenario::Ambient);
        assert_eq!(cotton.mode, EffectMode::PlasmaFlow);
        assert_eq!(
            [cotton.primary_hex, cotton.secondary_hex, cotton.tertiary_hex],
            ["#A5F3FC", "#C4B5FD", "#FBCFE8"]
        );

        let velvet = find_preset_meta("crimson-velvet-cinema").unwrap();
        assert_eq!(velvet.scenario, PresetScenario::Cinema);
        assert_eq!(velvet.mode, EffectMode::Breathing);
        assert_eq!(velvet.brightness, 28);
        assert_eq!(
            [velvet.primary_hex, velvet.secondary_hex, velvet.tertiary_hex],
            ["#E11D48", "#881337", "#1C040B"]
        );

        let reef = find_preset_meta("bioluminescent-reef").unwrap();
        assert_eq!(reef.scenario, PresetScenario::Ambient);
        assert_eq!(reef.mode, EffectMode::GradientFlow);
        assert_eq!(
            [reef.primary_hex, reef.secondary_hex, reef.tertiary_hex],
            ["#2DD4BF", "#8B5CF6", "#FB7185"]
        );

        // Spot-check newly appended v3 community classics, GPU exclusives, and dual-zone presets (`50..86`)
        let pacifica = find_preset_meta("wled-pacifica").unwrap();
        assert_eq!(pacifica.mode, EffectMode::PlasmaFlow);
        assert!(!pacifica.gpu_only);
        assert!(pacifica.gpu_effect_override.is_none());

        let synthwave = find_preset_meta("signal-synthwave-84").unwrap();
        assert_eq!(synthwave.mode, EffectMode::GradientFlow);
        assert_eq!(synthwave.primary_hex, "#FF2A85");

        let studio3200 = find_preset_meta("desk-warm-studio").unwrap();
        assert_eq!(studio3200.mode, EffectMode::Static);
        assert_eq!(studio3200.primary_hex, "#FFD9A0");

        let gpu_white = find_preset_meta("gpu-glacier-white").unwrap();
        assert!(gpu_white.gpu_only);
        assert_eq!(gpu_white.mode, EffectMode::Static);

        let gpu_beat = find_preset_meta("gpu-audio-beat").unwrap();
        assert!(gpu_beat.gpu_only);
        assert_eq!(gpu_beat.mode, EffectMode::AudioReactive);

        for dual_id in [
            "dual-ice-and-fire",
            "dual-mint-violet",
            "dual-sakura-sky",
            "dual-stealth-emerald",
            "dual-sunset-cyber",
            "dual-white-gold",
        ] {
            let meta = find_preset_meta(dual_id).unwrap();
            assert!(!meta.gpu_only, "{dual_id} must not be gpu_only");
            assert!(
                meta.gpu_effect_override.is_some(),
                "{dual_id} must define a dual-zone gpu_effect_override"
            );
        }

        // Materialized `Vec<Preset>` matches catalog count and dual-zone / gpu_only rules
        let materialized = all_builtin_presets();
        assert_eq!(materialized.len(), 86);
        for (preset, meta) in materialized.iter().zip(PRESET_CATALOG.iter()) {
            assert_eq!(preset.id, meta.id);
            assert_eq!(preset.name, meta.name(ResolvedLang::EnUs));
            assert_eq!(
                preset.sync_all,
                !meta.gpu_only && meta.gpu_effect_override.is_none(),
                "sync_all mismatch for {}",
                meta.id
            );
            assert_eq!(preset.gpu_only, meta.gpu_only);
            assert_eq!(preset.gpu_effect, meta.gpu_effect_config());
            assert_eq!(preset.global_effect, meta.effect_config());
            assert!(preset.zone_effects.is_empty());
            assert!(preset.channel_effects.is_empty());
        }
    }

    #[test]
    fn gpu_exclusives_and_quick_gpu_strip_are_complete_and_tuned() {
        let gpus = gpu_presets();
        assert_eq!(gpus.len(), 32);
        assert_eq!(presets_for_scenario(PresetScenario::Gpu), gpus);

        for meta in &gpus {
            assert!(meta.gpu_only, "GPU preset {} must set gpu_only=true", meta.id);
            assert_eq!(meta.scenario, PresetScenario::Gpu);
            assert!(meta.gpu_effect_override.is_none());
            assert!(
                meta.vibe_tags.contains(&"GPU"),
                "GPU preset {} must include \"GPU\" vibe tag",
                meta.id
            );
            let p = meta.preset();
            assert!(!p.sync_all);
            assert!(p.gpu_only);
            assert!(p.gpu_effect.is_none());
        }

        // Quick GPU strip
        assert_eq!(QUICK_GPU_PRESET_IDS.len(), 8);
        let mut quick_seen = HashSet::new();
        for &id in QUICK_GPU_PRESET_IDS {
            assert!(quick_seen.insert(id), "Duplicate quick GPU preset ID: {id}");
            let meta = find_preset_meta(id)
                .unwrap_or_else(|| panic!("Quick GPU preset {id} missing from catalog"));
            assert!(meta.gpu_only, "Quick GPU preset {id} must be gpu_only");
            assert_eq!(meta.scenario, PresetScenario::Gpu);
        }

        // Targeted checks on flagship GPU presets
        let emerald = find_preset_meta("gpu-geforce-emerald").unwrap();
        assert_eq!(emerald.mode, EffectMode::Breathing);
        assert_eq!(emerald.brightness, 82);
        assert_eq!(emerald.speed, 24);
        assert_eq!(emerald.smoothness, 88);

        let sentinel = find_preset_meta("gpu-thermal-sentinel").unwrap();
        assert_eq!(sentinel.mode, EffectMode::TemperatureSync);
        assert_eq!(sentinel.temp_source, TempSource::Gpu);
        assert_eq!(sentinel.cool_c, 38);
        assert_eq!(sentinel.hot_c, 80);

        let load_meter = find_preset_meta("gpu-lava-load-meter").unwrap();
        assert_eq!(load_meter.mode, EffectMode::TemperatureSync);
        assert_eq!(load_meter.temp_source, TempSource::CpuLoad);
        assert_eq!(load_meter.cool_c, 30);
        assert_eq!(load_meter.hot_c, 90);

        let bass = find_preset_meta("gpu-bass-reactor").unwrap();
        assert_eq!(bass.mode, EffectMode::AudioReactive);
        assert_eq!(bass.audio_sensitivity, 115);

        let blackout = find_preset_meta("gpu-stealth-off").unwrap();
        assert_eq!(blackout.mode, EffectMode::Off);
        assert_eq!(blackout.brightness, 0);
        assert!(blackout.gpu_only);
    }

    #[test]
    fn all_86_presets_have_valid_hex_palettes_params_and_4_language_copy() {
        const CANONICAL_VIBES: &[&str] = &[
            "Cyberpunk",
            "Nordic",
            "Cozy Desk",
            "Vaporwave",
            "Stealth",
            "Nature",
            "Reactive",
            "Minimal",
            "GPU",
        ];

        for meta in PRESET_CATALOG {
            // Hex <-> Rgb round-trip verification
            assert_eq!(
                Rgb::from_hex(meta.primary_hex),
                Some(meta.primary),
                "Primary hex mismatch for {}",
                meta.id
            );
            assert_eq!(
                Rgb::from_hex(meta.secondary_hex),
                Some(meta.secondary),
                "Secondary hex mismatch for {}",
                meta.id
            );
            assert_eq!(
                Rgb::from_hex(meta.tertiary_hex),
                Some(meta.tertiary),
                "Tertiary hex mismatch for {}",
                meta.id
            );
            assert_eq!(meta.primary.to_hex(), meta.primary_hex);
            assert_eq!(meta.secondary.to_hex(), meta.secondary_hex);
            assert_eq!(meta.tertiary.to_hex(), meta.tertiary_hex);
            assert_eq!(
                meta.palette(),
                [meta.primary, meta.secondary, meta.tertiary]
            );

            // EffectConfig bounds (global + optional GPU override)
            let eff = meta.effect_config();
            assert_valid_effect_config(&eff, meta.id);
            if let Some(gpu_eff) = meta.gpu_effect_config() {
                assert_valid_effect_config(&gpu_eff, &format!("{}.gpu_effect_override", meta.id));
            }

            // Vibe tags non-empty and canonical
            assert!(
                !meta.vibe_tags.is_empty(),
                "Preset {} must have at least one vibe tag",
                meta.id
            );
            for &tag in meta.vibe_tags {
                assert!(
                    CANONICAL_VIBES.contains(&tag),
                    "Non-canonical vibe tag {tag:?} on preset {}",
                    meta.id
                );
            }

            // All 4 languages verified
            for &lang in ResolvedLang::ALL {
                let ctx = format!("preset({}, {lang:?})", meta.id);
                assert_clean_copy(meta.name(lang), &format!("{ctx}.name"));
                assert_clean_copy(
                    meta.recommended_for(lang),
                    &format!("{ctx}.recommended_for"),
                );
                assert_clean_copy(meta.tuning_tip(lang), &format!("{ctx}.tuning_tip"));
                assert_eq!(
                    localized_preset_name(lang, meta.id, "__FALLBACK__"),
                    meta.name(lang)
                );
                assert_eq!(
                    localized_preset_name(lang, "custom-user-1", "My Rig"),
                    "My Rig"
                );
            }
        }
    }

    #[test]
    fn all_7_preset_scenarios_cover_all_86_presets_and_localize_in_4_languages() {
        assert_eq!(PresetScenario::ALL.len(), 7);
        assert_eq!(PresetScenario::ALL[0], PresetScenario::Gpu);
        assert_eq!(presets_for_scenario(PresetScenario::Gpu).len(), 32);

        let mut total_covered = 0usize;
        for &scenario in PresetScenario::ALL {
            assert_eq!(PresetScenario::from_id(scenario.id()), Some(scenario));
            let items = presets_for_scenario(scenario);
            assert!(
                items.len() >= 2,
                "Scenario {scenario:?} should contain at least 2 presets, found {}",
                items.len()
            );
            total_covered += items.len();

            for &lang in ResolvedLang::ALL {
                let ctx = format!("scenario({scenario:?}, {lang:?})");
                assert_clean_copy(scenario.label(lang), &format!("{ctx}.label"));
                assert_clean_copy(scenario.description(lang), &format!("{ctx}.description"));
            }
        }
        assert_eq!(total_covered, PRESET_CATALOG.len());

        // GPU scenario aliases (case-insensitive)
        for alias in ["gpu", "GPU", "graphics", "RTX", "gpu-only", "GPU_ONLY"] {
            assert_eq!(
                PresetScenario::from_id(alias),
                Some(PresetScenario::Gpu),
                "Failed to parse GPU alias {alias:?}"
            );
        }
        assert_eq!(PresetScenario::from_id("work_focus"), Some(PresetScenario::WorkFocus));
        assert_eq!(PresetScenario::from_id("unknown-scenario"), None);
    }

    #[test]
    fn existing_config_builtins_remain_consistent_with_catalog() {
        for existing in crate::engine::config::builtin_presets() {
            if let Some(meta) = find_preset_meta(&existing.id) {
                assert_eq!(
                    existing.global_effect,
                    meta.effect_config(),
                    "Catalog diverged from config::builtin_presets() for {}",
                    existing.id
                );
                assert_eq!(
                    existing.gpu_only, meta.gpu_only,
                    "gpu_only diverged for {}",
                    existing.id
                );
                assert_eq!(
                    existing.gpu_effect,
                    meta.gpu_effect_config(),
                    "gpu_effect diverged for {}",
                    existing.id
                );
                let expected_tags: Vec<String> =
                    meta.vibe_tags.iter().map(|t| (*t).to_string()).collect();
                assert_eq!(
                    existing.vibe_tags, expected_tags,
                    "Vibe tags diverged for {}",
                    existing.id
                );
            }
        }
    }

    #[test]
    fn all_8_setup_recipes_are_valid_localized_and_link_to_presets() {
        assert_eq!(SETUP_RECIPES.len(), 8);

        let mut seen_ids = HashSet::new();
        for recipe in SETUP_RECIPES {
            assert!(
                seen_ids.insert(recipe.id),
                "Duplicate setup recipe ID: {}",
                recipe.id
            );
            assert_eq!(find_setup_recipe(recipe.id), Some(recipe));

            let linked = recipe.linked_preset().unwrap_or_else(|| {
                panic!(
                    "Setup recipe {} references unknown preset_id {}",
                    recipe.id, recipe.preset_id
                )
            });
            assert_eq!(linked.id, recipe.preset_id);

            let eff = recipe.effect_config();
            assert_valid_effect_config(&eff, recipe.id);
            assert_eq!(
                [eff.primary, eff.secondary, eff.tertiary],
                recipe.preview_colors
            );

            if let Some(gpu_eff) = recipe.gpu_effect_config() {
                assert_valid_effect_config(&gpu_eff, &format!("{}.gpu_effect_override", recipe.id));
            }

            for &lang in ResolvedLang::ALL {
                let ctx = format!("recipe({}, {lang:?})", recipe.id);
                assert_clean_copy(recipe.title(lang), &format!("{ctx}.title"));
                assert_clean_copy(recipe.badge(lang), &format!("{ctx}.badge"));
                assert_clean_copy(recipe.why_it_works(lang), &format!("{ctx}.why_it_works"));
                assert_clean_copy(
                    recipe.recommended_params_summary(lang),
                    &format!("{ctx}.recommended_params_summary"),
                );
            }
        }

        // Targeted checks on 6 preserved classic recipes
        let night = find_setup_recipe("night-eye-care").unwrap();
        assert!((35..=45).contains(&night.brightness));
        assert!(night.recommend_gamma);
        assert!(night.gpu_effect_override.is_none());

        let esports = find_setup_recipe("esports-relay").unwrap();
        assert!((80..=90).contains(&esports.brightness));
        assert_eq!(esports.zone_phase, 0);
        assert!(esports.gpu_effect_override.is_none());

        let cinema = find_setup_recipe("cinema-zero-glare").unwrap();
        assert!((20..=28).contains(&cinema.brightness));
        assert!(cinema.smoothness >= 90);
        assert!(cinema.gpu_effect_override.is_none());

        let minimal = find_setup_recipe("studio-minimal-silk").unwrap();
        assert!((30..=50).contains(&minimal.brightness));
        assert!((24..=30).contains(&minimal.speed));
        assert_eq!(minimal.mode, EffectMode::AuroraSilk);
        assert!(minimal.gpu_effect_override.is_none());

        let thermal = find_setup_recipe("gpu-thermal-radar").unwrap();
        assert_eq!(thermal.mode, EffectMode::TemperatureSync);
        assert_eq!(thermal.cool_c, 38);
        assert_eq!(thermal.hot_c, 82);
        assert!(thermal.gpu_effect_override.is_none());

        let audio = find_setup_recipe("audio-beat-desk").unwrap();
        assert_eq!(audio.mode, EffectMode::AudioReactive);
        assert_eq!(audio.audio_sensitivity, 110);
        assert!(audio.gpu_effect_override.is_none());

        // Targeted checks on 2 new GPU-pairing recipes
        let hero = find_setup_recipe("gpu-hero-contrast").unwrap();
        assert_eq!(hero.scenario, PresetScenario::Gpu);
        assert_eq!(hero.preset_id, "stealth-gpu-accent");
        assert_eq!(hero.mode, EffectMode::Breathing);
        assert_eq!(hero.brightness, 22);
        let hero_gpu = hero
            .gpu_effect_override
            .expect("gpu-hero-contrast must include GPU override");
        assert_eq!(hero_gpu.mode, EffectMode::AuroraSilk);
        assert_eq!(hero_gpu.brightness, 88);

        let hybrid = find_setup_recipe("gpu-thermal-hybrid").unwrap();
        assert_eq!(hybrid.scenario, PresetScenario::Gpu);
        assert_eq!(hybrid.preset_id, "aurora-thermal-hybrid");
        assert_eq!(hybrid.mode, EffectMode::AuroraSilk);
        let hybrid_gpu = hybrid
            .gpu_effect_override
            .expect("gpu-thermal-hybrid must include GPU override");
        assert_eq!(hybrid_gpu.mode, EffectMode::TemperatureSync);
        assert_eq!(hybrid_gpu.temp_source, TempSource::Gpu);
        assert_eq!(hybrid_gpu.cool_c, 38);
        assert_eq!(hybrid_gpu.hot_c, 82);

        assert_eq!(recipes_for_scenario(PresetScenario::Reactive).len(), 2);
        assert_eq!(recipes_for_scenario(PresetScenario::Gpu).len(), 2);
        assert!(find_setup_recipe("missing-recipe").is_none());
    }

    #[test]
    fn all_5_parameter_tips_are_unique_and_localized_in_4_languages() {
        assert_eq!(PARAMETER_TIPS.len(), 5);

        let expected_keys = [
            "brightness",
            "scale",
            "zone_phase",
            "smoothness",
            "gamma_correction",
        ];

        let mut seen = HashSet::new();
        for (idx, tip) in PARAMETER_TIPS.iter().enumerate() {
            assert!(seen.insert(tip.key), "Duplicate ParameterTip key: {}", tip.key);
            assert_eq!(tip.key, expected_keys[idx]);
            assert_eq!(find_parameter_tip(tip.key), Some(tip));

            for &lang in ResolvedLang::ALL {
                let ctx = format!("tip({}, {lang:?})", tip.key);
                assert_clean_copy(tip.name(lang), &format!("{ctx}.name"));
                assert_clean_copy(tip.sweet_spot(lang), &format!("{ctx}.sweet_spot"));
                assert_clean_copy(tip.summary(lang), &format!("{ctx}.summary"));
                assert_clean_copy(tip.detail(lang), &format!("{ctx}.detail"));
            }
        }
        assert!(find_parameter_tip("non-existent-tip").is_none());
    }

    #[test]
    fn all_pulsing_presets_and_recipes_default_to_zero_zone_phase() {
        fn is_pulsing(mode: EffectMode) -> bool {
            matches!(
                mode,
                EffectMode::Breathing
                    | EffectMode::NeonPulse
                    | EffectMode::Comet
                    | EffectMode::Starlight
                    | EffectMode::AudioReactive
            )
        }

        let mut pulsing_preset_count = 0usize;
        for meta in PRESET_CATALOG {
            let main_pulsing = is_pulsing(meta.mode);
            let gpu_pulsing = meta
                .gpu_effect_override
                .map(|g| is_pulsing(g.mode))
                .unwrap_or(false);

            if main_pulsing {
                pulsing_preset_count += 1;
                assert_eq!(
                    meta.zone_phase, 0,
                    "Pulsing preset '{}' ({:?}) must default to zone_phase == 0, found {}",
                    meta.id, meta.mode, meta.zone_phase
                );
            }
            if let Some(gpu) = meta.gpu_effect_override {
                if gpu_pulsing {
                    assert_eq!(
                        gpu.zone_phase, 0,
                        "Pulsing gpu_effect on preset '{}' ({:?}) must default to zone_phase == 0, found {}",
                        meta.id, gpu.mode, gpu.zone_phase
                    );
                }
                if main_pulsing || gpu_pulsing {
                    assert_eq!(
                        meta.zone_phase, 0,
                        "Dual-zone pulsing preset '{}' fan zone_phase must be 0, found {}",
                        meta.id, meta.zone_phase
                    );
                    assert_eq!(
                        gpu.zone_phase, 0,
                        "Dual-zone pulsing preset '{}' GPU zone_phase must be 0, found {}",
                        meta.id, gpu.zone_phase
                    );
                    assert_eq!(
                        meta.speed, gpu.speed,
                        "Dual-zone pulsing preset '{}' must match fan speed ({}) and GPU speed ({})",
                        meta.id, meta.speed, gpu.speed
                    );
                }
            }
        }
        assert!(
            pulsing_preset_count >= 30,
            "Expected at least 30 pulsing built-in presets, found {pulsing_preset_count}"
        );

        for recipe in SETUP_RECIPES {
            let main_pulsing = is_pulsing(recipe.mode);
            let gpu_pulsing = recipe
                .gpu_effect_override
                .map(|g| is_pulsing(g.mode))
                .unwrap_or(false);

            if main_pulsing {
                assert_eq!(
                    recipe.zone_phase, 0,
                    "Pulsing recipe '{}' ({:?}) must default to zone_phase == 0, found {}",
                    recipe.id, recipe.mode, recipe.zone_phase
                );
            }
            if let Some(gpu) = recipe.gpu_effect_override {
                if main_pulsing || gpu_pulsing {
                    assert_eq!(
                        recipe.zone_phase, 0,
                        "Dual-zone pulsing recipe '{}' fan zone_phase must be 0",
                        recipe.id
                    );
                    assert_eq!(
                        gpu.zone_phase, 0,
                        "Dual-zone pulsing recipe '{}' GPU zone_phase must be 0",
                        recipe.id
                    );
                    assert_eq!(
                        recipe.speed, gpu.speed,
                        "Dual-zone pulsing recipe '{}' must match fan speed ({}) and GPU speed ({})",
                        recipe.id, recipe.speed, gpu.speed
                    );
                }
            }
        }
    }
}
