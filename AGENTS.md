# AGENTS.md — Engineering Reference for Developers & AI Agents

> Note: This repository runs on Windows NTFS (case-insensitive filesystem). Keep this canonical guide at repo root as `AGENTS.md`; `CLAUDE.md` at repo root points directly here via `@AGENTS.md`.

## 1. Project Overview & Tech Stack

**Aura Studio** is a standalone native Windows ARGB lighting console and hardware telemetry app (pure user-mode by default, with optional opt-in PawnIO telemetry).

- **Language & Edition**: Rust (`edition = "2024"`, crate `aura-studio` / lib `aura_studio`, `Cargo.toml`).
- **GUI Runtime**: **NSH `0.10.1`** (`nsh-core`, `nsh-base`, `nsh-platform-windows` with `default-features = false`; `features = ["svg"]` on `nsh-core` and `nsh-platform-windows`), backed by Win32 + Direct2D / Direct3D 11.
- **Window Subsystem**: `#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]` in `src/main.rs` (zero console window). Unified 40pt frameless Windows 11 titlebar (`TitleBarStyle::Hidden`, `TitleBarControls::System`, `QuitMode::Explicit`, `WindowPosition::Center`, default `1240×820`, min `760×540`, `app_id = "com.local.aurastudio"`).
- **Windows Bindings**: `windows = "0.62"` strictly using user-mode APIs (HID, SetupAPI, DXGI, WASAPI, FileMapping/Memory, COM/WMI, Registry, Shell NotifyIcon, Power/Device messages).
- **Serialization & Logging**: `serde` 1 (`derive`), `serde_json` 1, `log` 0.4, `env_logger` 0.11.
- **Assets & Resources**: `build.rs` uses `winresource 0.1` to embed `assets/icon.ico` as Resource ID `1` (used by Explorer, taskbar, and `tray_win32.rs`). `src/ui/titlebar.rs` embeds `assets/logo.png` via `include_bytes!` for the titlebar brand mark and dedicated `About` page (`src/ui/about_page.rs`).
- **Release Profile**: `opt-level = 3`, `lto = "thin"`, `codegen-units = 1`, `strip = true`.

---

## 2. `docs/` Engineering Documentation Map & Maintenance Rules

Detailed subsystem specifications live under `docs/` (indexed at [`docs/README.md`](docs/README.md)). Repository root `CLAUDE.md` expands `@AGENTS.md`, so every AI coding agent and contributor shares this single entry point.

| Document | Contents | Read Before Modifying |
| :--- | :--- | :--- |
| [`docs/README.md`](docs/README.md) | Documentation hub, audience reading map, `docs/assets/` & `docs/screenshots/` layout, and doc update checklist. | Adding/moving docs or visual assets |
| [`docs/architecture.md`](docs/architecture.md) | Layered system architecture, OS thread topology (`aura-hid-engine`, `aura-nvapi-i2c-*`, `aura-telemetry`, `aura-win32-tray`, `aura-refresh`), sync primitives, lock-ordering rules, and startup/shutdown lifecycle. | `src/main.rs`, `src/lib.rs`, `src/engine/mod.rs`, `src/tray_win32.rs`, `src/telemetry/mod.rs`, threading or locks |
| [`docs/ui-design.md`](docs/ui-design.md) | Adaptive Light/Dark palette tokens (`theme.rs`), 40pt frameless titlebar, collapsible `220px <-> 64px` 5-page sidebar curves, `content_w` breakpoints, typography & `80%-135%` scale slider, Direct2D `SourceOver` law, 3D perspective orbit chassis (`preview_3d.rs` + `preview.rs`, Snow-White Light / Obsidian Dark), `20°C..100°C` fan-curve plots, hotkey recorder, inline preset rename, dedicated `About` page, and 4-language i18n rules. | Any `src/ui/*.rs` or `src/i18n.rs` file |
| [`docs/frontend-backend-protocol.md`](docs/frontend-backend-protocol.md) | Live Sync vs Preview-Only Sandbox, async device refresh & streaming PawnIO auto-install/uninstall (`mpsc` + `Owner::detached()`), reactive global hotkey binding, custom preset rename, and Win32 tray bridge sequences; 26-signal `AppStore` inventory; NSH main-thread Signal law; `%APPDATA%\AuraStudio\config.json` schema & v1->v2 migration. | `src/store.rs`, `src/engine/config.rs`, `src/engine/presets_catalog.rs`, `src/tray_win32.rs` |
| [`docs/hardware-protocols.md`](docs/hardware-protocols.md) | ASUS Aura USB `0xEC` 65B HID protocol & `LightingService` guard, NVIDIA NVAPI I2C (`NvI2cInfoV3` 64B ABI, `0x51`/`0x49` fingerprints & live-RAM streaming), single-LED GPU lockstep math, user-mode telemetry (`NVML`/`DXGI`/`ADL2`/`WASAPI`/`HWiNFO64 SM2`/`LHM WMI` + read-only ASUS BIOS Q-Fan WMI via `wmiacpi.sys`), optional opt-in PawnIO (`PawnIOLib.dll` C ABI, signed `.bin` modules, 10-point Nuvoton `NCT6701D` SmartFan IV curves, streaming Authenticode-verified auto-installer & 1-click uninstaller), anti-cheat safety, and new `RgbController` guide. | `src/hal/*`, `src/telemetry/*`, `src/engine/effects.rs`, `src/engine/asus_guard.rs`, `scripts/switch_from_asus.ps1` |

