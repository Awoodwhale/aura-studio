# System Architecture & Concurrency Model

**Aura Studio** is a single-binary native Windows desktop application built with **Rust (2024 edition)**, **NSH `0.10.1`** (Win32 + Direct2D / Direct3D 11), and **`windows 0.62`**. By default (`pawnio_enabled = false`), every hardware and sensor pathway runs strictly in **pure user-mode** — zero bundled kernel drivers, zero Electron/WebView2 runtime, and lightweight tray-resident background execution. This includes read-only ASUS BIOS Q-Fan curve inspection via Windows inbox `wmiacpi.sys` (`root\wmi\ASUSManagement`). An optional opt-in **PawnIO** subsystem (`src/telemetry/pawnio.rs`, `src/telemetry/pawnio_installer.rs`) lets users automatically download (with live progress streaming), Authenticode-verify, install, or 1-click uninstall the official signed PawnIO driver and `.bin` modules to read CPU temperature and Nuvoton SuperIO fan RPM directly without running HWiNFO64.

---

## 1. Layered System Architecture

```mermaid
flowchart TB
    subgraph L1["Layer 1: Presentation & Desktop Shell (UI Main Thread)"]
        MAIN["src/main.rs (windows_subsystem, AppOptions 1240x820)"]
        APP["src/lib.rs (App component, WindowPosition::Center, QuitMode::Explicit, global hotkey, 80ms tray drain)"]
        SHELL["src/ui/mod.rs (app_shell, 33ms/1s/5s timers, 5-page router, banner, toast)"]
        PAGES["src/ui/{titlebar,sidebar,preview,preview_3d,studio_page,presets_page,devices_page,settings_page,about_page}.rs"]
        THEME["src/ui/{theme,fonts,controls,icons}.rs (AdaptiveColor, typography, pure SourceOver, 24x24 SVG)"]
    end

    subgraph L2["Layer 2: Reactive State & Localization (UI Main Thread)"]
        STORE["src/store.rs (global::AppStore 26 Signals, Sandbox draft, mpsc refresh & PawnIO setup)"]
        I18N["src/i18n.rs (4-language tr(), Windows MUI & NSH ambient locale sync)"]
    end

    subgraph L3["Layer 3: Core Lighting, Config & Conflict Engine"]
        ENGINE["src/engine/mod.rs (AuraEngine on aura-hid-engine, 30 FPS / 0% idle Condvar)"]
        EFFECTS["src/engine/effects.rs (14 pure-math effects, 3-stop palette, Gamma 2.2 LUT)"]
        CONFIG["src/engine/config.rs (AppConfig, v1->v2 migration, 300ms debounced JSON)"]
        CATALOG["src/engine/presets_catalog.rs (128 built-in presets, 8 recipes, 5 param tips)"]
        GUARD["src/engine/{asus_guard,autostart}.rs (hidden sc.exe guard, HKCU Run)"]
    end

    subgraph L4["Layer 4: HAL & Telemetry (User-Mode Default + Optional PawnIO)"]
        HAL["src/hal/mod.rs (RgbController trait, discover_all_controllers, SMBIOS name)"]
        AURA["src/hal/aura_usb.rs (ASUS Aura USB 0xEC 65B HID, Gen1-Gen5 + Legacy)"]
        NVAPI["src/hal/nvapi_gpu.rs (nvapi64.dll 100 kHz I2C + aura-nvapi-i2c worker)"]
        DEMO["src/hal/virtual_demo.rs (VirtualDemoController + VirtualDemoGpuController)"]
        TELEM["src/telemetry/mod.rs (TelemetryService 1 Hz poller, 0% tray-idle pause)"]
        SENS["src/telemetry/{nvml,gpu_fallback,cpu_mem,motherboard_fans,bios_fan_curves,audio}.rs"]
        PAWN["src/telemetry/{pawnio,pawnio_installer}.rs (Opt-in PawnIoReader + streaming auto-setup, OFF by default)"]
        TRAY["src/tray_win32.rs (aura-win32-tray HWND, Shell_NotifyIconW, Power/USB events)"]
    end

    subgraph L5["Layer 5: Windows OS, Vendor DLLs & Optional External Signed Driver"]
        WINHID["Inbox HidUsb.sys (setupapi.dll / hid.dll / CreateFileW Overlapped)"]
        NVDLLS["Official NVIDIA nvapi64.dll & nvml.dll + AMD atiadlxx.dll / DXGI"]
        OSSENS["WASAPI + HWiNFO64 SM2 + LHM/OHM WMI + inbox wmiacpi.sys ASUSManagement + Win32 API"]
        PAWNDRV["External Signed PawnIOLib.dll + .bin modules (Downloaded & loaded ONLY if opted in)"]
        WINSHELL["Win32 Shell_NotifyIconW + Direct2D/D3D11 + HKCU Registry + sc.exe + curl.exe"]
    end

    MAIN --> APP --> SHELL --> PAGES
    PAGES --> THEME
    PAGES <--> STORE
    PAGES --> I18N
    APP <--> STORE
    TRAY -->|"Mutex VecDeque TrayCommand"| APP
    STORE <-->|"Mutex snapshots & update_config"| ENGINE
    STORE -->|"1 Hz snapshot / refresh_now"| TELEM
    STORE --> GUARD

    ENGINE --> EFFECTS
    ENGINE --> CONFIG
    CONFIG --> CATALOG
    ENGINE --> HAL
    ENGINE -->|"30 FPS only in AudioReactive"| SENS
    ENGINE -->|"EMA temp in TemperatureSync"| TELEM

    HAL --> AURA
    HAL --> NVAPI
    HAL --> DEMO
    TELEM --> SENS
    TELEM -.->|"Only when pawnio_enabled = true"| PAWN

    AURA --> WINHID
    NVAPI --> NVDLLS
    SENS --> NVDLLS
    SENS --> OSSENS
    PAWN -.-> PAWNDRV
    TRAY --> WINSHELL
    GUARD --> WINSHELL
    SHELL --> WINSHELL
```

