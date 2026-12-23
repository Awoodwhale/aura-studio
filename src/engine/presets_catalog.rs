//! Curated preset catalog (128 built-in scenes: 78 whole-rig, case-fan & dual-zone showcase
//! scenes and 50 GPU-exclusive RTX lightbar scenes) and interactive lighting guide (8 setup
//! recipes + 5 parameter tips).
//!
//! All 86 prior built-in preset IDs (including the 12 legacy v2 IDs) are preserved in exact
//! order with identical palettes and motion defaults so existing `config.json` files stay
//! 100% compatible. All user-facing copy is localized in `zh-CN`, `en-US`, `zh-TW`, and `ja-JP`.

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
        Self { zh_cn, en_us, zh_tw, ja_jp }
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
        Self::Gpu,
        Self::Gaming,
        Self::WorkFocus,
        Self::Cinema,
        Self::Ambient,
        Self::Minimal,
        Self::Reactive,
    ];

    pub const fn id(self) -> &'static str {
        match self {
            Self::Gpu => "gpu",
            Self::Gaming => "gaming",
            Self::WorkFocus => "work-focus",
            Self::Cinema => "cinema",
            Self::Ambient => "ambient",
            Self::Minimal => "minimal",
            Self::Reactive => "reactive",
        }
    }

    pub fn from_id(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "gpu" | "graphics" | "rtx" | "gpu-only" | "gpu_only" => Some(Self::Gpu),
            "gaming" => Some(Self::Gaming),
            "work-focus" | "work_focus" | "workfocus" | "work" | "focus" => Some(Self::WorkFocus),
            "cinema" | "movie" => Some(Self::Cinema),
            "ambient" => Some(Self::Ambient),
            "minimal" | "stealth" => Some(Self::Minimal),
            "reactive" => Some(Self::Reactive),
            _ => None,
        }
    }

    pub const fn label(self, lang: ResolvedLang) -> &'static str {
        match self {
            Self::Gpu => LocalizedText::new("显卡专属", "GPU Exclusives", "顯示卡專屬", "GPU 専用"),
            Self::Gaming => LocalizedText::new("电竞沉浸", "Gaming", "電競沉浸", "ゲーミング"),
            Self::WorkFocus => LocalizedText::new("专注办公", "Work & Focus", "專注辦公", "仕事・集中"),
            Self::Cinema => LocalizedText::new("观影氛围", "Cinema", "觀影氛圍", "シネマ"),
            Self::Ambient => LocalizedText::new("桌面氛围", "Ambient", "桌面氛圍", "アンビエント"),
            Self::Minimal => LocalizedText::new("极简隐匿", "Minimal", "極簡隱匿", "ミニマル"),
            Self::Reactive => LocalizedText::new("智能联动", "Reactive", "智慧聯動", "リアクティブ"),
        }
        .get(lang)
    }

    pub const fn description(self, lang: ResolvedLang) -> &'static str {
        match self {
            Self::Gpu => LocalizedText::new(
                "专为显卡灯条精调的独立灯效，点击仅换显卡风格（保留机箱风扇），亦可一键同步全机",
                "Tuned specifically for GPU lightbars—click to style your GPU alone while keeping case fans intact, or sync all zones with one click",
                "專為顯示卡燈條精調的獨立燈效，點擊僅換顯示卡風格（保留機殼風扇），亦可一鍵同步全機",
                "GPU ライトバー向けに最適化した専用シーン。クリックでケースファンを保ったまま GPU のみ演出でき、ワンクリック全同期にも対応",
            ),
            Self::Gaming => LocalizedText::new(
                "高对比动感脉冲与彗星光轨，点燃沉浸式电竞桌面",
                "High-contrast pulses and kinetic trails built for immersive gaming rigs",
                "高對比動感脈衝與彗星光軌，點燃沉浸式電競桌面",
                "高コントラストなパルスと軌跡で没入感あふれるゲーミング空間を演出",
            ),
            Self::WorkFocus => LocalizedText::new(
                "低眩光、无干扰的舒适照度，适合长时间办公与编程",
                "Low-glare, distraction-free illumination tuned for deep work and coding",
                "低眩光、無干擾的舒適照度，適合長時間辦公與開發",
                "低グレアで目に優しい光量設計。長時間の作業や開発に最適",
            ),
            Self::Cinema => LocalizedText::new(
                "暗房偏置微光与暖调落日，观影与沉浸剧情零反光干扰",
                "Soft dark-room bias lighting and cinematic warmth without screen glare",
                "暗房偏置微光與暖調落日，觀影與沉浸劇情零反光干擾",
                "暗室バイアス光と暖色トーンで映画鑑賞や物語没入を妨げません",
            ),
            Self::Ambient => LocalizedText::new(
                "柔滑三色丝绸与自然流光，为日常桌面注入高级感氛围",
                "Silky 3-stop gradients and organic flow that elevate everyday desk aesthetics",
                "柔滑三色絲綢與自然流光，為日常桌面注入高級感氛圍",
                "なめらかな 3 色グラデーションと自然な流れで日常デスクを格上げ",
            ),
            Self::Minimal => LocalizedText::new(
                "克制内敛的低亮度深色美学，低调质感不喧宾夺主",
                "Understated low-luminance palettes for clean, stealthy desk builds",
                "克制內斂的低亮度深色美學，低調質感不喧賓奪主",
                "控えめな輝度と静かな陰影で魅せる、洗練されたステルス美学",
            ),
            Self::Reactive => LocalizedText::new(
                "随显卡温度或系统声波实时律动，让机箱成为直观状态仪",
                "Live GPU thermal spectrum and WASAPI audio response in real time",
                "隨顯示卡溫度或系統聲波即時律動，讓機殼成為直覺狀態儀",
                "GPU 温度やシステム音声にリアルタイム連動し、状態を直感的に可視化",
            ),
        }
        .get(lang)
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

/// Catalog metadata for a curated built-in lighting preset.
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
    pub const fn name(&self, lang: ResolvedLang) -> &'static str {
        self.name_i18n.get(lang)
    }

    pub const fn recommended_for(&self, lang: ResolvedLang) -> &'static str {
        self.recommended_for_i18n.get(lang)
    }

    pub const fn tuning_tip(&self, lang: ResolvedLang) -> &'static str {
        self.tuning_tip_i18n.get(lang)
    }

    pub const fn palette(&self) -> [Rgb; 3] {
        [self.primary, self.secondary, self.tertiary]
    }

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

    pub fn gpu_effect_config(&self) -> Option<EffectConfig> {
        self.gpu_effect_override.map(|o| o.to_effect_config())
    }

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

/// One-click scenario recipe shown in the Interactive Lighting Guide.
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

    pub fn gpu_effect_config(&self) -> Option<EffectConfig> {
        self.gpu_effect_override.map(|o| o.to_effect_config())
    }

    pub fn linked_preset(&self) -> Option<&'static PresetMeta> {
        find_preset_meta(self.preset_id)
    }
}

/// Localized studio slider explanation shown in the Interactive Lighting Guide.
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

// ===========================================================================
// Compile-Time Catalog Macros & Defaults
// ===========================================================================

const fn hex_nibble(b: u8) -> u8 {
    match b {
        b'0'..=b'9' => b - b'0',
        b'a'..=b'f' => b - b'a' + 10,
        b'A'..=b'F' => b - b'A' + 10,
        _ => panic!("invalid hex digit in catalog color"),
    }
}

const fn parse_hex_rgb(hex: &str) -> Rgb {
    let b = hex.as_bytes();
    assert!(b.len() == 7 && b[0] == b'#', "expected #RRGGBB hex literal");
    Rgb::new(
        (hex_nibble(b[1]) << 4) | hex_nibble(b[2]),
        (hex_nibble(b[3]) << 4) | hex_nibble(b[4]),
        (hex_nibble(b[5]) << 4) | hex_nibble(b[6]),
    )
}

const EMPTY_L10N: LocalizedText = LocalizedText::new("", "", "", "");

const DEFAULT_GPU_OVERRIDE: GpuEffectOverride = GpuEffectOverride {
    mode: EffectMode::Static,
    primary: Rgb::BLACK,
    secondary: Rgb::BLACK,
    tertiary: Rgb::BLACK,
    brightness: 80,
    speed: 30,
    scale: 100,
    zone_phase: 0,
    smoothness: 80,
    reverse: false,
    temp_source: TempSource::Gpu,
    cool_c: 38,
    hot_c: 82,
    audio_sensitivity: 100,
};

const DEFAULT_PRESET_META: PresetMeta = PresetMeta {
    id: "",
    scenario: PresetScenario::Ambient,
    name_i18n: EMPTY_L10N,
    recommended_for_i18n: EMPTY_L10N,
    tuning_tip_i18n: EMPTY_L10N,
    vibe_tags: &[],
    mode: EffectMode::Static,
    primary_hex: "#000000",
    secondary_hex: "#000000",
    tertiary_hex: "#000000",
    primary: Rgb::BLACK,
    secondary: Rgb::BLACK,
    tertiary: Rgb::BLACK,
    brightness: 80,
    speed: 30,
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
};

const DEFAULT_SETUP_RECIPE: SetupRecipe = SetupRecipe {
    id: "",
    scenario: PresetScenario::Ambient,
    preset_id: "",
    recommend_gamma: true,
    title_i18n: EMPTY_L10N,
    badge_i18n: EMPTY_L10N,
    why_it_works_i18n: EMPTY_L10N,
    recommended_params_summary_i18n: EMPTY_L10N,
    preview_colors: [Rgb::BLACK; 3],
    mode: EffectMode::Static,
    brightness: 80,
    speed: 30,
    scale: 100,
    zone_phase: 0,
    smoothness: 80,
    reverse: false,
    temp_source: TempSource::Gpu,
    cool_c: 38,
    hot_c: 82,
    audio_sensitivity: 100,
    gpu_effect_override: None,
};

macro_rules! gpu_override {
    (
        $mode:ident, [$p:expr, $s:expr, $t:expr],
        ($bright:expr, $speed:expr, $scale:expr, $phase:expr, $smooth:expr)
        $(, $field:ident : $val:expr)* $(,)?
    ) => {
        GpuEffectOverride {
            mode: EffectMode::$mode,
            primary: parse_hex_rgb($p),
            secondary: parse_hex_rgb($s),
            tertiary: parse_hex_rgb($t),
            brightness: $bright,
            speed: $speed,
            scale: $scale,
            zone_phase: $phase,
            smoothness: $smooth,
            $($field: $val,)*
            ..DEFAULT_GPU_OVERRIDE
        }
    };
}

macro_rules! define_presets {
    ($(
        $id:literal => $scen:ident, $mode:ident,
        [$p:expr, $s:expr, $t:expr], &[$($tag:literal),+ $(,)?],
        ($bright:expr, $speed:expr, $scale:expr, $phase:expr, $smooth:expr)
        $(, $field:ident : $val:expr)* ;
        name: ($n_zh:expr, $n_en:expr, $n_tw:expr, $n_ja:expr);
        rec:  ($r_zh:expr, $r_en:expr, $r_tw:expr, $r_ja:expr);
        tip:  ($t_zh:expr, $t_en:expr, $t_tw:expr, $t_ja:expr);
    )*) => {
        /// All 128 built-in curated preset IDs in canonical display order.
        pub const BUILTIN_PRESET_IDS: &[&str] = &[$($id,)*];

        /// All 128 curated designer presets.
        pub const PRESET_CATALOG: &[PresetMeta] = &[$(
            PresetMeta {
                id: $id,
                scenario: PresetScenario::$scen,
                name_i18n: LocalizedText::new($n_zh, $n_en, $n_tw, $n_ja),
                recommended_for_i18n: LocalizedText::new($r_zh, $r_en, $r_tw, $r_ja),
                tuning_tip_i18n: LocalizedText::new($t_zh, $t_en, $t_tw, $t_ja),
                vibe_tags: &[$($tag),+],
                mode: EffectMode::$mode,
                primary_hex: $p,
                secondary_hex: $s,
                tertiary_hex: $t,
                primary: parse_hex_rgb($p),
                secondary: parse_hex_rgb($s),
                tertiary: parse_hex_rgb($t),
                brightness: $bright,
                speed: $speed,
                scale: $scale,
                zone_phase: $phase,
                smoothness: $smooth,
                $($field: $val,)*
                ..DEFAULT_PRESET_META
            },
        )*];
    };
}

macro_rules! recipe {
    (
        $id:literal, $scen:ident, $preset_id:literal, $mode:ident,
        [$c0:expr, $c1:expr, $c2:expr],
        ($bright:expr, $speed:expr, $scale:expr, $phase:expr, $smooth:expr)
        $(, $field:ident : $val:expr)* ;
        title:  ($t_zh:expr, $t_en:expr, $t_tw:expr, $t_ja:expr);
        badge:  ($b_zh:expr, $b_en:expr, $b_tw:expr, $b_ja:expr);
        why:    ($w_zh:expr, $w_en:expr, $w_tw:expr, $w_ja:expr);
        params: ($p_zh:expr, $p_en:expr, $p_tw:expr, $p_ja:expr);
    ) => {
        SetupRecipe {
            id: $id,
            scenario: PresetScenario::$scen,
            preset_id: $preset_id,
            title_i18n: LocalizedText::new($t_zh, $t_en, $t_tw, $t_ja),
            badge_i18n: LocalizedText::new($b_zh, $b_en, $b_tw, $b_ja),
            why_it_works_i18n: LocalizedText::new($w_zh, $w_en, $w_tw, $w_ja),
            recommended_params_summary_i18n: LocalizedText::new($p_zh, $p_en, $p_tw, $p_ja),
            preview_colors: [parse_hex_rgb($c0), parse_hex_rgb($c1), parse_hex_rgb($c2)],
            mode: EffectMode::$mode,
            brightness: $bright,
            speed: $speed,
            scale: $scale,
            zone_phase: $phase,
            smoothness: $smooth,
            $($field: $val,)*
            ..DEFAULT_SETUP_RECIPE
        }
    };
}

macro_rules! param_tip {
    (
        $key:literal;
        name:       ($n_zh:expr, $n_en:expr, $n_tw:expr, $n_ja:expr);
        sweet_spot: ($s_zh:expr, $s_en:expr, $s_tw:expr, $s_ja:expr);
        summary:    ($u_zh:expr, $u_en:expr, $u_tw:expr, $u_ja:expr);
        detail:     ($d_zh:expr, $d_en:expr, $d_tw:expr, $d_ja:expr);
    ) => {
        ParameterTip {
            key: $key,
            name_i18n: LocalizedText::new($n_zh, $n_en, $n_tw, $n_ja),
            sweet_spot_i18n: LocalizedText::new($s_zh, $s_en, $s_tw, $s_ja),
            summary_i18n: LocalizedText::new($u_zh, $u_en, $u_tw, $u_ja),
            detail_i18n: LocalizedText::new($d_zh, $d_en, $d_tw, $d_ja),
        }
    };
}

/// Original 12 legacy preset IDs (guaranteed backward compatibility).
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

