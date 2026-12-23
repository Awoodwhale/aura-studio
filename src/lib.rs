//! Aura Studio — Native Windows Rust + NSH ARGB lighting console.

pub mod engine;
pub mod hal;
pub mod i18n;
pub mod store;
pub mod telemetry;
pub mod tray_win32;
pub mod ui;

use std::cell::Cell;
use std::rc::Rc;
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

    let theme_memo = computed(store::app_theme);
    effect(move || {
        let appearance = match theme_memo.get() {
            AppTheme::System => Appearance::System,
            AppTheme::Dark => Appearance::Dark,
            AppTheme::Light => Appearance::Light,
        };
        set_color_scheme(appearance);
    });

    // 2b. Synchronize global UI typography stack (`FONT_SANS`) & text scale reactively.
    //     `tokens()` is read inside `untracked(...)` so calling `set_tokens(...)` never loops.
    let typography_memo = computed(|| (store::resolved_font_stack(), store::font_scale_pct()));
    effect(move || {
        let (stack, scale_pct) = typography_memo.get();
        let scale = (scale_pct as f32) / 100.0;
        let mut next = untracked(|| (*tokens()).clone());
        next.set_font(nsh_core::element::FONT_SANS, stack);
        set_tokens(next);
        set_font_scale(Some(scale));
    });

    // 3. Synchronize NSH ambient locale and Win32 tray tooltip on language change.
    let lang_memo = computed(store::selected_language);
    effect(move || {
        let selected = lang_memo.get();
        i18n::sync_nsh_locale(selected);
        tray_win32::refresh_tooltip();
    });

    // 4. Process clicks & menu selections from our native Win32 system tray icon.
    set_interval(Duration::from_millis(80), || {
        for cmd in tray_win32::drain_commands() {
            match cmd {
                TrayCommand::OpenConsole => {
                    store::show_main_window();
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
    //    Memoized on `(recording, hotkey)` so unrelated config writes (slider drags, preset
    //    clicks, or power toggles) never unregister/re-register the OS hotkey. A monotonic
    //    generation counter prevents stale async answers from superseded registrations from
    //    overwriting `HotkeyBindStatus`.
    let hotkey_memo = computed(|| (store::is_hotkey_recording(), store::global_hotkey()));
    let hotkey_bind_gen = Rc::new(Cell::new(0u64));
    effect(move || {
        let gen_id = hotkey_bind_gen.get().wrapping_add(1);
        hotkey_bind_gen.set(gen_id);
        let (recording, hotkey) = hotkey_memo.get();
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
        let bind_gen_check = Rc::clone(&hotkey_bind_gen);
        spawn(async move {
            let ok = answer.await;
            if bind_gen_check.get() == gen_id && store::global_hotkey_untracked() == expected {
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