### Key Architectural Boundaries

1. **Strict UI / Engine Separation**: Background OS threads (`aura-hid-engine`, `aura-nvapi-i2c-*`, `aura-telemetry`, `aura-win32-tray`, `aura-refresh`, `aura-pawnio-setup`, `aura-pawnio-uninstall`) **never** touch NSH reactive `Signal`s. They publish immutable snapshot clones via `Mutex` or `mpsc::channel`, and the UI main thread pulls/applies them inside its own reactive scope.
2. **Split Snapshot Frequency**: Low-frequency controller status (`DeviceStatusSnapshot`) and hardware sensors (`TelemetrySnapshot`) are decoupled from high-frequency 30 FPS sRGB preview frames (`LiveFrameSnapshot`), ensuring collapsed previews, non-Studio pages, and Static/Off modes trigger zero unnecessary Direct2D redraws.
3. **Hardware-Only Gamma 2.2 & Zero-Padding**: `src/engine/effects.rs` renders pure sRGB frames for screen preview. Perceptual Gamma 2.2 (`GAMMA_22_LUT`) and `HARDWARE_PAD_MAX` (`120`) zero-padding are applied exclusively inside `build_physical_hw_frame()` (`src/engine/mod.rs`) before calling `RgbController::set_zone_frame()`.
4. **Multi-Controller Isolation**: `AuraEngine` manages a heterogeneous `Vec<ManagedController>` (e.g., ASUS Aura USB motherboard + one or more NVIDIA NVAPI I2C GPUs). Routing maps `(controller_id, zone.id)` independently, deduplicates unchanged frames per zone, and isolates I/O errors per controller so one failing device never stalls others.

---

## 2. Concurrency & Threading Topology

```mermaid
flowchart LR
    subgraph UI_THREAD["UI Main Thread (NSH Direct2D / Win32)"]
        UI_SIGNALS["AppStore Signals (26)"]
        UI_TIMERS["Intervals: 80ms tray / 33ms frame / 1s status / 5s guard"]
        UI_ASYNC["Owner::detached() async mpsc receivers (refresh + PawnIO)"]
    end

    subgraph ENGINE_THREAD["aura-hid-engine (src/engine/mod.rs)"]
        ENG_LOOP["30 FPS render loop / 0% CPU Condvar idle"]
        ENG_WASAPI["AudioPeakMeter (WASAPI inline, AudioReactive only)"]
        ENG_USB["AuraUsbController Overlapped HID I/O"]
        ENG_SAVE["300ms debounced config.json writer"]
    end

    subgraph I2C_THREAD["aura-nvapi-i2c-N (src/hal/nvapi_gpu.rs)"]
        I2C_LOOP["1-slot latest-wins mailbox, 33ms pacing"]
    end

    subgraph TELEM_THREAD["aura-telemetry (src/telemetry/mod.rs)"]
        TEL_LOOP["1 Hz NVML/DXGI/ADL2 + CPU/RAM + HWiNFO SM2/WMI (+ opt-in PawnIO) + 1-shot BIOS curves / 0% idle"]
    end

    subgraph TRAY_THREAD["aura-win32-tray (src/tray_win32.rs)"]
        TRAY_LOOP["Hidden HWND GetMessageW pump + Power/USB watcher"]
    end

    subgraph REFRESH_THREAD["aura-refresh (transient, src/store.rs)"]
        REF_JOB["request_reconnect + refresh_now (incl. BIOS) + sc.exe guard"]
    end

    subgraph PAWNIO_THREAD["aura-pawnio-setup / uninstall (transient, src/store.rs)"]
        PAWN_JOB["curl --progress-meter + Authenticode + UAC setup/uninstall"]
    end

    UI_SIGNALS -->|"update_config + wake_cv"| ENG_LOOP
    ENG_LOOP -->|"frame_snapshot Mutex"| UI_TIMERS
    ENG_LOOP -->|"status_snapshot Mutex"| UI_TIMERS
    ENG_LOOP -->|"GpuI2cMailbox Mutex + wake_cv"| I2C_LOOP
    TEL_LOOP -->|"snapshot Mutex"| UI_TIMERS
    TEL_LOOP -->|"snapshot Mutex (TemperatureSync)"| ENG_LOOP
    ENG_WASAPI -->|"set_audio_peak"| TEL_LOOP
    TRAY_LOOP -->|"PENDING_COMMANDS VecDeque"| UI_TIMERS
    TRAY_LOOP -->|"Power/USB delayed reconnect"| ENG_LOOP
    UI_SIGNALS -->|"spawn on Refresh click"| REF_JOB
    REF_JOB -->|"mpsc RefreshCompletion"| UI_ASYNC
    UI_SIGNALS -->|"spawn on PawnIO install/uninstall"| PAWN_JOB
    PAWN_JOB -->|"mpsc PawnIoInstallEvent / UninstallResult"| UI_ASYNC
    UI_ASYNC -->|"batch(...)"| UI_SIGNALS
```

