//! Dedicated full-page "About Aura Studio" showcase: hero brand header, 6-card core
//! capability grid, hardware & platform compatibility matrix, project metadata table,
//! and interactive shortcuts / open-source community panel.

use nsh_base::button;
use nsh_core::prelude::*;

use crate::i18n::{TextKey, tr};
use crate::store;
use crate::ui::controls::{card, cyan_cta_button, pill_badge, section_title, surface_button};
use crate::ui::icons::{
    ICON_BUG, ICON_COPY, ICON_CUBE, ICON_DEVICES, ICON_EXTERNAL_LINK, ICON_EYE, ICON_FAN,
    ICON_GAUGE, ICON_GITHUB, ICON_GPU, ICON_KEYBOARD, ICON_MOTHERBOARD, ICON_ORBIT, ICON_PRESETS,
    ICON_SETTINGS, ICON_SHIELD_CHECK, ICON_STAR, ICON_STUDIO, ICON_TAG, ICON_USER, ICON_VOLUME,
    ICON_ZAP, svg_icon_adaptive,
};
use crate::ui::theme;

const APP_RUNTIME_LABEL: &str = "Rust 2024 · NSH · Direct2D";
const APP_STACK_BADGE: &str = "Rust + Direct2D";
const APP_PLATFORM_BADGE: &str = "Windows 10 / 11 x64";
const APP_REPO_SHORT: &str = "Awoodwhale/aura-studio";
const APP_CONFIG_DISPLAY_PATH: &str = r"%APPDATA%\AuraStudio\config.json";

fn capabilities_grid_cols(content_w: f32) -> u16 {
    if content_w < 580.0 {
        1
    } else if content_w < 860.0 {
        2
    } else {
        3
    }
}

fn compatibility_grid_cols(content_w: f32) -> u16 {
    if content_w < 640.0 {
        1
    } else {
        2
    }
}

fn bottom_details_grid_cols(content_w: f32) -> u16 {
    if content_w < 740.0 {
        1
    } else {
        2
    }
}

/// Full dedicated About page rendered inside the main scroll shell.
pub fn about_page() -> impl IntoElement {
    view()
        .w_full()
        .max_w(px(940.0))
        .gap_5()
        .child(page_header())
        .child(hero_showcase_card())
        .child(capabilities_section_card())
        .child(compatibility_matrix_card())
        .child(bottom_details_row())
}

fn divider() -> View {
    view().w_full().h(px(1.0)).bg(theme::border_subtle())
}

// ---------------------------------------------------------------------------
// 1. Page Header
// ---------------------------------------------------------------------------

fn page_header() -> impl IntoElement {
    view()
        .gap_1()
        .child(
            text(move || tr(store::lang(), TextKey::NavAbout))
                .text_xl()
                .font_weight(FontWeight::MEDIUM)
                .text_color(theme::text_primary()),
        )
        .child(
            text(move || tr(store::lang(), TextKey::AboutPageSubtitle))
                .text_xs()
                .text_color(theme::text_secondary()),
        )
}

// ---------------------------------------------------------------------------
// 2. Hero Showcase Card
// ---------------------------------------------------------------------------

fn hero_showcase_card() -> impl IntoElement {
    card()
        .p_5()
        .gap_4()
        .child(hero_brand_header())
        .child(
            view().w_full().min_w(px(0.0)).child(
                text(move || tr(store::lang(), TextKey::AboutDescription))
                    .text_xs()
                    .text_color(theme::text_secondary()),
            ),
        )
        .child(divider())
        .child(hero_actions_bar())
}

