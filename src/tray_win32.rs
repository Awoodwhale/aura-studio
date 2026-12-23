//! Native Win32 System Tray (`Shell_NotifyIconW`) + Power Resume & USB Arrival host window.
//!
//! Runs on its own dedicated hidden top-level Win32 message loop so the notification-area
//! icon (loaded in full color from executable Resource ID 1 `assets/icon.ico`) stays alive
//! even when the NSH console window is closed/hidden to tray, survives Explorer restarts
//! (`TaskbarCreated`), and dynamically builds localized right-click menus on every open.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::thread;
use std::time::Duration;

use windows::Win32::Foundation::{HWND, LPARAM, POINT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Shell::{
    NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NOTIFY_ICON_MESSAGE,
    NOTIFYICONDATAW, Shell_NotifyIconW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyIcon, DestroyMenu,
    DestroyWindow, DispatchMessageW, EnumWindows, GetCursorPos, GetMessageW, GetSystemMetrics,
    GetWindowThreadProcessId, HICON, HMENU, IDI_APPLICATION, IMAGE_ICON, IsIconic,
    IsWindowVisible, LR_DEFAULTCOLOR, LoadIconW, LoadImageW, MF_CHECKED, MF_POPUP, MF_SEPARATOR,
    MF_STRING, MSG, PBT_APMRESUMEAUTOMATIC, PBT_APMRESUMESUSPEND, PostMessageW, PostQuitMessage,
    RegisterClassW, RegisterWindowMessageW, SM_CXSMICON, SM_CYSMICON, SW_RESTORE, SW_SHOW,
    SetForegroundWindow, ShowWindow, TPM_BOTTOMALIGN, TPM_LEFTALIGN, TPM_RIGHTBUTTON,
    TrackPopupMenu, TranslateMessage, WM_APP, WM_COMMAND, WM_DEVICECHANGE, WM_LBUTTONDBLCLK,
    WM_LBUTTONUP, WM_POWERBROADCAST, WM_RBUTTONUP, WNDCLASSW, WS_OVERLAPPEDWINDOW,
};
use windows::core::{BOOL, PCWSTR};

use crate::engine::AuraEngine;
use crate::i18n::{self, TextKey, tr};

const WM_TRAY_CALLBACK: u32 = WM_APP + 101;
const WM_TRAY_UPDATE_TIP: u32 = WM_APP + 102;
const WM_TRAY_SHUTDOWN: u32 = WM_APP + 103;
const TRAY_UID: u32 = 1;

const CMD_OPEN_CONSOLE: usize = 1001;
const CMD_TOGGLE_POWER: usize = 1002;
const CMD_RECONNECT: usize = 1003;
const CMD_QUIT: usize = 1004;
const CMD_PRESET_BASE: usize = 2000;

#[derive(Debug, Clone)]
pub enum TrayCommand {
    OpenConsole,
    TogglePower,
    ApplyPreset(String),
    Reconnect,
    Quit,
}

static PENDING_COMMANDS: OnceLock<Mutex<VecDeque<TrayCommand>>> = OnceLock::new();
static TRAY_HWND: OnceLock<Mutex<isize>> = OnceLock::new();
static TASKBAR_CREATED_MSG: OnceLock<u32> = OnceLock::new();
static STARTED: OnceLock<()> = OnceLock::new();
static RECONNECT_SCHEDULED: AtomicBool = AtomicBool::new(false);

thread_local! {
    /// Snapshot of preset IDs indexed by `(cmd_id - CMD_PRESET_BASE)` for the active popup menu.
    /// Prevents index drift if presets are added/deleted while the menu is open.
    static MENU_PRESET_IDS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

fn schedule_delayed_reconnect(delay: Duration) {
    if RECONNECT_SCHEDULED
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        return;
    }
    if thread::Builder::new()
        .name("aura-tray-reconnect".to_string())
        .spawn(move || {
            thread::sleep(delay);
            RECONNECT_SCHEDULED.store(false, Ordering::Release);
            AuraEngine::global().request_reconnect();
        })
        .is_err()
    {
        RECONNECT_SCHEDULED.store(false, Ordering::Release);
    }
}

fn queue() -> &'static Mutex<VecDeque<TrayCommand>> {
    PENDING_COMMANDS.get_or_init(|| Mutex::new(VecDeque::new()))
}