### Complete OS Thread Inventory

| Thread Name | Spawn Location | Lifecycle | Cadence / Idle Behavior | Owned Resources & Responsibilities |
| :--- | :--- | :--- | :--- | :--- |
| **UI Main Thread** | `src/main.rs::main()` -> `nsh_platform_windows::run_app()` | Process lifetime | Event-driven + timers (`80 ms` tray in `lib.rs`; `33 ms` frame, `1 s` status/telemetry, `5 s` ASUS guard in `ui/mod.rs`). Closing window to tray unmounts `app_shell` and cancels `33 ms`/`1 s`/`5 s` timers automatically. | Owns NSH runtime, all 26 `AppStore` `Signal`s, Direct2D rendering, centered main window (`WindowPosition::Center`), reactive global shortcut (`global_hotkey`, default `Ctrl+Alt+L`), `next_second_instance()` loop, and `Owner::detached()` async refresh and PawnIO setup/uninstall consumers. |
| **`aura-hid-engine`** | `src/engine/mod.rs::AuraEngine::spawn_worker()` | Booted lazily by `AuraEngine::global()` until `shutdown()` | `30 FPS` (`FRAME_INTERVAL = 33 ms`) while animated; **blocks on `wake_cv` at 0% CPU** when Static/Off and save flushed (bounded wait for `300 ms` save debounce, `3 s` disconnected HW retry, or driver retry delay). | Owns `Vec<ManagedController>` (USB HID & virtual drivers), `AudioPeakMeter` (WASAPI COM initialized lazily on this thread — **there is no separate WASAPI capture thread**), renders 14 effects, applies Gamma 2.2 + `120`-LED pad + per-zone dirty dedup, flushes debounced `config.json`. |
| **`aura-nvapi-i2c-<gpu_idx>`** | `src/hal/nvapi_gpu.rs::NvApiGpuController::probe_gpu()` | One thread per verified NVIDIA RGB GPU; joined cleanly in `NvApiGpuController::drop()` | Blocks on `GpuI2cMailbox::wake_cv` at 0% CPU when idle; paces consecutive live RGB writes to `MIN_I2C_WRITE_INTERVAL = 33 ms` while allowing `force_off` / `[0,0,0]` immediately. | Owns `GpuI2cSession` (`Arc<NvApiLibrary>`, `gpu_handle`, protocol `0x51` or `0x49`). Keeps slow 100 kHz I2C bus writes off `aura-hid-engine`. |
| **`aura-telemetry`** | `src/telemetry/mod.rs::TelemetryService::spawn_worker()` | Booted by `TelemetryService::global()` until `shutdown()` | `1 Hz` (`POLL_INTERVAL = 1 s`) when `active_polling == true`; **blocks on `wake_cv` at 0% CPU** when main window is hidden AND `TemperatureSync` is inactive. | Owns `CpuUsageSampler`, `GpuBackend` (`NvmlClient` or `GpuFallbackClient` DXGI+ADL2), `MotherboardFanReader` (COM MTA + HWiNFO64 SM2 + WMI fallback), one-shot `bios_fan_curves::read_bios_fan_profiles()` (called once on startup/first active poll + on explicit `refresh_now()` only), and `PawnIoReader` (starts `disabled()`, zero DLL/handle opens unless `pawnio_enabled == true`, immediately closes/unloads when toggled off). |
| **`aura-win32-tray`** | `src/tray_win32.rs::start()` | Immortal hidden Win32 thread until `WM_TRAY_SHUTDOWN` -> `PostQuitMessage(0)` | Blocks inside Win32 `GetMessageW` message pump at 0% CPU. | Owns hidden top-level window `AuraStudioTrayHost`, `Shell_NotifyIconW` (Resource ID `1`), dynamic localized popup menu, `TaskbarCreated` recovery, `WM_POWERBROADCAST` & `WM_DEVICECHANGE` handlers. |
| **`aura-refresh`** | `src/store.rs::refresh_devices()` | Transient (one-shot per refresh click; guarded by `is_refreshing`) | Runs once (`450 ms` minimum spin floor, capped at `2000 ms` frame wait), sends `RefreshCompletion` over `mpsc::channel`, then exits. | Invokes `TelemetryService::refresh_now()` (including BIOS Q-Fan curve refresh), `AuraEngine::request_reconnect()`, `asus_guard::check_asus_conflict()`, and pure-stat `pawnio_installer::is_driver_installed()` off the UI thread. |
| **`aura-pawnio-setup`** | `src/store.rs::install_pawnio_async()` | Transient (guarded by `pawnio_install_stage.is_busy()`) | Streams `DownloadProgress` (~10 Hz via `curl.exe --progress-meter`) and stage events over `mpsc::channel`, then exits on completion. | Downloads official `PawnIO_setup.exe` & `.bin` modules, verifies size + PE `MZ` + Authenticode `Valid`, invokes elevated UAC setup, deploys signed `.bin` modules, and triggers `TelemetryService::reset_pawnio_probe()`. |
| **`aura-pawnio-uninstall`** | `src/store.rs::uninstall_pawnio_async()` | Transient (guarded by `pawnio_install_stage.is_busy()`) | Runs once, sends `PawnIoUninstallResult` over `mpsc::channel`, then exits. | Calls `TelemetryService::disable_pawnio_and_wait_unload(2s)` to close handles/`FreeLibrary`, runs elevated PawnIO uninstaller, and triggers telemetry refresh. |
| **Transient Helper Threads** | `src/tray_win32.rs` & `src/lib.rs` | Short-lived one-shot (`120 ms`–`1200 ms`) | Sleep once, perform action, exit. | `tray_win32.rs`: delayed `request_reconnect()` on resume (`1200 ms`) and USB arrival (`500 ms`). `lib.rs`: delayed `focus_existing_main_window()` retry (`120 ms`) on `OpenConsole`, and `350 ms` `std::process::exit(0)` failsafe in `perform_full_quit()`. |