fn hero_brand_header() -> impl IntoElement {
    view()
        .w_full()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap_4()
        .child(
            // 64x64 crisp framed application emblem
            view()
                .size(px(64.0))
                .flex_shrink_0()
                .rounded(px(16.0))
                .bg(theme::bg_elevated())
                .border_1()
                .border_color(theme::border_default())
                .items_center()
                .justify_center()
                .child(crate::ui::titlebar::app_logo_image(54.0)),
        )
        .child(
            view()
                .flex_1()
                .min_w(px(220.0))
                .gap_1p5()
                .child(
                    view()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .child(
                            text(move || tr(store::lang(), TextKey::BrandName))
                                .text_xl()
                                .font_weight(FontWeight::BOLD)
                                .text_color(theme::text_primary()),
                        )
                        .child(pill_badge(
                            || format!("v{}", env!("CARGO_PKG_VERSION")),
                            theme::accent_cyan(),
                            theme::accent_cyan_dim(),
                            theme::accent_cyan(),
                        ))
                        .child(pill_badge(
                            || tr(store::lang(), TextKey::AboutBadgeMitLicense).to_string(),
                            theme::accent_emerald(),
                            theme::accent_emerald_dim(),
                            theme::accent_emerald(),
                        ))
                        .child(pill_badge(
                            || APP_STACK_BADGE.to_string(),
                            theme::accent_violet(),
                            theme::accent_violet_dim(),
                            theme::accent_violet(),
                        ))
                        .child(live_architecture_badge()),
                )
                .child(
                    text(move || tr(store::lang(), TextKey::AboutTagline))
                        .text_sm()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme::text_secondary()),
                ),
        )
}

fn live_architecture_badge() -> impl IntoElement {
    view()
        .px_2p5()
        .py_0p5()
        .rounded_full()
        .bg(move || {
            if store::pawnio_enabled() {
                theme::accent_cyan_dim()
            } else {
                theme::accent_emerald_dim()
            }
        })
        .border_1()
        .border_color(move || {
            if store::pawnio_enabled() {
                theme::accent_cyan()
            } else {
                theme::accent_emerald()
            }
        })
        .flex_row()
        .items_center()
        .gap_1p5()
        .child(
            view()
                .size(px(6.5))
                .flex_shrink_0()
                .rounded_full()
                .bg(move || {
                    if store::pawnio_enabled() {
                        theme::accent_cyan()
                    } else {
                        theme::accent_emerald()
                    }
                }),
        )
        .child(
            text(move || {
                let key = if store::pawnio_enabled() {
                    TextKey::AboutArchPawnIo
                } else {
                    TextKey::AboutArchUserMode
                };
                tr(store::lang(), key)
            })
            .text_xs()
            .font_weight(FontWeight::MEDIUM)
            .text_color(move || {
                if store::pawnio_enabled() {
                    theme::accent_cyan()
                } else {
                    theme::accent_emerald()
                }
            }),
        )
}

fn hero_actions_bar() -> impl IntoElement {
    view()
        .w_full()
        .flex_row()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap_3()
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(
                    cyan_cta_button(34.0, 8.0, || {
                        store::open_external_url(store::GITHUB_REPO_URL)
                    })
                    .px_3p5()
                    .gap_1p5()
                    .child(svg_icon_adaptive(ICON_GITHUB, 14.5, theme::accent_cyan()))
                    .child(
                        text(move || tr(store::lang(), TextKey::AboutBtnGitHub))
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(theme::accent_cyan()),
                    )
                    .child(svg_icon_adaptive(
                        ICON_EXTERNAL_LINK,
                        11.5,
                        theme::accent_cyan(),
                    )),
                )
                .child(
                    surface_button(34.0, 8.0, || {
                        store::open_external_url(store::GITHUB_RELEASES_URL)
                    })
                    .px_3()
                    .gap_1p5()
                    .child(svg_icon_adaptive(ICON_TAG, 13.5, theme::text_secondary()))
                    .child(
                        text(move || tr(store::lang(), TextKey::AboutBtnReleases))
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(theme::text_primary()),
                    ),
                )
                .child(
                    surface_button(34.0, 8.0, || {
                        store::open_external_url(store::GITHUB_ISSUES_URL)
                    })
                    .px_3()
                    .gap_1p5()
                    .child(svg_icon_adaptive(ICON_BUG, 13.5, theme::text_secondary()))
                    .child(
                        text(move || tr(store::lang(), TextKey::AboutBtnIssues))
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(theme::text_primary()),
                    ),
                )
                .child(
                    surface_button(34.0, 8.0, || store::copy_repo_url())
                        .px_3()
                        .gap_1p5()
                        .child(svg_icon_adaptive(ICON_COPY, 13.0, theme::text_secondary()))
                        .child(
                            text(move || tr(store::lang(), TextKey::AboutBtnCopyUrl))
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(theme::text_primary()),
                        ),
                ),
        )
        .child(
            pill_badge(
                || tr(store::lang(), TextKey::AboutOpenSourceBadge).to_string(),
                theme::text_secondary(),
                theme::bg_surface(),
                theme::border_default(),
            ),
        )
}

