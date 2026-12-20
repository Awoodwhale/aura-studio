//! Curated Presets Catalog (20 commercial-grade designer scenes) & Interactive Lighting
//! Configuration Guide (6 one-click setup recipes + 5 jargon-free parameter tips) for
//! Aura Studio v2.
//!
//! All 12 original v2 preset IDs are preserved with identical palettes and motion defaults
//! so existing `config.json` files stay 100% compatible, while 8 new real-world scenes expand
//! coverage across Gaming, Work & Focus, Cinema, Ambient, Minimal, and Reactive workflows.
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
    Gaming,
    WorkFocus,
    Cinema,
    Ambient,
    Minimal,
    Reactive,
}

impl PresetScenario {
    pub const ALL: &'static [PresetScenario] = &[
        PresetScenario::Gaming,
        PresetScenario::WorkFocus,
        PresetScenario::Cinema,
        PresetScenario::Ambient,
        PresetScenario::Minimal,
        PresetScenario::Reactive,
    ];

    pub const fn id(self) -> &'static str {
        match self {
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
        if s.eq_ignore_ascii_case("gaming") {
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

    /// Materialize this catalog entry as a persistent `Preset` compatible with `AppConfig`.
    pub fn preset(&self) -> Preset {
        Preset {
            id: self.id.to_string(),
            name: self.name(ResolvedLang::EnUs).to_string(),
            vibe_tags: self.vibe_tags.iter().map(|t| (*t).to_string()).collect(),
            sync_all: true,
            global_effect: self.effect_config(),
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

/// All 20 built-in curated preset IDs in canonical display order.
pub const BUILTIN_PRESET_IDS: &[&str] = &[
    // 12 preserved v2 built-in presets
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
    // 8 new commercial-grade designer scenes
    "sakura-breeze",
    "esports-crimson",
    "focus-daylight",
    "matrix-terminal",
    "deep-cinema",
    "electric-blue",
    "golden-hour",
    "prism-studio",
];

/// All 20 curated designer presets for Aura Studio v2.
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
            "区域相位差调至 22–28% 可在多组风扇间形成酷炫接力对撞，柔和度越低光束越锐利",
            "Set Zone Phase to 22–28% for cross-chassis relay beams; lower Smoothness for sharper pulses",
            "區域相位差調至 22–28% 可在多組風扇間形成酷炫接力對撞，柔和度越低光束越銳利",
            "ゾーン位相差を 22–28% にすると筐体全体でリレー衝突感が増し、なめらかさを下げると鋭くなります",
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
        zone_phase: 25,
        smoothness: 55,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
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
        zone_phase: 10,
        smoothness: 95,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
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
            "相位差 30% 可让彗星在不同风扇间错峰追逐；想拉长拖尾可将柔和度提升至 65–75%",
            "30% Zone Phase staggers comets across zones; raise Smoothness to 65–75% for longer tails",
            "相位差 30% 可讓彗星在不同風扇間錯峰追逐；想拉長拖尾可將柔和度提升至 65–75%",
            "位相差 30% でファン間を駆け巡る立体感に。尾を長くしたい時はなめらかさ 65–75% がおすすめ",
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
        zone_phase: 30,
        smoothness: 50,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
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
        zone_phase: 15,
        smoothness: 75,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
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
        zone_phase: 12,
        smoothness: 65,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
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
            "将区域相位差保持在 24–30% 让赤焰在前后风扇间高速接力；想更激进可把速度提至 70%",
            "Keep Zone Phase at 24–30% for aggressive chassis relays; push Speed to 70% for peak intensity",
            "將區域相位差保持在 24–30% 讓赤焰在前後風扇間高速接力；想更激進可把速度提至 70%",
            "位相差 24–30% で筐体前後のリレー疾走感が際立ちます。さらに攻めるなら速度 70% へ",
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
        zone_phase: 26,
        smoothness: 42,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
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
        zone_phase: 22,
        smoothness: 48,
        reverse: true,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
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
        zone_phase: 12,
        smoothness: 92,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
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
            "搭配 24% 区域相位差让电弧从前排风扇一路涌向后排；柔和度降至 35% 脉冲更凌厉",
            "24% Zone Phase sweeps arcs across fan banks; drop Smoothness to 35% for razor-tight beams",
            "搭配 24% 區域相位差讓電弧從前排風扇一路湧向後排；柔和度降至 35% 脈衝更凌厲",
            "位相差 24% でファン群を駆け抜ける電撃演出に。なめらかさ 35% でさらに鋭く引き締まります",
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
        zone_phase: 24,
        smoothness: 48,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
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
    },
];

// ===========================================================================
// Interactive Lighting Configuration Guide: 6 One-Click Setup Recipes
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

    /// Look up the companion preset metadata referenced by `self.preset_id`.
    pub fn linked_preset(&self) -> Option<&'static PresetMeta> {
        find_preset_meta(self.preset_id)
    }
}