> **Important Note on WASAPI Audio Reactivity**: `src/telemetry/audio.rs` uses zero-buffer `IAudioMeterInformation::GetPeakValue()` on the default render console endpoint (`eRender`, `eConsole`) rather than a loopback PCM capture stream. It is lazily initialized and sampled directly on `aura-hid-engine` at 30 FPS **only** when `cfg.uses_audio_reactive()` is true, and immediately releases its endpoint meter interface (`AudioPeakMeter::reset()`) when switched off — adding zero extra threads and zero background audio overhead.

---

## 3. Synchronization Primitives & Lock-Ordering Rules

### Primitive Inventory

| Module | Symbol / Field | Primitive | Purpose |
| :--- | :--- | :--- | :--- |
| `src/engine/mod.rs` | `GLOBAL_ENGINE` | `OnceLock<Arc<AuraEngine>>` | Process-wide singleton initialization of engine & worker thread. |
| `src/engine/mod.rs` | `AuraEngine::state` + `wake_cv` | `Mutex<EngineState>` + `Condvar` | Guards active `AppConfig`, `ui_visible`, `dirty`, `reconnect_requested`, `shutdown`, `pad_next_frame`, `save_dirty_since`; wakes `aura-hid-engine` from 0% CPU sleep. |
| `src/engine/mod.rs` | `AuraEngine::status_snapshot` | `Mutex<DeviceStatusSnapshot>` | Low-frequency aggregate & per-controller health snapshot (polled at 1 Hz). |
| `src/engine/mod.rs` | `AuraEngine::frame_snapshot` | `Mutex<LiveFrameSnapshot>` | High-frequency sRGB LED frame snapshot (`frame_seq`, `anim_time`, `zone_leds`, `audio_peak`). |
| `src/hal/nvapi_gpu.rs` | `GpuI2cMailbox::state` + `wake_cv` | `Mutex<GpuI2cSlot>` + `Condvar` | 1-slot latest-wins RGB mailbox (`desired_rgb`, `force_off`, `connected`, `last_error`, `shutdown`) between `aura-hid-engine` and `aura-nvapi-i2c-<N>`. |
| `src/hal/nvapi_gpu.rs` | `NvApiLibrary::i2c_lock` | `Mutex<()>` | Serializes `NvAPI_I2CReadEx` / `NvAPI_I2CWriteEx` calls across multi-GPU threads sharing one `nvapi64.dll` session. |
| `src/telemetry/mod.rs` | `GLOBAL_TELEMETRY` | `OnceLock<Arc<TelemetryService>>` | Process-wide telemetry singleton. |
| `src/telemetry/mod.rs` | `TelemetryService::ctrl` + `wake_cv` | `Mutex<ControlState>` + `Condvar` | Controls `active_polling`, `refresh_requested`, `bios_refresh_requested`, `pawnio_enabled`, `pawnio_reprobe_requested`, `shutdown`; parks `aura-telemetry` at 0% CPU when idle. |
| `src/telemetry/mod.rs` | `TelemetryService::snapshot` | `Mutex<TelemetrySnapshot>` | Shared latest CPU/RAM/GPU/MB-fan/audio telemetry readings, `bios_fan_profiles: Vec<BiosFanProfile>`, and `pawnio_state: PawnIoState`. |
| `src/telemetry/mod.rs` | `pawnio_active`, `poll_seq` | `AtomicBool`, `AtomicU64` | Coordinates clean `PawnIOLib.dll` unload before uninstallation (`disable_pawnio_and_wait_unload`) and post-setup poll completion waits (`poll_seq()`). |
| `src/telemetry/pawnio.rs` | `Global\Access_PCI`, `Global\Access_ISABUS.HTP.Method` | Win32 Named Mutex (opened only while opted in) | Cross-process hardware arbitration with HWiNFO64 / LHM during active PawnIO SMN/LPC reads; never opened when `pawnio_enabled == false`, and never held across any Rust `Mutex`. |
| `src/tray_win32.rs` | `PENDING_COMMANDS` | `OnceLock<Mutex<VecDeque<TrayCommand>>>` | Lock-protected command queue from `aura-win32-tray` to UI main thread (`80 ms` drain). |
| `src/tray_win32.rs` | `TRAY_HWND`, `TASKBAR_CREATED_MSG`, `STARTED` | `OnceLock<Mutex<isize>>`, `OnceLock<u32>`, `OnceLock<()>` | Cross-thread tray window handle for `WM_TRAY_UPDATE_TIP` / `WM_TRAY_SHUTDOWN`, Explorer restart message ID, and idempotent start guard. |
| `src/store.rs` | `refresh_devices()` / `install_pawnio_async()` / `uninstall_pawnio_async()` channels | `std::sync::mpsc::channel` | Transfers background refresh results and streamed `PawnIoInstallEvent` / `PawnIoUninstallResult` updates to UI main thread's `Owner::detached()` async consumers. |
| `src/i18n.rs` | `NSH_LOCALE_OVERRIDDEN`, `NSH_LOCALE_RESET_PENDING` | `AtomicBool` (`Ordering::Relaxed`) | Tracks explicit NSH locale override vs pending revert to OS locale without locking. |
| `src/ui/titlebar.rs` | `DATA_URI` | `OnceLock<String>` | One-time Base64 encoding cache for embedded `assets/logo.png`. |