// ---------------------------------------------------------------------------
// 3. Core Capabilities 6-Card Grid
// ---------------------------------------------------------------------------

fn capabilities_section_card() -> impl IntoElement {
    let pink_dim = theme::adaptive(0xFCE7F3, 0x2D1325);

    card()
        .gap_3p5()
        .child(section_title(move || {
            tr(store::lang(), TextKey::AboutSectionCapabilities)
        }))
        .child(
            view()
                .w_full()
                .grid()
                .grid_cols(move || capabilities_grid_cols(store::content_w()))
                .gap_3()
                .child(capability_tile(
                    ICON_ZAP,
                    theme::accent_cyan(),
                    theme::accent_cyan_dim(),
                    TextKey::AboutHighlightEngineTitle,
                    TextKey::AboutHighlightEngineBody,
                ))
                .child(capability_tile(
                    ICON_STUDIO,
                    theme::accent_violet(),
                    theme::accent_violet_dim(),
                    TextKey::AboutHighlightSyncTitle,
                    TextKey::AboutHighlightSyncBody,
                ))
                .child(capability_tile(
                    ICON_CUBE,
                    theme::accent_amber(),
                    theme::accent_warn_dim(),
                    TextKey::AboutHighlight3dTitle,
                    TextKey::AboutHighlight3dBody,
                ))
                .child(capability_tile(
                    ICON_PRESETS,
                    theme::accent_pink(),
                    pink_dim,
                    TextKey::AboutHighlightPresetsTitle,
                    TextKey::AboutHighlightPresetsBody,
                ))
                .child(capability_tile(
                    ICON_GAUGE,
                    theme::accent_cyan(),
                    theme::accent_cyan_dim(),
                    TextKey::AboutHighlightCurvesTitle,
                    TextKey::AboutHighlightCurvesBody,
                ))
                .child(capability_tile(
                    ICON_SHIELD_CHECK,
                    theme::accent_emerald(),
                    theme::accent_emerald_dim(),
                    TextKey::AboutHighlightSafeTitle,
                    TextKey::AboutHighlightSafeBody,
                )),
        )
}

fn capability_tile(
    icon: &'static str,
    accent_fg: AdaptiveColor,
    accent_bg: AdaptiveColor,
    title_key: TextKey,
    body_key: TextKey,
) -> impl IntoElement {
    view()
        .w_full()
        .min_w(px(0.0))
        .rounded(px(10.0))
        .bg(theme::bg_surface())
        .border_1()
        .border_color(theme::border_subtle())
        .p_3p5()
        .gap_2p5()
        .child(
            view()
                .flex_row()
                .items_center()
                .gap_2p5()
                .child(
                    view()
                        .size(px(30.0))
                        .flex_shrink_0()
                        .rounded(px(8.0))
                        .bg(accent_bg)
                        .items_center()
                        .justify_center()
                        .child(svg_icon_adaptive(icon, 15.0, accent_fg)),
                )
                .child(
                    view()
                        .flex_1()
                        .min_w(px(0.0))
                        .child(
                            text(move || tr(store::lang(), title_key))
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(theme::text_primary()),
                        ),
                ),
        )
        .child(
            text(move || tr(store::lang(), body_key))
                .text_xs()
                .text_color(theme::text_secondary()),
        )
}

// ---------------------------------------------------------------------------
// 4. Supported Hardware & Platform Compatibility Matrix Card
// ---------------------------------------------------------------------------