### Documentation Maintenance Rules (Mandatory)

1. **Read First**: Before editing UI/tokens/3D preview, state/IPC/config, threading/lifecycle, or HAL/telemetry code, read the corresponding `docs/*.md` specification above so you preserve all documented invariants and ABI/layout contracts.
2. **Update in the Same Change**: Whenever you change thread topology or locks, UI tokens/layouts/breakpoints, `AppStore` signals, `config.json` fields/migrations, built-in preset counts, or hardware/telemetry protocols, update the affected `docs/*.md` file(s) and `AGENTS.md` in the same commit.
3. **100% Factual Code Verification**: Every file path, struct/enum/function name, hex color, byte offset, USB/PCI/I2C constant, and count written in `docs/` MUST be verified directly against the Rust source tree.
4. **GitHub-Safe Mermaid Diagrams**: Use only standard `flowchart TB/TD/LR`, `sequenceDiagram`, and `stateDiagram-v2`, quote node labels containing parentheses/brackets/punctuation, and never use HTML tags inside Mermaid labels.
5. **Language Policy**: `AGENTS.md` and every file under `docs/` MUST remain 100% English (zero CJK characters, including inside Mermaid labels). Only repository-root `README*.md` files are localized (`README.md` English default, `README.zh-CN.md`, `README.zh-TW.md`, `README.ja.md`).

---

## 3. Module Architecture & Data Flow

### Module Map

