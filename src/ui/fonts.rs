//! Typography stack resolution, Direct2D canvas font formatting, family sanitization,
//! and cached Win32 DirectWrite system font enumeration.

use std::collections::HashSet;
use std::sync::OnceLock;

use crate::engine::config::FontPreset;

/// Hard upper bound (64 MiB) for user-imported `.ttf` / `.otf` / `.ttc` / `.woff2` font files.
pub const MAX_CUSTOM_FONT_BYTES: usize = 64 * 1024 * 1024;

const MODERN_SANS_STACK: &str = r#""Segoe UI Variable Text", "Inter", "HarmonyOS Sans SC", "MiSans", "Noto Sans SC", "PingFang SC", "Yu Gothic UI", "Microsoft JhengHei UI", "Microsoft YaHei UI""#;
const NOTO_SANS_STACK: &str = r#""Noto Sans SC", "Source Han Sans SC", "Segoe UI Variable Text", "Yu Gothic UI", "Microsoft JhengHei UI", "Microsoft YaHei UI""#;
const TECH_GEOMETRIC_STACK: &str = r#""Bahnschrift", "DIN Alternate", "Noto Sans SC", "Segoe UI Variable Text", "Yu Gothic UI", "Microsoft YaHei UI""#;
const DEV_MONO_STACK: &str = r#""Cascadia Code", "Cascadia Mono", "JetBrains Mono", "Fira Code", "Sarasa Gothic SC", "Noto Sans SC", "Consolas""#;
const EDITORIAL_SERIF_STACK: &str = r#""Noto Serif SC", "Source Han Serif SC", "Georgia", "Segoe UI Variable Text", "Microsoft YaHei UI""#;

/// Curated modern designer / CJK / developer fonts pinned to the top of the system font picker.
const CURATED_FONT_ORDER: &[&str] = &[
    "Segoe UI Variable Text",
    "Segoe UI Variable Display",
    "Inter",
    "Geist",
    "SF Pro Display",
    "SF Pro Text",
    "PingFang SC",
    "HarmonyOS Sans SC",
    "MiSans",
    "OPPO Sans",
    "LXGW WenKai",
    "Maple Mono",
    "Noto Sans SC",
    "Source Han Sans SC",
    "Sarasa Gothic SC",
    "Bahnschrift",
    "Cascadia Code",
    "Cascadia Mono",
    "JetBrains Mono",
    "Fira Code",
    "Noto Serif SC",
    "DengXian",
    "Yu Gothic UI",
    "Segoe UI",
    "Consolas",
];

/// Non-UI icon, symbol, novelty, or legacy bitmap-era font families excluded from the picker.
const BLOCKED_FONT_FAMILIES: &[&str] = &[
    "segoe fluent icons",
    "segoe mdl2 assets",
    "hololens mdl2 assets",
    "segoe ui emoji",
    "segoe ui symbol",
    "wingdings",
    "webdings",
    "symbol",
    "marlett",
    "mt extra",
    "ms outlook",
    "ms reference specialty",
    "bookshelf symbol",
    "gabriola",
    "comic sans",
    "papyrus",
    "chiller",
    "jokerman",
    "curlz",
    "brush script",
    "impact",
    "simsun",
    "nsimsun",
    "fangsong",
    "kaiti",
    "youyuan",
    "stxingkai",
    "sthupo",
    "stcaiyun",
    "stxinwei",
    "stliti",
];

static INSTALLED_SYSTEM_FONTS: OnceLock<Vec<String>> = OnceLock::new();

