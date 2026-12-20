//! Aura Studio Windows entry point (Win32 + Direct2D, zero console window).

#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use nsh_platform_windows as platform;

fn main() -> impl std::process::Termination {
    env_logger::init();
    platform::set_ui_sets(vec![nsh_base::registry(), aura_studio::registry()]);
    platform::run_app(
        platform::AppSource::Rust(platform::Root::of::<aura_studio::App>()),
        platform::AppOptions {
            title: "Aura Studio".to_owned(),
            app_id: "com.local.aurastudio".to_owned(),
            size: (1240, 820),
            ..Default::default()
        },
    )
}