```text
src/
├── main.rs                    # Windows entry point, registers nsh_base + aura_studio, launches App
├── lib.rs                     # #[component] App: boots AuraEngine + tray_win32, syncs theme/locale/fonts,
│                              # 80ms tray command drain, reactive global hotkey binding, second-instance wakeup
├── store.rs                   # Global NSH reactive AppStore (26 Signals via global::<AppStore>()), gated frame
│                              # polling, preview-only sandbox draft, preset baseline reset & inline rename_preset(),
│                              # continuous font_scale_pct, global hotkey recording/status, async refresh & PawnIO setup
├── i18n.rs                    # Language (Auto/ZhCn/EnUs/ZhTw/JaJp), ResolvedLang, TextKey + TextKey::ALL,
│                              # tr(), NSH ambient locale sync, Windows MUI locale detection
├── tray_win32.rs              # Dedicated Win32 thread ("aura-win32-tray"): Shell_NotifyIconW, TaskbarCreated
│                              # recovery, WM_POWERBROADCAST & WM_DEVICECHANGE auto-reconnect, localized context menus
│                              # with dynamic global hotkey label
├── hal/
│   ├── mod.rs                 # RgbController trait, DeviceTopology, ZoneDescriptor, ZoneKind, ZoneCapability,
│   │                          # discover_all_controllers(), SMBIOS BaseBoardProduct registry reader
│   ├── aura_usb.rs            # ASUS Aura USB 0xEC (Gen1–Gen5 + Legacy Addressable + heuristic) Win32 HID driver
│   ├── nvapi_gpu.rs           # Dynamic nvapi64.dll I2C GPU RGB (0x51 Gainward/GALAX v2, 0x49 Palit/Gainward v2)
│   │                          # with dedicated non-blocking "aura-nvapi-i2c" 1-slot latest-wins worker thread
│   └── virtual_demo.rs        # VirtualDemoController (3 zones) + VirtualDemoGpuController (1 GPU zone)
├── engine/
│   ├── mod.rs                 # AuraEngine ("aura-hid-engine" thread): 30 FPS direct streaming / 0% CPU idle
│   │                          # Condvar sleep, multi-controller routing & error isolation, dirty-frame dedup,
│   │                          # 300ms debounced disk save, rename_preset() (RenamePresetOutcome), split snapshots
│   ├── config.rs              # AppConfig, EffectMode (14), EffectConfig, ZoneConfig, Preset, ChassisProportions,
│   │                          # ChassisSlotLayout, ChassisMount, AppTheme, CloseBehavior, font_scale_pct (80..=135),
│   │                          # global_hotkey capture/normalize/format, v1->v2 migration, reconcile_with_topologies()
│   ├── effects.rs             # Pure-math 14-effect renderer (render_effect), 3-stop palettes, Gamma 2.2 LUT,
│   │                          # lockstep n==1 (GPU) & multi-LED (fan) math
│   ├── presets_catalog.rs     # 128 built-in presets across 7 PresetScenarios (78 whole-rig/fan/dual-zone +
│   │                          # 50 GPU-exclusive RTX), 8 SETUP_RECIPES, 5 PARAMETER_TIPS, 4-language LocalizedText
│   ├── asus_guard.rs          # Hidden sc.exe (CREATE_NO_WINDOW) ASUS LightingService conflict guard
│   └── autostart.rs           # HKCU\Software\Microsoft\Windows\CurrentVersion\Run\AuraStudio ("<exe>" --minimized)
├── telemetry/
│   ├── mod.rs                 # TelemetryService ("aura-telemetry" 1 Hz worker, Condvar idle pause at 0% CPU,
│   │                          # one-shot startup/refresh BIOS curve read, set_pawnio_enabled(),
│   │                          # reset_pawnio_probe(), disable_pawnio_and_wait_unload(), poll_seq(),
│   │                          # BiosFanProfile / FanCurvePoint / DownloadProgress / PawnIo* exports)
│   ├── nvml.rs                # Dynamic nvml.dll client (temp, per-fan RPM/duty %, load, power, VRAM)
│   ├── gpu_fallback.rs        # Windows DXGI + optional dynamic AMD ADL2 (atiadlxx.dll) fallback
│   ├── cpu_mem.rs             # Registry CPU brand, logical cores, GetSystemTimes, GlobalMemoryStatusEx
│   ├── motherboard_fans.rs    # Pure user-mode HWiNFO64 SM2 (Global\HWiNFO_SENS_SM2), LHM/OHM WMI fallback,
│   │                          # and merge_pawnio_and_usermode() priority merge
│   ├── bios_fan_curves.rs     # Pure user-mode read-only ASUS BIOS Q-Fan curve reader via root\wmi\ASUSManagement
│   │                          # (inbox wmiacpi.sys, GetFanPolicy/GetManualFanCurvePro/GetManualFanCurve ONLY;
│   │                          # zero Set* writes, queried once at startup and on manual refresh_now())
│   ├── pawnio.rs              # Optional opt-in PawnIO reader (OFF by default): dynamic PawnIOLib.dll C ABI,
│   │                          # AMDFamily17.bin / IntelMSR.bin / LpcIO.bin (Nuvoton SuperIO + 10-point NCT6701D
│   │                          # SmartFan IV curves at 0x38 bit 1 & 0x70..=0x7B), PawnIoState, force_reprobe()
│   ├── pawnio_installer.rs    # On-demand PawnIO auto-installer & 1-click uninstaller (OFF until user opts in):
│   │                          # streaming hidden curl.exe --progress-meter (DownloadProgress in PawnIoInstallStage)
│   │                          # with registry ProxyServer fallback, PE MZ + Authenticode Valid check, UAC
│   │                          # ShellExecuteExW("-install"), hidden tar.exe .bin deploy, RAII temp cleanup
│   └── audio.rs               # Lazy zero-buffer WASAPI IAudioMeterInformation peak meter (30 FPS on engine thread)
└── ui/
    ├── mod.rs                 # app_shell(), 5-page router, smart gated timers (33ms / 1s / 5s), banner & toast
    ├── titlebar.rs            # Unified 40pt frameless titlebar + embedded assets/logo.png Base64 data URI
    ├── sidebar.rs             # Collapsible 220px <-> 64px nav rail (animate_layout, 5 pages), brightness, status footer
    ├── preview.rs             # Interactive 3D orbit dual-chamber chassis canvas (360° orbit, auto-orbit HUD, click, drag layout, edge resize)
    ├── preview_3d.rs          # Pure-Rust 3D math, OrbitCamera, 3-point Lambertian lighting, Snow-White Light / Obsidian Dark materials
    ├── studio_page.rs         # Zone scope bar, sandbox strip, 14-effect grid, Color Studio, Motion & Tuning deck
    ├── presets_page.rs        # 128-preset responsive 2–5 col gallery + custom save / inline rename / delete + Lighting Guide tab
    ├── devices_page.rs        # GPU / MB Fan & AIO Pump (+ PWM duty %, idle headers strip, PawnIO live progress bar,
    │                          # read-only WMI + 10-pt SuperIO SmartFan IV curve cards & 72px 20°C..100°C Direct2D plot) / CPU & RAM / Zone Cards
    ├── settings_page.rs       # General (+ KeyCapture::All global hotkey recorder), Typography (5 presets, 80%-135% slider + 4 quick scale pills, system picker, local import), Rendering/Gamma/Demo/PawnIO, Diagnostics
    ├── about_page.rs          # Dedicated 5th sidebar About showcase (hero, 6 capability cards, hardware compatibility matrix, maintainer/GitHub links, dynamic hotkey tip & MITNC-1.0 license)
    ├── fonts.rs               # Default Segoe UI Variable + Noto Sans SC stack, 5 presets, DirectWrite system font enumeration, custom font import
    ├── theme.rs               # DARK_PALETTE, LIGHT_PALETTE, AdaptiveColor helpers, 12 COLOR_SWATCHES
    ├── controls.rs            # Shared card, section_title, action_button, styled_switch, labeled_slider, badges, refresh_devices_button
    └── icons.rs               # Inline 24x24 Lucide-style SVG markup (currentColor), effect_mode_icon(), adaptive helpers
```