### Lock-Ordering & Deadlock-Prevention Rules

To guarantee zero deadlocks and zero UI jank across all 6+ threads, **every contributor must obey these 5 lock invariants**:

1. **Zero Nested Mutexes Across Subsystems**: Never hold `AuraEngine::state` while locking `TelemetryService::ctrl`, `TelemetryService::snapshot`, `AuraEngine::status_snapshot`, or `AuraEngine::frame_snapshot`.
   - Verified pattern (`AuraEngine::update_config`, `AuraEngine::set_ui_visible`): lock `self.state`, mutate and clone `AppConfig`, **drop the lock guard**, then call `Self::sync_telemetry_polling(...)` and `self.wake_cv.notify_all()`.
2. **Never Hold Any Mutex Across Blocking I/O or Subprocess Calls**:
   - `discover_all_controllers()`, `AuraUsbController::write_report()` / `read_report()`, `AppConfig::save()`, `sc.exe`, WMI queries, PawnIO ioctls, and NVML/NVAPI calls MUST always execute with all shared snapshot/state locks released.
3. **Single-Lock Sequential Access on `aura-hid-engine`**:
   - Each tick acquires and drops locks strictly one at a time in sequence: `state` (clone config & clear flags) -> drop -> hardware I/O & `TelemetryService::snapshot()` -> `status_snapshot` (if dirty) -> drop -> `frame_snapshot` (publish sRGB frame) -> drop.
4. **Mailbox-Before-Bus Separation in `nvapi_gpu.rs`**:
   - `NvApiGpuController::set_zone_frame()` locks `GpuI2cMailbox::state`, writes the 1-slot `desired_rgb`, drops the guard, then calls `wake_cv.notify_one()`.
   - `GpuI2cSession::run_worker()` pops `desired_rgb` and drops `GpuI2cMailbox::state` BEFORE acquiring `NvApiLibrary::i2c_lock` for I2C register writes.