fn compatibility_matrix_card() -> impl IntoElement {
    card()
        .gap_3p5()
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap_2()
                .child(section_title(move || {
                    tr(store::lang(), TextKey::AboutSectionCompatibility)
                }))
                .child(pill_badge(
                    || APP_PLATFORM_BADGE.to_string(),
                    theme::text_secondary(),
                    theme::bg_surface(),
                    theme::border_default(),
                )),
        )
        .child(
            view()
                .w_full()
                .grid()
                .grid_cols(move || compatibility_grid_cols(store::content_w()))
                .gap_2p5()
                .child(compatibility_tile(
                    ICON_MOTHERBOARD,
                    theme::accent_cyan(),
                    theme::accent_cyan_dim(),
                    TextKey::AboutCompatMbLabel,
                    TextKey::AboutCompatMbValue,
                ))
                .child(compatibility_tile(
                    ICON_GPU,
                    theme::accent_violet(),
                    theme::accent_violet_dim(),
                    TextKey::AboutCompatGpuLabel,
                    TextKey::AboutCompatGpuValue,
                ))
                .child(compatibility_tile(
                    ICON_FAN,
                    theme::accent_emerald(),
                    theme::accent_emerald_dim(),
                    TextKey::AboutCompatFanLabel,
                    TextKey::AboutCompatFanValue,
                ))
                .child(compatibility_tile(
                    ICON_VOLUME,
                    theme::accent_amber(),
                    theme::accent_warn_dim(),
                    TextKey::AboutCompatSysLabel,
                    TextKey::AboutCompatSysValue,
                )),
        )
}

fn compatibility_tile(
    icon: &'static str,
    accent_fg: AdaptiveColor,
    accent_bg: AdaptiveColor,
    label_key: TextKey,
    value_key: TextKey,
) -> impl IntoElement {
    view()
        .w_full()
        .min_w(px(0.0))
        .rounded(px(10.0))
        .bg(theme::bg_surface())
        .border_1()
        .border_color(theme::border_subtle())
        .p_3()
        .flex_row()
        .items_start()
        .gap_3()
        .child(
            view()
                .size(px(32.0))
                .flex_shrink_0()
                .rounded(px(8.0))
                .bg(accent_bg)
                .items_center()
                .justify_center()
                .child(svg_icon_adaptive(icon, 16.0, accent_fg)),
        )
        .child(
            view()
                .flex_1()
                .min_w(px(0.0))
                .gap_1()
                .child(
                    text(move || tr(store::lang(), label_key))
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme::text_primary()),
                )
                .child(
                    text(move || tr(store::lang(), value_key))
                        .text_xs()
                        .text_color(theme::text_secondary()),
                ),
        )
}

// ---------------------------------------------------------------------------
// 5. Two-Column Bottom Row (Project Details + Shortcuts & Open-Source Tips)
// ---------------------------------------------------------------------------

fn bottom_details_row() -> impl IntoElement {
    view()
        .w_full()
        .grid()
        .grid_cols(move || bottom_details_grid_cols(store::content_w()))
        .gap_4()
        .child(project_details_card())
        .child(shortcuts_and_community_card())
}