### Runtime Threading & Data Flow

```text
Hardware / OS Sources (Background OS Threads — NEVER touch NSH Signals!)
  ├── aura-hid-engine (engine/mod.rs)
  │     • Owns RgbController drivers (AuraUsbController, NvApiGpuController, VirtualDemo*)
  │     • Samples AudioPeakMeter (WASAPI) at 30 FPS ONLY when AudioReactive is active
  │     • Writes Gamma-2.2 frames to physical controllers; publishes sRGB frames to:
  │         - status_snapshot: Mutex<DeviceStatusSnapshot>   (low-freq)
  │         - frame_snapshot:  Mutex<LiveFrameSnapshot>      (up to 30 FPS)
  │     • Sleeps on wake_cv: Condvar at 0% CPU when Static / Off & save flushed
  ├── aura-nvapi-i2c (hal/nvapi_gpu.rs)
  │     • Dedicated non-blocking 1-slot latest-wins mailbox (Mutex + Condvar), 33ms pacing
  ├── aura-telemetry (telemetry/mod.rs)
  │     • 1 Hz NVML/ADL/DXGI + CPU/RAM + HWiNFO64 SM2 / LHM WMI (+ optional PawnIO when pawnio_enabled=true)
  │     • One-shot read-only ASUS BIOS Q-Fan curve read (bios_fan_curves.rs) on startup + manual refresh_now() only
  │     • Pauses on Condvar at 0% CPU when UI window is hidden & TemperatureSync is inactive
  ├── aura-win32-tray (tray_win32.rs)
  │     • Hidden Win32 WndProc -> pushes TrayCommand into Mutex<VecDeque<TrayCommand>>
  ├── aura-refresh (store.rs::refresh_devices, transient)
  │     • Runs reconnect + telemetry (including BIOS curves) + sc.exe conflict check + PawnIO stat -> mpsc RefreshCompletion
  ├── aura-pawnio-setup (store.rs::install_pawnio_async, transient)
  │     • Streams curl.exe --progress-meter DownloadProgress, verifies PE MZ + Authenticode Valid, installs PawnIO + .bin -> mpsc PawnIoInstallEvent
  └── aura-pawnio-uninstall (store.rs::uninstall_pawnio_async, transient)
        • Unloads PawnIOLib.dll first (disable_pawnio_and_wait_unload), runs elevated uninstaller -> mpsc PawnIoUninstallResult
                                   │
                                   ▼  (UI-Thread Polling & Async Handoff)
NSH UI Main Thread (lib.rs + ui/mod.rs + store.rs)
  ├── 80ms  timer (lib.rs)    -> drains tray_win32::drain_commands()
  ├── 33ms  timer (ui/mod.rs) -> store::refresh_frame_if_needed() (strictly gated!)
  ├── 1s    timer (ui/mod.rs) -> store::refresh_status_and_telemetry()
  ├── 5s    timer (ui/mod.rs) -> store::refresh_asus_conflict()
  └── Owner::detached().run(|| spawn(...)) + batch(|| ...) -> applies mpsc RefreshCompletion / PawnIO setup events
                                   │
                                   ▼
AppStore Reactive Signals (global::<AppStore>())
  └── config, status, frame, telemetry, target, preview_only, draft_config, pawnio_install_stage, pawnio_driver_detected, ...
                                   │
                                   ▼
NSH UI Views & Pure-SourceOver Direct2D Canvases (ui/*.rs)
```

---

## 4. Non-Negotiable Engineering Invariants

### 4.1 Pure User-Mode by Default, Optional Signed PawnIO & Anti-Cheat Safety