fn push_cmd(cmd: TrayCommand) {
    if let Ok(mut q) = queue().lock() {
        q.push_back(cmd);
    }
}

/// Drain pending tray commands from the NSH reactive UI thread.
pub fn drain_commands() -> Vec<TrayCommand> {
    if let Ok(mut q) = queue().lock() {
        q.drain(..).collect()
    } else {
        Vec::new()
    }
}

/// Start the immortal native Win32 Tray + Sleep/Wake + USB watcher thread (idempotent).
pub fn start() {
    STARTED.get_or_init(|| {
        let _ = TRAY_HWND.get_or_init(|| Mutex::new(0));
        thread::Builder::new()
            .name("aura-win32-tray".to_string())
            .spawn(run_tray_loop)
            .expect("spawn aura-win32-tray thread");
    });
}

/// Ask the tray thread to refresh its localized tooltip (e.g. after switching language).
pub fn refresh_tooltip() {
    if let Some(m) = TRAY_HWND.get() {
        if let Ok(raw) = m.lock() {
            if *raw != 0 {
                unsafe {
                    let _ = PostMessageW(
                        Some(HWND(*raw as *mut _)),
                        WM_TRAY_UPDATE_TIP,
                        WPARAM(0),
                        LPARAM(0),
                    );
                }
            }
        }
    }
}

/// Immediately remove the tray icon and stop the tray loop (called before app exit).
pub fn shutdown_tray() {
    if let Some(m) = TRAY_HWND.get() {
        if let Ok(raw) = m.lock() {
            if *raw != 0 {
                let hwnd = HWND(*raw as *mut _);
                unsafe {
                    remove_notify_icon(hwnd);
                    let _ = PostMessageW(Some(hwnd), WM_TRAY_SHUTDOWN, WPARAM(0), LPARAM(0));
                }
            }
        }
    }
}

/// Bring any existing visible NshWindow of this process to the foreground (e.g., if minimized or behind other apps).
pub fn focus_existing_main_window() {
    unsafe {
        let mut target = HWND::default();
        let _ = EnumWindows(
            Some(find_nsh_window_proc),
            LPARAM(&mut target as *mut HWND as isize),
        );
        if !target.is_invalid() && !target.0.is_null() {
            if IsIconic(target).as_bool() {
                let _ = ShowWindow(target, SW_RESTORE);
            } else {
                let _ = ShowWindow(target, SW_SHOW);
            }
            let _ = SetForegroundWindow(target);
        }
    }
}

unsafe extern "system" fn find_nsh_window_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
    unsafe {
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid == std::process::id() && IsWindowVisible(hwnd).as_bool() {
            let out = lparam.0 as *mut HWND;
            if !out.is_null() {
                *out = hwnd;
            }
            return BOOL(0);
        }
        BOOL(1)
    }
}