5. **NSH Main-Thread UI Signal Isolation**:
   - Background threads NEVER call `store::state()` or read/write NSH `Signal`s. All UI mutations happen exclusively on the UI main thread via `set_interval` or `Owner::detached().run(|| spawn(...))` + `batch(...)`.

---

## 4. Directory & Module Responsibility Matrix

| Path | Responsibility |
| :--- | :--- |
| `build.rs` | Embeds `assets/icon.ico` as Win32 Resource ID `1` plus PE version metadata via `winresource 0.1`. |
| `src/main.rs` | `#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]` GUI entrypoint; initializes `env_logger`, registers `nsh_base` + `aura_studio`, launches `App` (`app_id = "com.local.aurastudio"`, `1240×820`). |
| `src/lib.rs` | `#[component] App`: boots `AuraEngine::global()`, `tray_win32::start()`, and `bootstrap_custom_font_on_startup()`, sets `QuitMode::Explicit`, binds `computed`-memoized reactive `Appearance`, typography (`FONT_SANS` + `font_scale_factor`), `i18n`, and configurable global hotkey (`register_global_shortcut` with monotonic generation guard -> `HotkeyBindStatus`) effects, `80 ms` tray command drain, `next_second_instance()` wake loop, and centered (`WindowPosition::Center`) `40pt` frameless `desktop::window()`. |
| `src/store.rs` | Global NSH reactive `AppStore` (`global::<AppStore>()`, 26 `Signal`s), gated 30 FPS preview polling, Preview-Only Sandbox draft engine, preset baseline reset & inline custom preset `rename_preset()`, continuous `font_scale_pct` (`80..=135`), hotkey recording/status, `aura-refresh` async device refresh, and streaming PawnIO auto-install/uninstall handoff. |
| `src/i18n.rs` | `Language` (`Auto`, `ZhCn`, `EnUs`, `ZhTw`, `JaJp`), `ResolvedLang`, exhaustive `TextKey` + `TextKey::ALL`, `tr()`, NSH ambient locale sync, and Windows `GetUserPreferredUILanguages` / `GetUserDefaultLocaleName` detection. |
| `src/tray_win32.rs` | Dedicated Win32 `aura-win32-tray` thread: full-color `Shell_NotifyIconW`, `TaskbarCreated` recovery, localized popup menus (dynamic global hotkey label + `thread_local!` preset ID snapshot for Whole-Rig & GPU-Exclusive submenus), coalesced `WM_POWERBROADCAST` resume & `WM_DEVICECHANGE` auto-reconnect, and clean HWND destruction on shutdown. |
| `src/hal/mod.rs` | `RgbController` trait, `DeviceTopology`, `ZoneDescriptor`, `ZoneKind`, `ZoneCapability`, `DeviceDiagnostics`, `discover_all_controllers(prefer_demo)`, and SMBIOS `BaseBoardProduct` Registry reader. |
| `src/hal/aura_usb.rs` | Pure Win32 Overlapped HID driver for ASUS Aura USB `0xEC` (Gen1–Gen5 Mainboard, Legacy Addressable, heuristic fallback, excluded non-LED PIDs). |
| `src/hal/nvapi_gpu.rs` | Dynamic `nvapi64.dll` 100 kHz I2C GPU RGB driver (`0x51` Gainward/GALAX v2, `0x49` Palit/Gainward v2) with dual PCI + read-only MCU fingerprint gates and non-blocking `aura-nvapi-i2c-*` workers. |
| `src/hal/virtual_demo.rs` | Software-emulated `VirtualDemoController` (3 zones) + `VirtualDemoGpuController` (1 GPU zone) for Demo Mode & hardware-free previews. |
| `src/engine/mod.rs` | `AuraEngine` (`aura-hid-engine`): 30 FPS / 0% idle loop, multi-controller routing, per-zone dirty-frame dedup, Gamma 2.2 & `120`-LED padding, 300 ms debounced save, custom preset `rename_preset()` (`RenamePresetOutcome`, `MAX_CUSTOM_PRESET_NAME_LEN = 48`), split status & frame snapshots. |
| `src/engine/config.rs` | Persistent v2 schema (`%APPDATA%\AuraStudio\config.json`), 14 `EffectMode`s, `EffectConfig`, `ZoneConfig`, `Preset`, `ChassisProportions`, `ChassisSlotLayout`, `font_scale_pct` (`80..=135`), `global_hotkey` capture/normalize/format, lossless v1->v2 migration, idempotent 128-preset refresh, `reconcile_with_topologies()`. |
| `src/engine/effects.rs` | Pure-math 14-effect renderer (`render_effect`), 3-stop linear & cyclic palettes, `GAMMA_22_LUT`, and single-LED GPU (`n == 1`) lockstep cadence matching multi-LED (`n > 1`) fans. |
| `src/engine/presets_catalog.rs` | 128 curated built-in presets across 7 `PresetScenario`s (78 whole-rig/fan/dual-zone + 50 in `PresetScenario::Gpu`), 8 `SETUP_RECIPES`, 5 `PARAMETER_TIPS`, all 4-language `LocalizedText`. |
| `src/engine/asus_guard.rs` | Hidden `sc.exe` (`CREATE_NO_WINDOW = 0x0800_0000`) detector and non-destructive runtime stopper for `LightingService`, `ArmouryCrateService`, and `ROG Live Service`. |
| `src/engine/autostart.rs` | `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\AuraStudio` reader/writer launching `"<exe>" --minimized`. |
| `src/telemetry/mod.rs` | `TelemetryService` (`aura-telemetry` 1 Hz thread) with 0% CPU Condvar pause when hidden to tray & `TemperatureSync` inactive, one-shot startup/refresh BIOS Q-Fan curve read, plus `set_pawnio_enabled()`, `reset_pawnio_probe()`, `disable_pawnio_and_wait_unload()`, and `BiosFanProfile` / `FanCurvePoint` / `DownloadProgress` / `PawnIo*` exports. |
| `src/telemetry/nvml.rs` | Dynamic `nvml.dll` client: GPU temp, load, power/limit, VRAM, per-fan duty % & RPM, zero-RPM stop detection. |
| `src/telemetry/gpu_fallback.rs` | Windows DXGI (`CreateDXGIFactory1`, skipping software adapters) + optional dynamic AMD ADL2 (`atiadlxx.dll`) fallback. |
| `src/telemetry/cpu_mem.rs` | Registry `ProcessorNameString`, logical cores, `GetSystemTimes` delta CPU %, `GlobalMemoryStatusEx` RAM stats. |
| `src/telemetry/motherboard_fans.rs` | Pure user-mode HWiNFO64 Shared Memory (`Global\HWiNFO_SENS_SM2`, `< 0.05 ms`), `LibreHardwareMonitor` / `OpenHardwareMonitor` WMI fallback (`15 s` reprobe throttle), and `merge_pawnio_and_usermode()` fallback merger. |
| `src/telemetry/bios_fan_curves.rs` | Pure user-mode read-only ASUS BIOS Q-Fan policy & curve reader (`root\wmi\ASUSManagement` via inbox `wmiacpi.sys`): `GetFanPolicy`, `GetManualFanCurvePro` (8-point), and `GetManualFanCurve` (3-point fallback), zero `Set*` writes, queried once at startup and on manual `refresh_now()`. |
| `src/telemetry/pawnio.rs` | Optional opt-in signed PawnIO telemetry reader (`PawnIoReader`, `PawnIoState`, `dll_search_paths()`, `module_search_dirs()`). Completely inert when disabled; dynamically loads `PawnIOLib.dll` and signed `.bin` modules (`AMDFamily17.bin`, `IntelMSR.bin`, `LpcIO.bin`) only when `pawnio_enabled == true`, including read-only 10-point Nuvoton `NCT6701D` SmartFan IV curve decoding (`0x38` bit 1, `0x70..=0x7B`). |
| `src/telemetry/pawnio_installer.rs` | On-demand PawnIO auto-installer & 1-click uninstaller (`DownloadProgress`, `PawnIoInstallStage`, `auto_install_pawnio()`, `uninstall_pawnio()`): streams `curl.exe --progress-meter` progress with registry `ProxyServer` fallback, validates size/PE `MZ`/Authenticode `Valid`, invokes elevated UAC setup, deploys signed `.bin` modules via `tar.exe`, and cleans temp files via RAII `TempDirGuard`. |
| `src/telemetry/audio.rs` | Lazy zero-buffer WASAPI `IAudioMeterInformation` peak meter with 20 ms attack / 180 ms decay smoothing (runs inline on `aura-hid-engine`). |
| `src/ui/*` | Adaptive Light/Dark UI shell, 40pt frameless titlebar, collapsible `220px <-> 64px` 5-page sidebar, pure-Rust 3D perspective orbit chassis (`preview.rs` + `preview_3d.rs`, Snow-White Light / Obsidian Dark), typography (`fonts.rs`), and 5 pages (`studio_page`, `presets_page` with inline custom preset rename, `devices_page` with live PawnIO download progress bar & 72px `20°C..100°C` `SourceOver` Direct2D BIOS/SmartFan IV curve plots, `settings_page` with `KeyCapture::All` hotkey recorder & `80%-135%` font slider, and dedicated `about_page`). |
| `scripts/install_aura_studio.ps1` | Copies `target\release\aura-studio.exe` into `%LOCALAPPDATA%\Programs\AuraStudio\` (normal Medium Integrity ACL) and refreshes Start Menu shortcut. |
| `scripts/switch_from_asus.ps1` | 100% reversible ASUS service / `\ASUS\` task / `StartupApproved` switcher with JSON baseline backup (`%APPDATA%\AuraStudio\asus_switch_backup.json`). |

---

## 5. Application Startup, Background & Shutdown Lifecycle

```mermaid
stateDiagram-v2
    [*] --> BootProcess: aura-studio.exe launched
    BootProcess --> EngineInit: AuraEngine loads config.json and discovers HAL
    EngineInit --> TrayAndHotkey: tray_win32 start, reactive global hotkey, second-instance listener

    TrayAndHotkey --> VisibleConsole: Normal launch (main_open = true)
    TrayAndHotkey --> HeadlessTray: --minimized flag (main_open = false, telemetry paused)

    VisibleConsole --> HeadlessTray: Window closed with MinimizeToTray
    VisibleConsole --> FullShutdown: Window closed with QuitApp
    VisibleConsole --> FullShutdown: Tray Quit command

    HeadlessTray --> VisibleConsole: Tray OpenConsole or second EXE launch
    HeadlessTray --> FullShutdown: Tray Quit command

    FullShutdown --> [*]: Flush config.json, stop engine and telemetry, NIM_DELETE tray, quit