- **Zero bundled kernel drivers**: NEVER bundle, embed, or silently install any `.sys` kernel driver in this repository or on launch. Legacy/arbitrary Ring-0 drivers (`WinRing0`, `AsIO3.sys`, unsigned SMBus/EC drivers) are strictly forbidden.
- **100% pure user-mode by default (`pawnio_enabled = false`)**:
  - Motherboard ARGB: Windows inbox `HidUsb.sys` via Win32 `setupapi.dll` / `hid.dll` / `CreateFileW`.
  - GPU RGB & Telemetry: Official dynamically loaded `nvapi64.dll`, `nvml.dll`, `atiadlxx.dll`, and Windows DXGI.
  - Motherboard Fans & CPU Temp (default): HWiNFO64 Shared Memory (`Global\HWiNFO_SENS_SM2`, read-only `OpenFileMappingW` + `MapViewOfFile`) and LibreHardwareMonitor/OpenHardwareMonitor WMI (`root\LibreHardwareMonitor` / `root\OpenHardwareMonitor`).
  - Read-Only ASUS BIOS Q-Fan Curves (`src/telemetry/bios_fan_curves.rs`): Pure user-mode COM/WMI queries against `root\wmi\ASUSManagement` (`ACPI\PNP0C14\AsusMbSwInterface_0`, Microsoft inbox signed `wmiacpi.sys`, zero custom drivers). Strictly read-only `GetFanPolicy`, `GetManualFanCurvePro`, and `GetManualFanCurve` fallback — **NEVER** call `Set*` write methods (`exec_readonly_method()` enforces `method_name.starts_with("Get")`). Queried once at startup and on manual `refresh_now()` only (zero 1 Hz polling cost).
  - When `pawnio_enabled == false` (the default in `AppConfig::default()` and `from_json_str()`), `PawnIoReader` and `pawnio_installer` MUST stay completely inert: ZERO downloads, ZERO UAC prompts, ZERO `LoadLibraryW("PawnIOLib.dll")`, ZERO `\\.\PawnIO` open calls, and ZERO ISA/PCI mutex opens — keeping zero conflict with Tencent ACE, Riot Vanguard, FACEIT, EAC, and BattlEye.