/// 6 practical scenario-based one-click setup recipes for the Interactive Lighting Guide.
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
            "高对比 · 相位接力",
            "High Contrast · Relay",
            "高對比 · 相位接力",
            "高コントラスト · リレー",
        ),
        why_it_works_i18n: LocalizedText::new(
            "80–90% 亮度的高对比青粉/赤焰双色脉冲可穿透深色熏黑钢化玻璃；关键在于把「区域相位差」设为 25%，让多组风扇与灯带之间产生由前到后的流动接力波浪感。",
            "80–90% high-contrast cyan/magenta or crimson pulses punch cleanly through tinted tempered glass. Setting Zone Phase to 25% staggers each fan group so energy sweeps across the chassis like a relay wave.",
            "80–90% 亮度的高對比青粉/赤焰雙色脈衝可穿透深色燻黑強化玻璃；關鍵在於把「區域相位差」設為 25%，讓多組風扇與燈條之間產生由前到後的流動接力波浪感。",
            "輝度 80–90% の高コントラストなシアン×マゼンタがスモークガラス越しに鮮烈に映えます。ゾーン位相差を 25% にすることで各ファン群が連動する波紋リレーを生み出します。",
        ),
        recommended_params_summary_i18n: LocalizedText::new(
            "霓虹脉冲 · 亮度 80–90%（一键 88%）· 相位差 25% · 柔和度 55%",
            "Neon Pulse · Brightness 80–90% (88%) · Zone Phase 25% · Smoothness 55%",
            "霓虹脈衝 · 亮度 80–90%（一鍵 88%）· 相位差 25% · 柔和度 55%",
            "ネオンパルス · 輝度 80–90%（適用値 88%）· 位相差 25% · なめらかさ 55%",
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
        zone_phase: 25,
        smoothness: 55,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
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
        zone_phase: 12,
        smoothness: 92,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 100,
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
        zone_phase: 12,
        smoothness: 65,
        reverse: false,
        temp_source: TempSource::Gpu,
        cool_c: 38,
        hot_c: 82,
        audio_sensitivity: 110,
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

/// Materialize all 20 curated built-in presets for `AppConfig`.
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

/// Returns `true` if `id` is one of the 20 curated built-in catalog preset IDs.
pub fn is_builtin_preset_id(id: &str) -> bool {
    BUILTIN_PRESET_IDS.contains(&id)
}

/// Resolve the localized display name for any of the 20 built-in catalog presets,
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
        assert!(
            (1..=100).contains(&eff.brightness),
            "Invalid brightness {} in {context}",
            eff.brightness
        );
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
    fn catalog_has_20_unique_presets_and_preserves_all_12_legacy_v2_ids() {
        assert_eq!(PRESET_CATALOG.len(), 20);
        assert_eq!(BUILTIN_PRESET_IDS.len(), 20);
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

        // All 12 original v2 preset IDs are intact
        for &legacy_id in LEGACY_V2_PRESET_IDS {
            assert!(
                find_preset_meta(legacy_id).is_some(),
                "Missing preserved v2 preset ID: {legacy_id}"
            );
        }

        // All 8 new curated presets exist with exact requested modes, scenarios, palettes & key tuning
        let expected_new: &[(&str, PresetScenario, EffectMode, [&str; 3])] = &[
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

        for &(id, scenario, mode, hexes) in expected_new {
            let meta = find_preset_meta(id)
                .unwrap_or_else(|| panic!("Missing new curated preset: {id}"));
            assert_eq!(meta.scenario, scenario, "Scenario mismatch for {id}");
            assert_eq!(meta.mode, mode, "EffectMode mismatch for {id}");
            assert_eq!(
                [meta.primary_hex, meta.secondary_hex, meta.tertiary_hex],
                hexes,
                "Hex palette mismatch for {id}"
            );
        }

        // Key signature parameter checks
        assert_eq!(find_preset_meta("focus-daylight").unwrap().brightness, 42);
        assert_eq!(find_preset_meta("deep-cinema").unwrap().brightness, 24);
        let prism = find_preset_meta("prism-studio").unwrap();
        assert_eq!(prism.brightness, 78);
        assert_eq!(prism.speed, 34);

        // Materialized `Vec<Preset>` matches catalog count and structure
        let materialized = all_builtin_presets();
        assert_eq!(materialized.len(), 20);
        for (preset, meta) in materialized.iter().zip(PRESET_CATALOG.iter()) {
            assert_eq!(preset.id, meta.id);
            assert_eq!(preset.name, meta.name(ResolvedLang::EnUs));
            assert!(preset.sync_all);
            assert_eq!(preset.global_effect, meta.effect_config());
            assert!(preset.zone_effects.is_empty());
            assert!(preset.channel_effects.is_empty());
        }
    }

    #[test]
    fn all_20_presets_have_valid_hex_palettes_params_and_4_language_copy() {
        const CANONICAL_VIBES: &[&str] = &[
            "Cyberpunk",
            "Nordic",
            "Cozy Desk",
            "Vaporwave",
            "Stealth",
            "Nature",
            "Reactive",
            "Minimal",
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

            // EffectConfig bounds
            let eff = meta.effect_config();
            assert_valid_effect_config(&eff, meta.id);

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
    fn preset_scenarios_cover_all_20_presets_and_localize_in_4_languages() {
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
    fn all_6_setup_recipes_are_valid_localized_and_link_to_presets() {
        assert_eq!(SETUP_RECIPES.len(), 6);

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

        // Targeted checks on key recipe parameters
        let night = find_setup_recipe("night-eye-care").unwrap();
        assert!((35..=45).contains(&night.brightness));
        assert!(night.recommend_gamma);

        let esports = find_setup_recipe("esports-relay").unwrap();
        assert!((80..=90).contains(&esports.brightness));
        assert_eq!(esports.zone_phase, 25);

        let cinema = find_setup_recipe("cinema-zero-glare").unwrap();
        assert!((20..=28).contains(&cinema.brightness));
        assert!(cinema.smoothness >= 90);

        let minimal = find_setup_recipe("studio-minimal-silk").unwrap();
        assert!((30..=50).contains(&minimal.brightness));
        assert!((24..=30).contains(&minimal.speed));
        assert_eq!(minimal.mode, EffectMode::AuroraSilk);

        let thermal = find_setup_recipe("gpu-thermal-radar").unwrap();
        assert_eq!(thermal.mode, EffectMode::TemperatureSync);
        assert_eq!(thermal.cool_c, 38);
        assert_eq!(thermal.hot_c, 82);

        let audio = find_setup_recipe("audio-beat-desk").unwrap();
        assert_eq!(audio.mode, EffectMode::AudioReactive);
        assert_eq!(audio.audio_sensitivity, 110);

        assert_eq!(recipes_for_scenario(PresetScenario::Reactive).len(), 2);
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
}