fn to_wide(s: &str) -> Vec<u16> {
    OsStr::new(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

fn current_tooltip() -> String {
    let lang = AuraEngine::global().config().language.resolve();
    tr(lang, TextKey::TrayTooltip).to_string()
}

fn load_app_small_icon() -> (HICON, bool) {
    unsafe {
        let hinst = GetModuleHandleW(PCWSTR::null()).unwrap_or_default();
        let cx = GetSystemMetrics(SM_CXSMICON).max(16);
        let cy = GetSystemMetrics(SM_CYSMICON).max(16);
        if let Ok(handle) = LoadImageW(
            Some(hinst.into()),
            PCWSTR(1 as *const u16),
            IMAGE_ICON,
            cx,
            cy,
            LR_DEFAULTCOLOR,
        ) {
            if !handle.is_invalid() && !handle.0.is_null() {
                return (HICON(handle.0), true);
            }
        }
        let fallback = LoadIconW(None, IDI_APPLICATION).unwrap_or_default();
        (fallback, false)
    }
}

unsafe fn build_nid(hwnd: HWND, icon: HICON, tooltip: &str) -> NOTIFYICONDATAW {
    let mut nid = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: TRAY_UID,
        uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
        uCallbackMessage: WM_TRAY_CALLBACK,
        hIcon: icon,
        ..Default::default()
    };
    let wide = to_wide(tooltip);
    let max_len = nid.szTip.len().saturating_sub(1);
    let copy_n = wide.len().min(max_len);
    nid.szTip[..copy_n].copy_from_slice(&wide[..copy_n]);
    nid.szTip[copy_n] = 0;
    nid
}

unsafe fn upsert_notify_icon(
    hwnd: HWND,
    primary: NOTIFY_ICON_MESSAGE,
    fallback: NOTIFY_ICON_MESSAGE,
) {
    let (icon, owned) = load_app_small_icon();
    let tip = current_tooltip();
    let nid = unsafe { build_nid(hwnd, icon, &tip) };
    if !unsafe { Shell_NotifyIconW(primary, &nid) }.as_bool() {
        let _ = unsafe { Shell_NotifyIconW(fallback, &nid) };
    }
    if owned && !icon.is_invalid() && !icon.0.is_null() {
        let _ = unsafe { DestroyIcon(icon) };
    }
}

unsafe fn add_notify_icon(hwnd: HWND) {
    unsafe { upsert_notify_icon(hwnd, NIM_ADD, NIM_MODIFY) };
}

unsafe fn update_notify_icon_tip(hwnd: HWND) {
    unsafe { upsert_notify_icon(hwnd, NIM_MODIFY, NIM_ADD) };
}

unsafe fn remove_notify_icon(hwnd: HWND) {
    let nid = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: TRAY_UID,
        ..Default::default()
    };
    let _ = unsafe { Shell_NotifyIconW(NIM_DELETE, &nid) };
}

fn run_tray_loop() {
    unsafe {
        let tb_msg = RegisterWindowMessageW(PCWSTR(to_wide("TaskbarCreated").as_ptr()));
        let _ = TASKBAR_CREATED_MSG.set(tb_msg);

        let class_name = to_wide("AuraStudioTrayHost");
        let hinst = GetModuleHandleW(PCWSTR::null()).unwrap_or_default();
        let wc = WNDCLASSW {
            lpfnWndProc: Some(tray_wnd_proc),
            hInstance: hinst.into(),
            lpszClassName: PCWSTR(class_name.as_ptr()),
            ..Default::default()
        };
        let _ = RegisterClassW(&wc);

        let Ok(hwnd) = CreateWindowExW(
            Default::default(),
            PCWSTR(class_name.as_ptr()),
            PCWSTR(to_wide("Aura Studio Tray").as_ptr()),
            WS_OVERLAPPEDWINDOW,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(hinst.into()),
            None,
        ) else {
            return;
        };
        if hwnd.is_invalid() {
            return;
        }

        if let Some(m) = TRAY_HWND.get() {
            if let Ok(mut slot) = m.lock() {
                *slot = hwnd.0 as isize;
            }
        }

        add_notify_icon(hwnd);

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        remove_notify_icon(hwnd);
        if let Some(m) = TRAY_HWND.get() {
            if let Ok(mut slot) = m.lock() {
                *slot = 0;
            }
        }
        let _ = DestroyWindow(hwnd);
    }
}

unsafe fn append_menu_item(hmenu: HMENU, id: usize, label: &str, checked: bool) {
    let wide = to_wide(label);
    let flags = if checked {
        MF_STRING | MF_CHECKED
    } else {
        MF_STRING
    };
    let _ = unsafe { AppendMenuW(hmenu, flags, id, PCWSTR(wide.as_ptr())) };
}

unsafe fn append_menu_separator(hmenu: HMENU) {
    let _ = unsafe { AppendMenuW(hmenu, MF_SEPARATOR, 0, PCWSTR::null()) };
}

unsafe fn attach_popup_submenu(parent: HMENU, sub: HMENU, title: &str) {
    let wide = to_wide(title);
    if unsafe { AppendMenuW(parent, MF_POPUP, sub.0 as usize, PCWSTR(wide.as_ptr())) }.is_err() {
        let _ = unsafe { DestroyMenu(sub) };
    }
}