/// Returns the built-in CSS font fallback stack for a [`FontPreset`].
///
/// `nsh-platform-windows` builds a true `IDWriteFontFallback` chain across comma-separated
/// CSS font stacks, so placing optical Latin/variable fonts ahead of `Noto Sans SC` ensures
/// crisp Latin numerals and CJK glyphs without falling back to `Microsoft YaHei UI`.
pub fn preset_font_stack(preset: FontPreset) -> &'static str {
    match preset {
        FontPreset::ModernSans | FontPreset::Custom => MODERN_SANS_STACK,
        FontPreset::NotoSans => NOTO_SANS_STACK,
        FontPreset::TechGeometric => TECH_GEOMETRIC_STACK,
        FontPreset::DevMono => DEV_MONO_STACK,
        FontPreset::EditorialSerif => EDITORIAL_SERIF_STACK,
    }
}

/// Sanitizes a raw font family name before inserting it into a CSS font stack.
///
/// Trims whitespace, strips control characters, quotes, semicolons, commas, and backslashes,
/// and rejects empty or overly long (`> 128` chars) names.
pub fn sanitize_font_family_name(raw: &str) -> Option<String> {
    let cleaned: String = raw
        .trim()
        .chars()
        .filter(|c| !c.is_control() && !matches!(c, '"' | '\'' | ';' | ',' | '\\'))
        .collect();
    let trimmed = cleaned.trim();
    if trimmed.is_empty() || trimmed.chars().count() > 128 {
        return None;
    }
    Some(trimmed.to_string())
}

/// Resolves the active CSS font stack for a preset and optional custom family name.
///
/// When `preset == FontPreset::Custom` and `custom_family` sanitizes to a valid family name,
/// the family is placed at the head of a clean CJK/Latin fallback chain so Latin-only custom
/// fonts (such as `Inter` or `JetBrains Mono`) still fall back to `Noto Sans SC` for CJK text.
pub fn resolved_font_stack(preset: FontPreset, custom_family: Option<&str>) -> String {
    if preset == FontPreset::Custom {
        if let Some(fam) = custom_family.and_then(sanitize_font_family_name) {
            return format!(
                r#""{fam}", "Noto Sans SC", "Segoe UI Variable Text", "Yu Gothic UI", "Microsoft JhengHei UI", "Microsoft YaHei UI""#
            );
        }
    }
    preset_font_stack(preset).to_string()
}

/// Formats a valid CSS canvas shorthand font string for NSH Direct2D `Painter::font(...)`.
pub fn canvas_font_spec(
    weight: u16,
    size_px: f32,
    preset: FontPreset,
    custom_family: Option<&str>,
) -> String {
    let w = weight.clamp(1, 1000);
    let sz = if size_px.is_finite() {
        size_px.max(1.0)
    } else {
        12.0
    };
    format!("{w} {sz}px {}", resolved_font_stack(preset, custom_family))
}

fn matches_blocked_family(lower: &str, pat: &str) -> bool {
    match lower.strip_prefix(pat) {
        Some(rest) => {
            rest.is_empty()
                || rest.starts_with(' ')
                || rest.starts_with('-')
                || rest.starts_with('_')
        }
        None => false,
    }
}

/// Returns `true` if `name` is suitable for the UI system font picker.
///
/// Rejects empty strings, vertical CJK `@`-prefixed families, control characters, and
/// symbol/dingbat/icon/novelty/legacy-bitmap-style font families.
pub fn is_clean_ui_font_family(name: &str) -> bool {
    let trimmed = name.trim();
    if trimmed.is_empty() || trimmed.starts_with('@') || trimmed.chars().any(|c| c.is_control()) {
        return false;
    }
    let lower = trimmed.to_ascii_lowercase();
    !BLOCKED_FONT_FAMILIES
        .iter()
        .any(|pat| matches_blocked_family(&lower, pat))
}

fn curated_rank(name: &str) -> Option<usize> {
    CURATED_FONT_ORDER
        .iter()
        .position(|candidate| candidate.eq_ignore_ascii_case(name))
}