- **Optional opt-in PawnIO & on-demand auto-installer (`src/telemetry/pawnio.rs`, `src/telemetry/pawnio_installer.rs`)**:
  - Activated ONLY when the user explicitly toggles **Settings -> PawnIO** ON (`pawnio_enabled = true`) or clicks **Auto-Install PawnIO** / **Retry Install**.
  - When `needs_auto_install()` is `true` (missing `PawnIOLib.dll` or missing required `.bin` modules), `auto_install_pawnio()` downloads the official signed `PawnIO_setup.exe` (`namazso/PawnIO.Setup`) and official signed modules (`namazso/PawnIO.Modules`: `AMDFamily17.bin`, `IntelMSR.bin`, `LpcIO.bin`) via hidden `curl.exe -fL --progress-meter` (streaming live `DownloadProgress` into `PawnIoInstallStage::DownloadingDriver`/`DownloadingModules` at ~10 Hz with Windows registry `ProxyServer` retry fallback).
  - Before launching elevated `-install` via `ShellExecuteExW("runas")`, `verify_downloaded_installer()` MUST validate file size (`100 KiB..20 MiB`), PE `MZ` header (`validate_pe_header()`), and Windows Authenticode signature (`(Get-AuthenticodeSignature).Status -eq 'Valid'`). All temporary files under `%TEMP%\AuraStudio\pawnio-install\` are cleaned up via RAII `TempDirGuard`.
  - Toggling `pawnio_enabled` back to `false` MUST immediately call `pawnio_close` + `FreeLibrary` and reset `TelemetrySnapshot.pawnio_state = PawnIoState::Disabled`. 1-click **Uninstall Driver** (`store::uninstall_pawnio_async()`) MUST first unload `PawnIOLib.dll` via `TelemetryService::disable_pawnio_and_wait_unload()` before running the official PawnIO uninstaller elevated.

### 4.2 Direct2D Rendering Performance Law (`< 1.5 ms/frame`)

- **NEVER** use `Composite::Lighter` (additive blending) or `.shadow()` inside any `canvas()` painter. On Windows 11 Direct2D, both cause severe per-frame stalls and DWM hitching.
- Keep all `canvas()` rendering strictly on the **`SourceOver`** fast path (vector polygons, rounded rects, arcs, ellipses, linear/radial `CanvasGradient`s).
- **On-demand canvas redraw discipline**:
  - `presets_page.rs`, `devices_page.rs`, `settings_page.rs`, `about_page.rs`, and the collapsed header ambient ribbon in `preview.rs` MUST NEVER read `s.frame` (`LiveFrameSnapshot`).
  - `store::refresh_frame_if_needed()` MUST early-return unless `main_open && page == AppPage::Studio && !preview_collapsed && needs_animation()`.
  - All `set_interval` timers in `ui::app_shell()` live inside the main window's reactive scope so hiding to tray cancels every UI timer automatically.

### 4.3 NSH `0.10.1` Threading & UI Gotchas

- **NEVER mutate (or read) NSH `Signal`s from a background `std::thread`**:
  - NSH reactive runtime state is bound to the UI main thread.
  - Pattern to follow (see `store::refresh_devices()`, `store::install_pawnio_async()`, `store::uninstall_pawnio_async()`): run blocking work on a named `std::thread`, send updates/results over `std::sync::mpsc::channel`, and consume them on the UI thread via `Owner::detached().run(move || spawn(async move { ... }))` followed by `batch(|| ...)` to coalesce updates.
  - Using `Owner::detached()` is critical for async UI completions so navigating pages or hiding the window to tray does NOT cancel the task and strand flags like `is_refreshing`.
- **NEVER wrap `canvas()` inside `collapsible().reveal(true)`**:
  - `collapsible().reveal(true)` causes clip-rect / layout stalls on `canvas()` elements when switching pages back to Studio.
  - Always use an outer card `view()` + explicit `when(move || !store::preview_collapsed(), ...)` and persist the measured canvas width in `store::state().preview_stage_w` (see `ui/preview.rs`).
- **Adaptive Light / Dark / System theme parity**:
  - Always use `AdaptiveColor` tokens from `src/ui/theme.rs` (`theme::bg_*()`, `theme::text_*()`, `theme::accent_*()`, `theme::adaptive(light_hex, dark_hex)`, `theme::solid(rgba)`), and `icons::svg_icon_adaptive` / `svg_icon_adaptive_reactive` for SVGs.
  - Inside `canvas()` painters, read `nsh_core::prelude::dark()` or `theme::current_palette()`.
- **Tooltips & Animations**:
  - Build tooltips with `.tooltip(tooltip().placement(Placement::...).delay(...).child(text(...)))` (see `sidebar.rs`).
  - Animate structural layout transitions (e.g., sidebar width) by calling `animate_layout(LayoutAnimation { ... })` immediately before mutating the driving signal (`toggle_sidebar_animated()` in `sidebar.rs`).
  - Use `.transition_colors()` / `.transition_opacity()` + `.duration(...)` for hover/active micro-interactions, and toggle `.animate_spin()` vs `.animate_none()` inside `when(...)` for loading spinners (see `controls::refresh_devices_button()`).

### 4.4 Lighting Sync & Hardware Protocol Rules

- **ASUS Aura USB HID (`src/hal/aura_usb.rs`)**:
  - Strict **65-byte** HID report (`REPORT_ID = 0xEC`).
  - Verified PIDs (`VID = 0x0B05`): Mainboard `0xEC` (`0x1BED`, `0x1AA6`, `0x19AF`, `0x1939`, `0x18F3`, `0x1B29`), Legacy Addressable (`0x1867`, `0x1872`, `0x18A3`, `0x18A5`, `0x1889`), plus heuristic probe (`0xFF72:0x00A1` + 65B report + `"AURA"` product string + strict `EC 82` / `EC B0` handshake).
  - `0x19AF` is multi-collection and MUST strictly match `UsagePage = 0xFF72, Usage = 0x00A1`.
  - NEVER probe excluded non-LED PIDs (`0x1A52` ALC4080 USB Audio, `0x1B11`).
  - Direct-mode arming: send `Gen1` switch (`EC 52 53 00 01`) on `MainboardEc`, then arm `MODE_DIRECT = 0xFF` on every channel in `arm_effect_channels` (preserving all `0x10` effect channels on `AULA3-AR32` while exposing one logical `mb-fixed` `0x04` zone).
  - Frame packets: max 20 LEDs/packet, set `DIRECT_APPLY_FLAG` (`0x80`) ONLY on the last packet, set `DIRECT_OFFSET_HIGH_FLAG` (`0x10`) when `offset >= 256`.
  - Apply `GAMMA_22_LUT` ONLY on physical hardware frames (never on sRGB UI previews).
  - Apply `HARDWARE_PAD_MAX` (`120`) zero-padding ONLY on `ZoneCapability::Addressable` zones with `max_leds > 1` — NEVER on `FixedMultiLed` or GPU zones.
- **NVIDIA NVAPI I2C (`src/hal/nvapi_gpu.rs`)**:
  - `#[repr(C)] pub struct NvI2cInfoV3` MUST stay exact x64 ABI (`size_of::<NvI2cInfoV3>() == 64`, `NV_I2C_INFO_VER3 = (3 << 16) | 64 = 0x0003_0040`, zero-initialized padding via `std::mem::zeroed()`).
  - MUST use `i2c_speed = 0xFFFF`, `i2c_speed_khz = 4` (`NVAPI_I2C_SPEED_100KHZ` — **NEVER `0`**!), `port_id = 1`, `is_port_id_set = 1`, `i2c_dev_address = addr7 << 1`.
  - Every probe MUST pass both its PCI ID gate AND read-only MCU register fingerprint gate (`0x51`: `r00 == 0x01 && r2d <= 0x03 && (r2f == 0x07 || r05..07 == [FF,00,00])`; `0x49`: `r00 == 0x00 && rE0 < 0x05`) before any I2C write.
  - **NEVER** write flash-save register `0x40 = 0x5A` on `0x51` MCUs (prevents EEPROM/flash wear). Stream live RAM (`reg 0x02..0x04`) only.
  - Keep GPU I2C off the USB HID loop via the dedicated `aura-nvapi-i2c` latest-wins worker (`MIN_I2C_WRITE_INTERVAL = 33ms`) + per-zone dirty-frame dedup in `AuraEngine` (0 I2C writes/sec when GPU color is unchanged).