fn preset_submenu_title(
    cfg: &crate::engine::config::AppConfig,
    lang: i18n::ResolvedLang,
    active_id: Option<&str>,
    base_key: TextKey,
) -> String {
    let active_label = active_id.and_then(|aid| {
        cfg.presets
            .iter()
            .find(|p| p.id == aid)
            .map(|p| i18n::preset_name(lang, &p.id, &p.name))
    });
    match active_label {
        Some(name) => format!("{} · {name}", tr(lang, base_key)),
        None => tr(lang, base_key).to_string(),
    }
}

unsafe fn show_context_menu(hwnd: HWND) {
    let cfg = AuraEngine::global().config();
    let lang = cfg.language.resolve();

    let Ok(hmenu) = (unsafe { CreatePopupMenu() }) else {
        return;
    };

    let toggle_label = {
        let base = tr(lang, TextKey::TrayToggleLights);
        match crate::engine::config::format_global_hotkey_compact(&cfg.global_hotkey) {
            Some(hk) => format!("{base} ({hk})"),
            None => base.to_string(),
        }
    };

    unsafe {
        append_menu_item(hmenu, CMD_OPEN_CONSOLE, tr(lang, TextKey::TrayOpenConsole), false);
        append_menu_item(hmenu, CMD_TOGGLE_POWER, &toggle_label, cfg.master_power);
        append_menu_separator(hmenu);
    }

    let mut menu_preset_ids: Vec<String> = Vec::with_capacity(cfg.presets.len());
    if !cfg.presets.is_empty() {
        // 1. Whole-rig & Custom Presets submenu
        if let Ok(sub_menu) = unsafe { CreatePopupMenu() } {
            let mut builtin_count = 0usize;
            for preset in &cfg.presets {
                if preset.is_builtin() && !preset.gpu_only {
                    let cmd_id = CMD_PRESET_BASE + menu_preset_ids.len();
                    menu_preset_ids.push(preset.id.clone());
                    let label = i18n::preset_name(lang, &preset.id, &preset.name);
                    let active = cfg.active_preset_id.as_deref() == Some(preset.id.as_str());
                    unsafe { append_menu_item(sub_menu, cmd_id, label, active) };
                    builtin_count += 1;
                }
            }

            if builtin_count > 0 && cfg.presets.iter().any(|p| !p.is_builtin()) {
                unsafe { append_menu_separator(sub_menu) };
            }

            for preset in &cfg.presets {
                if !preset.is_builtin() {
                    let cmd_id = CMD_PRESET_BASE + menu_preset_ids.len();
                    menu_preset_ids.push(preset.id.clone());
                    let label = i18n::preset_name(lang, &preset.id, &preset.name);
                    let active = cfg.active_preset_id.as_deref() == Some(preset.id.as_str());
                    unsafe { append_menu_item(sub_menu, cmd_id, label, active) };
                }
            }

            let title = preset_submenu_title(
                &cfg,
                lang,
                cfg.active_preset_id.as_deref(),
                TextKey::NavPresets,
            );
            unsafe { attach_popup_submenu(hmenu, sub_menu, &title) };
        }

        // 2. Dedicated GPU-Exclusive Presets submenu
        if cfg.presets.iter().any(|p| p.gpu_only) {
            if let Ok(gpu_menu) = unsafe { CreatePopupMenu() } {
                for preset in &cfg.presets {
                    if preset.gpu_only {
                        let cmd_id = CMD_PRESET_BASE + menu_preset_ids.len();
                        menu_preset_ids.push(preset.id.clone());
                        let label = i18n::preset_name(lang, &preset.id, &preset.name);
                        let active =
                            cfg.active_gpu_preset_id.as_deref() == Some(preset.id.as_str());
                        unsafe { append_menu_item(gpu_menu, cmd_id, label, active) };
                    }
                }

                let title = preset_submenu_title(
                    &cfg,
                    lang,
                    cfg.active_gpu_preset_id.as_deref(),
                    TextKey::TrayGpuPresetsMenu,
                );
                unsafe { attach_popup_submenu(hmenu, gpu_menu, &title) };
            }
        }
    }
    MENU_PRESET_IDS.with(|slot| *slot.borrow_mut() = menu_preset_ids);

    unsafe {
        append_menu_separator(hmenu);
        append_menu_item(hmenu, CMD_RECONNECT, tr(lang, TextKey::TrayReconnect), false);
        append_menu_item(hmenu, CMD_QUIT, tr(lang, TextKey::TrayQuit), false);
    }

    let mut pt = POINT::default();
    let _ = unsafe { GetCursorPos(&mut pt) };
    // Per Win32 TrackPopupMenu docs: must set foreground on hidden owner window so clicking outside dismisses the menu.
    let _ = unsafe { SetForegroundWindow(hwnd) };
    let _ = unsafe {
        TrackPopupMenu(
            hmenu,
            TPM_LEFTALIGN | TPM_BOTTOMALIGN | TPM_RIGHTBUTTON,
            pt.x,
            pt.y,
            Some(0),
            hwnd,
            None,
        )
    };
    let _ = unsafe { PostMessageW(Some(hwnd), 0, WPARAM(0), LPARAM(0)) };
    let _ = unsafe { DestroyMenu(hmenu) };
}