fn project_details_card() -> impl IntoElement {
    card()
        .w_full()
        .min_w(px(0.0))
        .gap_3()
        .child(section_title(move || {
            tr(store::lang(), TextKey::AboutSectionProject)
        }))
        .child(
            view()
                .w_full()
                .rounded(px(10.0))
                .bg(theme::bg_surface())
                .border_1()
                .border_color(theme::border_subtle())
                .overflow_hidden()
                .child(info_row(
                    ICON_USER,
                    TextKey::AboutLabelAuthor,
                    false,
                    about_link_button(store::GITHUB_AUTHOR_URL, || {
                        view()
                            .flex_row()
                            .items_center()
                            .gap_1p5()
                            .child(
                                text(store::GITHUB_AUTHOR_NAME)
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(theme::text_primary()),
                            )
                            .child(
                                text(format!("({})", store::GITHUB_AUTHOR_HANDLE))
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(theme::accent_cyan()),
                            )
                            .child(svg_icon_adaptive(
                                ICON_EXTERNAL_LINK,
                                11.0,
                                theme::accent_cyan(),
                            ))
                    }),
                ))
                .child(info_row(
                    ICON_GITHUB,
                    TextKey::AboutLabelRepository,
                    true,
                    about_link_button(store::GITHUB_REPO_URL, || {
                        view()
                            .flex_row()
                            .items_center()
                            .gap_1p5()
                            .min_w(px(0.0))
                            .child(
                                text(APP_REPO_SHORT)
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .truncate()
                                    .text_color(theme::accent_cyan()),
                            )
                            .child(svg_icon_adaptive(
                                ICON_EXTERNAL_LINK,
                                11.0,
                                theme::accent_cyan(),
                            ))
                    }),
                ))
                .child(info_row(
                    ICON_SHIELD_CHECK,
                    TextKey::AboutLabelLicense,
                    true,
                    pill_badge(
                        || tr(store::lang(), TextKey::AboutBadgeMitLicense).to_string(),
                        theme::accent_emerald(),
                        theme::accent_emerald_dim(),
                        theme::accent_emerald(),
                    ),
                ))
                .child(info_row(
                    ICON_DEVICES,
                    TextKey::AboutLabelRuntime,
                    true,
                    text(APP_RUNTIME_LABEL)
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_right()
                        .text_color(theme::text_primary()),
                ))
                .child(info_row(
                    ICON_TAG,
                    TextKey::AboutVersion,
                    true,
                    text(format!("v{}", env!("CARGO_PKG_VERSION")))
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .tabular_nums()
                        .text_color(theme::text_primary()),
                ))
                .child(info_row(
                    ICON_SETTINGS,
                    TextKey::AboutLabelConfigPath,
                    true,
                    text(APP_CONFIG_DISPLAY_PATH)
                        .max_w(percentage(1.0))
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .truncate()
                        .text_right()
                        .text_color(theme::text_secondary()),
                )),
        )
}

fn shortcuts_and_community_card() -> impl IntoElement {
    card()
        .w_full()
        .min_w(px(0.0))
        .gap_3()
        .child(section_title(move || {
            tr(store::lang(), TextKey::AboutSectionTips)
        }))
        .child(
            view()
                .w_full()
                .gap_2()
                .child(tip_row(
                    ICON_KEYBOARD,
                    theme::accent_cyan(),
                    theme::accent_cyan_dim(),
                    TextKey::AboutTipHotkeyTitle,
                    true,
                    TextKey::AboutTipHotkeyBody,
                ))
                .child(tip_row(
                    ICON_ORBIT,
                    theme::accent_amber(),
                    theme::accent_warn_dim(),
                    TextKey::AboutTipOrbitTitle,
                    false,
                    TextKey::AboutTipOrbitBody,
                ))
                .child(tip_row(
                    ICON_EYE,
                    theme::accent_violet(),
                    theme::accent_violet_dim(),
                    TextKey::AboutTipSandboxTitle,
                    false,
                    TextKey::AboutTipSandboxBody,
                )),
        )
        .child(community_banner())
}

fn tip_row(
    icon: &'static str,
    accent_fg: AdaptiveColor,
    accent_bg: AdaptiveColor,
    title_key: TextKey,
    show_live_hotkey_chip: bool,
    body_key: TextKey,
) -> impl IntoElement {
    let mut header = view()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap_2()
        .child(
            text(move || tr(store::lang(), title_key))
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(theme::text_primary()),
        );

    if show_live_hotkey_chip {
        header = header.child(
            view()
                .px_1p5()
                .py_0p5()
                .rounded(px(5.0))
                .bg(theme::bg_elevated())
                .border_1()
                .border_color(theme::border_default())
                .child(
                    text(move || {
                        store::global_hotkey_display().unwrap_or_else(|| {
                            tr(store::lang(), TextKey::HotkeyDisabledLabel).to_string()
                        })
                    })
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .tabular_nums()
                    .text_color(move || {
                        if store::global_hotkey_display().is_some() {
                            theme::accent_cyan()
                        } else {
                            theme::text_muted()
                        }
                    }),
                ),
        );
    }

    view()
        .w_full()
        .min_w(px(0.0))
        .rounded(px(10.0))
        .bg(theme::bg_surface())
        .border_1()
        .border_color(theme::border_subtle())
        .p_3()
        .flex_row()
        .items_start()
        .gap_2p5()
        .child(
            view()
                .size(px(28.0))
                .flex_shrink_0()
                .rounded(px(7.0))
                .bg(accent_bg)
                .items_center()
                .justify_center()
                .child(svg_icon_adaptive(icon, 14.0, accent_fg)),
        )
        .child(
            view()
                .flex_1()
                .min_w(px(0.0))
                .gap_1()
                .child(header)
                .child(
                    text(move || tr(store::lang(), body_key))
                        .text_xs()
                        .text_color(theme::text_secondary()),
                ),
        )
}