fn filter_dedup_and_sort_fonts<I: IntoIterator<Item = String>>(raw_names: I) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut fonts = Vec::new();
    for raw in raw_names {
        let trimmed = raw.trim();
        if !is_clean_ui_font_family(trimmed) {
            continue;
        }
        let key = trimmed.to_lowercase();
        if seen.insert(key) {
            fonts.push(trimmed.to_string());
        }
    }

    fonts.sort_by(|a, b| match (curated_rank(a), curated_rank(b)) {
        (Some(ra), Some(rb)) => ra.cmp(&rb),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => a.to_lowercase().cmp(&b.to_lowercase()).then_with(|| a.cmp(b)),
    });
    fonts
}

#[cfg(windows)]
fn query_installed_system_fonts() -> Vec<String> {
    use windows::Win32::Graphics::DirectWrite::{
        DWRITE_FACTORY_TYPE_SHARED, DWriteCreateFactory, IDWriteFactory, IDWriteFontCollection,
    };
    use windows::core::{BOOL, PCWSTR};

    // SAFETY: Pure read-only COM calls against the shared DirectWrite factory and system
    // font collection; all output pointers and UTF-16 buffers are stack/Vec owned locals.
    let raw_names = unsafe {
        let Ok(factory) = DWriteCreateFactory::<IDWriteFactory>(DWRITE_FACTORY_TYPE_SHARED) else {
            return Vec::new();
        };

        let mut collection: Option<IDWriteFontCollection> = None;
        if factory
            .GetSystemFontCollection(&mut collection, false)
            .is_err()
        {
            return Vec::new();
        }
        let Some(collection) = collection else {
            return Vec::new();
        };

        let en_us_utf16: Vec<u16> = "en-us\0".encode_utf16().collect();
        let en_us = PCWSTR(en_us_utf16.as_ptr());

        let count = collection.GetFontFamilyCount();
        let mut names_out = Vec::with_capacity(count as usize);

        for i in 0..count {
            let Ok(family) = collection.GetFontFamily(i) else {
                continue;
            };
            let Ok(localized) = family.GetFamilyNames() else {
                continue;
            };
            let entry_count = localized.GetCount();
            if entry_count == 0 {
                continue;
            }

            let mut locale_idx: u32 = 0;
            let mut exists = BOOL(0);
            let _ = localized.FindLocaleName(en_us, &mut locale_idx, &mut exists);
            let chosen_idx = if exists.as_bool() { locale_idx } else { 0 };

            let Ok(len) = localized.GetStringLength(chosen_idx) else {
                continue;
            };
            if len == 0 {
                continue;
            }

            let mut buf = vec![0u16; len as usize + 1];
            if localized.GetString(chosen_idx, &mut buf).is_ok() {
                let family_name = String::from_utf16_lossy(&buf[..len as usize]);
                names_out.push(family_name);
            }
        }

        names_out
    };

    filter_dedup_and_sort_fonts(raw_names)
}

#[cfg(not(windows))]
fn query_installed_system_fonts() -> Vec<String> {
    Vec::new()
}

/// Returns clean installed UI font families from Windows DirectWrite, cached for instant access.
///
/// Curated modern designer, CJK, and developer fonts appear first in priority order, followed
/// by all remaining clean installed families sorted alphabetically.
pub fn list_installed_system_fonts() -> Vec<String> {
    INSTALLED_SYSTEM_FONTS
        .get_or_init(query_installed_system_fonts)
        .clone()
}

#[cfg(test)]
mod tests {
    use nsh_core::canvas::CanvasFont;

    use super::*;