- **Lockstep Fan + GPU Pulse Sync (`effects.rs` & `presets_catalog.rs`)**:
  - Every pulsing/flashing factory preset and setup recipe (`Breathing`, `NeonPulse`, `Comet`, `Starlight`, `AudioReactive`) MUST default to **`zone_phase: 0`**, and dual-zone pulsing presets MUST match fan & GPU `speed`.
  - Single-LED GPU (`n == 1`) branches in `render_effect()` MUST lock cleanly to the same fundamental cadence/envelope as multi-LED (`n > 1`) fan branches.
  - Enforced by `engine::presets_catalog::tests::all_pulsing_presets_and_recipes_default_to_zero_zone_phase`.

### 4.5 Config & Persistence Rules (`src/engine/config.rs`)

- File path: `%APPDATA%\AuraStudio\config.json` (debounced 300 ms async writes on `aura-hid-engine`, flushed synchronously in `AuraEngine::shutdown()`).
- **Lossless v1 -> v2 migration**: Every new field added to `AppConfig`, `EffectConfig`, `ZoneConfig`, or `Preset` MUST carry `#[serde(default)]` (including `pawnio_enabled: bool`, which MUST default to `false`). Preserve legacy `channels` -> `zones` and `channel_effects` -> `zone_effects` migration and UTF-8 BOM stripping.
- **Idempotent built-in preset refresh**: `from_json_str()` MUST always rebuild the canonical 128 built-in presets in order while keeping all user custom presets intact and clearing obsolete/dangling `active_*` / `last_*` preset IDs.
- **Baseline reset tracking**: Always maintain `last_preset_id` and `last_gpu_preset_id` alongside `active_preset_id` / `active_gpu_preset_id` so one-click `Reset Default` in Studio continues to know which preset to restore even after manual tweaks clear `active_*`.
- **Zone healing & preference cache**: Always enforce `ZoneKind::Gpu` on `gpu-*` and `demo-gpu-rgb` zones, sanitize corrupted/mojibake names, and preserve `saved_zone_profiles` across controller swaps and Demo Mode toggles.

### 4.6 Localization (`src/i18n.rs` & `src/engine/presets_catalog.rs`)

- Exactly 4 concrete display languages (`ResolvedLang::ALL`): `ZhCn`, `EnUs`, `ZhTw`, `JaJp` (plus `Language::Auto`).
- **Every** new `TextKey` variant MUST be added to `TextKey::ALL` and given clean, non-empty translations for all 4 languages in `tr(...)`.
- All preset/recipe/tip strings in `presets_catalog.rs` use 4-language `LocalizedText` and are validated by `presets_catalog::tests`.

---

## 5. Build, Test, Install & Non-Intrusive QA Workflow

### Windows PowerShell 5.1 Rules

- This workspace uses **Windows PowerShell 5.1**: **NEVER** chain commands with `&&` or `||`. Use `;` and check `$LASTEXITCODE`.
- In fresh shells, ensure Cargo and Git are on `$env:PATH`:

```powershell
$env:PATH = "$env:USERPROFILE\.cargo\bin;C:\Program Files\Git\cmd;$env:PATH"
```

### Verification Commands

```powershell
# Type-check library, binary, and all unit tests (must have 0 warnings)
cargo check --all-targets

# Run the full unit test suite (no hardware required; must be 100% pass, 0 warnings)
cargo test --lib

# Build optimized release executable (target\release\aura-studio.exe)
cargo build --release
```

### Local Installation & NTFS Integrity Level

```powershell
# Stop existing instance, copy release binary to %LOCALAPPDATA%\Programs\AuraStudio\aura-studio.exe,
# and refresh Start Menu shortcut (%APPDATA%\Microsoft\Windows\Start Menu\Programs\Aura Studio.lnk)
powershell -ExecutionPolicy Bypass -File .\scripts\install_aura_studio.ps1
```