fn community_banner() -> impl IntoElement {
    view()
        .w_full()
        .min_w(px(0.0))
        .rounded(px(10.0))
        .bg(theme::bg_surface())
        .border_1()
        .border_color(theme::border_subtle())
        .p_3()
        .gap_2()
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap_2()
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .child(svg_icon_adaptive(ICON_STAR, 14.0, theme::accent_amber()))
                        .child(
                            text(move || tr(store::lang(), TextKey::AboutCommunityTitle))
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(theme::text_primary()),
                        ),
                )
                .child(about_link_button(store::GITHUB_REPO_URL, || {
                    view()
                        .flex_row()
                        .items_center()
                        .gap_1()
                        .child(svg_icon_adaptive(ICON_GITHUB, 12.0, theme::accent_cyan()))
                        .child(
                            text(move || tr(store::lang(), TextKey::AboutBtnGitHub))
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(theme::accent_cyan()),
                        )
                        .child(svg_icon_adaptive(
                            ICON_EXTERNAL_LINK,
                            10.5,
                            theme::accent_cyan(),
                        ))
                })),
        )
        .child(
            text(move || tr(store::lang(), TextKey::AboutCommunityBody))
                .text_xs()
                .text_color(theme::text_secondary()),
        )
}

fn info_row(
    icon: &'static str,
    label_key: TextKey,
    top_border: bool,
    value_el: impl IntoElement,
) -> impl IntoElement {
    let mut row = view()
        .w_full()
        .px_3p5()
        .py_2p5()
        .flex_row()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap_2p5();
    if top_border {
        row = row.border_t_1().border_color(theme::border_subtle());
    }
    row.child(
        view()
            .flex_row()
            .items_center()
            .gap_2()
            .flex_shrink_0()
            .child(svg_icon_adaptive(icon, 13.5, theme::text_muted()))
            .child(
                text(move || tr(store::lang(), label_key))
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(theme::text_muted()),
            ),
    )
    .child(
        view()
            .flex_1()
            .min_w(px(140.0))
            .items_end()
            .child(value_el),
    )
}

fn about_link_button<E: IntoElement>(
    url: &'static str,
    content: impl FnOnce() -> E,
) -> impl IntoElement {
    button()
        .on_press(move || store::open_external_url(url))
        .cursor_pointer()
        .max_w(percentage(1.0))
        .min_w(px(0.0))
        .px_2p5()
        .py_1()
        .rounded(px(7.0))
        .bg(theme::bg_elevated())
        .border_1()
        .border_color(theme::border_subtle())
        .hover(|s| s.bg(theme::bg_hover()).border_color(theme::accent_cyan()))
        .active(|s| s.opacity(0.82))
        .transition_colors()
        .duration(160.0_f32)
        .ease_out()
        .items_center()
        .justify_center()
        .child(content())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn responsive_grid_breakpoints_scale_cleanly() {
        assert_eq!(capabilities_grid_cols(480.0), 1);
        assert_eq!(capabilities_grid_cols(700.0), 2);
        assert_eq!(capabilities_grid_cols(920.0), 3);

        assert_eq!(compatibility_grid_cols(560.0), 1);
        assert_eq!(compatibility_grid_cols(720.0), 2);

        assert_eq!(bottom_details_grid_cols(680.0), 1);
        assert_eq!(bottom_details_grid_cols(820.0), 2);
    }

    #[test]
    fn about_page_constants_are_clean_and_valid() {
        assert!(!APP_RUNTIME_LABEL.is_empty());
        assert!(!APP_STACK_BADGE.is_empty());
        assert!(!APP_PLATFORM_BADGE.is_empty());
        assert!(APP_CONFIG_DISPLAY_PATH.ends_with("config.json"));
        assert!(store::GITHUB_REPO_URL.ends_with(APP_REPO_SHORT));
    }
}