    #[test]
    fn preset_font_stacks_match_curated_typography_chains() {
        assert_eq!(preset_font_stack(FontPreset::ModernSans), MODERN_SANS_STACK);
        assert_eq!(preset_font_stack(FontPreset::Custom), MODERN_SANS_STACK);
        assert!(preset_font_stack(FontPreset::ModernSans).starts_with(r#""Segoe UI Variable Text""#));
        assert!(preset_font_stack(FontPreset::ModernSans).contains(r#""Noto Sans SC""#));

        assert!(preset_font_stack(FontPreset::NotoSans).starts_with(r#""Noto Sans SC""#));
        assert!(preset_font_stack(FontPreset::TechGeometric).starts_with(r#""Bahnschrift""#));
        assert!(preset_font_stack(FontPreset::DevMono).starts_with(r#""Cascadia Code""#));
        assert!(preset_font_stack(FontPreset::EditorialSerif).starts_with(r#""Noto Serif SC""#));
    }

    #[test]
    fn sanitize_font_family_name_cleans_and_validates() {
        assert_eq!(
            sanitize_font_family_name("  Segoe UI Variable Text  ").as_deref(),
            Some("Segoe UI Variable Text")
        );
        assert_eq!(
            sanitize_font_family_name(r#""Inter"; 'fallback', \x"#).as_deref(),
            Some("Inter fallback x")
        );
        assert_eq!(
            sanitize_font_family_name("Noto\tSans\nSC\0").as_deref(),
            Some("NotoSansSC")
        );
        assert_eq!(sanitize_font_family_name(""), None);
        assert_eq!(sanitize_font_family_name("   \"' ;, \\ \t\n  "), None);
        assert_eq!(sanitize_font_family_name(&"A".repeat(128)).map(|s| s.len()), Some(128));
        assert_eq!(sanitize_font_family_name(&"A".repeat(129)), None);
    }

    #[test]
    fn resolved_font_stack_handles_custom_and_fallback() {
        let custom = resolved_font_stack(FontPreset::Custom, Some("  \"JetBrains Mono\" ; "));
        assert_eq!(
            custom,
            r#""JetBrains Mono", "Noto Sans SC", "Segoe UI Variable Text", "Yu Gothic UI", "Microsoft JhengHei UI", "Microsoft YaHei UI""#
        );

        // Missing or invalid custom family falls back cleanly to ModernSans stack.
        assert_eq!(
            resolved_font_stack(FontPreset::Custom, None),
            preset_font_stack(FontPreset::ModernSans)
        );
        assert_eq!(
            resolved_font_stack(FontPreset::Custom, Some("   \"\" ; ,  ")),
            preset_font_stack(FontPreset::ModernSans)
        );

        // Non-Custom presets ignore custom_family.
        assert_eq!(
            resolved_font_stack(FontPreset::DevMono, Some("Inter")),
            preset_font_stack(FontPreset::DevMono)
        );
    }

    #[test]
    fn canvas_font_spec_formats_valid_nsh_canvas_fonts() {
        for &preset in FontPreset::ALL {
            let custom = if preset == FontPreset::Custom {
                Some("Inter")
            } else {
                None
            };
            let spec = canvas_font_spec(600, 10.5, preset, custom);
            assert!(spec.starts_with("600 10.5px "));
            let parsed = CanvasFont::parse(&spec)
                .unwrap_or_else(|| panic!("CanvasFont::parse failed for {preset:?}: {spec}"));
            assert_eq!(parsed.weight, 600);
            assert!((parsed.size.0 - 10.5).abs() < 1e-4);
            assert!(parsed.family.is_some());
        }

        // Edge-case weight/size clamping stays parseable.
        let clamped = canvas_font_spec(0, -5.0, FontPreset::ModernSans, None);
        let parsed = CanvasFont::parse(&clamped).expect("clamped canvas font parses");
        assert_eq!(parsed.weight, 1);
        assert!((parsed.size.0 - 1.0).abs() < 1e-4);
    }

    #[test]
    fn clean_ui_font_filter_rejects_junk_and_keeps_modern_fonts() {
        let good = [
            "Segoe UI Variable Text",
            "Noto Sans SC",
            "Noto Serif SC",
            "Bahnschrift",
            "Cascadia Code",
            "Inter",
            "Yu Gothic UI",
            "DengXian",
            "Consolas",
        ];
        for name in good {
            assert!(
                is_clean_ui_font_family(name),
                "expected clean UI font to be accepted: {name}"
            );
        }

        let junk = [
            "",
            "   ",
            "@Microsoft YaHei",
            "@Noto Sans SC",
            "Segoe Fluent Icons",
            "Segoe MDL2 Assets",
            "HoloLens MDL2 Assets",
            "Segoe UI Emoji",
            "Segoe UI Symbol",
            "Wingdings",
            "Wingdings 2",
            "Wingdings 3",
            "Webdings",
            "Symbol",
            "Marlett",
            "MT Extra",
            "MS Outlook",
            "MS Reference Specialty",
            "Bookshelf Symbol 7",
            "Gabriola",
            "Comic Sans MS",
            "Papyrus",
            "Chiller",
            "Jokerman",
            "Curlz MT",
            "Brush Script MT",
            "Impact",
            "SimSun",
            "SimSun-ExtB",
            "NSimSun",
            "FangSong",
            "KaiTi",
            "YouYuan",
            "STXingkai",
            "STHupo",
            "STCaiyun",
            "STXinwei",
            "STLiti",
        ];
        for name in junk {
            assert!(
                !is_clean_ui_font_family(name),
                "expected junk font to be rejected: {name}"
            );
        }
    }

    #[test]
    fn sorting_prioritizes_curated_fonts_and_deduplicates_case_insensitively() {
        let raw = vec![
            "Zeta Sans".to_string(),
            "Arial".to_string(),
            "Noto Sans SC".to_string(),
            "noto sans sc".to_string(),
            "Wingdings".to_string(),
            "@SimHei".to_string(),
            "Segoe UI Variable Text".to_string(),
            "Consolas".to_string(),
            "Inter".to_string(),
            "Bahnschrift".to_string(),
        ];
        let sorted = filter_dedup_and_sort_fonts(raw);
        assert_eq!(
            sorted,
            vec![
                "Segoe UI Variable Text",
                "Inter",
                "Noto Sans SC",
                "Bahnschrift",
                "Consolas",
                "Arial",
                "Zeta Sans",
            ]
        );
    }

    #[cfg(windows)]
    #[test]
    fn live_windows_directwrite_system_fonts_enumeration() {
        let fonts = list_installed_system_fonts();
        assert!(
            !fonts.is_empty(),
            "DirectWrite system font collection should not be empty on Windows"
        );
        assert!(
            fonts.iter().any(|f| f == "Segoe UI Variable Text"),
            "expected 'Segoe UI Variable Text' in installed system fonts; got top 15: {:?}",
            &fonts[..fonts.len().min(15)]
        );
        assert!(
            fonts.iter().any(|f| f == "Noto Sans SC"),
            "expected 'Noto Sans SC' in installed system fonts; got top 15: {:?}",
            &fonts[..fonts.len().min(15)]
        );
        assert!(
            fonts.iter().all(|f| !f.starts_with('@')),
            "vertical '@'-prefixed fonts must be filtered out"
        );
        assert!(
            fonts
                .iter()
                .all(|f| !f.to_ascii_lowercase().starts_with("wingdings")),
            "Wingdings fonts must be filtered out"
        );
        assert!(
            fonts.iter().all(|f| is_clean_ui_font_family(f)),
            "all returned fonts must satisfy is_clean_ui_font_family"
        );

        // Curated priority: Segoe UI Variable Text must rank ahead of Noto Sans SC & generic fonts.
        let pos_segoe_var = fonts
            .iter()
            .position(|f| f == "Segoe UI Variable Text")
            .unwrap();
        let pos_noto = fonts.iter().position(|f| f == "Noto Sans SC").unwrap();
        assert!(
            pos_segoe_var < pos_noto,
            "expected Segoe UI Variable Text ({pos_segoe_var}) before Noto Sans SC ({pos_noto})"
        );

        // Second call returns identical cached result.
        assert_eq!(fonts, list_installed_system_fonts());
    }
}
