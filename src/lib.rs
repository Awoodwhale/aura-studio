//! Aura Studio — Native Windows Rust + NSH ARGB lighting console.

pub mod engine;
pub mod hal;
pub mod i18n;
pub mod store;
pub mod telemetry;
pub mod tray_win32;
pub mod ui;

use std::time::Duration;

use nsh_core::desktop::{
    QuitMode, TitleBarControls, TitleBarOptions, TitleBarStyle, WindowAttributes, WindowPosition,
};
use nsh_core::element::desktop::{
    self, OpenChange, quit, register_global_shortcut, set_quit_mode,
};
use nsh_core::prelude::*;

use crate::engine::AuraEngine;
use crate::engine::config::{AppTheme, CloseBehavior};
use crate::i18n::{TextKey, tr};
use crate::tray_win32::TrayCommand;

#[native_module("aura-studio")]
fn native(registry: &mut Registry) {
    registry.register::<App>();
}

fn perform_full_quit() {
    AuraEngine::global().shutdown();
    tray_win32::shutdown_tray();
    quit();
    std::thread::spawn(|| {
        std::thread::sleep(Duration::from_millis(350));
        std::process::exit(0);
    });
}

#[component]
pub fn App() -> impl IntoElement {
    // 1. Boot the background HID lighting engine, immortal Win32 system tray host,
    //    and optional user-imported local font file re-registration.
    let _ = AuraEngine::global();
    tray_win32::start();
    store::bootstrap_custom_font_on_startup();

    // 2. Synchronize window chrome & NSH appearance (Light / Dark / System) reactively
    //    and let our CloseBehavior setting decide whether closing hides to tray or exits.
    set_quit_mode(QuitMode::Explicit);

    effect(|| {
        let appearance = match store::app_theme() {
            AppTheme::System => Appearance::System,
            AppTheme::Dark => Appearance::Dark,
            AppTheme::Light => Appearance::Light,
        };
        set_color_scheme(appearance);
    });

    // 2b. Synchronize global UI typography stack (`FONT_SANS`) & text scale reactively.
    //     `tokens()` is read inside `untracked(...)` so calling `set_tokens(...)` never loops.
    effect(|| {
        let stack = store::resolved_font_stack();
        let scale = store::font_scale_factor();
        let mut next = untracked(|| (*tokens()).clone());
        next.set_font(nsh_core::element::FONT_SANS, stack);
        set_tokens(next);
        set_font_scale(Some(scale));
    });

    // 3. Synchronize NSH ambient locale and Win32 tray tooltip on language change.
    effect(|| {
        let selected = store::selected_language();
        i18n::sync_nsh_locale(selected);
        tray_win32::refresh_tooltip();
    });

    // 4. Process clicks & menu selections from our native Win32 system tray icon.
    set_interval(Duration::from_millis(80), || {
        for cmd in tray_win32::drain_commands() {
            match cmd {
                TrayCommand::OpenConsole => {
                    store::show_main_window();
                    AuraEngine::global().set_ui_visible(true);
                    tray_win32::focus_existing_main_window();
                    std::thread::spawn(|| {
                        std::thread::sleep(Duration::from_millis(120));
                        tray_win32::focus_existing_main_window();
                    });
                }
                TrayCommand::TogglePower => store::toggle_power(),
                TrayCommand::ApplyPreset(id) => store::apply_preset(&id),
                TrayCommand::Reconnect => store::reconnect_hardware(),
                TrayCommand::Quit => perform_full_quit(),
            }
        }
    });

    // 5. Dynamically register the user-configured global lighting toggle shortcut.
    //    Automatically unregisters the old binding whenever the shortcut changes, is disabled,
    //    or while the Settings key recorder is actively capturing a new combination.
    effect(|| {
        let recording = store::is_hotkey_recording();
        let hotkey = store::global_hotkey();
        if recording {
            return;
        }
        if hotkey.trim().is_empty() {
            store::set_hotkey_bind_status(store::HotkeyBindStatus::Disabled);
            return;
        }
        let answer = register_global_shortcut(&hotkey, || {
            store::toggle_power();
        });
        let expected = hotkey.clone();
        spawn(async move {
            let ok = answer.await;
            if store::global_hotkey_untracked() == expected && !store::is_hotkey_recording() {
                store::set_hotkey_bind_status(if ok {
                    store::HotkeyBindStatus::Active
                } else {
                    store::HotkeyBindStatus::Conflict
                });
            }
        });
    });

    // 6. Wake and show the existing window if the user launches the EXE a second time.
    spawn(async {
        loop {
            let _ = next_second_instance().await;
            store::show_main_window();
            AuraEngine::global().set_ui_visible(true);
            tray_win32::focus_existing_main_window();
        }
    });

    let main_open = store::state().with(|s| s.main_open);

    // Keep background telemetry polling synchronized whenever main window visibility changes.
    effect(move || {
        AuraEngine::global().set_ui_visible(main_open.get());
    });

    // 7. Configure Win11 frameless unified titlebar (preserves native rounded corners, shadow,
    //    resize edges, Aero Snap / Snap Layouts, and Segoe Fluent caption buttons).
    let mut tb = TitleBarOptions::default();
    tb.style = TitleBarStyle::Hidden;
    tb.height = Some(px(40.0));
    tb.controls = TitleBarControls::System;

    let mut attrs = WindowAttributes::default();
    attrs.title_bar = Some(tb);
    attrs.min_size = Some(Some(size(px(760.0), px(540.0))));

    desktop::window()
        .id("main")
        .title(move || tr(store::lang(), TextKey::WindowTitle).to_string())
        .default_size(size(px(1240.0), px(820.0)))
        .default_position(WindowPosition::Center)
        .attributes(attrs)
        .open(main_open)
        .on_open_change(move |ev: &OpenChange| {
            AuraEngine::global().set_ui_visible(ev.open);
            main_open.set(ev.open);
            if !ev.open && store::close_behavior_untracked() == CloseBehavior::QuitApp {
                perform_full_quit();
            }
        })
        .content(ui::app_shell)
}