unsafe extern "system" fn tray_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> windows::Win32::Foundation::LRESULT {
    if let Some(&tb_msg) = TASKBAR_CREATED_MSG.get() {
        if tb_msg != 0 && msg == tb_msg {
            unsafe { add_notify_icon(hwnd) };
            return windows::Win32::Foundation::LRESULT(0);
        }
    }

    match msg {
        WM_TRAY_CALLBACK => {
            let ev = (lparam.0 as u32) & 0xFFFF;
            match ev {
                WM_LBUTTONUP | WM_LBUTTONDBLCLK => {
                    push_cmd(TrayCommand::OpenConsole);
                    focus_existing_main_window();
                }
                WM_RBUTTONUP => unsafe {
                    show_context_menu(hwnd);
                },
                _ => {}
            }
            return windows::Win32::Foundation::LRESULT(0);
        }
        WM_COMMAND => {
            let cmd_id = (wparam.0 & 0xFFFF) as usize;
            match cmd_id {
                CMD_OPEN_CONSOLE => {
                    push_cmd(TrayCommand::OpenConsole);
                    focus_existing_main_window();
                }
                CMD_TOGGLE_POWER => push_cmd(TrayCommand::TogglePower),
                CMD_RECONNECT => push_cmd(TrayCommand::Reconnect),
                CMD_QUIT => {
                    unsafe { remove_notify_icon(hwnd) };
                    push_cmd(TrayCommand::Quit);
                }
                id if id >= CMD_PRESET_BASE => {
                    let idx = id - CMD_PRESET_BASE;
                    let preset_id = MENU_PRESET_IDS.with(|slot| slot.borrow().get(idx).cloned());
                    if let Some(pid) = preset_id {
                        push_cmd(TrayCommand::ApplyPreset(pid));
                    }
                }
                _ => {}
            }
            return windows::Win32::Foundation::LRESULT(0);
        }
        WM_TRAY_UPDATE_TIP => {
            unsafe { update_notify_icon_tip(hwnd) };
            return windows::Win32::Foundation::LRESULT(0);
        }
        WM_TRAY_SHUTDOWN => {
            unsafe {
                remove_notify_icon(hwnd);
                PostQuitMessage(0);
            }
            return windows::Win32::Foundation::LRESULT(0);
        }
        WM_POWERBROADCAST => {
            let ev = wparam.0 as u32;
            if ev == PBT_APMRESUMEAUTOMATIC || ev == PBT_APMRESUMESUSPEND {
                schedule_delayed_reconnect(Duration::from_millis(1200));
            }
        }
        WM_DEVICECHANGE => {
            if wparam.0 == 0x8000 || wparam.0 == 0x0007 {
                let eng = AuraEngine::global();
                let status = eng.status_snapshot();
                if !status.connected && !eng.config().demo_mode {
                    schedule_delayed_reconnect(Duration::from_millis(500));
                }
            }
        }
        _ => {}
    }

    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}