define_presets! {
    // 1..=12: Preserved legacy built-in presets
    "aurora-borealis" => Ambient, AuroraSilk, ["#00F5D4", "#00BBF9", "#7B2CBF"], &["Nordic", "Nature"], (85, 32, 90, 20, 80);
        name: ("极地极光", "Aurora Borealis", "極地極光", "オーロラ・ボレアリス");
        rec: ("日常桌面主力氛围，清透青蓝紫三色丝绸缓慢流淌", "All-day signature desk ambience with silky cyan, sky, and violet waves", "日常桌面主力氛圍，清透青藍紫三色絲綢緩慢流淌", "日常デスクの定番アンビエント。透き通るシアンと紫が絹のように揺らめきます");
        tip: ("夜间可将亮度降至 45–55%，保持柔和度 80% 以上以维持丝绸渐变质感", "Dim brightness to 45–55% at night while keeping Smoothness ≥ 80% for silky blends", "夜間可將亮度降至 45–55%，保持柔和度 80% 以上以維持絲綢漸層質感", "夜間は輝度を 45–55% に落とし、なめらかさ 80% 以上を保つと上質な光沢が続きます");
    "neon-tokyo" => Gaming, NeonPulse, ["#00F0FF", "#FF2A85", "#1B0B2E"], &["Cyberpunk"], (92, 55, 110, 0, 55);
        name: ("赛博东京", "Neon Tokyo", "賽博東京", "ネオン東京");
        rec: ("深夜游戏/赛博风桌面，高对比青品双色脉冲对撞", "Late-night cyberpunk & esports rigs with high-contrast cyan/magenta colliding pulses", "深夜遊戲/賽博風桌面，高對比青品雙色脈衝對撞", "深夜ゲームやサイバー風デスクに。高コントラストなシアンとマゼンタが交差します");
        tip: ("出厂区域相位差 0% 让风扇与显卡同步闪烁起落；如需错峰波浪感可手动调至 22–28%，柔和度越低光束越锐利", "Defaults to 0% Zone Phase so fans and GPU flash in lockstep; raise to 22–28% for staggered relays, or lower Smoothness for sharper pulses", "出廠區域相位差 0% 讓風扇與顯示卡同步閃爍起落；如需錯峰波浪感可手動調至 22–28%，柔和度越低光束越銳利", "初期値の位相差 0% でファンと GPU が完全同期発光します。ずらしたい時は 22–28%、鋭くするならなめらかさを下げてください");
    "vaporwave-sunset" => Ambient, GradientFlow, ["#FF71CE", "#B967FF", "#01CDFE"], &["Vaporwave"], (85, 38, 100, 18, 75);
        name: ("蒸汽波日落", "Vaporwave Sunset", "蒸汽波日落", "ヴェイパーサンセット");
        rec: ("复古潮流与音乐休闲桌面，霓虹粉紫青三段霓彩流光", "Retro-aesthetic and chill music setups with dreamy pink, lavender, and cyan flow", "復古潮流與音樂休閒桌面，霓虹粉紫青三段霓彩流光", "レトロ・音楽鑑賞デスクに最適。ピンク・紫・シアンの夢幻的な 3 色フロー");
        tip: ("波纹密度设为 85–115% 时每把风扇恰好呈现完整三色过渡，开启反转可改变视觉流向", "Keep Wave Scale at 85–115% so each fan displays the full 3-color arc; toggle Reverse to flip flow", "波紋密度設為 85–115% 時每顆風扇恰好呈現完整三色過渡，開啟反轉可改變視覺流向", "波形スケール 85–115% で各ファンに 3 色が綺麗に収まります。流れ反転で印象も自在です");
    "nordic-glacier" => WorkFocus, PlasmaFlow, ["#E0F7FF", "#38BDF8", "#1E3A8A"], &["Nordic", "Minimal"], (75, 24, 80, 15, 85);
        name: ("北欧冰川", "Nordic Glacier", "北歐冰川", "ノルディック氷河");
        rec: ("白色海景房与日间高效办公，清爽冰蓝液态缓慢流动", "White showcase builds and daytime deep work with calm glacial liquid blue motion", "白色海景房與日間高效辦公，清爽冰藍液態緩慢流動", "ホワイト筐体や日中の集中作業に。透き通る氷青が穏やかに揺らぎます");
        tip: ("白色机箱建议保持 65–75% 亮度，过亮会削弱冰蓝到深海蓝的层次纵深感", "On white cases, stay around 65–75% brightness to preserve the icy-to-deep-blue depth", "白色機殼建議保持 65–75% 亮度，過亮會削弱冰藍到深海藍的層次縱深感", "ホワイトケースでは輝度 65–75% に抑えると氷青から深藍への立体感が際立ちます");
    "kyoto-warm-desk" => WorkFocus, Static, ["#FFD29D", "#FFB067", "#8C4A1C"], &["Cozy Desk", "Minimal"], (48, 20, 100, 0, 90);
        name: ("暖木书桌", "Kyoto Warm Desk", "暖木書桌", "京都ウォームデスク");
        rec: ("夜间护眼阅读与专注码字，48% 温润木质暖白零闪烁", "Nighttime reading and focused writing with flicker-free 48% warm tungsten glow", "夜間護眼閱讀與專注碼字，48% 溫潤木質暖白零閃爍", "夜間の読書や執筆に。ちらつきゼロの 48% 暖色光が目を優しく包みます");
        tip: ("配合 Gamma 2.2 开启效果最佳，暗房下可微调至 35–45% 且静态模式零 CPU 占用", "Best with Gamma 2.2 enabled; trim to 35–45% in dark rooms—Static mode uses 0% CPU", "搭配 Gamma 2.2 開啟效果最佳，暗房下可微調至 35–45% 且靜態模式零 CPU 佔用", "ガンマ 2.2 オンと好相性。暗室では 35–45% が快適で、単色モードは CPU 負荷 0% です");
    "candlelight-hearth" => Cinema, CyberFire, ["#FFF1C1", "#FF6B1A", "#4A0E02"], &["Cozy Desk"], (78, 42, 115, 22, 70);
        name: ("炉火微醺", "Candlelight Hearth", "爐火微醺", "暖炉キャンドル");
        rec: ("晚间放松、播客或温馨桌面，拟真壁炉余烬轻柔跃动", "Cozy evening lounge, podcasts, and warm wooden desks with organic flickering embers", "晚間放鬆、Podcast 或溫馨桌面，擬真壁爐餘燼輕柔躍動", "夜のリラックスタイムや温もりあるデスクに。暖炉の炎が心地よく揺らぎます");
        tip: ("速度降至 28–35%、亮度调至 50–60% 可变成更克制的深夜烛火氛围", "Lower Speed to 28–35% and Brightness to 50–60% for a gentler late-night candle glow", "速度降至 28–35%、亮度調至 50–60% 可變成更克制的深夜燭火氛圍", "速度 28–35%・輝度 50–60% に抑えると、深夜向けの落ち着いたキャンドル調になります");
    "obsidian-stealth" => Minimal, Breathing, ["#94A3B8", "#1E293B", "#090D16"], &["Stealth"], (28, 18, 100, 0, 95);
        name: ("黑曜隐匿", "Obsidian Stealth", "黑曜隱匿", "オブシディアン隠密");
        rec: ("全黑静音主机与深夜无打扰使用，28% 银灰微光缓息", "Blackout stealth builds and distraction-free nights with subtle 28% slate breathing", "全黑靜音主機與深夜無打擾使用，28% 銀灰微光緩息", "ブラックアウト構成や深夜作業に。28% の静かなスレート光がほのかに呼吸します");
        tip: ("请务必开启 Gamma 2.2，否则低亮度灰蓝灯珠易发白；柔和度 95% 让明暗起伏几乎无感", "Keep Gamma 2.2 on so dim slate LEDs stay rich; 95% Smoothness makes each breath seamless", "請務必開啟 Gamma 2.2，否則低亮度灰藍燈珠易發白；柔和度 95% 讓明暗起伏幾乎無感", "低輝度時の白飛びを防ぐためガンマ 2.2 オン推奨。なめらかさ 95% で極上の静けさに");
    "emerald-abyss" => Ambient, PlasmaFlow, ["#34D399", "#06B6D4", "#0F172A"], &["Nature"], (80, 30, 95, 20, 80);
        name: ("翡翠深海", "Emerald Abyss", "翡翠深海", "エメラルド深海");
        rec: ("绿植桌面与自然治愈风格，翡翠绿与深海青液态交融", "Botanical desk setups and calming ambience blending emerald teal with abyssal navy", "綠植桌面與自然治癒風格，翡翠綠與深海青液態交融", "観葉植物のあるデスクに映える癒やし系。翡翠と深海ブルーが溶け合います");
        tip: ("波纹密度微调至 75–95% 可呈现更宽广的深海涌动感，搭配深色玻璃侧板高级感十足", "Dial Wave Scale to 75–95% for broader ocean swells—especially lush behind tinted glass", "波紋密度微調至 75–95% 可呈現更寬廣的深海湧動感，搭配深色玻璃側板高級感十足", "波形スケール 75–95% で深海のうねり感が向上。スモークガラス越しに格別な深みが出ます");
    "solar-flare" => Gaming, Comet, ["#FFE066", "#FF4D00", "#3B0712"], &["Cyberpunk"], (90, 58, 105, 0, 50);
        name: ("日冕耀斑", "Solar Flare", "日冕耀斑", "ソーラーフレア");
        rec: ("动作/竞速游戏热血氛围，炽金烈橙彗星高速环绕拖尾", "Action and racing sessions with blazing gold-to-amber comet streaks racing around fans", "動作/競速遊戲熱血氛圍，熾金烈橙彗星高速環繞拖尾", "アクション・レースゲーム向け。灼熱のゴールドとオレンジの彗星が駆け抜けます");
        tip: ("出厂 0% 相位差让风扇与显卡同步起落；想拉长拖尾可将柔和度提升至 65–75%，也可按需调高相位差实现错峰追逐", "0% Zone Phase locks GPU and fan comet surges together; raise Smoothness to 65–75% for longer tails or add Zone Phase for staggered chases", "出廠 0% 相位差讓風扇與顯示卡同步起落；想拉長拖尾可將柔和度提升至 65–75%，也可按需調高相位差實現錯峰追逐", "初期値の位相差 0% で GPU とファンの閃光を完全同期。尾を伸ばすならなめらかさ 65–75%、ずらす時は位相差を調整してください");
    "midnight-starlight" => Minimal, Starlight, ["#E2EEFF", "#60A5FA", "#0C142B"], &["Minimal", "Stealth"], (68, 34, 100, 0, 75);
        name: ("午夜星尘", "Midnight Starlight", "午夜星塵", "ミッドナイト星屑");
        rec: ("静谧夜空与极简暗色桌搭，深蓝底色上随机点缀星芒", "Quiet night desks and minimal dark setups with delicate star glints over deep midnight", "靜謐夜空與極簡暗色桌搭，深藍底色上隨機點綴星芒", "静かな夜のミニマルデスクに。深い夜空ベースに繊細な星屑が瞬きます");
        tip: ("调低柔和度至 45–55% 可让星光更像针尖闪烁，调高至 80% 则呈现朦胧萤火质感", "Lower Smoothness (45–55%) for crisp pinpoint twinkles, or raise to 80% for soft fireflies", "調低柔和度至 45–55% 可讓星光更像針尖閃爍，調高至 80% 則呈現朦朧螢火質感", "なめらかさ 45–55% で鋭い星瞬き、80% 付近では淡いホタルのような揺らめきになります");
    "thermal-pulse" => Reactive, TemperatureSync, ["#00E5FF", "#F59E0B", "#FF2E54"], &["Reactive"], (82, 35, 100, 0, 80);
        name: ("温控光谱", "Thermal Pulse", "溫控光譜", "サーマルパルス");
        rec: ("3A 大作与渲染烤机监控，38°C 冰蓝至 82°C 赤红直显显卡温度", "AAA gaming & rendering telemetry—smoothly maps 38°C ice cyan to 82°C crimson alert", "3A 大作與渲染烤機監控，38°C 冰藍至 82°C 赤紅直顯顯示卡溫度", "3A ゲームや負荷監視に最適。38°C 氷青から 82°C 警戒レッドまで GPU 温度を直感表示");
        tip: ("可根据机箱风道微调高低温阈值（如水冷设 35–75°C），超出上限时自动柔和脉冲提醒", "Tailor Cool/Hot thresholds to your cooling loop (e.g. 35–75°C for AIO); pulses above Hot", "可依機殼風道微調高低溫閾值（如水冷設 35–75°C），超出上限時自動柔和脈衝提醒", "冷却構成に合わせて上下限（水冷なら 35–75°C 等）を調整可能。上限超過で警告パルスします");
    "pulse-visualizer" => Reactive, AudioReactive, ["#00F5FF", "#A855F7", "#EC4899"], &["Reactive", "Cyberpunk"], (90, 60, 100, 0, 65);
        name: ("声波律动", "Pulse Visualizer", "聲波律動", "パルスビジュアライザ");
        rec: ("音乐播放、派对与节奏游戏，随系统音量中心向外实时扩散", "Music listening, rhythm games, and lively desks—expands outward with live WASAPI audio", "音樂播放、派對與節奏遊戲，隨系統音量中心向外即時擴散", "音楽再生や音ゲーに。WASAPI 音声ピークに合わせて中心から光波が広がります");
        tip: ("日常中小音量听歌建议将声波灵敏度调至 110–130%，开启反转可改为由外向内汇聚", "Boost Audio Sensitivity to 110–130% for casual listening volumes; Reverse pulls energy inward", "日常中小音量聽歌建議將聲波靈敏度調至 110–130%，開啟反轉可改為由外向內匯聚", "通常音量での音楽鑑賞は感度 110–130% が目安。流れ反転で外側から中央へ収束します");

    // 13..=20: Core designer scenes
    "sakura-breeze" => Ambient, AuroraSilk, ["#FFB7C5", "#F472B6", "#3B0764"], &["Nature", "Cozy Desk"], (72, 26, 88, 20, 88);
        name: ("樱花微风", "Sakura Breeze", "櫻花微風", "桜ブリーズ");
        rec: ("浅色/二次元与温柔氛围桌搭，淡粉绯樱配深紫丝绸微拂", "Pastel & light-colored desk builds with dreamy sakura petal pink over velvet plum", "淺色/溫柔系氛圍桌搭，淡粉緋櫻配深紫絲綢微拂", "パステル・白基調デスクに。淡い桜ピンクと深紫が春のそよ風のように揺らめきます");
        tip: ("粉嫩色系亮度保持在 65–75% 最显通透粉感，避免拉满 100% 导致淡粉发白失去层次", "Keep Brightness at 65–75% so pastel pink stays luscious instead of clipping toward white", "粉嫩色系亮度保持在 65–75% 最顯通透粉感，避免拉滿 100% 導致淡粉發白失去層次", "パステル系は輝度 65–75% が最も繊細に発色します。100% にすると白っぽくなりやすいです");
    "esports-crimson" => Gaming, Comet, ["#FF2E54", "#FF7A00", "#1A050A"], &["Cyberpunk"], (92, 64, 112, 0, 42);
        name: ("电竞赤焰", "Esports Crimson", "電競赤焰", "eスポーツ紅蓮");
        rec: ("FPS 竞技与黑红性能主机，锐利绯红烈焰彗星高速掠过", "Competitive FPS & black-red gaming rigs with razor-sharp crimson-ember comet sweeps", "FPS 競技與黑紅效能主機，銳利緋紅烈焰彗星高速掠過", "FPS 対戦や黒赤ゲーミング PC に。鋭い深紅と炎オレンジの彗星が疾走します");
        tip: ("出厂 0% 区域相位差让风扇与显卡同频爆发赤焰；想更激进可把速度提至 70%，或调高相位差实现前后接力", "0% Zone Phase fires crimson comet surges across fans and GPU in lockstep; push Speed to 70% for peak intensity or add Zone Phase for relays", "出廠 0% 區域相位差讓風扇與顯示卡同頻爆發赤焰；想更激進可把速度提至 70%，或調高相位差實現前後接力", "初期値の位相差 0% でファンと GPU が同時に紅蓮発光。さらに攻めるなら速度 70%、リレー感を出したい時は位相差を上げてください");
    "focus-daylight" => WorkFocus, Static, ["#E6F0FF", "#93C5FD", "#1E293B"], &["Minimal", "Nordic"], (42, 15, 100, 0, 90);
        name: ("清澈白昼", "Focus Daylight", "清澈白晝", "クリアデイライト");
        rec: ("编程、修图与高效专注工作，42% 护眼清冽冷白均匀打光", "Coding, photo editing, and crisp productivity with eye-friendly 42% cool daylight", "開發、修圖與高效專注工作，42% 護眼清冽冷白均勻打光", "開発・写真編集・集中作業に。目に優しい 42% の澄んだクールホワイト常時点灯");
        tip: ("静态常亮模式下渲染线程自动休眠（0% CPU）；白天强光环境可将亮度提升至 55–65%", "Static mode puts the render loop to sleep (0% CPU); bump Brightness to 55–65% in bright rooms", "靜態恆亮模式下渲染執行緒自動休眠（0% CPU）；白天強光環境可將亮度提升至 55–65%", "単色モードは描画スレッドが完全休止（CPU 0%）。明るい昼間は輝度 55–65% も快適です");
    "matrix-terminal" => Gaming, Starlight, ["#22C55E", "#10B981", "#022C22"], &["Cyberpunk", "Stealth"], (78, 46, 125, 0, 48), reverse: true;
        name: ("黑客矩阵", "Matrix Terminal", "駭客矩陣", "マトリックス端末");
        rec: ("极客桌面与科幻游戏主题，幽绿数字代码雨星点高频闪烁", "Hacker desks & sci-fi gaming builds with glowing emerald digital code-rain sparkles", "極客桌面與科幻遊戲主題，幽綠數字代碼雨星點高頻閃爍", "ギーク系・SF ゲーム環境に。深緑にエメラルドのデジタルコード雨が瞬きます");
        tip: ("提高波纹密度至 125–150% 会让绿光脉冲更密集跳跃，降低柔和度至 35–45% 更有像素数字感", "Raise Wave Scale to 125–150% for denser code rain; lower Smoothness (35–45%) for crisp glints", "提高波紋密度至 125–150% 會讓綠光脈衝更密集跳躍，降低柔和度至 35–45% 更有像素數位感", "波形スケール 125–150% でコード雨の密度がアップ。なめらかさ 35–45% でデジタル感が際立ちます");
    "deep-cinema" => Cinema, Breathing, ["#6366F1", "#312E81", "#070914"], &["Stealth", "Minimal"], (24, 14, 100, 0, 92);
        name: ("影院暗幕", "Deep Cinema", "影院暗幕", "ディープシネマ");
        rec: ("关灯观影与 OLED 沉浸单机，24% 超低眩光深靛蓝偏置微光", "Lights-off movies & OLED gaming with 24% ultra-low-glare indigo bias lighting", "關燈觀影與 OLED 沉浸單機，24% 超低眩光深靛藍偏置微光", "暗室での映画鑑賞や OLED ゲームに。視界を邪魔しない 24% 深藍バイアス微光");
        tip: ("亮度严格控制在 20–28% 并开启 Gamma 2.2，既消除全黑屏前眼疲劳又绝不反光抢戏", "Keep Brightness within 20–28% with Gamma 2.2 on to ease dark-room eye strain with zero glare", "亮度嚴格控制在 20–28% 並開啟 Gamma 2.2，既消除全黑屏前眼疲勞又絕不反光搶戲", "輝度 20–28%＋ガンマ 2.2 オンを保つと、暗室の眼精疲労を和らげつつ映り込みを防ぎます");
    "electric-blue" => Gaming, NeonPulse, ["#38BDF8", "#2563EB", "#0B1120"], &["Cyberpunk", "Nordic"], (88, 54, 115, 0, 48);
        name: ("雷霆冰蓝", "Electric Blue", "雷霆冰藍", "エレクトリックブルー");
        rec: ("硬核电竞与科技蓝主机，锐利天蓝宝蓝双束脉冲疾驰", "High-energy esports & sapphire rigs with sharp icy-cyan and cobalt energy pulses", "硬核電競與科技藍主機，銳利天藍寶藍雙束脈衝疾馳", "クールな e スポーツ・ブルー構成に。鋭い氷青とコバルトのエネルギーパルスが交差");
        tip: ("出厂 0% 相位差让电弧在风扇与显卡间同频点亮；柔和度降至 35% 脉冲更凌厉，也可调高相位差体验前后扫掠", "0% Zone Phase synchronizes electric pulses across fans and GPU; drop Smoothness to 35% for razor-tight beams or raise Zone Phase to stagger", "出廠 0% 相位差讓電弧在風扇與顯示卡間同頻點亮；柔和度降至 35% 脈衝更凌厲，也可調高相位差體驗前後掃掠", "初期値の位相差 0% でファンと GPU の電撃パルスが完全一致。なめらかさ 35% でさらに鋭く引き締まります");
    "golden-hour" => Cinema, GradientFlow, ["#FDE68A", "#F97316", "#7C2D12"], &["Cozy Desk", "Nature"], (66, 24, 82, 16, 86);
        name: ("落日余晖", "Golden Hour", "落日餘暉", "ゴールデンアワー");
        rec: ("傍晚观影、剪辑与氛围桌搭，琥珀暖金与落日珊瑚宽幅流光", "Evening cinema, video editing, and warm desks with sweeping amber-to-coral sunset flow", "傍晚觀影、剪輯與氛圍桌搭，琥珀暖金與落日珊瑚寬幅流光", "夕暮れの映画鑑賞や映像制作デスクに。琥珀と夕焼けサンゴ色がゆったり流れます");
        tip: ("波纹密度保持在 70–85% 呈现电影级大色块缓流，观影时将亮度微调至 45% 更显温润", "Keep Wave Scale at 70–85% for wide cinematic sweeps; dim to 45% while watching films", "波紋密度保持在 70–85% 呈現電影級大色塊緩流，觀影時將亮度微調至 45% 更顯溫潤", "波形スケール 70–85% で映画のような大きな色帯に。鑑賞中は輝度 45% 付近が心地よいです");
    "prism-studio" => Ambient, RainbowWave, ["#00E5FF", "#A855F7", "#EC4899"], &["Vaporwave"], (78, 34, 85, 22, 82);
        name: ("全彩棱镜", "Prism Studio", "全彩稜鏡", "プリズムスタジオ");
        rec: ("旗舰展示与高质感全彩方案，78% 亮度与 34% 慢速告别廉价跑马灯", "Flagship showcase rainbow—refined at 78% brightness & 34% speed so it looks studio-grade", "旗艦展示與高質感全彩方案，78% 亮度與 34% 慢速告別廉價跑馬燈", "洗練されたショーケース向けレインボー。輝度 78%・速度 34% で上質なプリズム表現に");
        tip: ("全彩高级感的秘诀在于降速与拉宽波纹（密度 75–90%），避免高饱和高转速造成的杂乱感", "Refined rainbow lighting comes from slower speeds and wider waves (Scale 75–90%)—never frantic", "全彩高級感的秘訣在於降速與拉寬波紋（密度 75–90%），避免高飽和高轉速造成的雜亂感", "上質なレインボーのコツは控えめな速度と広めの波形（スケール 75–90%）で落ち着かせることです");

    // 21..=26: Whole-rig & dual-zone Fan+GPU contrasting presets
    "cyber-ice-fire" => Gaming, AuroraSilk, ["#00F0FF", "#38BDF8", "#1E3A8A"], &["Cyberpunk", "GPU"], (82, 32, 92, 22, 82), gpu_effect_override: Some(gpu_override!(CyberFire, ["#FFE066", "#FF4D00", "#3B0712"], (90, 46, 110, 15, 64)));
        name: ("冰火对撞", "Cyber Ice & Fire", "冰火對撞", "サイバー氷炎");
        rec: ("风扇冰青极光配显卡炽焰熔火，一冷一热打造视觉中心反差", "Dual-zone spectacle pairing icy cyan Aurora Silk fans with a molten Cyber Fire GPU", "風扇冰青極光配顯示卡熾焰熔火，一冷一熱打造視覺中心反差", "氷青オーロラのケースファンと灼熱の溶岩 GPU を組み合わせたデュアルゾーン対比演出");
        tip: ("应用后自动解锁双区独立控制：风扇维持清冷极光，显卡灯条以 90% 炽焰熔火突出焦点", "Automatically activates dual-zone styling: keep fans cool cyan while the GPU blazes at 90%", "套用後自動解鎖雙區獨立控制：風扇維持清冷極光，顯示卡燈條以 90% 熾焰熔火突出焦點", "適用するとデュアルゾーンが自動有効化。冷徹なファンと 90% 輝度の灼熱 GPU が際立ちます");
    "stealth-gpu-accent" => Minimal, Breathing, ["#64748B", "#1E293B", "#090D16"], &["Stealth", "Minimal", "GPU"], (22, 20, 100, 0, 95), gpu_effect_override: Some(gpu_override!(AuroraSilk, ["#E0F7FF", "#00E5FF", "#1E3A8A"], (88, 20, 90, 0, 84)));
        name: ("暗影显卡焦点", "Stealth GPU Accent", "暗影顯示卡焦點", "ステルス GPU 焦点");
        rec: ("风扇 22% 暗岩微息退隐背景，让 88% 钛金冰青显卡成为全场主角", "22% stealth slate fans recede into shadow so an 88% titanium-cyan GPU steals the spotlight", "風扇 22% 暗岩微息退隱背景，讓 88% 鈦金冰青顯示卡成為全場主角", "ケースファンを 22% 暗岩呼吸に抑え、88% チタンシアンの GPU を主役に据える構成");
        tip: ("非常适合熏黑玻璃与全黑海景房：保持风扇亮度 ≤ 25%，显卡主体立体感瞬间翻倍", "Ideal behind tinted glass and blackout builds—keeping fans ≤ 25% makes the GPU float in depth", "非常適合燻黑玻璃與全黑海景房：保持風扇亮度 ≤ 25%，顯示卡主體立體感瞬間翻倍", "スモークガラスや黒筐体に最適。ファン輝度 25% 以下で GPU の存在感が劇的に際立ちます");
    "aurora-thermal-hybrid" => Reactive, AuroraSilk, ["#00F5D4", "#00BBF9", "#7B2CBF"], &["Reactive", "Nordic", "GPU"], (64, 26, 88, 20, 86), gpu_effect_override: Some(gpu_override!(TemperatureSync, ["#00E5FF", "#F59E0B", "#FF2E54"], (86, 35, 100, 0, 82)));
        name: ("极光温控混搭", "Aurora Thermal Hybrid", "極光溫控混搭", "オーロラ温度ハイブリッド");
        rec: ("风扇保持静谧极光丝绸，显卡灯条独立化身 38–82°C 实时温度计", "Calm Aurora Silk case fans paired with a dedicated 38–82°C live GPU thermal gauge", "風扇保持靜謐極光絲綢，顯示卡燈條獨立化身 38–82°C 即時溫度計", "静かなオーロラファンを保ちつつ、GPU バーのみを 38–82°C リアルタイム温度計として連動");
        tip: ("兼顾氛围审美与硬核监控：整机颜值不受温度波动打扰，余光扫一眼显卡即知核心温升", "Best of both worlds—case aesthetics stay serene while your GPU bar reports live thermals", "兼顧氛圍審美與硬核監控：整機顏值不受溫度波動打擾，餘光掃一眼顯示卡即知核心溫升", "美観と監視を両立。ケース全体の雰囲気を崩さず、GPU バーの色変化だけで温度変化を把握");
    "cotton-candy-cloud" => Ambient, PlasmaFlow, ["#A5F3FC", "#C4B5FD", "#FBCFE8"], &["Cozy Desk", "Vaporwave"], (70, 24, 86, 18, 88);
        name: ("云端棉花糖", "Cotton Candy Cloud", "雲端棉花糖", "コットンキャンディ雲");
        rec: ("白色海景房与奶油系桌搭，晴空浅蓝、丁香紫与柔粉云朵交融", "Dreamy white showcase builds blending pastel sky blue, soft lilac, and cotton-candy pink", "白色海景房與奶油系桌搭，晴空淺藍、丁香紫與柔粉雲朵交融", "ホワイト筐体やパステル系デスクに。空色・ライラック・淡いピンクが雲のように溶け合います");
        tip: ("马卡龙浅色调亮度维持在 62–72% 最显梦幻通透，避免过亮导致三色融成纯白", "Keep pastel brightness around 62–72% so sky, lilac, and pink stay distinct instead of washing white", "馬卡龍淺色調亮度維持在 62–72% 最顯夢幻通透，避免過亮導致三色融成純白", "パステル調は輝度 62–72% が絶妙。明るすぎると白飛びしやすいため控えめが上品です");
    "crimson-velvet-cinema" => Cinema, Breathing, ["#E11D48", "#881337", "#1C040B"], &["Stealth", "Cozy Desk"], (28, 16, 100, 0, 92);
        name: ("红绒影院", "Crimson Velvet Cinema", "紅絨影院", "深紅ベルベットシネマ");
        rec: ("关灯看大片与古典红幕氛围，28% 低眩光勃艮第酒红深呼吸", "Classic movie-house ambience with 28% low-glare burgundy velvet slow breathing", "關燈看大片與古典紅幕氛圍，28% 低眩光勃艮第酒紅深呼吸", "暗室の映画鑑賞や重厚なシアター空間に。28% 低グレアの深紅ベルベットが静かに呼吸します");
        tip: ("红光波长对暗视力干扰极低，开启 Gamma 2.2 并保持 24–30% 亮度呈现天鹅绒般深邃酒红", "Deep red preserves night vision—enable Gamma 2.2 at 24–30% for rich velvet burgundy depth", "紅光波長對暗視力干擾極低，開啟 Gamma 2.2 並保持 24–30% 亮度呈現天鵝絨般深邃酒紅", "赤色光は暗所視力を妨げません。ガンマ 2.2＋輝度 24–30% で気品あるボルドーに仕上がります");
    "bioluminescent-reef" => Ambient, GradientFlow, ["#2DD4BF", "#8B5CF6", "#FB7185"], &["Nature", "Vaporwave"], (78, 28, 94, 20, 84);
        name: ("荧光珊瑚礁", "Bioluminescent Reef", "螢光珊瑚礁", "発光サンゴ礁");
        rec: ("深海奇境与多彩质感桌搭，松石青、深紫罗兰与珊瑚粉三色涌动", "Vibrant tropical reef flow weaving luminous turquoise, violet, and living coral hues", "深海奇境與多彩質感桌搭，松石青、深紫羅蘭與珊瑚粉三色湧動", "神秘的な深海リゾート気分に。ターコイズ・バイオレット・コーラルが豊かに流れます");
        tip: ("波纹密度 90–105% 可让青紫粉三色在每把风扇交替浮现，搭配 20% 相位差立体层次拉满", "Set Wave Scale to 90–105% with 20% Zone Phase so turquoise, violet, and coral ripple organically", "波紋密度 90–105% 可讓青紫粉三色在每顆風扇交替浮現，搭配 20% 相位差立體層次拉滿", "波形スケール 90–105%・位相差 20% で 3 色が波打つように連なり奥行きが増します");

    // 27..=50: GPU-Exclusive lightbar presets
    "gpu-geforce-emerald" => Gpu, Breathing, ["#76B900", "#2E5900", "#081400"], &["GPU", "Nature"], (82, 24, 100, 0, 88), gpu_only: true;
        name: ("GeForce 信仰绿", "GeForce Emerald", "GeForce 信仰綠", "GeForce エメラルド");
        rec: ("经典 GeForce 标识绿灯条，82% 饱满鲜绿沉稳呼吸致敬旗舰基因", "Iconic signature GeForce emerald breathing glow tuned for flagship GPU logo lightbars", "經典 GeForce 標識綠燈條，82% 飽滿鮮綠沉穩呼吸致敬旗艦基因", "象徴的な GeForce エメラルドグリーン。旗艦 GPU ロゴバーに映える重厚な呼吸発光");
        tip: ("仅作用于显卡不改动机箱风扇；偏好经典常亮标牌可一键切换为「纯色常亮」模式", "Styles only your GPU while keeping case fans intact; switch mode to Static for a classic logo badge", "僅作用於顯示卡不更動機殼風扇；偏好經典恆亮標牌可一鍵切換為「純色恆亮」模式", "ケースファンを変えず GPU のみに適用。定番ロゴ常時点灯にしたい時は単色モードへ切替可能");
    "gpu-founders-titanium" => Gpu, Static, ["#EEF4FF", "#94A3B8", "#1E293B"], &["GPU", "Minimal", "Nordic"], (62, 15, 100, 0, 90), gpu_only: true;
        name: ("钛金公版白", "Founders Titanium", "鈦金公版白", "ファウンダーズ・チタン");
        rec: ("致敬公版 FE 极简工业美学，62% 纯净冷钛白常亮百搭任意风扇配色", "Clean Founders Edition industrial aesthetic—crisp 62% titanium white pairs with any fan theme", "致敬公版 FE 極簡工業美學，62% 純淨冷鈦白恆亮百搭任意風扇配色", "FE 公版モデルの工業美に敬意を表した 62% チタンホワイト単色。どんなファン色とも好相性");
        tip: ("显卡灯条静态常亮零 CPU 占用；深色机箱可提至 70%，暗房使用可压至 40–50%", "Static GPU lighting uses 0% CPU—raise to 70% in dark cases or dim to 40–50% at night", "顯示卡燈條靜態恆亮零 CPU 佔用；深色機殼可提至 70%，暗房使用可壓至 40–50%", "静止点灯で CPU 負荷 0%。暗色ケースは 70%、夜間は 40–50% に調整すると上品です");
    "gpu-blackwell-core" => Gpu, AuroraSilk, ["#00F5A0", "#00D9F5", "#0B132B"], &["GPU", "Cyberpunk", "Nordic"], (82, 30, 92, 16, 84), gpu_only: true;
        name: ("Blackwell 算力核", "Blackwell Core", "Blackwell 算力核", "Blackwell コア");
        rec: ("次世代旗舰显卡专属流光，翡翠青绿与量子天蓝在灯条上如丝绸涌动", "Next-gen flagship GPU signature blending luminous emerald mint and quantum cyan silk", "次世代旗艦顯示卡專屬流光，翡翠青綠與量子天藍在燈條上如絲綢湧動", "次世代フラッグシップ GPU 向けの象徴フロー。エメラルドミントと量子シアンが滑らかに巡ります");
        tip: ("速度保持 26–34% 展现强劲而克制的算力脉冲感；也可点击一键同步全机形成统一旗舰主题", "Keep Speed at 26–34% for refined flagship energy, or click Sync All to unify the entire rig", "速度保持 26–34% 展現強勁而克制的算力脈衝感；也可點擊一鍵同步全機形成統一旗艦主題", "速度 26–34% で洗練された演算コアの脈動を演出。全同期で筐体全体の統一テーマにも最適");
    "gpu-overclock-crimson" => Gpu, NeonPulse, ["#FF1E42", "#FF6B00", "#24040A"], &["GPU", "Cyberpunk"], (92, 52, 112, 0, 48), gpu_only: true;
        name: ("超频红警", "Overclock Crimson", "超頻紅警", "オーバークロック紅蓮");
        rec: ("高频超频与极限竞技状态，92% 炽烈绯红与熔橙脉冲释放显卡战力", "High-voltage overclock energy—92% crimson and molten-orange pulses ignite your GPU bar", "高頻超頻與極限競技狀態，92% 熾烈緋紅與熔橙脈衝釋放顯示卡戰力", "極限オーバークロック演出。92% の鮮烈な深紅と溶岩オレンジのパルスが戦闘力を主張します");
        tip: ("搭配暗色静音风扇时视觉冲击力最强；觉得节奏过猛可将速度微调至 38–44%", "Pops dramatically against stealth case fans; trim Speed to 38–44% for a heavier pulse cadence", "搭配暗色靜音風扇時視覺衝擊力最強；覺得節奏過猛可將速度微調至 38–44%", "暗めのケースファンと組むと迫力抜群。強すぎると感じたら速度 38–44% に緩めてください");
    "gpu-thermal-sentinel" => Gpu, TemperatureSync, ["#00E5FF", "#F59E0B", "#FF2E54"], &["GPU", "Reactive"], (84, 34, 100, 0, 82), hot_c: 80, gpu_only: true;
        name: ("显卡温控哨兵", "GPU Thermal Sentinel", "顯示卡溫控哨兵", "GPU サーマル監視");
        rec: ("专为显卡本体打造的实时温度指示灯：38°C 冰青 → 59°C 琥珀 → 80°C 赤红", "Turns your GPU lightbar into a live NVML thermal gauge: 38°C ice cyan → 59°C amber → 80°C red", "專為顯示卡本體打造的即時溫度指示燈：38°C 冰青 → 59°C 琥珀 → 80°C 赤紅", "GPU ライトバー自体をリアルタイム温度計に。38°C 氷青 → 59°C 琥珀 → 80°C 深紅へ直感変化");
        tip: ("无需改动机箱风扇灯效，单看显卡侧标即可实时掌控 3A 游戏与渲染时的核心温度", "Leaves your case fans untouched while giving instant peripheral readouts of GPU core thermals", "無需更動機殼風扇燈效，單看顯示卡側標即可即時掌控 3A 遊戲與渲染時的核心溫度", "ケースファンの色を崩さず、GPU 側面ロゴの色だけで 3A ゲーム中の発熱を瞬時に把握できます");
    "gpu-silent-ice-guard" => Gpu, TemperatureSync, ["#E0F7FF", "#38BDF8", "#FF2E54"], &["GPU", "Reactive", "Nordic"], (72, 28, 100, 0, 86), cool_c: 32, hot_c: 75, gpu_only: true;
        name: ("低温静音守卫", "Silent Ice Guard", "低溫靜音守衛", "静音アイスガード");
        rec: ("水冷与大散热旗舰显卡优选，32–75°C 精细冰白转蔚蓝并在高载时红警提示", "Calibrated for water-cooled & triple-fan GPUs (32–75°C): frost white → sky blue → crimson alert", "水冷與大散熱旗艦顯示卡優選，32–75°C 精細冰白轉蔚藍並在高載時紅警提示", "水冷・大型クーラー搭載 GPU 向けの 32–75°C 精密レンジ。氷白→空青→高負荷時のみ紅警告");
        tip: ("日常低载保持淡雅冰白毫不刺眼，仅当显卡接近 75°C 警戒线时转为醒目绯红提醒", "Stays serene frost-white during quiet browsing and only shifts to crimson near the 75°C ceiling", "日常低載保持淡雅冰白毫不刺眼，僅當顯示卡接近 75°C 警戒線時轉為醒目緋紅提醒", "普段の静音稼働時は穏やかな氷白を保ち、75°C 付近に迫った時だけ鮮やかに警告します");
    "gpu-lava-load-meter" => Gpu, TemperatureSync, ["#6366F1", "#A855F7", "#F59E0B"], &["GPU", "Reactive", "Cyberpunk"], (85, 36, 100, 0, 78), temp_source: TempSource::CpuLoad, cool_c: 30, hot_c: 90, gpu_only: true;
        name: ("算力负载熔炉", "Compute Load Forge", "算力負載熔爐", "演算ロード・フォージ");
        rec: ("编译、AI 推理与视频导出监控，随 30–90% 系统算力负载由靛紫渐变为熔金", "Maps 30–90% compute load onto your GPU bar—shifting smoothly from indigo through violet to amber", "編譯、AI 推理與影片匯出監控，隨 30–90% 系統算力負載由靛紫漸變為熔金", "ビルドや AI 推論、書き出し作業に。30–90% の演算負荷に応じて藍紫から溶岩ゴールドへ変貌");
        tip: ("采用系统负载曲线驱动，即使散热极佳温度不高也能直观感知后台高并发运算进度", "Driven by live load utilization so you can spot heavy background workloads even on cool loops", "採用系統負載曲線驅動，即使散熱極佳溫度不高也能直覺感知後台高併發運算進度", "温度ではなく負荷率で駆動するため、冷却性能が高く温度が上がらない環境でも稼働状況が一目瞭然");
    "gpu-bass-reactor" => Gpu, AudioReactive, ["#00F5FF", "#A855F7", "#EC4899"], &["GPU", "Reactive", "Cyberpunk"], (90, 58, 100, 0, 64), audio_sensitivity: 115, gpu_only: true;
        name: ("显卡声波反应堆", "GPU Bass Reactor", "顯示卡聲波反應堆", "GPU ベース・リアクター");
        rec: ("听歌与影音律动神器，仅让显卡灯条随系统鼓点节奏实时呼吸跃动", "Turns your GPU lightbar into a crisp WASAPI beat reactor (115% gain) while fans stay calm", "聽歌與影音律動神器，僅讓顯示卡燈條隨系統鼓點節奏即時呼吸躍動", "音楽再生や MV 鑑賞に。ケースファンは落ち着いたまま GPU バーだけが低音ビートに連動します");
        tip: ("115% 灵敏度专为显卡短灯条优化；若播放器音量偏小可进一步上调至 135–150%", "115% audio gain is tuned for punchy GPU lightbar response—raise to 135–150% for low volume", "115% 靈敏度專為顯示卡短燈條優化；若播放器音量偏小可進一步上調至 135–150%", "感度 115% は GPU バーで弾む絶妙値。小音量再生時は 135–150% まで上げると反応が増します");
    "gpu-cyber-katana" => Gpu, NeonPulse, ["#FF007F", "#00F0FF", "#160826"], &["GPU", "Cyberpunk"], (90, 48, 110, 0, 52), gpu_only: true;
        name: ("赛博武士刃", "Cyber Katana", "賽博武士刃", "サイバー刀");
        rec: ("霓虹赛博机箱点睛之笔，激光洋红与电光青蓝在显卡刃口凌厉交替", "Laser-magenta and electric-cyan blade pulses engineered for cybernetic GPU showcases", "霓虹賽博機殼點睛之筆，雷射洋紅與電光青藍在顯示卡刃口凌厲交替", "サイバーパンク筐体の主役に。レーザーマゼンタと電撃シアンが刃のように鋭く交差します");
        tip: ("52% 柔和度保留利落刀锋对比，将柔和度调低至 35% 会呈现更具侵略性的霓虹闪切感", "52% Smoothness preserves crisp edge contrast; lower to 35% for razor-sharp neon flashes", "52% 柔和度保留俐落刀鋒對比，將柔和度調低至 35% 會呈現更具侵略性的霓虹閃切感", "なめらかさ 52% でシャープな刃先を維持。35% 付近にするとさらに鋭いフラッシュ感になります");
    "gpu-plasma-arc" => Gpu, PlasmaFlow, ["#E0F7FF", "#00C2FF", "#0A2463"], &["GPU", "Cyberpunk", "Nordic"], (86, 34, 94, 14, 80), gpu_only: true;
        name: ("电弧核聚变", "Arc Reactor", "電弧核融合", "アーク・リアクター");
        rec: ("科幻反应堆视觉核心，冰白电弧与深钴等离子体在显卡中央蓄能涌动", "Sci-fi core aesthetic—luminous arc white and cobalt plasma surging across the GPU bar", "科幻反應堆視覺核心，冰白電弧與深鈷電漿體在顯示卡中央蓄能湧動", "SF リアクター風のエネルギー核。白熱アークと深海コバルトのプラズマが GPU 中央で脈打ちます");
        tip: ("配黑灰/银白金属显卡装甲极具机械感，开启 Gamma 2.2 让深蓝暗部层次更加立体", "Looks unmistakable on gunmetal or silver shrouds; Gamma 2.2 deepens the cobalt core contrast", "配黑灰/銀白金屬顯示卡裝甲極具機械感，開啟 Gamma 2.2 讓深藍暗部層次更加立體", "ガンメタやシルバー筐体の GPU に抜群の重厚感。ガンマ 2.2 で深藍の陰影が引き締まります");
    "gpu-hyper-violet" => Gpu, Comet, ["#C084FC", "#7C3AED", "#1E103C"], &["GPU", "Cyberpunk", "Vaporwave"], (88, 46, 108, 0, 54), gpu_only: true;
        name: ("超维紫电", "Hyper Violet", "超維紫電", "ハイパーバイオレット");
        rec: ("紫黑高能主机专属灯效，电光薰衣草与深渊紫彗星沿显卡灯带疾驰", "High-energy purple-black rigs—electric lavender and deep amethyst comets streak across your GPU", "紫黑高能主機專屬燈效，電光薰衣草與深淵紫彗星沿顯示卡燈帶疾馳", "黒紫ゲーミング構成に。鮮やかなラベンダーと深紫の彗星が GPU ライトバーを疾走します");
        tip: ("长条形显卡灯带效果尤为惊艳；开启反转可自由切换紫电从左向右或从右向左划过", "Shines on full-length GPU lightbars; toggle Reverse to flip the violet comet direction", "長條形顯示卡燈帶效果尤為驚豔；開啟反轉可自由切換紫電從左向右或從右向左劃過", "横長ライトバー搭載 GPU で真価を発揮。流れ反転で彗星の進行方向を自在に切り替えられます");
    "gpu-acid-venom" => Gpu, GradientFlow, ["#A3FF12", "#10B981", "#052E16"], &["GPU", "Cyberpunk", "Nature"], (85, 38, 100, 16, 74), gpu_only: true;
        name: ("毒液酸绿", "Acid Venom", "毒液酸綠", "アシッドヴェノム");
        rec: ("生化机甲与暗黑绿装主机，高饱和荧光酸绿与翡翠毒液流光奔涌", "Bio-mech & dark-green showcase builds with toxic acid-lime and emerald gradient flow", "生化機甲與暗黑綠裝主機，高飽和螢光酸綠與翡翠毒液流光奔湧", "バイオメカ・黒緑ビルドに。鮮烈なアシッドライムとエメラルドが脈打つように流れます");
        tip: ("深森绿底色（#052E16）让亮酸绿更具通透立体感，搭配黑曜隐匿风扇反差极佳", "The deep forest base (#052E16) makes acid lime pop—pairs sharply with dark stealth fans", "深森綠底色（#052E16）讓亮酸綠更具通透立體感，搭配黑曜隱匿風扇反差極佳", "深緑ベース（#052E16）が鮮やかなライムを際立たせます。暗いステルスファンと相性抜群");
    "gpu-crimson-samurai" => Gpu, Breathing, ["#FF2E54", "#B91C1C", "#18050A"], &["GPU", "Stealth"], (78, 26, 100, 0, 86), gpu_only: true;
        name: ("绯红浪人", "Crimson Samurai", "緋紅浪人", "緋紅の浪人");
        rec: ("黑红硬朗风格显卡灯效，沉稳绯红与深赤暗影缓慢吐纳不张扬", "Brooding black-and-red GPU style—refined crimson breathing with deep obsidian shadows", "黑紅硬朗風格顯示卡燈效，沉穩緋紅與深赤暗影緩慢吐納不張揚", "重厚な黒赤構成向けの GPU 演出。気品ある深紅と漆黒の陰影が落ち着いて呼吸します");
        tip: ("78% 亮度兼顾红光质感与护眼平衡，夜间玩单机大作时可将亮度降至 55% 更显沉稳", "78% balances rich crimson punch without harshness; lower to 55% for late-night story games", "78% 亮度兼顧紅光質感與護眼平衡，夜間玩單機大作時可將亮度降至 55% 更顯沉穩", "輝度 78% で重厚さと見やすさを両立。深夜のソロゲームでは 55% に落とすとさらに渋く映えます");
    "gpu-neon-outrun" => Gpu, GradientFlow, ["#FF4ECD", "#FF9F1C", "#3A0CA3"], &["GPU", "Vaporwave"], (86, 36, 98, 16, 76), gpu_only: true;
        name: ("落日飙车 84", "Outrun '84", "落日飆車 84", "アウトラン '84");
        rec: ("80 年代合成波与复古霓虹公路主题，落日粉、琥珀橙与霓紫顺滑流淌", "Retro 80s synthwave GPU glow blending neon magenta, sunset amber, and royal ultraviolet", "80 年代合成波與復古霓虹公路主題，落日粉、琥珀橙與霓紫順滑流淌", "80 年代シンセウェーブ気分に。ネオンピンク・夕陽オレンジ・深い紫が滑らかに流れます");
        tip: ("单点 LED 显卡也会完整循环三色复古色调；与「蒸汽波日落」风扇组合尤为协调", "Cycles smoothly across all 3 synthwave stops even on 1-LED GPUs—pairs naturally with Vaporwave fans", "單點 LED 顯示卡也會完整循環三色復古色調；與「蒸汽波日落」風扇組合尤為協調", "単灯 GPU でも 3 色が綺麗に循環。ケースファンを「ヴェイパーサンセット」にすると統一感抜群");
    "gpu-quantum-prism" => Gpu, RainbowWave, ["#00E5FF", "#A855F7", "#EC4899"], &["GPU", "Vaporwave"], (80, 28, 88, 16, 84), gpu_only: true;
        name: ("量子光谱", "Quantum Prism", "量子光譜", "クォンタムプリズム");
        rec: ("高级感显卡彩虹方案，80% 亮度配 28% 从容流速呈现光学棱镜折射质感", "Studio-refined GPU rainbow wave at 80% brightness and calm 28% speed—sleek optical prism sheen", "高級感顯示卡彩虹方案，80% 亮度配 28% 從容流速呈現光學稜鏡折射質感", "上品な GPU レインボー。輝度 80%・速度 28% の落ち着いた流れで光学プリズムのような輝きに");
        tip: ("刻意压低转速告别刺眼跑马灯；若想更快展示全色谱可将速度调至 40–48%", "Intentionally paced slow to avoid cheap rainbow flicker; bump Speed to 40–48% for brisker sweeps", "刻意壓低轉速告別刺眼跑馬燈；若想更快展示全色譜可將速度調至 40–48%", "あえて低速に抑えて安っぽい点滅感を排除。もう少し動きを出したい時は速度 40–48% が目安");
    "gpu-holo-cycle" => Gpu, ColorCycle, ["#38BDF8", "#F472B6", "#34D399"], &["GPU", "Vaporwave"], (78, 30, 100, 0, 88), gpu_only: true;
        name: ("全息幻彩环", "Hologram Cycle", "全息幻彩環", "ホログラムサイクル");
        rec: ("专为单区/整条同步显卡灯效优化，丝滑遍历全色环如全息镀膜般温润流转", "Tailored for single-zone & logo GPU LEDs—glides smoothly through the full holographic spectrum", "專為單區/整條同步顯示卡燈效優化，絲滑遍歷全色環如全息鍍膜般溫潤流轉", "単ゾーン・ロゴ LED 搭載 GPU に最適化。ホログラム塗装のように滑らかに全色相を巡ります");
        tip: ("Color Cycle 让整块显卡灯牌同步匀变无断层，30% 速度配合 88% 柔和度极具质感", "Color Cycle shifts the entire GPU emblem seamlessly—30% Speed and 88% Smoothness stay effortless", "Color Cycle 讓整塊顯示卡燈牌同步勻變無斷層，30% 速度配合 88% 柔和度極具質感", "色相循環は GPU ロゴ全体がムラなく美しく移り変わります。速度 30%・なめらかさ 88% が王道");
    "gpu-champagne-gold" => Gpu, Breathing, ["#FFE8A3", "#D4AF37", "#3D2B07"], &["GPU", "Cozy Desk", "Minimal"], (68, 22, 100, 0, 90), gpu_only: true;
        name: ("香槟鎏金", "Champagne Gold", "香檳鎏金", "シャンパンゴールド");
        rec: ("黑金奢华主机与胡桃木桌面点睛，68% 香槟暖金配古铜暗底轻奢呼吸", "Luxury black-and-gold or walnut builds—68% champagne gold breathing gently over bronze shadow", "黑金奢華主機與胡桃木桌面點睛，68% 香檳暖金配古銅暗底輕奢呼吸", "黒金ラグジュアリーやウォールナットデスクに。68% のシャンパンゴールドが優雅に呼吸します");
        tip: ("金色系高度依赖 Gamma 2.2 校正以避免偏黄偏绿；开启后呈现纯正高级香槟鎏金", "Gold tones rely on Gamma 2.2 to avoid looking greenish—keep Gamma enabled for true champagne warmth", "金色系高度依賴 Gamma 2.2 校正以避免偏黃偏綠；開啟後呈現純正高級香檳鎏金", "ゴールド発色はガンマ 2.2 オンが鍵。緑みを抑え、気品あるシャンパンの輝きを忠実に再現します");
    "gpu-frost-diamond" => Gpu, Starlight, ["#FFFFFF", "#BAE6FD", "#0F172A"], &["GPU", "Nordic", "Minimal"], (74, 30, 102, 0, 72), gpu_only: true;
        name: ("冰晶钻白", "Frost Diamond", "冰晶鑽白", "フロストダイヤ");
        rec: ("白色旗舰显卡与水钻风灯条，纯白与冰蓝星芒细碎闪烁如切面水晶", "Crystal-cut white & silver GPU shrouds with pure diamond and frost-blue starlight glints", "白色旗艦顯示卡與水鑽風燈條，純白與冰藍星芒細碎閃爍如切面水晶", "ホワイト旗艦 GPU やクリスタル調バーに。純白と氷青の星屑がカットダイヤのように煌めきます");
        tip: ("调低柔和度至 50% 可强化钻石切面的清脆微闪感；搭配白色机箱清透不发黄", "Lower Smoothness to 50% for sharper crystal facets; stays crisp ice-white inside white builds", "調低柔和度至 50% 可強化鑽石切面的清脆微閃感；搭配白色機殼清透不發黃", "なめらかさ 50% 付近でより繊細なクリスタルの煌めきに。白筐体でも黄ばみのない透明感です");
    "gpu-rose-quartz" => Gpu, AuroraSilk, ["#FFC8DD", "#FF8FAB", "#590D22"], &["GPU", "Cozy Desk", "Nature"], (70, 24, 90, 14, 88), gpu_only: true;
        name: ("玫瑰石英", "Rose Quartz", "玫瑰石英", "ローズクォーツ");
        rec: ("粉色与浅色主题装机优选，樱粉与蔷薇玫瑰在深莓底色上如玉石丝滑流转", "Pastel & white-pink GPU builds with silky petal pink and rose quartz over deep berry velvet", "粉色與淺色主題裝機優選，櫻粉與薔薇玫瑰在深莓底色上如玉石絲滑流轉", "ピンク・ホワイト系ビルドの GPU に。桜ピンクとローズクォーツが宝石のように滑らかに揺らぎます");
        tip: ("70% 亮度保留柔粉的温润饱和度，配合 88% 高柔和度呈现天然玫瑰石英的温润光泽", "70% Brightness and 88% Smoothness preserve creamy rose saturation without clipping into white", "70% 亮度保留柔粉的溫潤飽和度，配合 88% 高柔和度呈現天然玫瑰石英的溫潤光澤", "輝度 70%・なめらかさ 88% が最も上品。白飛びを防ぎ天然ローズクォーツの艶を再現します");
    "gpu-midnight-obsidian" => Gpu, Breathing, ["#64748B", "#1E293B", "#090D16"], &["GPU", "Stealth", "Minimal"], (22, 16, 100, 0, 95), gpu_only: true;
        name: ("暗影潜行", "Shadow Stealth", "暗影潛行", "シャドウステルス");
        rec: ("极致低调与夜间观影专享，仅保留 22% 灰蓝微光勾勒显卡轮廓绝不抢镜", "Ultra-stealth GPU silhouette—22% slate breathing subtly outlines your card with zero glare", "極致低調與夜間觀影專享，僅保留 22% 灰藍微光勾勒顯示卡輪廓絕不搶鏡", "究極の控えめ美学・夜間視聴に。22% のスレート微光が GPU 輪郭だけを静かに浮かび上がらせます");
        tip: ("95% 柔和度配合 16% 超缓速呼吸几乎无存在感，是既想保留一点质感又怕刺眼时的理想选择", "95% Smoothness at 16% Speed feels whisper-quiet—ideal when you want subtle presence without glare", "95% 柔和度配合 16% 超緩速呼吸幾乎無存在感，是既想保留一點質感又怕刺眼時的理想選擇", "なめらかさ 95%・速度 16% でほとんど意識させない静謐さ。完全消灯より少しだけ質感を残したい時に");
    "gpu-amber-forge" => Gpu, CyberFire, ["#FFD166", "#F95700", "#3D0C02"], &["GPU", "Cozy Desk"], (82, 36, 112, 16, 68), gpu_only: true;
        name: ("熔岩余烬", "Molten Ember", "熔岩餘燼", "モルテン・エンバー");
        rec: ("暖橙工业风与黑橙主机显卡焦点，金黄炉火与深褐余烬在散热装甲间轻柔摇曳", "Forged amber-and-ember firelight flickering warmly across matte-black GPU armor", "暖橙工業風與黑橙主機顯示卡焦點，金黃爐火與深褐餘燼在散熱裝甲間輕柔搖曳", "黒橙ビルドやインダストリアル系に。黄金の炎と深い熾火が GPU クーラー間で温かく揺らめきます");
        tip: ("与「暖木书桌」或「炉火微醺」风扇绝配；想更温和可将亮度微降至 65%", "Pairs effortlessly with Kyoto Warm Desk or Hearth fans; dim to 65% for gentler evening warmth", "與「暖木書桌」或「爐火微醺」風扇絕配；想更溫和可將亮度微降至 65%", "暖木デスクや暖炉ファンと好相性。夜間に落ち着かせたい時は輝度 65% 付近が心地よいです");
    "gpu-deep-ocean" => Gpu, PlasmaFlow, ["#38BDF8", "#1D4ED8", "#091029"], &["GPU", "Nature", "Nordic"], (74, 24, 88, 14, 86), gpu_only: true;
        name: ("深海幽蓝", "Abyssal Sapphire", "深海幽藍", "アビサルサファイア");
        rec: ("冷静沉稳的深海蓝宝石流光，天蓝、宝蓝与午夜深蓝如暗流静谧涌动", "Calm abyssal sapphire plasma flow weaving sky blue, royal cobalt, and deep ocean midnight", "冷靜沉穩的深海藍寶石流光，天藍、寶藍與午夜深藍如暗流靜謐湧動", "静謐な深海サファイアの液態フロー。空青とロイヤルブルーが深い群青に溶け合います");
        tip: ("24% 舒缓流速久看不累，适合长时间编程、建模或全天候常驻显卡灯效", "24% flow speed stays effortless to live with all day—ideal for coding, 3D work, and clean builds", "24% 舒緩流速久看不累，適合長時間開發、建模或全天候常駐顯示卡燈效", "速度 24% の穏やかな揺らぎで長時間見ても疲れず、開発・制作環境の常駐 GPU 光に最適です");
    "gpu-matcha-zen" => Gpu, AuroraSilk, ["#BBF7D0", "#4ADE80", "#14532D"], &["GPU", "Nature", "Cozy Desk"], (64, 22, 88, 14, 88), gpu_only: true;
        name: ("京都抹茶", "Matcha Zen", "京都抹茶", "京都抹茶");
        rec: ("绿植与原木治愈桌面专属，嫩叶抹茶与森绿丝绸为显卡注入清新禅意", "Organic botanical desk accent—soft matcha mist and forest green silk flowing calmly across your GPU", "綠植與原木治癒桌面專屬，嫩葉抹茶與森綠絲綢為顯示卡注入清新禪意", "観葉植物や木目デスクに寄り添う癒やし系。若葉の抹茶色と深森グリーンが静かに揺らぎます");
        tip: ("64% 柔和亮度还原自然叶绿质感，不会像荧光绿那样刺眼，白天夜间同样舒适", "64% Brightness keeps matcha organic and soothing rather than neon—comfortable day or night", "64% 柔和亮度還原自然葉綠質感，不會像螢光綠那樣刺眼，白天夜間同樣舒適", "輝度 64% でネオン感を抑えた自然な抹茶発色に。昼夜を問わず目に優しい落ち着きです");
    "gpu-stealth-off" => Gpu, Off, ["#1E293B", "#0F172A", "#020617"], &["GPU", "Stealth", "Minimal"], (0, 15, 100, 0, 90), gpu_only: true;
        name: ("显卡纯黑熄灯", "GPU Blackout", "顯示卡純黑熄燈", "GPU ブラックアウト");
        rec: ("一键仅关闭显卡 LED（完全保留机箱风扇灯效），彻底消除显卡标牌反光", "Turns off ONLY your GPU LED while keeping case fans lit—zero badge glare on OLED screens", "一鍵僅關閉顯示卡 LED（完全保留機殼風扇燈效），徹底消除顯示卡標牌反光", "ケースファンの光を保ったまま GPU LED のみを完全消灯。画面へのロゴ映り込みをゼロにします");
        tip: ("纯黑关闭后显卡灯区进入 0% CPU 休眠，随时点击任意显卡专属方案即可瞬间唤醒点亮", "Puts GPU RGB into 0% CPU sleep; click any other GPU Exclusive preset anytime to relight instantly", "純黑關閉後顯示卡燈區進入 0% CPU 休眠，隨時點擊任意顯示卡專屬方案即可瞬間喚醒點亮", "消灯中は GPU ゾーンが CPU 0% で完全休止。他の GPU 専用プリセットを押せば即座に再点灯します");

    // 51..=72: Community-inspired whole-rig classics
    "wled-pacifica" => Ambient, PlasmaFlow, ["#006B8F", "#00E5CC", "#03182B"], &["Nature", "Nordic"], (80, 28, 92, 20, 86);
        name: ("太平洋浪涌", "Pacifica Waves", "太平洋浪湧", "パシフィカ・ウェーブ");
        rec: ("致敬经典 WLED Pacifica 海浪，深海碧青与水漾蓝在午夜潮汐中层叠涌动", "Inspired by classic WLED Pacifica—layered deep ocean teal and aqua swells over midnight navy", "致敬經典 WLED Pacifica 海浪，深海碧青與水漾藍在午夜潮汐中層疊湧動", "名作 WLED Pacifica 着想。深いオーシャンティールとアクアの波が夜の海のように重なり合います");
        tip: ("柔和度 85% 以上配 20% 区域相位差，能让多把风扇呈现连绵起伏的潮汐波浪感", "Keep Smoothness ≥ 85% with 20% Zone Phase so ocean swells roll smoothly across every fan", "柔和度 85% 以上配 20% 區域相位差，能讓多顆風扇呈現連綿起伏的潮汐波浪感", "なめらかさ 85% 以上・位相差 20% で、全ファンを横断する穏やかな潮のうねりを再現します");
    "wled-lava" => Gaming, CyberFire, ["#FF3B00", "#FF9900", "#260700"], &["Cyberpunk", "Cozy Desk"], (86, 44, 110, 22, 68);
        name: ("火山熔岩", "Molten Lava", "火山熔岩", "モルテン・ラバ");
        rec: ("经典 FastLED/WLED 熔岩调色，炽红岩浆与流金火星在玄武炭黑中翻涌", "Classic WLED/FastLED magma palette—searing ember red and molten gold over charcoal rock", "經典 FastLED/WLED 熔岩調色，熾紅岩漿與流金火星在玄武炭黑中翻湧", "定番 WLED/FastLED 溶岩パレット。灼熱の赤と溶融ゴールドが黒曜の闇に脈打ちます");
        tip: ("提高波纹密度至 110–125% 可增强岩浆裂缝对比，夜间可将亮度调降至 60%", "Raise Wave Scale to 110–125% for sharper magma fissures; trim Brightness to 60% at night", "提高波紋密度至 110–125% 可增強岩漿裂縫對比，夜間可將亮度調降至 60%", "波形スケール 110–125% で溶岩の亀裂感が際立ちます。夜間は輝度 60% 前後が快適です");
    "wled-forest" => Ambient, AuroraSilk, ["#10B981", "#84CC16", "#06281E"], &["Nature", "Cozy Desk"], (74, 26, 88, 18, 86);
        name: ("幽林苔藓", "Mystic Forest", "幽林苔蘚", "ミスティックフォレスト");
        rec: ("原木绿植与自然系桌搭，翡翠绿与嫩芽青柠在幽深松林间轻缓漫射", "Botanical and wood-accent desks—emerald foliage and lime leaf drifting over deep pine", "原木綠植與自然系桌搭，翡翠綠與嫩芽青檸在幽深松林間輕緩漫射", "観葉植物や木製デスクに調和。エメラルドと若葉ライムが深い松林のように揺らめきます");
        tip: ("开启 Gamma 2.2 并保持 68–76% 亮度，可保留森林深松暗部的通透层次", "Keep Gamma 2.2 on at 68–76% brightness to preserve lush emerald-to-pine shadow depth", "開啟 Gamma 2.2 並保持 68–76% 亮度，可保留森林深松暗部的通透層次", "ガンマ 2.2 オン＋輝度 68–76% で、森の深い陰影と瑞々しい葉緑のコントラストが活きます");
    "wled-pastel-dream" => Ambient, GradientFlow, ["#7BF1A8", "#C8B6FF", "#FFCAD4"], &["Cozy Desk", "Vaporwave"], (70, 28, 95, 18, 86);
        name: ("马卡龙柔彩", "Pastel Macaron", "馬卡龍柔彩", "パステルマカロン");
        rec: ("白色海景房与奶油风桌搭，薄荷青、薰衣草紫与蜜桃粉柔和流转", "White showcase builds and soft pastel desks—mint, lavender, and peach flowing effortlessly", "白色海景房與奶油風桌搭，薄荷青、薰衣草紫與蜜桃粉柔和流轉", "ホワイト筐体や淡色デスクに最適。ミント・ラベンダー・ピーチが優しく溶け合います");
        tip: ("浅粉马卡龙系建议亮度维持 65–72%，避免拉满过曝导致三色融为惨白", "Stay around 65–72% brightness so soft mint, lilac, and peach remain clearly distinct", "淺粉馬卡龍系建議亮度維持 65–72%，避免拉滿過曝導致三色融為慘白", "パステル系は輝度 65–72% に抑えると白飛びせず、3 色の繊細な甘さが保たれます");
    "wled-cloud-sky" => WorkFocus, AuroraSilk, ["#38BDF8", "#E0F2FE", "#1D4ED8"], &["Nordic", "Nature"], (72, 22, 84, 16, 88);
        name: ("晴空云海", "Sky Clouds", "晴空雲海", "スカイクラウド");
        rec: ("日间清爽办公与北欧白机箱，晴空天蓝、卷云柔白与湛蓝苍穹缓流", "Bright daytime work and white builds—crisp sky blue, cloud white, and azure silk", "日間清爽辦公與北歐白機殼，晴空天藍、卷雲柔白與湛藍蒼穹緩流", "日中の作業や白基調 PC に。澄んだ空色と雲の白、深い青空が穏やかに流れます");
        tip: ("将速度保持在 20–26% 如云卷云舒，工作时毫无视觉干扰", "Keep Speed at 20–26% for tranquil cloud drift that never distracts during focus work", "將速度保持在 20–26% 如雲捲雲舒，工作時毫無視覺干擾", "速度 20–26% で雲がゆっくり流れるような静けさになり、集中作業を妨げません");
    "wled-sakura-breeze" => Ambient, Starlight, ["#FF8FAB", "#FFE5EC", "#4A153B"], &["Nature", "Cozy Desk"], (68, 30, 96, 0, 68);
        name: ("夜樱星芒", "Sakura Starlight", "夜櫻星芒", "夜桜スターライト");
        rec: ("夜樱星芒落瓣氛围，柔粉花瓣与淡绯星光在暮紫夜色中轻盈闪烁", "Evening sakura starlight—blossom pink and pale petal glints twinkling over dusk plum", "夜櫻星芒落瓣氛圍，柔粉花瓣與淡緋星光在暮紫夜色中輕盈閃爍", "夜桜の花びらのような星屑演出。淡い桜色の煌めきが暮れ紫の背景に舞います");
        tip: ("微调柔和度在 60–75% 之间可自由切换落瓣闪烁锐度，夜间 55% 亮度最显温柔", "Adjust Smoothness between 60–75% to tune petal sparkle crispness; 55% feels dreamy at night", "微調柔和度在 60–75% 之間可自由切換落瓣閃爍銳度，夜間 55% 亮度最顯溫柔", "なめらかさ 60–75% で瞬きの繊細さを自在に調整。夜間は輝度 55% が優美です");
    "wled-ocean-coral" => Ambient, GradientFlow, ["#FF6B6B", "#06D6A0", "#073B4C"], &["Nature", "Vaporwave"], (82, 32, 96, 20, 80);
        name: ("深海珊瑚", "Coral Reef", "深海珊瑚", "コーラルリーフ");
        rec: ("热带珊瑚礁明快撞色，活力珊瑚红与松石青在深海碧蓝间轻快流淌", "Vibrant tropical reef palette—warm coral and turquoise gliding across abyssal teal", "熱帶珊瑚礁明快撞色，活力珊瑚紅與松石青在深海碧藍間輕快流淌", "南国のサンゴ礁を思わせる彩り。鮮やかなコーラルとターコイズが深海に映えます");
        tip: ("波纹密度 90–105% 配 20% 区域相位差，红青互补色在每组风扇上自然交替", "Set Wave Scale to 90–105% with 20% Zone Phase for balanced coral-and-turquoise ripples", "波紋密度 90–105% 配 20% 區域相位差，紅青互補色在每組風扇上自然交替", "波形スケール 90–105%・位相差 20% で、珊瑚色とターコイズがリズミカルに交差します");
    "wled-party-neon" => Gaming, NeonPulse, ["#FF007F", "#00D4FF", "#6D28D9"], &["Cyberpunk", "Vaporwave"], (90, 56, 112, 0, 56);
        name: ("霓虹派对", "Neon Party", "霓虹派對", "ネオンパーティー");
        rec: ("高能电竞与夜间派对灯效，品红、电光蓝与紫外光脉冲节拍炸裂", "High-energy esports and party vibes—hot magenta, electric blue, and UV neon pulses", "高能電競與夜間派對燈效，品紅、電光藍與紫外光脈衝節拍炸裂", "高揚感あふれるゲーミング＆パーティー演出。マゼンタ・電光ブルー・UV が弾けます");
        tip: ("将柔和度保持在 50–60% 凸显脉冲锐度，开启反转可切换机箱光束行进方向", "Keep Smoothness around 50–60% for punchy neon hits; toggle Reverse to flip travel direction", "將柔和度保持在 50–60% 凸顯脈衝銳度，開啟反轉可切換機殼光束行進方向", "なめらかさ 50–60% でキレのあるパルスに。反転トグルで光の進行方向も切り替え可能です");
    "wled-c9-holiday" => Ambient, ColorCycle, ["#EF4444", "#FACC15", "#10B981"], &["Cozy Desk", "Vaporwave"], (76, 28, 100, 18, 82);
        name: ("复古彩灯", "Vintage C9", "復古彩燈", "ヴィンテージ C9");
        rec: ("经典 WLED C9 复古玻璃灯串质感，暖红、琥珀金与松绿柔和轮转", "Classic WLED C9 vintage bulb glow—warm red, golden amber, and festive emerald cycling", "經典 WLED C9 復古玻璃燈串質感，暖紅、琥珀金與松綠柔和輪轉", "懐かしの C9 電球カラーを着想。温かな赤・ゴールド・エメラルドが穏やかに巡ります");
        tip: ("26–32% 缓速轮转保留复古灯串温暖氛围，不会变成刺眼跑马灯", "Keep Speed at 26–32% for cozy vintage bulb warmth without frantic strobe flashes", "26–32% 緩速輪轉保留復古燈串溫暖氛圍，不會變成刺眼跑馬燈", "速度 26–32% の穏やかな循環で、レトロ電球ならではの温かみを上品に楽しめます");
    "signal-synthwave-84" => Gaming, GradientFlow, ["#FF2A85", "#00F0FF", "#2E1065"], &["Cyberpunk", "Vaporwave"], (88, 42, 102, 20, 72);
        name: ("合成波 84", "Synthwave '84", "合成波 84", "シンセウェーブ '84");
        rec: ("致敬 SignalRGB 与经典 80s 合成波美学，霓虹粉、激光青与复古深紫交织", "Iconic 80s retro-future synthwave—neon pink, laser cyan, and deep arcade purple flow", "致敬 SignalRGB 與經典 80s 合成波美學，霓虹粉、雷射青與復古深紫交織", "80 年代シンセウェーブの王道配色。ネオンピンク・レーザーシアン・深紫が流麗に交差します");
        tip: ("搭配深色玻璃侧板与 85–90% 亮度，复古霓虹网格层次感立现", "Shines behind tinted glass at 85–90% brightness with 20% Zone Phase for arcade depth", "搭配深色玻璃側板與 85–90% 亮度，復古霓虹網格層次感立現", "スモークガラス筐体に輝度 85–90% で映える配色。位相差 20% でレトロな立体感が増します");
    "signal-cyber-ice" => Gaming, Comet, ["#E0FBFC", "#00B4D8", "#03045E"], &["Cyberpunk", "Nordic"], (86, 52, 104, 0, 58);
        name: ("赛博寒冰", "Cyber Ice", "賽博寒冰", "サイバーアイス");
        rec: ("极寒科幻风彗星流光，冰晶白与极地青光束在深钴蓝底色上疾驰", "Cryogenic sci-fi comet trails—glacier white and ice cyan streaking over deep cobalt", "極寒科幻風彗星流光，冰晶白與極地青光束在深鈷藍底色上疾馳", "極寒 SF スタイルの彗星トレイル。氷晶ホワイトと氷青が深いコバルトブルーを駆け抜けます");
        tip: ("出厂 0% 相位差让风扇与显卡同步触发冰蓝彗星，调高柔和度可延长冷光尾焰，也可按需调高相位差错峰接力", "0% Zone Phase synchronizes ice comet bursts across fans and GPU; raise Smoothness for longer trails or add Zone Phase for staggered relays", "出廠 0% 相位差讓風扇與顯示卡同步觸發冰藍彗星，調高柔和度可延長冷光尾焰，也可按需調高相位差錯峰接力", "初期値の位相差 0% でファンと GPU の氷彗星が完全同期。なめらかさを上げると氷の残光が伸びます");
    "signal-matcha-milk" => WorkFocus, Breathing, ["#84CC16", "#FEF3C7", "#14532D"], &["Nature", "Cozy Desk"], (58, 20, 95, 0, 90);
        name: ("抹茶拿铁", "Matcha Latte", "抹茶拿鐵", "抹茶ラテ");
        rec: ("文艺咖啡馆与日系原木桌面，清甜抹茶绿与奶泡米白温柔缓息", "Calm Japanese cafe desk aesthetic—fresh matcha green and warm cream slow breathing", "文藝咖啡館與日系原木桌面，清甜抹茶綠與奶泡米白溫柔緩息", "和モダン・木目デスクに寄り添う抹茶ラテ。若葉グリーンとクリーム色が穏やかに呼吸します");
        tip: ("55–62% 低眩光亮度配合 90% 柔和度，长时间码字或阅读清新护眼", "55–62% brightness with 90% Smoothness stays gentle on eyes during long coding sessions", "55–62% 低眩光亮度配合 90% 柔和度，長時間碼字或閱讀清新護眼", "輝度 55–62%・なめらかさ 90% で目に優しく、長時間の読書や開発作業を心地よく支えます");
    "signal-sunset-drive" => Cinema, AuroraSilk, ["#FB923C", "#F43F5E", "#3B0764"], &["Vaporwave", "Cozy Desk"], (74, 30, 92, 20, 84);
        name: ("落日飞车", "Sunset Drive", "落日飛車", "サンセットドライブ");
        rec: ("黄昏海岸公路与观影放松氛围，柑橘夕阳、玫瑰晚霞与暮紫丝绸漫游", "Coastal twilight cruising and evening chill—tangerine sun, rose dusk, and violet silk", "黃昏海岸公路與觀影放鬆氛圍，柑橘夕陽、玫瑰晚霞與暮紫絲綢漫遊", "黄昏の海辺ドライブと映画の夜に。夕焼けオレンジ・ローズ・暮れ紫が絹のように流れます");
        tip: ("关灯观影时将亮度微调至 45–55%，暖橙过渡至深紫营造高级电影感", "Dim to 45–55% for movie nights to turn tangerine and twilight plum into warm cinema bias light", "關燈觀影時將亮度微調至 45–55%，暖橙過渡至深紫營造高級電影感", "映画鑑賞時は輝度 45–55% に落とすと、夕焼けから夜紫への上質なシアター光になります");
    "signal-abyss-purple" => Cinema, PlasmaFlow, ["#A855F7", "#6366F1", "#120624"], &["Cyberpunk", "Stealth"], (72, 34, 96, 22, 78);
        name: ("深渊紫电", "Abyssal Volt", "深淵紫電", "アビサルボルト");
        rec: ("暗黑深邃与神秘紫电桌面，幻影紫与靛蓝液态能量在暗虚空中流转", "Deep dark-room ambiance—phantom violet and indigo plasma flowing through void darkness", "暗黑深邃與神秘紫電桌面，幻影紫與靛藍液態能量在暗虛空中流轉", "ダーク空間に映える深淵バイオレット。紫とインディゴのプラズマが闇の中に揺らぎます");
        tip: ("开启 Gamma 2.2 可让暗虚空底色更纯净深邃，搭配黑化硬件质感绝佳", "Enable Gamma 2.2 so the #120624 void shadows stay ink-deep behind stealth black components", "開啟 Gamma 2.2 可讓暗虛空底色更純淨深邃，搭配黑化硬體質感絕佳", "ガンマ 2.2 オンで深紫の暗部が引き締まり、ブラック基調パーツと抜群の調和を見せます");
    "icue-visor-red" => Gaming, Comet, ["#FF1744", "#B91C1C", "#1A0308"], &["Cyberpunk", "Stealth"], (88, 56, 108, 0, 52);
        name: ("骑士扫描红", "Crimson Visor", "騎士掃描紅", "クリムゾンバイザー");
        rec: ("致敬 Corsair iCUE 经典 Visor 扫描光轨，激光猩红在黑曜装甲间凌厉穿梭", "Inspired by classic iCUE Visor—laser crimson comet sweeping sharply across obsidian", "致敬 Corsair iCUE 經典 Visor 掃描光軌，雷射猩紅在黑曜裝甲間凌厲穿梭", "名作 iCUE Visor 着想。レーザー深紅の走査光が漆黒の筐体をシャープに駆け巡ります");
        tip: ("保持低柔和度 45–55% 呈现利落扫描光头，0% 相位差让风扇与显卡同步闪耀，也可按需调高相位差形成接力巡航", "Keep Smoothness at 45–55% for a crisp visor head; 0% Zone Phase locks GPU and fans in unison (raise Zone Phase for staggered patrols)", "保持低柔和度 45–55% 呈現俐落掃描光頭，0% 相位差讓風扇與顯示卡同步閃耀，也可按需調高相位差形成接力巡航", "なめらかさ 45–55% で鋭い走査ヘッドを維持。位相差 0% で GPU とファンが同時発光します");
    "icue-emerald-pulse" => Gaming, NeonPulse, ["#00E676", "#00BFA5", "#052E16"], &["Cyberpunk", "Nature"], (86, 48, 105, 0, 60);
        name: ("翡翠脉冲", "Emerald Pulse", "翡翠脈衝", "エメラルドパルス");
        rec: ("赛博绿洲与 GeForce 信仰主机，高亮翡翠绿与湖青脉动穿透玻璃侧板", "Vibrant green gaming rigs—electric emerald and teal pulses surging over deep moss", "賽博綠洲與 GeForce 信仰主機，高亮翡翠綠與湖青脈動穿透玻璃側板", "グリーン系ゲーミング構成に。鮮やかなエメラルドとティールの鼓動が力強く響きます");
        tip: ("速度 45–55% 与 0% 同步相位差让风扇与显卡同频跃动，夜间可降至 65% 亮度", "45–55% Speed with 0% lockstep Zone Phase keeps fans and GPU pulsing together; dim to 65% for late sessions", "速度 45–55% 與 0% 同步相位差讓風扇與顯示卡同頻躍動，夜間可降至 65% 亮度", "速度 45–55%・位相差 0% でファンと GPU が揃って躍動。深夜は輝度 65% が快適です");
    "icue-cotton-candy" => Ambient, Breathing, ["#F472B6", "#60A5FA", "#4C1D95"], &["Vaporwave", "Cozy Desk"], (68, 22, 96, 0, 90);
        name: ("棉花糖梦境", "Cotton Candy", "棉花糖夢境", "コットンキャンディ");
        rec: ("人气粉蓝治愈系桌搭，甜粉与晴空淡蓝在柔和紫影中轻缓呼吸", "Fan-favorite pastel pink and baby blue breathing softly against velvet violet", "人氣粉藍治癒系桌搭，甜粉與晴空淡藍在柔和紫影中輕緩呼吸", "定番人気のピンク＆ベビーブルー。柔らかな紫を添えて甘く穏やかに呼吸します");
        tip: ("90% 柔和度让粉蓝呼吸过渡如云朵般绵密，适合浅色桌面全天开启", "90% Smoothness melts pink into baby blue seamlessly—an effortless all-day pastel glow", "90% 柔和度讓粉藍呼吸過渡如雲朵般綿密，適合淺色桌面全天開啟", "なめらかさ 90% でピンクと水色が雲のように溶け合い、白系デスクの常時演出に最適です");
    "icue-solar-eclipse" => Cinema, AuroraSilk, ["#F59E0B", "#D97706", "#1C1004"], &["Cozy Desk", "Stealth"], (66, 24, 88, 18, 86);
        name: ("日蚀金环", "Solar Eclipse", "日蝕金環", "ソーラーエクリプス");
        rec: ("黑金奢华主机与暗室沉浸氛围，日冕琥珀金环在暗褐天幕中缓缓晕染", "Black-and-gold luxury builds—corona gold and amber silk emerging from eclipse shadow", "黑金奢華主機與暗室沉浸氛圍，日冕琥珀金環在暗褐天幕中緩緩暈染", "黒×ゴールド構成に極上の品格を。コロナゴールドと琥珀が日食の闇から静かに滲み出ます");
        tip: ("60–68% 亮度配 Gamma 2.2 能呈现厚重金属琥珀金，避免过亮偏黄", "60–68% brightness with Gamma 2.2 gives rich metallic gold instead of pale yellow", "60–68% 亮度配 Gamma 2.2 能呈現厚重金屬琥珀金，避免過亮偏黃", "輝度 60–68%＋ガンマ 2.2 で、白浮きしない重厚なメタリックゴールドに仕上がります");
    "nanoleaf-northern" => Ambient, PlasmaFlow, ["#22D3EE", "#34D399", "#4338CA"], &["Nordic", "Nature"], (80, 28, 90, 20, 84);
        name: ("纳米北境", "Nanoleaf Borealis", "奈米北境", "ナノリーフ極光");
        rec: ("致敬 Nanoleaf Northern Lights 氛围墙，极地青、翡翠绿与极夜靛紫液态流动", "Inspired by Nanoleaf Northern Lights—aurora cyan, emerald, and polar indigo plasma", "致敬 Nanoleaf Northern Lights 氛圍牆，極地青、翡翠綠與極夜靛紫液態流動", "Nanoleaf Northern Lights 着想。オーロラシアン・翡翠・極夜インディゴが優雅に揺らぎます");
        tip: ("波纹密度 85–95% 让每把风扇清晰展现青绿紫三段极光过渡", "Keep Wave Scale at 85–95% so cyan, emerald, and polar violet blend organically on every ring", "波紋密度 85–95% 讓每顆風扇清晰展現青綠紫三段極光過渡", "波形スケール 85–95% で各ファンにシアン・緑・紫の 3 色オーロラが美しく映えます");
    "nanoleaf-hearth" => Cinema, CyberFire, ["#FF7B00", "#FFB703", "#2B1204"], &["Cozy Desk"], (72, 38, 112, 20, 72);
        name: ("暖炉壁火", "Amber Hearth", "暖爐壁火", "アンバー暖炉");
        rec: ("秋冬季温馨书房与原木机箱，暖橘炉火与琥珀烛光在深橡木底色上摇曳", "Warm autumn lounge and wood-front cases—amber flame and candlelight over deep oak", "秋冬季溫馨書房與原木機殼，暖橘爐火與琥珀燭光在深橡木底色上搖曳", "ウッドパネル筐体や冬の書斎に。温かなオレンジと燭光の琥珀が心地よく揺らめきます");
        tip: ("速度 34–40% 最接近真实柴火呼吸节奏，深夜伴读可把亮度调至 50%", "Speed 34–40% mimics natural fireplace embers; dim to 50% for cozy late-night reading", "速度 34–40% 最接近真實柴火呼吸節奏，深夜伴讀可把亮度調至 50%", "速度 34–40% で本物の暖炉に近い揺らぎに。深夜の読書時は輝度 50% がおすすめです");
    "nanoleaf-cyber-mint" => WorkFocus, GradientFlow, ["#2DD4BF", "#67E8F9", "#0F292E"], &["Nordic", "Minimal"], (70, 28, 94, 18, 84);
        name: ("赛博薄荷", "Cyber Mint", "賽博薄荷", "サイバーミント");
        rec: ("极简科技感与现代洁净桌面，清冽薄荷绿、冰青与深岩青干净流动", "Clean modern tech desks—crisp mint, ice cyan, and deep slate gliding effortlessly", "極簡科技感與現代潔淨桌面，清冽薄荷綠、冰青與深岩青乾淨流動", "モダンで清潔感あるデスクに。爽やかなミントと氷シアンが深みあるスレートに映えます");
        tip: ("70% 亮度与 28% 慢速流光既具科技辨识度，又能维持全天清爽不刺眼", "70% brightness at 28% speed keeps your setup crisp and modern without harsh glare", "70% 亮度與 28% 慢速流光既具科技辨識度，又能維持全天清爽不刺眼", "輝度 70%・速度 28% で爽やかなテック感を保ちつつ、長時間の作業でも目が疲れません");
    "desk-warm-studio" => WorkFocus, Static, ["#FFD9A0", "#FFF3DC", "#784414"], &["Cozy Desk", "Minimal"], (46, 20, 100, 0, 92);
        name: ("建筑师暖白", "Studio 3200K", "建築師暖白", "スタジオ 3200K");
        rec: ("极简建筑师桌搭与夜间护眼，3200K 温润常亮暖白零闪烁、零 CPU 占用", "Architect desk minimalism—flicker-free 3200K warm studio white using 0% CPU", "極簡建築師桌搭與夜間護眼，3200K 溫潤恆亮暖白零閃爍、零 CPU 佔用", "建築家デスク向けの 3200K 電球色ホワイト。ちらつき無し・CPU 負荷 0% で穏やかに点灯");
        tip: ("开启 Gamma 2.2 可精准还原 3200K 暖白质感，搭配木质/铝制桌面极具设计感", "Enable Gamma 2.2 for true 3200K tungsten warmth—pairs effortlessly with wood and aluminum", "開啟 Gamma 2.2 可精準還原 3200K 暖白質感，搭配木質/鋁製桌面極具設計感", "ガンマ 2.2 オンで上質な 3200K 暖白色を忠実再現。木材やアルミ素材と好相性です");

    // 73..=80: Additional GPU-Exclusive lightbar presets
    "gpu-glacier-white" => Gpu, Static, ["#EEF6FF", "#CBD5E1", "#334155"], &["GPU", "Nordic", "Minimal"], (62, 20, 100, 0, 92), gpu_only: true;
        name: ("显卡雪域白", "GPU Glacier White", "顯示卡雪域白", "GPU 氷河ホワイト");
        rec: ("白色与银灰旗舰显卡专属，纯净冰川雪白常亮勾勒散热装甲线条", "Crisp icy glacier white static illumination tailored for white and silver GPU shrouds", "白色與銀灰旗艦顯示卡專屬，純淨冰川雪白恆亮勾勒散熱裝甲線條", "白・シルバー系 GPU 向けの澄んだ氷河ホワイト単色点灯。シュラウドの造形美を引き立てます");
        tip: ("62% 纯白既通透又不刺眼，且纯色常亮不占用任何后台渲染资源", "62% brightness keeps glacier white crisp without blowing out badges—0% render overhead", "62% 純白既通透又不刺眼，且純色恆亮不佔用任何背景渲染資源", "輝度 62% でロゴの白飛びを防ぎつつ透明感を演出。単色点灯のため負荷は 0% です");
    "gpu-emerald-core" => Gpu, Breathing, ["#00E676", "#047857", "#022C22"], &["GPU", "Nature"], (82, 26, 100, 0, 88), gpu_only: true;
        name: ("显卡翡翠核心", "GPU Emerald Core", "顯示卡翡翠核心", "GPU エメラルドコア");
        rec: ("黑绿与信仰显卡灯条专属，高饱和翡翠绿核在深松影中沉稳呼吸", "Rich emerald reactor glow breathing calmly across your GPU shroud and lightbar", "黑綠與信仰顯示卡燈條專屬，高飽和翡翠綠核在深松影中沉穩呼吸", "漆黒の GPU に映える鮮やかなエメラルドの鼓動。深い森の陰影で力強く呼吸します");
        tip: ("点击仅切换显卡灯光，如需将整机风扇一同同步为翡翠风，请点击「同步全机」", "Styles only your GPU by default—use Sync All anytime to match your whole case", "點擊僅切換顯示卡燈光，如需將整機風扇一同同步為翡翠風，請點擊「同步全機」", "クリックで GPU のみ適用。ケース全体も揃えたい時は「全同期」ボタンを押してください");
    "gpu-vapor-prism" => Gpu, GradientFlow, ["#FF4D94", "#00F0FF", "#7C3AED"], &["GPU", "Vaporwave"], (86, 38, 100, 16, 78), gpu_only: true;
        name: ("显卡蒸汽棱镜", "GPU Vapor Prism", "顯示卡蒸汽稜鏡", "GPU ヴェイパープリズム");
        rec: ("霓虹粉、激光青与电光紫三色棱镜流光，赋予显卡侧标高辨识度焦点", "Neon pink, laser cyan, and electric violet prism flowing seamlessly across the GPU bar", "霓虹粉、雷射青與電光紫三色稜鏡流光，賦予顯示卡側標高辨識度焦點", "ネオンピンク・シアン・紫が流れるプリズム演出。GPU サイドバーを華やかに彩ります");
        tip: ("波纹密度 100% 恰好让单根显卡灯条同时呈现粉青紫三色霓虹梯度", "100% Wave Scale displays the full pink-cyan-violet spectrum cleanly along your GPU strip", "波紋密度 100% 恰好讓單根顯示卡燈條同時呈現粉青紫三色霓虹梯度", "波形スケール 100% で GPU バー 1 本に 3 色のネオングラデーションが綺麗に収まります");
    "gpu-solar-flare" => Gpu, AuroraSilk, ["#FFB703", "#FB8500", "#5C1900"], &["GPU", "Cozy Desk"], (86, 32, 92, 14, 82), gpu_only: true;
        name: ("显卡日冕金焰", "GPU Solar Flare", "顯示卡日冕金焰", "GPU ソーラーフレア");
        rec: ("黑金与性能怪兽显卡专属，炽金与日冕琥珀丝绸在灯条间缓缓流动", "Radiant solar gold and molten amber Aurora Silk tailored for flagship GPU lightbars", "黑金與性能怪獸顯示卡專屬，熾金與日冕琥珀絲綢在燈條間緩緩流動", "ハイエンド GPU の風格を高める太陽ゴールド。琥珀色の光帯が滑らかに流れます");
        tip: ("与冷白或暗岩机箱风扇混搭，能瞬间打造黑金对比视觉中心", "Pair with cool white or stealth dark fans to make this golden GPU flare the centerpiece", "與冷白或暗岩機殼風扇混搭，能瞬間打造黑金對比視覺中心", "白系や暗めのケースファンと合わせると、黄金に輝く GPU が主役として引き立ちます");
    "gpu-ocean-pulse" => Gpu, NeonPulse, ["#00E5FF", "#0284C7", "#082F49"], &["GPU", "Nordic"], (84, 44, 104, 0, 64), gpu_only: true;
        name: ("显卡深海脉动", "GPU Ocean Pulse", "顯示卡深海脈動", "GPU オーシャンパルス");
        rec: ("清冽电青与蔚蓝双色脉动，为显卡注入水冷般的冷静科技感", "Cool aquatic cyan and ocean blue pulses giving your GPU a liquid-cooled tech look", "清冽電青與蔚藍雙色脈動，為顯示卡注入水冷般的冷靜科技感", "水冷マシンのような冷却美。鮮やかなシアンとオーシャンブルーがリズミカルに脈打ちます");
        tip: ("44% 脉动节奏利落不急躁，调高柔和度至 80% 可变为舒缓深海呼吸", "44% speed gives a crisp pulse; raise Smoothness to 80% for a gentler oceanic swell", "44% 脈動節奏俐落不急躁，調高柔和度至 80% 可變為舒緩深海呼吸", "速度 44% で歯切れよい鼓動に。なめらかさ 80% に上げると穏やかな波打ちになります");
    "gpu-sakura-glow" => Gpu, Breathing, ["#FF8FAB", "#FB6F92", "#3B0D1D"], &["GPU", "Cozy Desk"], (68, 22, 96, 0, 90), gpu_only: true;
        name: ("显卡樱粉柔光", "GPU Sakura Glow", "顯示卡櫻粉柔光", "GPU 桜グロウ");
        rec: ("白粉与二次元装机显卡专属，樱花粉与蔷薇柔光如花瓣般轻缓吐息", "Delicate cherry-blossom pink breathing tuned specifically for white and pastel GPU builds", "白粉與柔和系裝機顯示卡專屬，櫻花粉與薔薇柔光如花瓣般輕緩吐息", "白・パステル構成の GPU に映える桜ピンクの優しい呼吸光。繊細な透明感を保ちます");
        tip: ("68% 柔和亮度配 90% 柔和度，避免樱粉在显卡导光条上过曝发白", "68% brightness with 90% Smoothness keeps petal pink luminous without turning pale", "68% 柔和亮度配 90% 柔和度，避免櫻粉在顯示卡導光條上過曝發白", "輝度 68%・なめらかさ 90% で、導光バーでも白飛びしない澄んだ桜色を実現します");
    "gpu-royal-amethyst" => Gpu, AuroraSilk, ["#C084FC", "#7E22CE", "#1E0B36"], &["GPU", "Cyberpunk"], (78, 28, 90, 16, 86), gpu_only: true;
        name: ("显卡皇家紫晶", "GPU Royal Amethyst", "顯示卡皇家紫晶", "GPU ロイヤルアメジスト");
        rec: ("高贵紫晶与深邃紫罗兰丝绸渐变，为全黑旗舰显卡增添沉稳神秘气质", "Regal amethyst and deep violet silk gliding smoothly across matte-black GPU armor", "高貴紫晶與深邃紫羅蘭絲綢漸層，為全黑旗艦顯示卡增添沉穩神秘氣質", "気品あるアメジストと深紫のオーロラ演出。ブラック筐体の GPU に静かな存在感を添えます");
        tip: ("开启 Gamma 2.2 可让皇家紫在低亮度区间依然晶莹饱满不偏蓝", "Keep Gamma 2.2 on so royal amethyst stays rich violet rather than shifting bluish", "開啟 Gamma 2.2 可讓皇家紫在低亮度區間依然晶瑩飽滿不偏藍", "ガンマ 2.2 オンにより青転びを防ぎ、宝石のように深い紫晶カラーを忠実に再現します");
    "gpu-audio-beat" => Gpu, AudioReactive, ["#00F0FF", "#EC4899", "#1E1B4B"], &["GPU", "Reactive", "Cyberpunk"], (90, 60, 100, 0, 64), audio_sensitivity: 115, gpu_only: true;
        name: ("显卡声浪节拍", "GPU Audio Beat", "顯示卡聲浪節拍", "GPU オーディオビート");
        rec: ("风扇保持静谧背景，仅让显卡灯条随系统音乐节拍实时迸发青粉声浪", "Turns your GPU lightbar alone into a live cyan-and-magenta WASAPI beat equalizer", "風扇保持靜謐背景，僅讓顯示卡燈條隨系統音樂節拍即時迸發青粉聲浪", "ケースファンをそのままに、GPU バーだけをシステム音声連動のビートメーター化します");
        tip: ("内置 115% 音频灵敏度适配日常听歌音量，听节奏电音时可在工作室按需微调", "Pre-tuned to 115% audio sensitivity for everyday music—fine-tune gain in Studio anytime", "內建 115% 音訊靈敏度適配日常聽歌音量，聽節奏電音時可在工作室按需微調", "普段の音量に合う感度 115% 設計。スタジオ画面でジャンルに合わせて微調整できます");

    // 81..=86: Additional dual-zone Fan+GPU contrasting presets
    "dual-ice-and-fire" => Gaming, GradientFlow, ["#00E5FF", "#3B82F6", "#0F172A"], &["Cyberpunk", "Nordic", "GPU"], (80, 34, 95, 20, 80), gpu_effect_override: Some(gpu_override!(CyberFire, ["#FF4500", "#F59E0B", "#2A0800"], (90, 46, 108, 14, 64)));
        name: ("冰火双擎", "Ice & Fire Dual", "冰火雙擎", "アイス＆ファイア双極");
        rec: ("机箱风扇冰川蓝流光配显卡炽焰熔岩，双区冷暖能量剧烈碰撞", "Glacier blue gradient fans contrasted against a blazing molten-lava GPU lightbar", "機殼風扇冰川藍流光配顯示卡熾焰熔岩，雙區冷暖能量劇烈碰撞", "氷河ブルーのケースファンと灼熱ラバの GPU を対比させた高コントラスト双極構成");
        tip: ("一键自动拆分风扇与显卡双区灯效，进入工作室即可分别精调冷区与热区亮度", "Automatically splits fans and GPU into dual zones—fine-tune cool and hot sides in Studio", "一鍵自動拆分風扇與顯示卡雙區燈效，進入工作室即可分別精調冷區與熱區亮度", "ファンと GPU を自動で独立制御。スタジオ画面で氷側・炎側それぞれの輝度を微調整できます");
    "dual-mint-violet" => Ambient, AuroraSilk, ["#2DD4BF", "#06B6D4", "#0A262E"], &["Vaporwave", "Nordic", "GPU"], (76, 36, 90, 0, 84), gpu_effect_override: Some(gpu_override!(NeonPulse, ["#A855F7", "#EC4899", "#1E0936"], (88, 36, 104, 0, 68)));
        name: ("薄荷紫影", "Mint & Violet Dual", "薄荷紫影", "ミント＆バイオレット");
        rec: ("机箱薄荷青丝绸环绕，显卡以霓虹紫品脉冲跃动成为视觉焦点", "Fresh mint-cyan Aurora Silk fans framing a vivid neon violet & magenta GPU accent", "機殼薄荷青絲綢環繞，顯示卡以霓虹紫品脈衝躍動成為視覺焦點", "爽やかなミントシアンのファンに、鮮やかなネオン紫の GPU アクセントを重ねた配色");
        tip: ("薄荷青与紫罗兰互补高级感十足，白色与黑色海景房机箱均能轻松驾驭", "Complementary mint and neon violet looks designer-grade inside both white and black cases", "薄荷青與紫羅蘭互補高級感十足，白色與黑色海景房機殼均能輕鬆駕馭", "ミントと紫の補色コントラストが美しく、白筐体・黒筐体のどちらにも映えます");
    "dual-sakura-sky" => Ambient, AuroraSilk, ["#38BDF8", "#60A5FA", "#172554"], &["Cozy Desk", "Nature", "GPU"], (72, 24, 88, 0, 88), gpu_effect_override: Some(gpu_override!(Breathing, ["#FF758F", "#FFB3C6", "#3D0E1E"], (80, 24, 96, 0, 90)));
        name: ("樱空物语", "Sakura & Sky Dual", "櫻空物語", "桜と空の物語");
        rec: ("晴空蓝风扇衬托樱花粉显卡灯条，日系二次元与浅色海景房人气双拼", "Clear sky-blue Aurora Silk fans paired with a soft cherry-blossom pink breathing GPU", "晴空藍風扇襯托櫻花粉顯示卡燈條，清新淺色海景房人氣雙拼", "澄んだ空色のファンと桜ピンクの GPU が響き合う、白系・パステル構成の定番デュアル配色");
        tip: ("保持双区 70–80% 柔和亮度，蓝粉撞色清爽通透宛如春日晴空樱树", "70–80% brightness keeps the sky-blue and sakura-pink pairing airy and pastel-clean", "保持雙區 70–80% 柔和亮度，藍粉撞色清爽通透宛如春日晴空櫻樹", "両ゾーン 70–80% の程よい輝度で、青空と桜の透明感あふれるコントラストを楽しめます");
    "dual-stealth-emerald" => Minimal, Breathing, ["#334155", "#0F2933", "#060B12"], &["Stealth", "Minimal", "GPU"], (24, 22, 100, 0, 94), gpu_effect_override: Some(gpu_override!(AuroraSilk, ["#76B900", "#22C55E", "#06240B"], (86, 22, 92, 0, 84)));
        name: ("暗夜翡翠", "Stealth & GeForce Dual", "暗夜翡翠", "ステルス＆GeForce");
        rec: ("风扇 24% 哑光暗青隐匿退场，只让经典 GeForce 翡翠绿显卡在机箱正中绽放", "24% matte stealth slate fans letting crisp signature GeForce green (#76B900) shine on the GPU", "風扇 24% 啞光暗青隱匿退場，只讓經典 GeForce 翡翠綠顯示卡在機殼正中綻放", "ファンを 24% のマットな暗青に抑え、象徴的な GeForce グリーン（#76B900）の GPU を際立たせます");
        tip: ("全黑静音机箱与 RTX 旗舰卡的绝配方案，夜间观影与游戏均无多余光污染", "Built for blackout RTX builds—zero peripheral glare while spotlighting your graphics card", "全黑靜音機殼與 RTX 旗艦卡的絕配方案，夜間觀影與遊戲均無多餘光污染", "ブラック RTX 構成の理想解。余計な光を抑えつつ GPU の存在感を鮮やかに演出します");
    "dual-sunset-cyber" => Gaming, GradientFlow, ["#FB923C", "#F43F5E", "#3B071C"], &["Cyberpunk", "Vaporwave", "GPU"], (78, 40, 96, 0, 78), gpu_effect_override: Some(gpu_override!(NeonPulse, ["#00F0FF", "#3B82F6", "#091330"], (90, 40, 106, 0, 62)));
        name: ("落日赛博", "Sunset & Cyber Dual", "落日賽博", "サンセット＆サイバー");
        rec: ("风扇暖橘玫红落日流光，显卡则以激光电青脉冲破冰，复刻迈阿密赛博夜色", "Warm tangerine-rose sunset fans cut through by a laser-cyan & electric-blue GPU pulse", "風扇暖橘玫紅落日流光，顯示卡則以雷射電青脈衝破冰，復刻邁阿密賽博夜色", "夕焼けオレンジ＆ローズのファンに、レーザーシアンの GPU パルスが切り込むサイバー配色");
        tip: ("经典电影橙青色调双区实装，在工作室点击显卡区域可单独调整电青脉冲速度", "Classic cinema teal-and-orange split across your rig—select GPU in Studio to tune pulse pace", "經典電影橙青色調雙區實裝，在工作室點擊顯示卡區域可單獨調整電青脈衝速度", "映画定番のティール＆オレンジを筐体内で再現。スタジオで GPU 側パルス速度を自在に調整可");
    "dual-white-gold" => WorkFocus, Static, ["#F1F5F9", "#CBD5E1", "#475569"], &["Minimal", "Cozy Desk", "GPU"], (48, 22, 100, 0, 92), gpu_effect_override: Some(gpu_override!(Breathing, ["#F5B759", "#D97706", "#2E1904"], (76, 22, 96, 0, 90)));
        name: ("极简白金", "Porcelain & Gold Dual", "極簡白金", "ポーセリン＆ゴールド");
        rec: ("高定白金工业设计美学，风扇 48% 冰瓷纯白常亮配显卡香槟流金缓息", "Haute-minimalist build—48% pure porcelain white static fans with champagne-gold GPU glow", "高訂白金工業設計美學，風扇 48% 冰瓷純白恆亮配顯示卡香檳流金緩息", "洗練された白×金の造形美。48% の純白単色ファンにシャンパンゴールドの GPU が静かに息づきます");
        tip: ("专为白色/银铝创作者主机调校：风扇静态柔和衬托，显卡香槟金低调点睛", "Crafted for white and silver creator builds—serene static fans accented by warm gold GPU", "專為白色/銀鋁創作者主機調校：風扇靜態柔和襯托，顯示卡香檳金低調點睛", "白・アルミ筐体のクリエイター PC 向け。静かな白ファンと上品なゴールド GPU が調和します");

    // 87..=90: Snow-White & Pearl showcase builds (light & dark compatible)
    "glacier-pearl-white" => WorkFocus, Static, ["#F4F9FF", "#DCEBFF", "#94A3B8"], &["Nordic", "Minimal"], (58, 20, 100, 0, 92);
        name: ("冰川珍珠白", "Glacier Pearl White", "冰川珍珠白", "グレイシャーパール白");
        rec: ("雪白海景房与日间极简桌搭，58% 冰润珍珠白常亮通透匀净、零闪烁", "Crafted for Snow-White showcase rigs and crisp desks—58% pearlescent glacier white with zero flicker", "雪白海景房與日間極簡桌搭，58% 冰潤珍珠白恆亮通透勻淨、零閃爍", "ホワイト筐体や清潔感あるデスクに。58% の澄んだパールホワイトがちらつき無しで輝きます");
        tip: ("白色机箱保持 52–62% 亮度即可呈现细腻瓷釉质感，常亮静谧且无闪烁干扰", "Keep white cases at 52–62% for porcelain sheen without clipping—steady, crisp, and flicker-free", "白色機殼保持 52–62% 亮度即可呈現細膩瓷釉質感，恆亮靜謐且無閃爍干擾", "ホワイト筐体は輝度 52–62% が上品な白磁感の最適値。ちらつきの無い澄んだ静止光が続きます");
    "alabaster-ice-flow" => Ambient, AuroraSilk, ["#F8FAFC", "#BAE6FD", "#38BDF8"], &["Nordic", "Minimal"], (70, 24, 86, 18, 88);
        name: ("雪花石冰流", "Alabaster Ice Flow", "雪花石冰流", "アラバスター氷流");
        rec: ("白银与浅色玻璃机箱氛围之选，雪花石纯白与浅冰蓝如丝绸般轻缓涌动", "Luminous alabaster white gliding into frost sky blue—tailored for white builds and clear glass", "白銀與淺色玻璃機殼氛圍之選，雪花石純白與淺冰藍如絲綢般輕緩湧動", "白・シルバー筐体向けの静謐なフロー。雪花石の白から淡い氷青へ絹のように揺らめきます");
        tip: ("88% 高柔和度配合 65–72% 亮度让纯白与冰蓝层次分明，黑化机箱同样显得通透清冽", "88% Smoothness at 65–72% brightness keeps frost blue distinct on both Snow-White and Obsidian builds", "88% 高柔和度配合 65–72% 亮度讓純白與冰藍層次分明，黑化機殼同樣顯得通透清冽", "なめらかさ 88%・輝度 65–72% で白と氷青の陰影が際立ち、黒筐体でも澄んだ透明感が出ます");
    "porcelain-sakura" => Ambient, GradientFlow, ["#FFF1F2", "#FBCFE8", "#F472B6"], &["Cozy Desk", "Nature"], (66, 26, 92, 18, 88);
        name: ("瓷白樱舞", "Porcelain Sakura", "瓷白櫻舞", "白磁サクラ");
        rec: ("白粉治愈系与奶油桌面，瓷白底光与初樱嫩粉在扇环间温柔流转", "Soft porcelain white flowing into delicate cherry-blossom pink for white and pastel desk builds", "白粉治癒系與奶油桌面，瓷白底光與初櫻嫩粉在扇環間溫柔流轉", "白ピンク系・淡色デスクに最適。白磁の光と淡い初桜ピンクがファンを優雅に巡ります");
        tip: ("亮度维持 60–68% 可完整保留瓷白到樱粉的轻盈层次，开启 Gamma 2.2 粉调更温润", "Stay at 60–68% brightness with Gamma 2.2 on so porcelain and sakura pink stay airy and refined", "亮度維持 60–68% 可完整保留瓷白到櫻粉的輕盈層次，開啟 Gamma 2.2 粉調更溫潤", "輝度 60–68%＋ガンマ 2.2 で白飛びを防ぎ、白磁から桜色への繊細な移ろいを保ちます");
    "frost-crystal-pulse" => Minimal, Breathing, ["#F0F9FF", "#7DD3FC", "#0F172A"], &["Nordic", "Minimal"], (62, 22, 100, 0, 90);
        name: ("霜晶脉息", "Frost Crystal Pulse", "霜晶脈息", "フロストクリスタル");
        rec: ("洁净霜白与晶蓝同步缓息，白色极简装机与黑曜静音主机皆显冰晶质感", "Crisp frosted crystal white and ice blue breathing in lockstep—refined on both light and dark rigs", "潔淨霜白與晶藍同步緩息，白色極簡裝機與黑曜靜音主機皆顯冰晶質感", "澄んだ霜白とクリスタルブルーの同期ブリージング。白筐体にも黒筐体にも品よく調和します");
        tip: ("0% 区域相位差让全机风扇与显卡同频起落，夜间调低至 40% 亮度依然清透不刺眼", "0% Zone Phase keeps fans and GPU breathing in exact lockstep; trim to 40% for calm night use", "0% 區域相位差讓全機風扇與顯示卡同頻起落，夜間調低至 40% 亮度依然清透不刺眼", "位相差 0% で全ファンと GPU が完全同期呼吸。夜間は輝度 40% に落とすと一層静謐です");

    // 91..=96: Atmospheric & nature showcase scenes
    "pacific-bioluminescence" => Ambient, PlasmaFlow, ["#00F5D4", "#0284C7", "#04162B"], &["Nature", "Nordic"], (78, 28, 92, 20, 86);
        name: ("太平洋荧光海", "Pacific Bioluminescence", "太平洋螢光海", "太平洋バイオルミ");
        rec: ("深海荧光蓝眼泪奇观，秘境海青与深洋蔚蓝在午夜潮汐间液态涌动", "Glowing coastal bioluminescent cyan and ocean cerulean surging smoothly over abyssal indigo", "深海螢光藍眼淚奇觀，秘境海青與深洋蔚藍在午夜潮汐間液態湧動", "夜の海に輝く発光プランクトンの情景。神秘的なシアンと深海ブルーが滑らかに揺らめきます");
        tip: ("保持 20% 区域相位差与 86% 柔和度，让荧光海浪在多组风扇间连绵接力", "Keep 20% Zone Phase and 86% Smoothness so glowing sea tides roll naturally across every fan bank", "保持 20% 區域相位差與 86% 柔和度，讓螢光海浪在多組風扇間連綿接力", "位相差 20%・なめらかさ 86% で、筐体全体に連なる夜の潮騒のような流れを楽しめます");
    "autumn-maple-dusk" => Cinema, AuroraSilk, ["#FB923C", "#DC2626", "#3B0A0A"], &["Nature", "Cozy Desk"], (68, 26, 88, 18, 86);
        name: ("秋枫暮色", "Autumn Maple Dusk", "秋楓暮色", "秋楓の夕暮れ");
        rec: ("京都红叶黄昏与胡桃木桌面，暖橘夕阳、枫叶丹红与暮褐丝绸交织", "Warm autumn maple crimson and dusk tangerine silk—crafted for walnut desks and cozy cinema nights", "京都紅葉黃昏與胡桃木桌面，暖橘夕陽、楓葉丹紅與暮褐絲綢交織", "秋の京都とウォールナット机に映える配色。夕焼けオレンジと紅葉の深紅が穏やかに流れます");
        tip: ("观影时将亮度微降至 45–55% 并开启 Gamma 2.2，红枫暖调沉稳醇厚且无屏面反光", "Dim to 45–55% with Gamma 2.2 on for movie nights to unlock deep velvet maple tones without glare", "觀影時將亮度微降至 45–55% 並開啟 Gamma 2.2，紅楓暖調沉穩醇厚且無屏面反光", "映画鑑賞時は輝度 45–55%＋ガンマ 2.2 で、映り込みの無い深みある紅葉トーンに整います");
    "alpine-pine-mist" => WorkFocus, AuroraSilk, ["#A7F3D0", "#059669", "#06231B"], &["Nature", "Nordic"], (64, 22, 86, 16, 88);
        name: ("阿尔卑斯松雾", "Alpine Pine Mist", "阿爾卑斯松霧", "アルプス松霧");
        rec: ("清新护眼办公与自然极简桌搭，晨雾浅翠与雪松常青缓缓舒展", "Tranquil mountain mist and alpine pine silk—gentle, eye-friendly green illumination for deep work", "清新護眼辦公與自然極簡桌搭，晨霧淺翠與雪松常青緩緩舒展", "目に優しい自然派ワーク環境向け。朝霧の淡緑と常緑パインが静かに広がる集中アンビエント");
        tip: ("22% 舒缓流速配 64% 亮度长看不腻，搭配白色或原木机箱清新治愈", "22% speed at 64% brightness stays effortless all day—pairs beautifully with white or wood cases", "22% 舒緩流速配 64% 亮度長看不膩，搭配白色或原木機殼清新治癒", "速度 22%・輝度 64% で長時間作業も疲れにくく、白筐体やウッドパネルに心地よく馴染みます");
    "sahara-amber-mirage" => Cinema, GradientFlow, ["#FDE047", "#EA580C", "#431407"], &["Nature", "Cozy Desk"], (72, 28, 88, 18, 84);
        name: ("撒哈拉琥珀蜃影", "Sahara Amber Mirage", "撒哈拉琥珀蜃影", "サハラ琥珀ミラージュ");
        rec: ("电影级暖沙金与赤陶落日宽幅流光，为暗室观影与黑金主机注入史诗氛围", "Cinematic desert gold, burnt terracotta, and warm umber sweeping smoothly across your chassis", "電影級暖沙金與赤陶落日寬幅流光，為暗室觀影與黑金主機注入史詩氛圍", "壮大な砂漠の夕陽を思わせる映画調グラデーション。黄金と赤土色が重厚に流れます");
        tip: ("波纹密度 80–90% 呈现宽阔沙丘光带，夜间调至 48–56% 亮度更显温润高级", "80–90% Wave Scale gives sweeping dune gradients; dim to 48–56% at night for rich golden warmth", "波紋密度 80–90% 呈現寬闊沙丘光帶，夜間調至 48–56% 亮度更顯溫潤高級", "波形スケール 80–90% で広大な光の帯に。夜間は輝度 48–56% に抑えると気品が増します");
    "lavender-twilight" => Cinema, PlasmaFlow, ["#DDD6FE", "#8B5CF6", "#1E1B4B"], &["Nature", "Cozy Desk"], (62, 24, 90, 18, 88);
        name: ("薰衣草暮光", "Lavender Twilight", "薰衣草暮光", "ラベンダートワイライト");
        rec: ("柔雾薰衣草与静谧暮紫液态交融，浅色白机箱与深色暗室均显温柔高级", "Velvet lavender mist dissolving into twilight indigo—soothing across both white and dark builds", "柔霧薰衣草與靜謐暮紫液態交融，淺色白機殼與深色暗室均顯溫柔高級", "柔らかなラベンダーと夕暮れの藍紫が溶け合う静謐な演出。白・黒どちらの筐体にも優美です");
        tip: ("62% 亮度保持淡紫轻盈通透，开启 Gamma 2.2 让深蓝暗部不发灰", "62% brightness keeps pastel lavender lush while Gamma 2.2 anchors the deep twilight indigo shadows", "62% 亮度保持淡紫輕盈通透，開啟 Gamma 2.2 讓深藍暗部不發灰", "輝度 62% で淡い紫の透明感を保ちつつ、ガンマ 2.2 が夜空の深藍を引き締めます");
    "coral-reef-shimmer" => Ambient, Starlight, ["#FB7185", "#2DD4BF", "#0B253A"], &["Nature", "Vaporwave"], (76, 32, 102, 0, 72);
        name: ("珊瑚海微光", "Coral Reef Shimmer", "珊瑚海微光", "サンゴ礁の煌めき");
        rec: ("热带珊瑚红与松石青在深海蓝底上点点闪烁，宛如阳光洒入海底珊瑚花园", "Sparkling living coral and lagoon turquoise starlight shimmering across deep marine blue", "熱帶珊瑚紅與松石青在深海藍底上點點閃爍，宛如陽光灑入海底珊瑚花園", "深海に差し込む光のように、珊瑚ピンクとターコイズの星屑が繊細に瞬くリゾート演出");
        tip: ("调低柔和度至 55% 星光更清脆灵动，调高至 85% 则化作柔和海底光斑", "Lower Smoothness to 55% for crisp sea-spray glints, or raise to 85% for soft underwater caustics", "調低柔和度至 55% 星光更清脆靈動，調高至 85% 則化作柔和海底光斑", "なめらかさ 55% で鮮やかな水面の煌めき、85% で柔らかな海底の揺らぎへと変化します");

    // 97..=102: Cyber, Sci-Fi, Gaming & Reactive showcase scenes
    "blade-runner-amber" => Cinema, CyberFire, ["#FCD34D", "#D97706", "#1C110A"], &["Cyberpunk", "Stealth"], (74, 34, 104, 18, 76);
        name: ("银翼琥珀", "Blade Runner Amber", "銀翼琥珀", "ブレードランナー琥珀");
        rec: ("新黑色电影赛博雨夜氛围，冷峻黑曜机箱中燃起琥珀霓光与炽金余焰", "Neo-noir rain-soaked cyberpunk warmth—amber tungsten embers glowing inside stealth obsidian rigs", "新黑色電影賽博雨夜氛圍，冷峻黑曜機殼中燃起琥珀霓光與熾金餘焰", "ネオノワール SF の雨夜を思わせる琥珀炎。漆黒の筐体で重厚なアンバー光が静かに揺らめきます");
        tip: ("搭配熏黑钢化玻璃与 60–74% 亮度最具电影胶片质感，速度 30–36% 沉稳不躁动", "Shines behind smoked glass at 60–74% brightness and 30–36% speed for moody neo-noir depth", "搭配燻黑強化玻璃與 60–74% 亮度最具電影膠片質感，速度 30–36% 沉穩不躁動", "スモークガラスに輝度 60–74%・速度 30–36% で映画フィルムのような渋い質感が際立ちます");
    "tron-legacy-grid" => Gaming, NeonPulse, ["#00E5FF", "#38BDF8", "#040B1A"], &["Cyberpunk", "Nordic"], (90, 52, 114, 0, 46);
        name: ("创战纪光网", "Tron Legacy Grid", "創戰紀光網", "トロン・レガシー網");
        rec: ("未来数字光网电竞氛围，锐利激光青与冰蓝能量束全机同步脉冲穿梭", "Futuristic digital grid energy—razor-sharp laser cyan and ice-blue beams pulsing in full lockstep", "未來數位光網電競氛圍，銳利雷射青與冰藍能量束全機同步脈衝穿梭", "未来の電子空間を再現。鋭いレーザーシアンと氷青パルスが筐体全体で完全同期発光します");
        tip: ("出厂 0% 相位差与 46% 柔和度呈现利落光轮轨迹，黑白双色机箱皆具强烈科幻辨识度", "0% Zone Phase and 46% Smoothness keep light-cycle edges razor-crisp on both black and white rigs", "出廠 0% 相位差與 46% 柔和度呈現俐落光輪軌跡，黑白雙色機殼皆具強烈科幻辨識度", "位相差 0%・なめらかさ 46% でシャープな光跡を維持。黒筐体にも白筐体にも鮮烈に映えます");
    "hologram-prism" => Ambient, RainbowWave, ["#67E8F9", "#C084FC", "#F472B6"], &["Vaporwave", "Nordic"], (76, 30, 88, 20, 86);
        name: ("全息棱镜光", "Hologram Prism", "全息稜鏡光", "ホログラムプリズム");
        rec: ("白银海景房高定全息彩虹，30% 从容慢速折射清透珠光棱镜光谱", "Refined holographic prism wave at calm 30% speed—tailored to sparkle inside white glass showcases", "白銀海景房高訂全息彩虹，30% 從容慢速折射清透珠光稜鏡光譜", "白・クリア筐体に映える上品なホログラム虹。速度 30% の優雅な流れで真珠光沢を演出します");
        tip: ("保持 80–90% 波纹密度与 86% 柔和度，让柔和彩虹光带如光学镀膜般顺滑展开", "80–90% Wave Scale with 86% Smoothness creates an iridescent optical coating rather than harsh strobe", "保持 80–90% 波紋密度與 86% 柔和度，讓柔和彩虹光帶如光學鍍膜般順滑展開", "波形スケール 80–90%・なめらかさ 86% で、派手すぎない光学プリズムのような光沢に整います");
    "synthwave-laser" => Reactive, AudioReactive, ["#FF0080", "#00F5FF", "#2B094C"], &["Reactive", "Cyberpunk", "Vaporwave"], (90, 58, 108, 0, 58), audio_sensitivity: 115;
        name: ("合成波激光律动", "Synthwave Laser", "合成波雷射律動", "シンセウェーブ光線");
        rec: ("电音派对与节奏游戏声控联动，随系统鼓点实时迸发洋红与激光青声浪", "Live WASAPI audio laser—explodes outward in hot magenta and laser cyan on every beat drop", "電音派對與節奏遊戲聲控聯動，隨系統鼓點即時迸發洋紅與雷射青聲浪", "EDM や音ゲーに最適。WASAPI 音声ピークに合わせてマゼンタとシアンの光波が炸裂します");
        tip: ("预调 115% 灵敏度与 58% 柔和度兼顾敏捷响应与顺滑回落，低音量听歌可提升至 135%", "Pre-tuned to 115% gain and 58% Smoothness for snappy beats; raise gain to 135% at quiet volumes", "預調 115% 靈敏度與 58% 柔和度兼顧敏捷響應與順滑回落，低音量聽歌可提升至 135%", "感度 115%・なめらかさ 58% でキレと余韻を両立。小音量時は感度 135% 付近がおすすめです");
    "mecha-unit-01" => Gaming, NeonPulse, ["#A855F7", "#84CC16", "#120621"], &["Cyberpunk"], (88, 50, 110, 0, 52);
        name: ("初号机紫绿", "Mecha Unit-01", "初號機紫綠", "初号機バイオレット");
        rec: ("经典机甲紫绿撞色电竞主题，霓虹紫罗兰与荧光初号绿同步高能爆发", "Iconic mecha violet and neon acid-lime colliding in lockstep pulses across fans and GPU", "經典機甲紫綠撞色電競主題，霓虹紫羅蘭與螢光初號綠同步高能爆發", "王道メカ配色の紫×ライムグリーン。ネオン紫と鮮緑パルスが筐体全体で力強く同調します");
        tip: ("0% 相位差让整机紫绿能量同步切换；搭配深黑机箱内部装甲层次感尤为震撼", "0% Zone Phase synchronizes purple-to-lime bursts across every zone—unmistakable in dark builds", "0% 相位差讓整機紫綠能量同步切換；搭配深黑機殼內部裝甲層次感尤為震撼", "位相差 0% で全ゾーンの紫と緑が完全同時切替。ブラック筐体で抜群のメカ存在感を放ちます");
    "hyperdrive-comet" => Gaming, Comet, ["#E0F2FE", "#3B82F6", "#090D24"], &["Cyberpunk", "Nordic"], (90, 62, 112, 0, 52);
        name: ("超空间跃迁彗星", "Hyperdrive Comet", "超空間躍遷彗星", "ハイパードライブ彗星");
        rec: ("科幻星际跃迁速度感，星芒冷白光头拖曳超蓝尾焰在灯环间高速疾驰", "Starship warp-speed streaks—brilliant star-white heads with hyper-blue comet tails racing at 62%", "科幻星際躍遷速度感，星芒冷白光頭拖曳超藍尾焰在燈環間高速疾馳", "ワープ航法のような疾走感。白熱する光頭とコバルトの尾を引く彗星が高速で駆け抜けます");
        tip: ("0% 相位差锁定风扇与显卡同步跃迁，调高柔和度至 70% 可拉长星际拖尾光迹", "0% Zone Phase locks GPU and fan warp surges together; raise Smoothness to 70% for longer trails", "0% 相位差鎖定風扇與顯示卡同步躍遷，調高柔和度至 70% 可拉長星際拖尾光跡", "位相差 0% で GPU とファンの閃光が一致。なめらかさ 70% で尾を引くワープ光跡が伸びます");

    // 103..=106: Minimal & Studio Focus scenes
    "warm-espresso-desk" => WorkFocus, Static, ["#E6B88A", "#B07D52", "#3B2314"], &["Cozy Desk", "Minimal"], (44, 20, 100, 0, 92);
        name: ("暖意浓缩咖啡", "Warm Espresso Desk", "暖意濃縮咖啡", "エスプレッソデスク");
        rec: ("胡桃木桌面与深夜专注书房，44% 醇厚咖啡暖棕静态柔光、柔和护眼零眩光", "Rich walnut-and-espresso tungsten glow at 44% static brightness—cozy, warm, and flicker-free", "胡桃木桌面與深夜專注書房，44% 醇厚咖啡暖棕靜態柔光、柔和護眼零眩光", "木目デスクや深夜の書斎に寄り添う 44% 暖色ブラウン。ちらつき無しで穏やかに点灯します");
        tip: ("请开启 Gamma 2.2 还原醇厚焦糖暖色，暗房写作或编程时 36–46% 亮度最舒适", "Enable Gamma 2.2 to preserve rich espresso warmth; 36–46% is the sweet spot for late-night focus", "請開啟 Gamma 2.2 還原醇厚焦糖暖色，暗房寫作或開發時 36–46% 亮度最舒適", "ガンマ 2.2 オンで深みのあるエスプレッソ色を実現。深夜作業は輝度 36–46% が快適です");
    "nordic-linen" => WorkFocus, Static, ["#F5EFE6", "#E2D9C8", "#78716C"], &["Nordic", "Minimal", "Cozy Desk"], (50, 20, 100, 0, 92);
        name: ("北欧亚麻白", "Nordic Linen", "北歐亞麻白", "ノルディックリネン");
        rec: ("白色极简机箱与自然日光工作台，50% 4000K 亚麻柔白常亮清爽不泛蓝", "Soft 4000K unbleached linen white at 50%—flattering inside Snow-White builds with zero blue harshness", "白色極簡機殼與自然日光工作台，50% 4000K 亞麻柔白恆亮清爽不泛藍", "白筐体と明るい作業デスク向け 4000K リネンホワイト。青みのない 50% 静止光で目に優しい設計");
        tip: ("静态柔和常亮能自然提亮白色硬件细节，又不抢占屏幕视觉重心，全天耐看舒适", "Serene static illumination gently highlights white hardware details without competing with your display", "靜態柔和恆亮能自然提亮白色硬體細節，又不搶佔螢幕視覺重心，全天耐看舒適", "穏やかな静止光が白いパーツの造形を優しく照らし、画面への集中を保ちます");
    "champagne-studio" => WorkFocus, AuroraSilk, ["#FDE6B8", "#D4AF37", "#423012"], &["Cozy Desk", "Minimal"], (54, 20, 86, 16, 90);
        name: ("香槟工作室", "Champagne Studio", "香檳工作室", "シャンパンスタジオ");
        rec: ("设计工作室与质感金属主机，54% 低调香槟流金以 20% 极缓丝绸流淌", "Refined creator studio lighting—54% champagne silk drifting serenely at 20% speed on white or black cases", "設計工作室與質感金屬主機，54% 低調香檳流金以 20% 極緩絲綢流淌", "クリエイター環境向けの上品なシャンパンゴールド。輝度 54%・速度 20% で静かに揺らめきます");
        tip: ("90% 柔和度配合 Gamma 2.2 呈现奢华香槟金属光泽，白铝与黑金主机皆百搭", "90% Smoothness with Gamma 2.2 yields true metallic champagne on both silver-white and obsidian rigs", "90% 柔和度配合 Gamma 2.2 呈現奢華香檳金屬光澤，白鋁與黑金主機皆百搭", "なめらかさ 90%＋ガンマ 2.2 で上品な金属光沢を再現。白アルミ・黒金どちらの筐体にも好相性");
    "graphite-focus" => Minimal, Static, ["#CBD5E1", "#64748B", "#0F172A"], &["Stealth", "Minimal"], (34, 15, 100, 0, 92);
        name: ("石墨专注灰", "Graphite Focus", "石墨專注灰", "グラファイト集中");
        rec: ("全黑低调静音主力机，34% 冷静石墨银灰静态勾勒机箱结构零干扰", "Monochrome architectural minimalism—34% graphite silver static glow for sleek obsidian builds", "全黑低調靜音主力機，34% 冷靜石墨銀灰靜態勾勒機殼結構零干擾", "ブラック構成の建築的な静けさ。34% のグラファイト銀灰が筐体ラインを控えめに浮かび上がらせます");
        tip: ("静态微光几乎无屏幕反光，深夜需要更隐匿时可直接压至 20–25% 亮度", "Subtle static sheen with near-zero reflection—trim down to 20–25% for pure stealth nights", "靜態微光幾乎無螢幕反光，深夜需要更隱匿時可直接壓至 20–25% 亮度", "映り込み極小の静かな単色光。さらに控えめにしたい深夜は輝度 20–25% が最適です");

    // 107..=110: Rich Dual-Zone Fan+GPU contrasting showcase scenes
    "dual-glacier-magma" => Gaming, PlasmaFlow, ["#E0F7FF", "#38BDF8", "#0C2D48"], &["Nordic", "Cyberpunk", "GPU"], (76, 36, 92, 18, 84), gpu_effect_override: Some(gpu_override!(CyberFire, ["#FDE047", "#F97316", "#3B0A02"], (90, 44, 108, 14, 66)));
        name: ("冰川熔岩双区", "Glacier & Magma Dual", "冰川熔岩雙區", "氷河＆マグマ双極");
        rec: ("风扇冰白苍蓝液态流光配显卡炽金熔岩火焰，雪白与黑曜主机皆可演绎冷热交锋", "Frost-white & glacier plasma fans colliding with an erupting molten-magma GPU—striking in light or dark cases", "風扇冰白蒼藍液態流光配顯示卡熾金熔岩火焰，雪白與黑曜主機皆可演繹冷熱交鋒", "氷白プラズマのケースファンと灼熱マグマの GPU を対比。白筐体でも黒筐体でも圧巻の対比美");
        tip: ("应用后自动开启双区独立控制，冷峻冰川风扇托起 90% 高能熔岩显卡成为全场核心", "Activates dual-zone automatically—calm glacier fans frame the blazing 90% magma GPU focal point", "套用後自動開啟雙區獨立控制，冷峻冰川風扇托起 90% 高能熔岩顯示卡成為全場核心", "自動でデュアルゾーン制御を有効化。冷徹な氷ファンの中央で 90% 輝度の溶岩 GPU が燃え上がります");
    "dual-sakura-midnight" => Ambient, AuroraSilk, ["#FFC2D4", "#F472B6", "#4A0E2E"], &["Nature", "Cozy Desk", "GPU"], (72, 24, 90, 0, 88), gpu_effect_override: Some(gpu_override!(Starlight, ["#E0E7FF", "#818CF8", "#0B1026"], (82, 24, 100, 0, 74)));
        name: ("夜樱星夜双区", "Sakura & Midnight Dual", "夜櫻星夜雙區", "夜桜＆ミッドナイト");
        rec: ("机箱风扇樱粉柔雾丝绸环绕，显卡灯条化作午夜靛蓝星尘微闪点缀中央", "Blossom-pink Aurora Silk fans framing a shimmering midnight-indigo starlight GPU centerpiece", "機殼風扇櫻粉柔霧絲綢環繞，顯示卡燈條化作午夜靛藍星塵微閃點綴中央", "桜ピンクのオーロラファンが、深藍に星屑が瞬くミッドナイト GPU を優美に引き立てます");
        tip: ("风扇与显卡共享 24% 优雅节拍与 0% 同步相位，兼具日系柔美与深邃夜空层次", "Fans and GPU share a serene 24% tempo and 0% lockstep phase—dreamy on both white and black builds", "風扇與顯示卡共享 24% 優雅節拍與 0% 同步相位，兼具日系柔美與深邃夜空層次", "ファンと GPU が速度 24%・位相差 0% で調和し、夜桜と星空の奥行きある世界観を描きます");
    "dual-emerald-gold" => Ambient, AuroraSilk, ["#34D399", "#059669", "#05261C"], &["Nature", "Cozy Desk", "GPU"], (74, 24, 88, 0, 86), gpu_effect_override: Some(gpu_override!(Breathing, ["#FFE8A3", "#D4AF37", "#362506"], (84, 24, 96, 0, 90)));
        name: ("祖母绿鎏金双区", "Emerald & Gold Dual", "祖母綠鎏金雙區", "エメラルド＆ゴールド");
        rec: ("轻奢复古祖母绿风扇丝绸衬托香槟鎏金显卡缓息，展厅级高级撞色", "Luxury emerald silk case fans elevating a breathing champagne-gold GPU bar for showroom polish", "輕奢復古祖母綠風扇絲綢襯托香檳鎏金顯示卡緩息，展廳級高級撞色", "気品あるエメラルドファンにシャンパンゴールド GPU の呼吸光を重ねたラグジュアリー双極配色");
        tip: ("开启 Gamma 2.2 可让祖母绿深影与香槟鎏金同样饱满通透，木纹与黑金机箱绝配", "Keep Gamma 2.2 on so deep emerald and champagne gold stay rich—ideal for wood-trim and dark rigs", "開啟 Gamma 2.2 可讓祖母綠深影與香檳鎏金同樣飽滿通透，木紋與黑金機殼絕配", "ガンマ 2.2 オンで深い緑と黄金の質感が格別。木目調パネルや黒金ビルドに極上の品格を添えます");
    "dual-cobalt-amber" => Gaming, GradientFlow, ["#60A5FA", "#1D4ED8", "#091330"], &["Cyberpunk", "Nordic", "GPU"], (78, 38, 96, 0, 80), gpu_effect_override: Some(gpu_override!(NeonPulse, ["#FBBF24", "#F97316", "#2E1202"], (90, 38, 106, 0, 62)));
        name: ("钴蓝琥珀双区", "Cobalt & Amber Dual", "鈷藍琥珀雙區", "コバルト＆アンバー");
        rec: ("深钴蓝机箱流光包裹炽热琥珀金显卡脉冲，高对比冷暖张力尽显硬核质感", "Deep cobalt-blue sweeping fans contrasted against punchy amber-gold GPU neon pulses", "深鈷藍機殼流光包裹熾熱琥珀金顯示卡脈衝，高對比冷暖張力盡顯硬核質感", "深いコバルトブルーのファン流光に、鮮烈なアンバーゴールドの GPU パルスが映える硬派構成");
        tip: ("蓝橙互补色视觉层次极强，双区 38% 同步节奏让整机在动感与秩序间完美平衡", "Complementary cobalt and amber create instant depth while matched 38% speed keeps motion cohesive", "藍橙互補色視覺層次極強，雙區 38% 同步節奏讓整機在動感與秩序間完美平衡", "青と橙の補色対比が際立ち、両ゾーン速度 38% の統一テンポで躍動感と秩序を両立します");

    // 111..=128: Additional GPU-Exclusive RTX lightbar scenes (total 50 GPU exclusives)
    "gpu-snow-pearl-rtx" => Gpu, Static, ["#F8FBFF", "#DCE8F7", "#64748B"], &["GPU", "Nordic", "Minimal"], (66, 20, 100, 0, 92), gpu_only: true;
        name: ("雪域珍珠 RTX", "Snow Pearl RTX", "雪域珍珠 RTX", "スノーパール RTX");
        rec: ("专为白色海景房与纯白 RTX 显卡精调，66% 珍珠雪白常亮勾勒纤净散热装甲", "Tailored for Snow-White builds & white RTX shrouds—66% pearlescent static glow with crisp clarity", "專為白色海景房與純白 RTX 顯示卡精調，66% 珍珠雪白恆亮勾勒纖淨散熱裝甲", "ホワイト筐体と白 RTX カード専用設計。66% の真珠ホワイト単色光が造形を美しく際立たせます");
        tip: ("纯净珍珠白常亮不发蓝不发黄；搭配浅色风冷或水冷冷头浑然一体", "Pure neutral pearl white static glow without tint—blends seamlessly into all-white showcase rigs", "純淨珍珠白恆亮不發藍不發黃；搭配淺色風冷或水冷冷頭渾然一體", "黄ばみや青みのない純粋な真珠ホワイト静止点灯。白基調パーツと完璧に調和します");
    "gpu-stealth-obsidian-rtx" => Gpu, Static, ["#475569", "#1E293B", "#090D16"], &["GPU", "Stealth", "Minimal"], (26, 15, 100, 0, 94), gpu_only: true;
        name: ("隐匿黑曜 RTX", "Stealth Obsidian RTX", "隱匿黑曜 RTX", "ステルス黒曜 RTX");
        rec: ("黑化静音旗舰主机专享，26% 哑光黑曜石微光低调点亮 RTX 侧标绝不抢镜", "Ultra-understated 26% matte obsidian static sheen that outlines your RTX logo with zero screen glare", "黑化靜音旗艦主機專享，26% 啞光黑曜石微光低調點亮 RTX 側標絕不搶鏡", "漆黒の静音マシン向け。26% のマット黒曜光が RTX ロゴだけを静かに浮かび上がらせます");
        tip: ("低亮静态常亮毫无闪烁干扰，非常适合关灯沉浸游戏与 OLED 桌面", "Flicker-free low-luminance static glow—crafted for dark-room OLED gaming where bright logos distract", "低亮靜態恆亮毫無閃爍干擾，非常適合關燈沉浸遊戲與 OLED 桌面", "ちらつき無しの控えめな静止光。暗室での OLED ゲームや映画鑑賞でも映り込みを抑えます");
    "gpu-founders-copper-rtx" => Gpu, Breathing, ["#FDBA74", "#C26D3A", "#2C1308"], &["GPU", "Cozy Desk", "Minimal"], (72, 22, 100, 0, 90), gpu_only: true;
        name: ("公版赤铜 RTX", "Founders Copper RTX", "公版赤銅 RTX", "ファウンダーズ銅 RTX");
        rec: ("致敬精密热管与金属阳极工艺，温润赤铜与古铜暗影在显卡灯条间沉稳呼吸", "Inspired by precision copper heatpipes—warm brushed copper breathing gently across your RTX bar", "致敬精密熱管與金屬陽極工藝，溫潤赤銅與古銅暗影在顯示卡燈條間沉穩呼吸", "精密な銅ヒートパイプに着想を得た金属質感。温かな赤銅とブロンズが滑らかに呼吸します");
        tip: ("开启 Gamma 2.2 让赤铜光泽醇厚不偏橙，搭配黑化或胡桃木主机质感出众", "Keep Gamma 2.2 on for authentic anodized copper warmth—pairs effortlessly with dark or walnut rigs", "開啟 Gamma 2.2 讓赤銅光澤醇厚不偏橙，搭配黑化或胡桃木主機質感出眾", "ガンマ 2.2 オンで上品なブロンズ発色に。ブラック筐体や木製デスクと抜群の相性です");
    "gpu-mint-vapor-rtx" => Gpu, AuroraSilk, ["#5EEAD4", "#99F6E4", "#0F3D3E"], &["GPU", "Nordic", "Vaporwave"], (76, 28, 92, 14, 86), gpu_only: true;
        name: ("薄荷蒸汽 RTX", "Mint Vapor RTX", "薄荷蒸汽 RTX", "ミントヴェイパー RTX");
        rec: ("清爽薄荷青与冰雾白绿丝绸流光，让白色或银灰显卡灯条如冰镇苏打般通透", "Airy mint-vapor silk drifting smoothly across the GPU bar—crisp on both Snow-White and dark shrouds", "清爽薄荷青與冰霧白綠絲綢流光，讓白色或銀灰顯示卡燈條如冰鎮蘇打般通透", "爽やかなミントと氷霧グリーンが流れる RTX 専用演出。白・黒どちらの GPU にも軽やかに映えます");
        tip: ("76% 亮度与 86% 柔和度保留薄荷清透感，与冷白或青色风扇搭配浑然天成", "76% brightness and 86% Smoothness keep mint airy and translucent beside white or cyan case fans", "76% 亮度與 86% 柔和度保留薄荷清透感，與冷白或青色風扇搭配渾然天成", "輝度 76%・なめらかさ 86% で透明感あるミント発色に。白やシアン系ファンと好相性です");
    "gpu-electric-violet-rtx" => Gpu, NeonPulse, ["#C084FC", "#9333EA", "#1B0736"], &["GPU", "Cyberpunk", "Vaporwave"], (88, 46, 106, 0, 56), gpu_only: true;
        name: ("电光紫罗兰 RTX", "Electric Violet RTX", "電光紫羅蘭 RTX", "エレクトリック紫 RTX");
        rec: ("高能电光紫与深罗兰脉冲跃动，为暗黑赛博显卡灯条注入锋利科幻能量", "High-voltage electric violet and deep purple pulses igniting your RTX shroud with crisp cyber punch", "高能電光紫與深羅蘭脈衝躍動，為暗黑賽博顯示卡燈條注入鋒利科幻能量", "鮮烈なエレクトリックバイオレットのパルス発光。ダーク系 RTX に鋭いサイバー存在感を宿します");
        tip: ("56% 柔和度带来干脆脉冲张力，点击「同步全机」可瞬间将整机变为电紫战舰", "56% Smoothness keeps pulses sharp and energetic; click Sync All anytime to match the whole case", "56% 柔和度帶來乾脆脈衝張力，點擊「同步全機」可瞬間將整機變為電紫戰艦", "なめらかさ 56% でキレのある鼓動を演出。「全同期」を押せば筐体全体を一瞬で統一できます");
    "gpu-rtx-solar-flare" => Gpu, Comet, ["#FEF08A", "#F97316", "#3B0A02"], &["GPU", "Cyberpunk"], (90, 54, 108, 0, 54), gpu_only: true;
        name: ("烈日耀斑 RTX", "Solar Flare RTX", "烈日耀斑 RTX", "ソーラーフレア RTX");
        rec: ("日冕炽金与熔橙彗星高速划过显卡长灯带，展现旗舰卡澎湃算力爆发感", "Blazing solar-gold and fiery-orange comet sweeping at 54% speed along your RTX lightbar", "日冕熾金與熔橙彗星高速劃過顯示卡長燈帶，展現旗艦卡澎湃算力爆發感", "灼熱の太陽ゴールドと炎オレンジの彗星が RTX ライトバーを高速で駆け抜ける高出力演出");
        tip: ("配合低调暗色风扇可打造极具焦点感的显卡核心光轨，开启反转可改变彗星扫掠方向", "Stands out vividly against dark fans; toggle Reverse to flip the solar comet travel direction", "配合低調暗色風扇可打造極具焦點感的顯示卡核心光軌，開啟反轉可改變彗星掃掠方向", "暗めのファンと合わせると GPU が主役として際立ちます。流れ反転で彗星方向も変更可能です");
    "gpu-arctic-pulse-rtx" => Gpu, NeonPulse, ["#E0F7FF", "#38BDF8", "#0A1E3D"], &["GPU", "Nordic"], (84, 42, 104, 0, 62), gpu_only: true;
        name: ("极地脉冲 RTX", "Arctic Pulse RTX", "極地脈衝 RTX", "アークティック RTX");
        rec: ("冰川雪白与极地天蓝双色节奏脉动，黑白双色 RTX 旗舰卡皆显冷静锋芒", "Glacier-white and arctic-blue pulses giving your RTX card a crisp, sub-zero flagship signature", "冰川雪白與極地天藍雙色節奏脈動，黑白雙色 RTX 旗艦卡皆顯冷靜鋒芒", "氷河ホワイトと極地ブルーのクリアなパルス。白・黒どちらの RTX カードにも冴えわたります");
        tip: ("42% 节奏张弛有度不急促，62% 柔和度兼顾冰晶锐度与顺滑回落", "42% tempo feels poised and powerful while 62% Smoothness balances crisp peaks with silky decay", "42% 節奏張弛有度不急促，62% 柔和度兼顧冰晶銳度與順滑回落", "速度 42% の落ち着いた鼓動となめらかさ 62% で、氷の鋭さと上品な余韻を両立しています");
    "gpu-cherry-blossom-rtx" => Gpu, AuroraSilk, ["#FFD6E0", "#F472B6", "#4A0E2E"], &["GPU", "Cozy Desk", "Nature"], (70, 24, 90, 14, 88), gpu_only: true;
        name: ("樱花绽放 RTX", "Cherry Blossom RTX", "櫻花綻放 RTX", "チェリーブロッサム RTX");
        rec: ("白色与粉色主题装机显卡点睛，初绽樱粉与深莓紫丝绸在灯条上温润流淌", "Delicate cherry-blossom petals gliding in Aurora Silk—designed to flatter white and pastel RTX builds", "白色與粉色主題裝機顯示卡點睛，初綻櫻粉與深莓紫絲綢在燈條上溫潤流淌", "白・パステル構成の RTX に寄り添う桜シルク演出。淡い花弁色と深紫が優しく揺らめきます");
        tip: ("70% 亮度与 88% 柔和度让樱粉饱满通透不发白，全天陪伴温柔护眼", "70% brightness and 88% Smoothness preserve creamy sakura color without clipping into plain white", "70% 亮度與 88% 柔和度讓櫻粉飽滿通透不發白，全天陪伴溫柔護眼", "輝度 70%・なめらかさ 88% で白飛びを防ぎ、自然な桜色の艶やかさを一日中楽しめます");
    "gpu-emerald-viper-rtx" => Gpu, NeonPulse, ["#4ADE80", "#10B981", "#042616"], &["GPU", "Cyberpunk", "Nature"], (86, 48, 108, 0, 54), gpu_only: true;
        name: ("翡翠蝰蛇 RTX", "Emerald Viper RTX", "翡翠蝰蛇 RTX", "エメラルド毒蛇 RTX");
        rec: ("高对比毒液翡翠与电绿脉动，在深黑显卡散热器上释放凌厉性能锋芒", "Razor-bright emerald and vibrant green pulses engineered for high-contrast black RTX builds", "高對比毒液翡翠與電綠脈動，在深黑顯示卡散熱器上釋放凌厲效能鋒芒", "鋭いエメラルドと鮮やかなグリーンの高速パルス。漆黒 RTX クーラーに精悍な迫力を与えます");
        tip: ("54% 柔和度塑造凌厉绿光脉冲，夜间可下调亮度至 65% 依然饱和鲜亮", "54% Smoothness keeps every strike sharp; dim to 65% at night while keeping vivid emerald punch", "54% 柔和度塑造凌厲綠光脈衝，夜間可下調亮度至 65% 依然飽和鮮亮", "なめらかさ 54% でエッジの効いた発光に。夜間は輝度 65% に落としても鮮やかさを維持します");
    "gpu-cobalt-plasma-rtx" => Gpu, PlasmaFlow, ["#60A5FA", "#2563EB", "#091438"], &["GPU", "Cyberpunk", "Nordic"], (84, 32, 94, 14, 82), gpu_only: true;
        name: ("钴蓝等离子 RTX", "Cobalt Plasma RTX", "鈷藍電漿 RTX", "コバルトプラズマ RTX");
        rec: ("高能天蓝、钴蓝与深海蓝液态等离子涌动，赋予 RTX 灯带水冷般深邃质感", "Fluid sky-to-cobalt plasma waves surging smoothly along your RTX bar with liquid-cooled poise", "高能天藍、鈷藍與深海藍液態電漿湧動，賦予 RTX 燈帶水冷般深邃質感", "空青とコバルトブルーの液態プラズマが揺らめく GPU 専用光。水冷機のような冷却美を演出します");
        tip: ("82% 柔和度让深浅钴蓝无缝融合，单灯与多段长灯带显卡皆显高级流动感", "82% Smoothness blends cobalt layers seamlessly across both 1-LED badges and multi-LED GPU strips", "82% 柔和度讓深淺鈷藍無縫融合，單燈與多段長燈帶顯示卡皆顯高級流動感", "なめらかさ 82% で単灯ロゴから長尺ライトバーまで滑らかな深青グラデーションを描きます");
    "gpu-deep-sea-teal-rtx" => Gpu, AuroraSilk, ["#2DD4BF", "#0E7490", "#041E28"], &["GPU", "Nature", "Nordic"], (76, 26, 90, 14, 86), gpu_only: true;
        name: ("深海碧青 RTX", "Deep Sea Teal RTX", "深海碧青 RTX", "ディープティール RTX");
        rec: ("克制深邃的深海松石青丝绸流光，适合编程工作站与耐看全天候显卡灯效", "Composed abyssal teal Aurora Silk—calm, refined all-day GPU styling for workstations and clean rigs", "克制深邃的深海松石青絲綢流光，適合開發工作站與耐看全天候顯示卡燈效", "落ち着いた深海ティールのオーロラシルク。開発環境や長時間の常用に心地よい気品ある GPU 光");
        tip: ("26% 舒缓流速与 76% 亮度久看丝毫不累，搭配黑白双色机箱皆显沉静格调", "26% flow pace and 76% brightness stay effortless for hours on either white or obsidian setups", "26% 舒緩流速與 76% 亮度久看絲毫不累，搭配黑白雙色機殼皆顯沉靜格調", "速度 26%・輝度 76% で長時間の作業でも視界を邪魔せず、白黒どちらの筐体にも洗練をもたらします");
    "gpu-sunset-coral-rtx" => Gpu, GradientFlow, ["#FF8A65", "#F43F5E", "#3B0A1F"], &["GPU", "Cozy Desk", "Vaporwave"], (82, 34, 96, 16, 80), gpu_only: true;
        name: ("落日珊瑚 RTX", "Sunset Coral RTX", "落日珊瑚 RTX", "サンセット珊瑚 RTX");
        rec: ("暖调珊瑚橙与玫瑰红落日梯度流光，为冷峻金属显卡增添一抹日落温情", "Warm tropical coral and sunset rose flowing smoothly along your RTX strip to soften dark armor", "暖調珊瑚橙與玫瑰紅落日梯度流光，為冷峻金屬顯示卡增添一抹日落溫情", "温かな珊瑚オレンジと夕焼けローズが流れる RTX 光。無骨な金属シュラウドに華やぎを添えます");
        tip: ("与冷白、暖木或暗影风扇混搭都极具层次感，波纹密度 96% 恰好展示完整暖色过渡", "Pairs gracefully with cool white, warm wood, or stealth fans; 96% Scale shows the full coral arc", "與冷白、暖木或暗影風扇混搭都極具層次感，波紋密度 96% 恰好展示完整暖色過渡", "白・木目・ステルス系ファンと相性抜群。スケール 96% で珊瑚から夕紅への美しい帯が広がります");
    "gpu-amber-beacon-rtx" => Gpu, Breathing, ["#FBBF24", "#D97706", "#2B1503"], &["GPU", "Cozy Desk", "Stealth"], (74, 24, 100, 0, 88), gpu_only: true;
        name: ("琥珀信标 RTX", "Amber Beacon RTX", "琥珀信標 RTX", "アンバービーコン RTX");
        rec: ("黑金与工业极客风显卡专属，温暖琥珀金如精密仪表信标般沉稳吐纳", "Precision amber beacon breathing gently across matte-black or gold-trimmed RTX graphics cards", "黑金與工業極客風顯示卡專屬，溫暖琥珀金如精密儀表信標般沉穩吐納", "精密計器の灯火のようなアンバー呼吸光。黒金構成やインダストリアル系 GPU に渋く映えます");
        tip: ("88% 柔和度让明暗呼吸如机械腕表般优雅，开启 Gamma 2.2 确保琥珀色醇正饱满", "88% Smoothness delivers a poised mechanical pulse; keep Gamma 2.2 on for rich, true amber tone", "88% 柔和度讓明暗呼吸如機械腕錶般優雅，開啟 Gamma 2.2 確保琥珀色醇正飽滿", "なめらかさ 88% で重厚な呼吸リズムに。ガンマ 2.2 オンで濁りのない純粋な琥珀色を発色します");
    "gpu-quantum-cyan-rtx" => Gpu, Comet, ["#A5F3FC", "#06B6D4", "#062030"], &["GPU", "Cyberpunk", "Nordic"], (88, 52, 106, 0, 56), gpu_only: true;
        name: ("量子电青 RTX", "Quantum Cyan RTX", "量子電青 RTX", "クォンタム青 RTX");
        rec: ("量子冰青与电光蓝彗星光束沿显卡高速滑过，兼具未来感与清冽冷调", "Sleek quantum-cyan light comet streaking briskly along your RTX lightbar with cool sci-fi precision", "量子冰青與電光藍彗星光束沿顯示卡高速滑過，兼具未來感與清冽冷調", "量子シアンと氷青の彗星が RTX バーを鋭く駆け抜ける未来感あふれるライト演出");
        tip: ("长条形多珠 RTX 灯带效果尤为立体；调高柔和度至 72% 可获得更绵长的量子尾光", "Shines on multi-LED RTX strips; raise Smoothness to 72% for a longer, silkier quantum tail", "長條形多珠 RTX 燈帶效果尤為立體；調高柔和度至 72% 可獲得更綿長的量子尾光", "多灯 RTX ライトバーで抜群の立体感。なめらかさ 72% に上げると光の尾がさらに美しく伸びます");
    "gpu-neon-acid-rtx" => Gpu, NeonPulse, ["#BEF264", "#22C55E", "#06240D"], &["GPU", "Cyberpunk"], (88, 50, 110, 0, 52), gpu_only: true;
        name: ("霓虹酸绿 RTX", "Neon Acid RTX", "霓虹酸綠 RTX", "ネオンアシッド RTX");
        rec: ("极具攻击性的霓虹酸黄绿与电光绿脉冲，点燃暗黑电竞主机显卡视觉重心", "Electric acid-lime and neon green pulses built to dominate dark-glass gaming RTX showcases", "極具攻擊性的霓虹酸黃綠與電光綠脈衝，點燃暗黑電競主機顯示卡視覺重心", "鮮烈なアシッドライムとネオングリーンの鼓動。スモークガラス越しに圧倒的な存在感を放ちます");
        tip: ("与黑曜隐匿风扇搭配反差感拉满；想要更凌厉的节奏可将柔和度微调至 40%", "Maximum contrast paired with Obsidian Stealth fans; drop Smoothness to 40% for an even snappier hit", "與黑曜隱匿風扇搭配反差感拉滿；想要更凌厲的節奏可將柔和度微調至 40%", "黒曜ステルスファンとの対比が強烈。さらに鋭い閃光にしたい時はなめらかさ 40% が目安です");
    "gpu-rtx-thermal-guard" => Gpu, TemperatureSync, ["#38BDF8", "#FBBF24", "#EF4444"], &["GPU", "Reactive"], (84, 34, 100, 0, 84), cool_c: 36, hot_c: 82, gpu_only: true;
        name: ("RTX 温控护盾", "RTX Thermal Guard", "RTX 溫控護盾", "RTX サーマルガード");
        rec: ("显卡独立 NVML 实时温度护盾：36°C 清凉天蓝 → 59°C 暖琥珀 → 82°C 警示绯红", "Dedicated NVML thermal guard on your GPU bar: 36°C cool sky → 59°C warm amber → 82°C red alert", "顯示卡獨立 NVML 即時溫度護盾：36°C 清涼天藍 → 59°C 暖琥珀 → 82°C 警示緋紅", "GPU 単体の NVML 温度監視バー。36°C 涼青 → 59°C 琥珀 → 82°C 警告レッドへ滑らかに変化");
        tip: ("机箱风扇可自由保留任意审美主题，仅凭显卡灯条色彩即可直觉掌控核心温升", "Keeps your case fans free for any aesthetic while your RTX bar quietly monitors live core thermals", "機殼風扇可自由保留任意審美主題，僅憑顯示卡燈條色彩即可直覺掌控核心溫升", "ケースファンの美観を崩さず、GPU バーの色変化だけでゲームや描画中の発熱を直感監視できます");
    "gpu-rtx-bass-pulse" => Gpu, AudioReactive, ["#38BDF8", "#C084FC", "#F43F5E"], &["GPU", "Reactive", "Cyberpunk"], (90, 60, 100, 0, 62), audio_sensitivity: 120, gpu_only: true;
        name: ("RTX 低音脉动", "RTX Bass Pulse", "RTX 低音脈動", "RTX ベースパルス");
        rec: ("听歌追剧不扰整机：仅让 RTX 显卡灯条随低音鼓点绽放天蓝、电紫与玫瑰声浪", "Styles only your RTX lightbar as a punchy sky-violet-rose WASAPI bass pulse while fans stay serene", "聽歌追劇不擾整機：僅讓 RTX 顯示卡燈條隨低音鼓點綻放天藍、電紫與玫瑰聲浪", "ケースファンを保ったまま、RTX バーだけを空青・電紫・ローズの低音ビート連動メーター化");
        tip: ("预设 120% 音频灵敏度在中等桌面音量下跃动灵敏，静音时自动保持柔和低亮待机光", "120% gain responds briskly at everyday speaker volumes and rests in a soft ambient glow when silent", "預設 120% 音訊靈敏度在中等桌面音量下躍動靈敏，靜音時自動保持柔和低亮待機光", "感度 120% で普段のスピーカー音量でも軽快に反応。無音時は穏やかな待機微光を保ちます");
    "gpu-monochrome-silver-rtx" => Gpu, Breathing, ["#F1F5F9", "#94A3B8", "#1E293B"], &["GPU", "Minimal", "Nordic"], (60, 20, 100, 0, 92), gpu_only: true;
        name: ("单色银霜 RTX", "Monochrome Silver RTX", "單色銀霜 RTX", "モノクロ銀霜 RTX");
        rec: ("建筑级单色银霜与铂金灰缓息，完美契合雪白海景房、银铝创作者与黑化旗舰卡", "Architectural silver-to-platinum breathing—effortlessly elevates Snow-White, silver, and obsidian RTX builds", "建築級單色銀霜與鉑金灰緩息，完美契合雪白海景房、銀鋁創作者與黑化旗艦卡", "建築美のような銀霜とプラチナグレーの呼吸光。白・アルミ・黒すべての RTX 構成に調和します");
        tip: ("60% 亮度与 92% 柔和度呈现温润金属呼吸质感，是零色偏百搭显卡灯效之选", "60% brightness and 92% Smoothness give refined metallic breathing—a zero-color-cast universal classic", "60% 亮度與 92% 柔和度呈現溫潤金屬呼吸質感，是零色偏百搭顯示卡燈效之選", "輝度 60%・なめらかさ 92% で上質な金属光沢の呼吸を実現。色被りゼロの万能定番シーンです");
}