```

### Detailed Lifecycle Mechanics

1. **Silent Boot (`--minimized`)**:
   - Checked independently in `AppStore::default()`, `AuraEngine::global()`, and `TelemetryService::global()` via `std::env::args().any(|a| a.eq_ignore_ascii_case("--minimized"))`.
   - Sets `main_open = false`, `ui_visible = false`, and `active_polling = false` (unless `TemperatureSync` is enabled in `config.json`).
   - Result: `MainWindowHandle == 0`, zero NSH UI timers mounted, `aura-telemetry` parked on `Condvar`, and `aura-hid-engine` either streaming 30 FPS animations or parked at 0% CPU in Static/Off mode.
2. **Single-Instance Wakeup**:
   - `App` spawns an async loop awaiting `next_second_instance().await` (`app_id = "com.local.aurastudio"`).
   - Launching `aura-studio.exe` a second time signals the running instance, which calls `store::show_main_window()`, `AuraEngine::global().set_ui_visible(true)`, and `tray_win32::focus_existing_main_window()` (which enumerates visible windows belonging to `std::process::id()` via `EnumWindows` and restores/focuses it).
3. **Configurable Global Hotkey (Default `Ctrl+Alt+L`)**:
   - Driven reactively in `App` by a `computed`-memoized `effect` tracking `(store::is_hotkey_recording(), store::global_hotkey())` via `register_global_shortcut(&hotkey, || store::toggle_power())`, with a monotonic generation guard preventing stale cancelled registrations from reporting false conflicts.
   - Changing the shortcut, clearing it (`""`), or entering recording mode in **Settings -> General** automatically runs NSH cleanup (`unregister_global_shortcut`), then registers the new combo and updates `HotkeyBindStatus` (`Active` / `Disabled` / `Conflict`).
   - Works even when the main window is hidden in the system tray or behind full-screen applications/games.
4. **Window Close (`CloseBehavior`)**:
   - `set_quit_mode(QuitMode::Explicit)` prevents NSH from terminating when the main window closes.
   - `desktop::window().on_open_change(...)` updates `AuraEngine::global().set_ui_visible(ev.open)` and `main_open.set(ev.open)`.
   - If `!ev.open`:
     - **`CloseBehavior::MinimizeToTray` (default)**: Window unmounts `app_shell` (auto-canceling `33 ms` / `1 s` / `5 s` UI timers), `aura-telemetry` pauses at 0% CPU (unless `TemperatureSync` is active), while `aura-hid-engine` and `aura-win32-tray` stay alive.
     - **`CloseBehavior::QuitApp`**: Immediately invokes `perform_full_quit()`.
5. **Clean Shutdown (`perform_full_quit()` in `src/lib.rs`)**:
   - `AuraEngine::global().shutdown()`: sets `shutdown = true`, takes any pending `save_dirty_since` and synchronously flushes `config.json`, notifies `wake_cv`, and calls `TelemetryService::global().shutdown()`.
   - `tray_win32::shutdown_tray()`: calls `Shell_NotifyIconW(NIM_DELETE)` immediately and posts `WM_TRAY_SHUTDOWN` -> `PostQuitMessage(0)`.
   - Calls NSH `quit()`, backed by a `350 ms` detached failsafe thread calling `std::process::exit(0)` so lingering COM/Win32 message pumps can never hang process exit.