**Why copy to `%LOCALAPPDATA%\Programs\AuraStudio` instead of running from `target\release\`?**
Binaries created inside restricted workspace/sandbox folders can inherit a **Low Mandatory Level** (NTFS Low Integrity ACL) or unstable dev paths, breaking Start Menu shortcuts, HKCU autostart paths, or cross-process shared-memory access (e.g., `Global\HWiNFO_SENS_SM2`). `Copy-Item` inside `install_aura_studio.ps1` creates a new file inheriting `%LOCALAPPDATA%\Programs` normal Medium Integrity ACLs.

### Non-Intrusive Live Deployment Rules (CRITICAL)

During automated/background verification or deployment:
- **NEVER** call `SetCursorPos`, `mouse_event`, `SendInput`, `SetForegroundWindow`, `ShowWindow`, pass `-Launch` to `install_aura_studio.ps1`, or invoke `PawnIO_setup.exe` during automated tests or QA (do not steal user window focus, pop visible GUI windows, or trigger UAC prompts!).
- Deploy silently to the system tray using `--minimized` via WMI/CIM and verify a headless tray process (`MainWindowHandle == 0`):

```powershell
$exe = Join-Path $env:LOCALAPPDATA "Programs\AuraStudio\aura-studio.exe"
Invoke-CimMethod -ClassName Win32_Process -MethodName Create -Arguments @{ CommandLine = "`"$exe`" --minimized" }
Start-Sleep -Milliseconds 1200
Get-Process -Name "aura-studio" | Select-Object Id, MainWindowHandle, Path
```

### Versioning & Release

- **Single Source of Truth**: `Cargo.toml` (`version = "1.2.0"`) is the canonical application version. Both the dedicated About page (`src/ui/about_page.rs`) and the Windows PE `FileVersion` / `ProductVersion` metadata (`build.rs`) read `env!("CARGO_PKG_VERSION")` at compile time — never hardcode version numbers elsewhere.
- **Release Cadence**: Follow Semantic Versioning (SemVer) (e.g., `1.1.1` for patches, `1.2.0` for features), tagging `v<major>.<minor>.<patch>` and verifying `(Get-Item target\release\aura-studio.exe).VersionInfo` before publishing GitHub Release artifacts.

---

## 6. How to Extend Cleanly

### Add a New Effect Mode
1. **`src/engine/config.rs`**: Add variant to `EffectMode`, append to `EffectMode::ALL`, update `id()`, `category()`, `is_animated()`, and `uses_*_color()` predicates.
2. **`src/engine/effects.rs`**: Implement both `n == 1` (single-LED GPU) and `n > 1` (multi-LED fan/strip) branches in `render_effect()`, ensuring phase/tempo lockstep if pulsing. Update `effects::tests` count assertions.
3. **`src/i18n.rs`**: Add 4-language name & description in `effect_mode_label()` / `effect_mode_desc()` (and any new `TextKey` to `TextKey::ALL`).
4. **`src/ui/icons.rs` & `src/ui/studio_page.rs`**: Map the mode in `icons::effect_mode_icon()` and wire any parameter controls in `studio_page.rs` (pure `SourceOver` if previewed in canvas).
5. Run `cargo test --lib` to verify edge LED counts (`0, 1, 2, 3, 20, 120`) and zero panics.

### Add a New Built-in Preset
1. **`src/engine/presets_catalog.rs`**: Append a `PresetMeta` entry to `PRESET_CATALOG` and its exact ID to `BUILTIN_PRESET_IDS`.
   - Use canonical `vibe_tags` (`Cyberpunk`, `Nordic`, `Cozy Desk`, `Vaporwave`, `Stealth`, `Nature`, `Reactive`, `Minimal`, `GPU`).
   - Supply all 4 languages in `LocalizedText` (`name_i18n`, `recommended_for_i18n`, `tuning_tip_i18n`).
   - If `mode` (or `gpu_effect_override.mode`) is `Breathing`, `NeonPulse`, `Comet`, `Starlight`, or `AudioReactive`, set **`zone_phase: 0`** (and match fan & GPU `speed` on dual-zone presets).
   - Never reorder or rename existing built-in IDs (preserves user `config.json` compatibility).
2. Update count assertions in `presets_catalog::tests` and run `cargo test --lib`.

### Add a New HAL Controller
1. Create `src/hal/<vendor>.rs` implementing `RgbController` (`Send`) using **pure user-mode I/O only** and strict hardware identity / read-only fingerprinting before any write.
2. Isolate slow buses (I2C/SMBus/serial) behind a non-blocking worker thread with dirty-frame dedup so `aura-hid-engine` stays locked at 30 FPS.
3. Export in `src/hal/mod.rs` and invoke from `discover_all_controllers(prefer_demo)`.
4. Add unit tests for packet layout, ABI struct size, and topology reconciliation in `src/engine/config.rs`.

### Add a New Language
1. **`src/i18n.rs`**: Add variant to `Language` & `ResolvedLang`, update `ALL`, `native_name()`, `short_label()`, `bcp47()`, `from_locale_tag()`, every `tr()` match arm, and formatters (`*_fmt`).
2. **`src/engine/presets_catalog.rs`**: Extend `LocalizedText` and `PresetScenario::{label, description}` with the new language field and update all catalog entries.
3. Run `cargo test --lib` to verify 100% coverage with zero empty or garbled strings.