/// 8 practical scenario-based one-click setup recipes for the Interactive Lighting Guide.
pub const SETUP_RECIPES: &[SetupRecipe] = &[
    recipe!("night-eye-care", WorkFocus, "kyoto-warm-desk", Static, ["#FFD29D", "#FFB067", "#8C4A1C"], (42, 20, 100, 0, 90);
        title: ("夜间护眼 / 专注办公", "Night Eye-Care & Deep Focus", "夜間護眼 / 專注辦公", "夜間アイケア・集中作業");
        badge: ("低眩光 · 零闪烁", "Low-Glare · 0% CPU", "低眩光 · 零閃爍", "低グレア · CPU 0%");
        why: ("夜间将静态暖木/清白微光控制在 35–45% 亮度，既能柔和衬托机箱轮廓又不刺眼、不反光；开启 Gamma 2.2 可避免低亮度发白，静态模式同时让渲染引擎以 0% CPU 休眠。", "Keeping static warm or cool-white desk light at 35–45% outlines your build without harsh glass glare. Gamma 2.2 preserves warm tone depth at low brightness while Static mode sleeps at 0% CPU.", "夜間將靜態暖木/清白微光控制在 35–45% 亮度，既能柔和襯托機殼輪廓又不刺眼、不反光；開啟 Gamma 2.2 可避免低亮度發白，靜態模式同時讓渲染引擎以 0% CPU 休眠。", "単色ウォーム光を輝度 35–45% に抑えることでガラスの反射やまぶしさを防ぎつつ、ガンマ 2.2 で低輝度でも豊かな暖色を維持。静止モードは CPU 負荷 0% で待機します。");
        params: ("纯色常亮 · 亮度 35–45%（一键 42%）· 开启 Gamma 2.2", "Static · Brightness 35–45% (42% preset) · Gamma 2.2 On", "純色恆亮 · 亮度 35–45%（一鍵 42%）· 開啟 Gamma 2.2", "単色点灯 · 輝度 35–45%（適用値 42%）· ガンマ 2.2 オン");
    ),
    recipe!("esports-relay", Gaming, "neon-tokyo", NeonPulse, ["#00F0FF", "#FF2A85", "#1B0B2E"], (88, 55, 110, 0, 55);
        title: ("电竞沉浸波浪联动", "Esports Immersion Relay", "電競沉浸波浪聯動", "eスポーツ没入リレー");
        badge: ("高对比 · 全机同步脉冲", "High Contrast · Lockstep Pulse", "高對比 · 全機同步脈衝", "高コントラスト · 同期パルス");
        why: ("80–90% 亮度的高对比青粉/赤焰双色脉冲可穿透深色熏黑钢化玻璃；默认将「区域相位差」设为 0%，让所有风扇与显卡同一时间点亮、同频收尾，展示观感更整齐震撼（也可按需调高相位差体验错峰接力）。", "80–90% high-contrast cyan/magenta pulses punch cleanly through tinted tempered glass. Defaulting Zone Phase to 0% fires every fan and GPU bar in crisp visual lockstep (raise Zone Phase anytime if you prefer staggered relay waves).", "80–90% 亮度的高對比青粉/赤焰雙色脈衝可穿透深色燻黑強化玻璃；預設將「區域相位差」設為 0%，讓所有風扇與顯示卡同一時間點亮、同頻收尾，展示觀感更整齊震撼（也可按需調高相位差體驗錯峰接力）。", "輝度 80–90% の高コントラストなシアン×マゼンタがスモークガラス越しに鮮烈に映えます。ゾーン位相差 0% で全ファンと GPU が同時に点灯・減衰し、圧巻の統一感を生み出します。");
        params: ("霓虹脉冲 · 亮度 80–90%（一键 88%）· 相位差 0% 同步 · 柔和度 55%", "Neon Pulse · Brightness 80–90% (88%) · Zone Phase 0% Sync · Smoothness 55%", "霓虹脈衝 · 亮度 80–90%（一鍵 88%）· 相位差 0% 同步 · 柔和度 55%", "ネオンパルス · 輝度 80–90%（適用値 88%）· 位相差 0% 同期 · なめらかさ 55%");
    ),
    recipe!("cinema-zero-glare", Cinema, "deep-cinema", Breathing, ["#6366F1", "#312E81", "#070914"], (24, 14, 100, 0, 92);
        title: ("观影零干扰氛围", "Zero-Glare Cinema Bias", "觀影零干擾氛圍", "映画鑑賞ゼロ干渉バイアス");
        badge: ("暗房偏置 · 柔和 92%", "Dark Room · 92% Soft", "暗房偏置 · 柔和 92%", "暗室バイアス · 92% 柔軟");
        why: ("20–28% 超低亮度深靛蓝配 90%+ 柔和缓慢呼吸，在全黑房间提供恰到好处的环境偏置光，缓解高亮屏幕带来的视觉疲劳，同时绝不在显示器或侧板上形成刺眼反光。", "20–28% deep indigo breathing at 90%+ smoothness acts as gentle dark-room bias lighting—reducing eye strain from bright HDR scenes without ever distracting peripheral vision or glaring on screens.", "20–28% 超低亮度深靛藍配 90%+ 柔和緩慢呼吸，在全黑房間提供恰到好處的環境偏置光，緩解高亮螢幕帶來的視覺疲勞，同時絕不在顯示器或側板上形成刺眼反光。", "輝度 20–28% の深藍をなめらかさ 90% 以上でゆったり呼吸させることで、暗室での HDR 視聴による眼精疲労を軽減しつつ、視界や画面への映り込みを一切起こしません。");
        params: ("呼吸渐变 · 亮度 20–28%（一键 24%）· 速度 14% · 柔和度 92%", "Breathing · Brightness 20–28% (24%) · Speed 14% · Smoothness 92%", "呼吸漸層 · 亮度 20–28%（一鍵 24%）· 速度 14% · 柔和度 92%", "ブリージング · 輝度 20–28%（適用値 24%）· 速度 14% · なめらかさ 92%");
    ),
    recipe!("studio-minimal-silk", Minimal, "aurora-borealis", AuroraSilk, ["#00F5D4", "#00BBF9", "#7B2CBF"], (45, 26, 88, 20, 86);
        title: ("高级感极简桌面", "Refined Minimal Studio", "高級感極簡桌面", "上質ミニマルスタジオ");
        badge: ("同色系 · 极光丝绸", "Analogous · Aurora Silk", "同色系 · 極光絲綢", "同系色 · オーロラシルク");
        why: ("真正显高级的桌搭往往克制亮度与速度：采用邻近同色系三段渐变，搭配 30–50% 亮度与 24–30% 慢速极光丝绸，彻底告别杂乱炫目，呈现建筑光影般的质感。", "High-taste setups stay restrained: pairing an analogous 3-stop palette with 30–50% brightness and slow 24–30% Aurora Silk motion avoids noisy RGB clutter and creates serene studio-grade depth.", "真正顯高級的桌搭往往克制亮度與速度：採用鄰近同色系三段漸層，搭配 30–50% 亮度與 24–30% 慢速極光絲綢，徹底告別雜亂炫目，呈現建築光影般的質感。", "洗練されたデスクの秘訣は「控えめな輝度と緩やかな動き」。同系 3 色グラデーションを輝度 30–50%・速度 24–30% のオーロラシルクで流すと、建築照明のような高級感が生まれます。");
        params: ("极光丝绸 · 亮度 30–50%（一键 45%）· 速度 26% · 柔和度 86%", "Aurora Silk · Brightness 30–50% (45%) · Speed 26% · Smoothness 86%", "極光絲綢 · 亮度 30–50%（一鍵 45%）· 速度 26% · 柔和度 86%", "オーロラシルク · 輝度 30–50%（適用値 45%）· 速度 26% · なめらかさ 86%");
    ),
    recipe!("gpu-thermal-radar", Reactive, "thermal-pulse", TemperatureSync, ["#00E5FF", "#F59E0B", "#FF2E54"], (80, 35, 100, 0, 80);
        title: ("显卡温度可视化", "Live GPU Thermal Spectrum", "顯示卡溫度視覺化", "GPU 温度ビジュアライズ");
        badge: ("NVML 温控 · 38–82°C", "NVML Thermal · 38–82°C", "NVML 溫控 · 38–82°C", "NVML 温度 · 38–82°C");
        why: ("通过官方安全用户态 NVML 实时读取显卡温度，将 38°C 待机冰蓝 → 60°C 中载琥珀 → 82°C 满载赤红平滑映射到机箱灯效；无需开屏显浮窗，余光一眼即知散热状态。", "Reads real-time GPU thermals safely via user-mode NVML, mapping 38°C idle cyan → 60°C load amber → 82°C hot crimson smoothly across your case—instant thermal awareness with zero on-screen overlays.", "透過官方安全使用者態 NVML 即時讀取顯示卡溫度，將 38°C 待機冰藍 → 60°C 中載琥珀 → 82°C 滿載赤紅平滑映射到機殼燈效；無需開螢幕浮窗，餘光一眼即知散熱狀態。", "安全なユーザーモード NVML で GPU 温度をリアルタイム取得し、38°C 氷青 → 60°C 琥珀 → 82°C 深紅へシームレスに連動。画面オーバーレイ無しで冷却状況を一目で把握できます。");
        params: ("温控光谱 · 38°C 冰蓝 → 60°C 琥珀 → 82°C 赤红 · 亮度 80%", "Thermal Sync · 38°C Ice → 60°C Amber → 82°C Crimson · Brightness 80%", "溫控光譜 · 38°C 冰藍 → 60°C 琥珀 → 82°C 赤紅 · 亮度 80%", "温度シンク · 38°C 氷青 → 60°C 琥珀 → 82°C 深紅 · 輝度 80%");
    ),
    recipe!("audio-beat-desk", Reactive, "pulse-visualizer", AudioReactive, ["#00F5FF", "#A855F7", "#EC4899"], (88, 60, 100, 0, 65), audio_sensitivity: 110;
        title: ("音乐律动桌面", "Live Audio Beat Desk", "音樂律動桌面", "ミュージックビート連動");
        badge: ("WASAPI 声波 · 灵敏度 110%", "WASAPI Audio · 110% Gain", "WASAPI 聲波 · 靈敏度 110%", "WASAPI 音声 · 感度 110%");
        why: ("利用 Windows WASAPI 系统回环实时捕捉人声与鼓点峰值，光浪从灯环中心向外呼吸爆发；110% 灵敏度在日常中等音量下反馈最灵动，静音时自动退守柔和底光不黑屏。", "Captures live system audio peaks via Windows WASAPI loopback, expanding neon waves from the center of each zone. 110% sensitivity makes beats pop at everyday volumes while holding a soft ambient idle glow.", "利用 Windows WASAPI 系統迴環即時捕捉人聲與鼓點峰值，光浪從燈環中心向外呼吸爆發；110% 靈敏度在日常中等音量下回饋最靈動，靜音時自動退守柔和底光不熄滅。", "Windows WASAPI ループバックでボーカルや低音ビートをリアルタイム検出し、中心から光波を展開。感度 110% は普段の音量で最も弾み、無音時も控えめな待機光を保ちます。");
        params: ("声波律动 · 灵敏度 110% · 亮度 88% · 柔和度 65%", "Audio Pulse · Sensitivity 110% · Brightness 88% · Smoothness 65%", "聲波律動 · 靈敏度 110% · 亮度 88% · 柔和度 65%", "オーディオ連動 · 感度 110% · 輝度 88% · なめらかさ 65%");
    ),
    recipe!("gpu-hero-contrast", Gpu, "stealth-gpu-accent", Breathing, ["#64748B", "#1E293B", "#090D16"], (22, 20, 100, 0, 95), gpu_effect_override: Some(gpu_override!(AuroraSilk, ["#E0F7FF", "#00E5FF", "#1E3A8A"], (88, 20, 90, 0, 84)));
        title: ("暗影风扇 + 显卡主角焦点", "Stealth Fans + GPU Hero Spotlight", "暗影風扇 + 顯示卡主角焦點", "ステルスファン＋GPU 主役スポットライト");
        badge: ("双区反差 · 显卡 88% 主角光", "Dual-Zone · 88% GPU Hero", "雙區反差 · 顯示卡 88% 主角光", "デュアルゾーン · GPU 主役 88%");
        why: ("全机亮成一片反而淹没硬件细节：把机箱风扇压暗至 22% 暗岩微息，同时让显卡灯条以 88% 钛金冰青极光丝绸独立绽放，瞬间营造展厅级视觉焦点与景深层次。", "When every fan blasts at 100%, your flagship GPU blends into the noise. Dimming case fans to 22% stealth slate while illuminating the GPU at 88% titanium-cyan Aurora Silk creates instant showroom depth.", "全機亮成一片反而淹沒硬體細節：把機殼風扇壓暗至 22% 暗岩微息，同時讓顯示卡燈條以 88% 鈦金冰青極光絲綢獨立綻放，瞬間營造展廳級視覺焦點與景深層次。", "全ファンを最大発光させると主役の GPU が埋もれてしまいます。ケースファンを 22% の暗岩呼吸に抑え、GPU だけを 88% チタンシアンで輝かせることで展示機のような立体感が生まれます。");
        params: ("风扇 22% 暗岩呼吸 · 显卡 88% 钛金冰青极光丝绸 · 自动双区控制", "Fans 22% Slate Breathing · GPU 88% Titanium-Cyan Aurora Silk · Dual-Zone", "風扇 22% 暗岩呼吸 · 顯示卡 88% 鈦金冰青極光絲綢 · 自動雙區控制", "ファン 22% 暗岩呼吸 · GPU 88% チタンシアンオーロラ · デュアルゾーン");
    ),
    recipe!("gpu-thermal-hybrid", Gpu, "aurora-thermal-hybrid", AuroraSilk, ["#00F5D4", "#00BBF9", "#7B2CBF"], (64, 26, 88, 20, 86), gpu_effect_override: Some(gpu_override!(TemperatureSync, ["#00E5FF", "#F59E0B", "#FF2E54"], (86, 35, 100, 0, 82)));
        title: ("风扇极光氛围 + 显卡独立温控表", "Aurora Fans + Live GPU Thermal Bar", "風扇極光氛圍 + 顯示卡獨立溫控表", "オーロラファン＋GPU 独立温度計");
        badge: ("颜值监控兼得 · 38–82°C", "Style + Telemetry · 38–82°C", "顏值監控兼得 · 38–82°C", "美観×監視 · 38–82°C");
        why: ("不想为了看温度牺牲整机桌搭颜值？此方案让机箱风扇常驻 64% 柔滑极光丝绸，仅把显卡灯条独立绑定 NVML 38–82°C 实时温度色阶——高载升温时只有显卡亮起暖琥珀与警示赤红。", "No need to sacrifice desk aesthetics for thermals: your case fans stay serene in 64% Aurora Silk while the GPU bar independently tracks live NVML thermals from 38°C ice cyan to 82°C crimson.", "不想為了看溫度犧牲整機桌搭顏值？此方案讓機殼風扇常駐 64% 柔滑極光絲綢，僅把顯示卡燈條獨立綁定 NVML 38–82°C 即時溫度色階——高載升溫時只有顯示卡亮起暖琥珀與警示赤紅。", "温度監視のためにケース全体の美観を妥協する必要はありません。ファンは穏やかな 64% オーロラシルクを維持し、GPU バーのみを 38–82°C の NVML リアルタイム温度計として連動させます。");
        params: ("风扇 64% 极光丝绸 · 显卡 38–82°C 温控光谱（86% 亮度）· 自动双区控制", "Fans 64% Aurora Silk · GPU 38–82°C Thermal Sync (86%) · Dual-Zone", "風扇 64% 極光絲綢 · 顯示卡 38–82°C 溫控光譜（86% 亮度）· 自動雙區控制", "ファン 64% オーロラシルク · GPU 38–82°C 温度シンク（輝度 86%）· デュアルゾーン");
    ),
];

/// 5 core parameter explanations shown in the Interactive Lighting Configuration Guide.
pub const PARAMETER_TIPS: &[ParameterTip] = &[
    param_tip!("brightness";
        name: ("亮度", "Brightness", "亮度", "輝度");
        sweet_spot: ("日间 75–90% · 夜间 25–48%", "Day 75–90% · Night 25–48%", "日間 75–90% · 夜間 25–48%", "日中 75–90% · 夜間 25–48%");
        summary: ("决定灯珠整体发光强度，按环境光线调节远比全程 100% 更显高级", "Controls overall LED output—matching room light looks far cleaner than locking at 100%", "決定燈珠整體發光強度，依環境光線調節遠比全程 100% 更顯高級", "LED 全体の発光量を調整。周囲の明るさに合わせると 100% 固定より格段に上質です");
        detail: ("白天明亮环境设 75–90% 色彩最饱满通透；夜间或关灯暗房建议降至 25–48%，既保护眼睛、避免玻璃侧板刺眼反光，也能让柔和色调保留更多层次感。", "In bright daytime rooms, 75–90% delivers rich saturation. In dim or dark rooms, lowering brightness to 25–48% protects your eyes, prevents glass glare, and preserves subtle pastel gradients.", "白天明亮環境設 75–90% 色彩最飽滿通透；夜間或關燈暗房建議降至 25–48%，既保護眼睛、避免玻璃側板刺眼反光，也能讓柔和色調保留更多層次感。", "明るい日中は 75–90% で色鮮やかに発色。夜間や暗室では 25–48% に下げると目の負担とガラス反射を抑え、淡い階調の美しさも保てます。");
    ),
    param_tip!("scale";
        name: ("波纹密度", "Wave Density (Scale)", "波紋密度", "波形スケール");
        sweet_spot: ("< 70% 柔和大渐变 · 100–130% 经典流光 · > 150% 密集霓虹", "< 70% Wide Silk · 100–130% Classic Flow · > 150% Dense Neon", "< 70% 柔和大漸層 · 100–130% 經典流光 · > 150% 密集霓虹", "< 70% 広帯域 · 100–130% 王道フロー · > 150% 高密度ネオン");
        summary: ("控制单个风扇或灯带上同时容纳多少段色彩波浪，决定氛围是舒展还是紧凑", "Stretches or compresses how many color waves fit along each fan ring or LED strip", "控制單顆風扇或燈條上同時容納多少段色彩波浪，決定氛圍是舒展還是緊湊", "1 基のファンやストリップに収まる色波の密度を調整し、伸びやかさと躍動感を切り替えます");
        detail: ("低于 70% 时整片区域呈现宽广柔和的大面积渐变；100–130% 是最百搭的经典双色/三色流光比例；高于 150% 则会压缩出紧凑动感的密集霓虹条纹。", "Below 70% produces wide, tranquil ambient washes. 100–130% is the classic sweet spot for balanced dual/tri-color flow. Above 150% packs tight, high-energy neon bands along every ring.", "低於 70% 時整片區域呈現寬廣柔和的大面積漸層；100–130% 是最百搭的經典雙色/三色流光比例；高於 150% 則會壓縮出緊湊動感的密集霓虹條紋。", "70% 未満で大きく穏やかなグラデーション、100–130% が最も万能な王道フロー比率、150% 超ではエッジの効いた高密度ネオンストライプになります。");
    ),
    param_tip!("zone_phase";
        name: ("区域相位差", "Zone Phase", "區域相位差", "ゾーン位相差");
        sweet_spot: ("0% 全机同步 · 18–30% 机箱接力波浪感", "0% Lockstep Sync · 18–30% Chassis Relay Wave", "0% 全機同步 · 18–30% 機殼接力波浪感", "0% 完全同期 · 18–30% 筐体リレーウェーブ");
        summary: ("错开不同灯光区域的动画节拍，让多组风扇与灯带之间产生连贯流动感", "Offsets animation timing between zones so color travels smoothly across your whole case", "錯開不同燈光區域的動畫節拍，讓多組風扇與燈條之間產生連貫流動感", "ゾーン間のアニメーション位相をずらし、筐体全体へ光が受け渡される流れを作ります");
        detail: ("设为 0% 时所有风扇、灯带与主板灯区完全同频变化；调至 18–30% 时，后置风扇与主风扇组依次错峰接力，让整台机箱呈现极具立体感的「流动接力波浪」。", "At 0%, every fan, strip, and header animates in lockstep. At 18–30%, rear fans, main fan banks, and strips trigger sequentially—creating a seamless wave sweeping across the entire chassis.", "設為 0% 時所有風扇、燈條與主機板燈區完全同頻變化；調至 18–30% 時，後置風扇與主風扇組依序錯峰接力，讓整台機殼呈現極具立體感的「流動接力波浪」。", "0% で全ファン・ストリップが完全同時変化。18–30% に設定するとリアファンとメインファン群が順にバトンタッチし、立体的なウェーブ連動が生まれます。");
    ),
    param_tip!("smoothness";
        name: ("过渡柔和度", "Smoothness", "過渡柔和度", "なめらかさ");
        sweet_spot: ("75–95% 丝绸柔和 · 20–45% 锐利脉冲", "75–95% Silky Blend · 20–45% Crisp Pulse", "75–95% 絲綢柔和 · 20–45% 銳利脈衝", "75–95% シルク調 · 20–45% シャープパルス");
        summary: ("控制颜色切换与光束边缘的缓动曲线，决定灯光更偏向柔滑氛围还是凌厉张力", "Shapes the easing curve between colors and beam edges—from silky washes to crisp pulses", "控制顏色切換與光束邊緣的緩動曲線，決定燈光更偏向柔滑氛圍還是凌厲張力", "色遷移やビーム輪郭のカーブを制御し、柔らかな雰囲気か鋭いキレかを調整します");
        detail: ("调高至 75–95% 时色彩衔接如丝绸般顺滑自然，适合氛围、办公与观影；调低至 20–45% 时边界收紧锐利、拖尾更干脆，非常适合赛博霓虹脉冲与电竞彗星。", "High Smoothness (75–95%) blends shades like silk for ambient, focus, and cinema scenes. Low Smoothness (20–45%) tightens beam edges and contrast for punchy cyberpunk pulses and esports comets.", "調高至 75–95% 時色彩銜接如絲綢般順滑自然，適合氛圍、辦公與觀影；調低至 20–45% 時邊界收緊銳利、拖尾更乾脆，非常適合賽博霓虹脈衝與電競彗星。", "75–95% では色と色が絹のように溶け合い、アンビエントや映画に最適。20–45% に下げると輪郭が引き締まり、サイバーパルスや彗星がキレよく際立ちます。");
    ),
    param_tip!("gamma_correction";
        name: ("Gamma 2.2 感知校正", "Perceptual Gamma 2.2", "Gamma 2.2 感知校正", "ガンマ 2.2 知覚色補正");
        sweet_spot: ("建议常开（仅硬件端生效）", "Recommended On (Hardware Output)", "建議常開（僅硬體端生效）", "常時オン推奨（実機出力のみ）");
        summary: ("校正物理 ARGB 灯珠的线性亮度偏差，让低亮度与暖色精准还原屏幕预览", "Corrects physical LED linearity so dim shades and warm hues faithfully match the preview", "校正實體 ARGB 燈珠的線性亮度偏差，讓低亮度與暖色精準還原螢幕預覽", "物理 ARGB LED の直線的な輝度特性を補正し、低輝度や暖色をプレビュー通りに再現");
        detail: ("物理 WS2812B/ARGB 灯珠默认在低亮度下极易发白、偏色。开启 Gamma 2.2 后，仅在发往硬件的帧上套用人眼感知映射，低亮度依然深邃通透且与屏幕预览高度一致。", "Physical WS2812B/ARGB LEDs look washed-out and overly pale at low PWM levels. Gamma 2.2 applies perceptual mapping exclusively to hardware HID frames, keeping dim tones rich and true to screen.", "實體 WS2812B/ARGB 燈珠預設在低亮度下極易發白、偏色。開啟 Gamma 2.2 後，僅在發往硬體的影格套用人眼感知映射，低亮度依然深邃通透且與螢幕預覽高度一致。", "物理 WS2812B LED は低輝度で白飛び・色ズレしやすい特性があります。ガンマ 2.2 を有効にすると実機 HID 出力のみに知覚補正を適用し、暗めでも深く美しい発色を保ちます。");
    ),
];

// ===========================================================================
// Catalog Lookup & Conversion Helpers
// ===========================================================================

/// Materialize all 128 curated built-in presets for `AppConfig`.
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

/// Return all 50 curated GPU-Exclusive presets (`gpu_only == true`).
pub fn gpu_presets() -> Vec<&'static PresetMeta> {
    PRESET_CATALOG.iter().filter(|meta| meta.gpu_only).collect()
}

/// Returns `true` if `id` is one of the 128 curated built-in catalog preset IDs.
pub fn is_builtin_preset_id(id: &str) -> bool {
    BUILTIN_PRESET_IDS.contains(&id)
}

/// Resolve the localized display name for any of the 128 built-in catalog presets,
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
    fn catalog_has_128_unique_presets_and_preserves_all_86_original_ids() {
        assert_eq!(PRESET_CATALOG.len(), 128);
        assert_eq!(BUILTIN_PRESET_IDS.len(), 128);
        assert_eq!(LEGACY_V2_PRESET_IDS.len(), 12);
        assert_eq!(
            PRESET_CATALOG.iter().filter(|meta| !meta.gpu_only).count(),
            78
        );
        assert_eq!(
            PRESET_CATALOG.iter().filter(|meta| meta.gpu_only).count(),
            50
        );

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

        // Spot-check community classics, GPU exclusives, and dual-zone presets (`50..86`)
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
            "dual-glacier-magma",
            "dual-sakura-midnight",
            "dual-emerald-gold",
            "dual-cobalt-amber",
        ] {
            let meta = find_preset_meta(dual_id).unwrap();
            assert!(!meta.gpu_only, "{dual_id} must not be gpu_only");
            assert!(
                meta.gpu_effect_override.is_some(),
                "{dual_id} must define a dual-zone gpu_effect_override"
            );
        }

        // Spot-check expanded showcase presets (`86..128`)
        let pearl = find_preset_meta("glacier-pearl-white").unwrap();
        assert_eq!(pearl.scenario, PresetScenario::WorkFocus);
        assert_eq!(pearl.mode, EffectMode::Static);
        assert!(!pearl.gpu_only);

        let laser = find_preset_meta("synthwave-laser").unwrap();
        assert_eq!(laser.scenario, PresetScenario::Reactive);
        assert_eq!(laser.mode, EffectMode::AudioReactive);
        assert_eq!(laser.zone_phase, 0);

        let snow_rtx = find_preset_meta("gpu-snow-pearl-rtx").unwrap();
        assert!(snow_rtx.gpu_only);
        assert_eq!(snow_rtx.scenario, PresetScenario::Gpu);
        assert_eq!(snow_rtx.mode, EffectMode::Static);

        let guard_rtx = find_preset_meta("gpu-rtx-thermal-guard").unwrap();
        assert!(guard_rtx.gpu_only);
        assert_eq!(guard_rtx.mode, EffectMode::TemperatureSync);
        assert_eq!(guard_rtx.zone_phase, 0);

        let bass_rtx = find_preset_meta("gpu-rtx-bass-pulse").unwrap();
        assert!(bass_rtx.gpu_only);
        assert_eq!(bass_rtx.mode, EffectMode::AudioReactive);
        assert_eq!(bass_rtx.zone_phase, 0);

        // Materialized `Vec<Preset>` matches catalog count and dual-zone / gpu_only rules
        let materialized = all_builtin_presets();
        assert_eq!(materialized.len(), 128);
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
        assert_eq!(gpus.len(), 50);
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
    fn all_128_presets_have_valid_hex_palettes_params_and_4_language_copy() {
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

        // Verify all 128 built-in presets have distinct display names in every locale
        for &lang in ResolvedLang::ALL {
            let mut seen_names = HashSet::new();
            for meta in PRESET_CATALOG {
                let display_name = meta.name(lang);
                assert!(
                    seen_names.insert(display_name),
                    "Duplicate localized preset name {display_name:?} for {lang:?} on preset {}",
                    meta.id
                );
            }
        }
    }

    #[test]
    fn all_7_preset_scenarios_cover_all_128_presets_and_localize_in_4_languages() {
        assert_eq!(PresetScenario::ALL.len(), 7);
        assert_eq!(PresetScenario::ALL[0], PresetScenario::Gpu);
        assert_eq!(presets_for_scenario(PresetScenario::Gpu).len(), 50);
        assert_eq!(
            PRESET_CATALOG.iter().filter(|meta| !meta.gpu_only).count(),
            78
        );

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
