# Frontend <-> Backend State Management & Interaction Protocol

This document specifies how Aura Studio's NSH UI Main Thread (`src/ui/*`, `src/lib.rs`, `src/store.rs`) exchanges state, events, and persistent configuration with the background lighting engine (`AuraEngine`), telemetry service (`TelemetryService`), and Win32 system tray (`tray_win32.rs`).

---

## 1. Core End-to-End Interaction Sequences

### 1.1 Live Sync vs Preview-Only Sandbox Edit Flow

```mermaid
sequenceDiagram
    actor User
    participant Studio as studio_page.rs
    participant Store as store.rs (UI Thread)
    participant Engine as AuraEngine (aura-hid-engine)
    participant HAL as RgbController (USB HID / NVAPI I2C)
    participant Preview as preview.rs (Direct2D)

    User->>Studio: Pick color / change mode / drag slider
    Studio->>Store: mutate_active_effect(f)

    alt Live Sync Mode (preview_only == false)
        Store->>Engine: update_config(apply_mutation)
        Note over Engine: Marks dirty = true, save_dirty_since = Some(now), wake_cv.notify_all()
        Engine-->>Store: Returns cloned AppConfig
        Store->>Store: Clear draft_config, s.config.set(cfg)
        Store->>Store: force_refresh_frame() -> render_sync_frame() -> s.frame.set()
        Store-->>Preview: Immediate 0ms sRGB repaint
        Engine->>Engine: Render sRGB + build_physical_hw_frame(Gamma 2.2 + pad)
        Engine->>HAL: set_zone_frame() + commit_frame() (deduped per zone)
        Engine->>Engine: Publish frame_snapshot (up to 30 FPS)
        loop Every 33ms (when Studio & expanded & animated)
            Store->>Engine: frame_snapshot()
            Store->>Preview: Update s.frame if frame_seq changed
        end
    else Preview-Only Sandbox Mode (preview_only == true)
        Store->>Store: Clone draft_config (or live config), apply_mutation(&mut draft)
        Store->>Store: s.draft_config.set(Some(draft)) (ZERO Engine/HAL writes)
        Store->>Store: force_refresh_frame() -> render_sync_frame(&draft) -> s.frame.set()
        Store-->>Preview: Immediate sandbox repaint + Pending Draft Strip shown
        loop Every 33ms (when Studio & expanded & draft.needs_animation())
            Store->>Store: Advance draft_anim_time += 1/30s, render_sync_frame(&draft)
            Store-->>Preview: Smooth 30 FPS local sandbox preview (hardware untouched)
        end
        User->>Studio: Click Apply to Hardware
        Studio->>Store: apply_draft_to_hardware()
        Store->>Engine: update_config(copy draft lighting fields)
        Engine->>HAL: Stream committed frame + debounce config.json save (300ms)
        Store->>Store: s.draft_config.set(None), s.config.set(cfg), toast ToastDraftApplied
    end
```

### 1.2 Async Device & Telemetry Refresh Flow (`store::refresh_devices`)

```mermaid
sequenceDiagram
    actor User
    participant Page as devices_page.rs / settings_page.rs
    participant Store as store.rs (UI Thread)
    participant Refresh as aura-refresh (std::thread)
    participant Engine as AuraEngine (aura-hid-engine)
    participant Telem as TelemetryService (aura-telemetry)
    participant Guard as asus_guard (sc.exe hidden)

    User->>Page: Click Refresh Devices button
    Page->>Store: refresh_devices()
    Note over Store: Guard: if is_refreshing == true, return early
    Store->>Store: is_refreshing.set(true), toast_msg.set(ToastReconnecting)
    Store-->>Page: Button icon switches to .animate_spin()
    Store->>Refresh: Spawn named thread "aura-refresh" with mpsc::Sender
    Store->>Store: Owner::detached().run(|| spawn(async ...))

    par Background Hardware & Sensor Probe
        Refresh->>Engine: Read frame_seq before reconnect
        Refresh->>Telem: refresh_now() (bypasses 15s WMI throttle + triggers 1-shot BIOS Q-Fan read)
        Refresh->>Engine: request_reconnect() (wakes aura-hid-engine)
        Refresh->>Guard: check_asus_conflict() (CREATE_NO_WINDOW sc.exe)
        Refresh->>Refresh: pawnio_installer::is_driver_installed() (stat only)
        Engine->>Engine: discover_all_controllers(), reconcile topologies, rebuild routes
        Engine->>Engine: Update status_snapshot & advance frame_seq
        Refresh->>Refresh: Enforce MIN_REFRESH_SPIN_DURATION (450ms) floor
        Refresh->>Refresh: Poll frame_seq every 25ms until advance (max 2000ms)
        Refresh->>Store: tx.send(RefreshCompletion) via mpsc channel
    and UI-Thread Detached Async Consumer
        Store->>Store: timer(450ms).await
        loop Every 30ms until Ok(res) or Disconnected
            Store->>Store: rx.try_recv()
        end
        Store->>Store: apply_refresh_completion() inside batch(...)
        Note over Store: Updates status, telemetry, asus_conflict, pawnio_driver_detected, config (if zones changed), frame, is_refreshing = false, refresh_done_fmt toast
        Store-->>Page: Spinner stops (.animate_none()) + localized summary toast
    end
```

> **Why `Owner::detached()` is Mandatory**: If the user clicks Refresh on `Devices`, immediately switches to `Studio`, or minimizes the window to tray before the 450–2000 ms probe finishes, a page-scoped `spawn` would be canceled on unmount and permanently strand `is_refreshing == true`. Wrapping `spawn(...)` inside `Owner::detached().run(...)` guarantees the completion callback always executes on the UI main thread.

### 1.3 Win32 System Tray -> UI Command Bridge

```mermaid
sequenceDiagram
    actor User
    participant Win32 as aura-win32-tray (tray_win32.rs)
    participant Queue as PENDING_COMMANDS (Mutex VecDeque)
    participant App as lib.rs (UI Thread 80ms interval)
    participant Store as store.rs
    participant Engine as AuraEngine

    alt User interacts with Tray Icon or Popup Menu
        User->>Win32: Left-click / Right-click menu item
        Note over Win32: Builds dynamic localized menu from AuraEngine::global().config()
        Win32->>Queue: push_cmd(OpenConsole / TogglePower / ApplyPreset / Reconnect / Quit)
        loop Every 80ms on UI Main Thread
            App->>Queue: drain_commands()
            Queue-->>App: Drained TrayCommand list
            alt OpenConsole
                App->>Store: show_main_window()
                App->>Engine: set_ui_visible(true)
                App->>Win32: focus_existing_main_window() (+ 120ms retry)
            else TogglePower
                App->>Store: toggle_power()
            else ApplyPreset(id)
                App->>Store: apply_preset(&id)
            else Reconnect
                App->>Store: reconnect_hardware() -> refresh_devices()
            else Quit
                App->>Engine: shutdown() (flushes config.json & TelemetryService)
                App->>Win32: shutdown_tray() (NIM_DELETE + WM_TRAY_SHUTDOWN)
                App->>App: quit() (+ 350ms exit failsafe)
            end
        end
    else OS Power Resume or USB Arrival (Bypasses UI Thread)
        Win32->>Win32: WM_POWERBROADCAST (1200ms delay) or WM_DEVICECHANGE (500ms delay)
        Win32->>Engine: AuraEngine::global().request_reconnect()
    end
```

### 1.4 Async PawnIO Auto-Install & 1-Click Uninstall Flow

```mermaid
sequenceDiagram
    actor User
    participant UI as settings_page.rs / devices_page.rs
    participant Store as store.rs (UI Thread)
    participant Setup as aura-pawnio-setup / uninstall (std::thread)
    participant Inst as pawnio_installer.rs
    participant Telem as TelemetryService (aura-telemetry)

    alt Enable Toggle ON or Click Auto-Install / Retry
        User->>UI: Toggle PawnIO ON or click Auto-Install PawnIO
        UI->>Store: set_pawnio_enabled(true) / install_pawnio_async()
        Store->>Store: Persist pawnio_enabled = true via AuraEngine
        alt needs_auto_install() == false (driver & modules present)
            Store->>Telem: reset_pawnio_probe()
            Store-->>UI: ToastPawnIoEnabled + immediate telemetry probe
        else needs_auto_install() == true (driver or .bin missing)
            Note over Store: Guard: no-op if pawnio_install_stage.is_busy()
            Store->>Store: Set pawnio_install_stage (DownloadingDriver(default) / DownloadingModules(default))
            Store->>Setup: Spawn "aura-pawnio-setup" with mpsc::Sender
            Store->>Store: Owner::detached().run(|| spawn(async ...))
            par Background Download, Verify & UAC Install
                Setup->>Inst: auto_install_pawnio(on_stage)
                Inst->>Setup: Stream DownloadingDriver(DownloadProgress) via curl.exe --progress-meter (~10 Hz) + PE MZ + Authenticode Valid
                Inst->>Setup: Emit InstallingDriver -> ShellExecuteExW("runas", "-install") + cleanup
                Inst->>Setup: Stream DownloadingModules(DownloadProgress) -> tar.exe -> %APPDATA%\AuraStudio\pawnio\modules\
                Setup->>Telem: On Ok: reset_pawnio_probe(), wait up to 2s for poll_seq() advance
                Setup->>Store: Send PawnIoInstallEvent::Finished via mpsc
            and UI-Thread Detached Consumer (50ms poll, drains all queued stages)
                Store->>Store: Drain all queued Stage updates & Finished inside single batch(...)
                Note over Store: Updates pawnio_install_stage (animated progress bar + tabular_nums suffix), pawnio_driver_detected, telemetry, localized toast
                Store-->>UI: Progress bar finishes -> Connected badge or Retry Install button
            end
        end
    else Click 1-Click Uninstall Driver
        User->>UI: Click Uninstall Driver in Settings
        UI->>Store: uninstall_pawnio_async()
        Store->>Store: Set pawnio_enabled = false, pawnio_install_stage = Uninstalling
        Store->>Setup: Spawn "aura-pawnio-uninstall" with mpsc::Sender
        Setup->>Telem: disable_pawnio_and_wait_unload(2s) (closes handles & FreeLibrary)
        Setup->>Inst: uninstall_pawnio() (elevated uninstall.exe / PawnIO_setup.exe -uninstall)
        Setup->>Telem: refresh_now() + wait poll_seq() advance
        Setup->>Store: Send PawnIoUninstallResult via mpsc -> batch(...) on UI thread
        Store-->>UI: Stage -> Idle, pawnio_driver_detected updated, ToastPawnIoUninstallDone
    end
```

---

## 2. Complete `AppStore` Reactive Signal Inventory (`src/store.rs`)

`AppStore` is registered as an NSH global reactive container accessed via `store::state()` (`global::<AppStore>()`). All 26 fields are NSH `Signal<T>` instances owned exclusively by the UI main thread:

| # | Field | Type | Default (`AppStore::default()`) | Primary Writers | Primary Readers | Cadence |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| 1 | `page` | `Signal<AppPage>` | `AppPage::Studio` (`Studio`, `Presets`, `Devices`, `Settings`, `About`) | `set_page`, `open_studio_for_zone`, `open_presets_guide` | `ui/mod.rs`, `titlebar.rs`, `sidebar.rs`, `refresh_frame_if_needed` | User click |
| 2 | `presets_tab` | `Signal<PresetsSubView>` | `PresetsSubView::Gallery` | `set_presets_tab`, `open_presets_guide` | `presets_page.rs` | User click |
| 3 | `config` | `Signal<AppConfig>` | `AuraEngine::global().config()` | All live config mutators (`rename_preset`, `set_font_scale_pct`, `set_global_hotkey`, `set_pawnio_enabled`, `install_pawnio_async`, `uninstall_pawnio_async`), `refresh_status_and_telemetry`, `apply_refresh_completion` | All pages, `titlebar.rs`, `sidebar.rs`, `lib.rs` | On edit / topology change |
| 4 | `status` | `Signal<DeviceStatusSnapshot>` | `AuraEngine::global().status_snapshot()` | `refresh_status_and_telemetry`, `apply_refresh_completion` | `sidebar.rs`, `devices_page.rs`, `settings_page.rs` | 1 Hz / refresh |
| 5 | `frame` | `Signal<LiveFrameSnapshot>` | `render_sync_frame(&cfg, &base, &telem)` | `refresh_frame_if_needed`, `force_refresh_frame`, `apply_refresh_completion` | **ONLY** `preview.rs` (expanded 3D stage) and gated live waveform/audio strips in `studio_page.rs` (never `presets_page`, `devices_page`, `settings_page`, `about_page`, or collapsed ribbon) | Gated 30 FPS / on edit |
| 6 | `telemetry` | `Signal<TelemetrySnapshot>` | `TelemetryService::global().snapshot()` | `refresh_status_and_telemetry`, `apply_refresh_completion`, `install_pawnio_async`, `uninstall_pawnio_async` | `devices_page.rs` (GPU/CPU/RAM/MB fans with `duty_pct`, `idle_fan_headers`, and merged `bios_fan_profiles` Direct2D curve plots), `settings_page.rs` (`pawnio_state`), `studio_page.rs` (reactive cards) | 1 Hz / refresh (BIOS + SuperIO curves: startup, PawnIO connect/toggle & `refresh_now()` only) |
| 7 | `target` | `Signal<EditTarget>` | `Global` if `sync_all` else first enabled `Zone(id)` | `set_target`, `open_studio_for_zone`, `apply_preset*`, `reset_to_preset_default` | `studio_page.rs`, `preview.rs` | User click / preset apply |
| 8 | `autostart` | `Signal<bool>` | `autostart::is_autostart_enabled()` | `set_autostart` | `settings_page.rs` | User toggle |
| 9 | `main_open` | `Signal<bool>` | `!start_minimized` (`--minimized`) | `show_main_window`, `lib.rs::on_open_change` | `lib.rs` (`window.open`), `refresh_frame_if_needed` | Window show/hide |
| 10 | `color_slot` | `Signal<u8>` | `0` (`0`=primary, `1`=secondary, `2`=tertiary) | `set_color_slot` | `studio_page.rs` (Color Studio) | User click |
| 11 | `effect_category` | `Signal<EffectCategory>` | `EffectCategory::All` | `set_effect_category` | `studio_page.rs` (Effect Modes grid) | User click |
| 12 | `vibe_filter` | `Signal<String>` | `"all"` | `set_vibe_filter` | `presets_page.rs` | User click |
| 13 | `toast_msg` | `Signal<Option<String>>` | `None` | Mutators, `apply_refresh_completion`, `install_pawnio_async`, `uninstall_pawnio_async`, `clear_toast` | `ui/mod.rs` (`floating_toast_overlay`, 4 s auto-dismiss) | Event-driven |
| 14 | `asus_conflict` | `Signal<AsusConflictStatus>` | `asus_guard::check_asus_conflict()` | `refresh_asus_conflict`, `stop_asus_lighting_service`, `apply_refresh_completion` | `ui/mod.rs` banner, `sidebar.rs` dot, `settings_page.rs` | 5 s / refresh |
| 15 | `preview_stage_w` | `Signal<f32>` | `920.0` | `preview.rs` canvas `.on_layout` | `preview.rs` (survives tab switches) | Layout change |
| 16 | `content_w` | `Signal<f32>` | `980.0` | `ui/mod.rs` scroll `.on_layout` (`set_content_w`, `> 2pt` delta) | Responsive grids in `mod.rs`, `studio_page`, `presets_page`, `devices_page` | Window/sidebar resize |
| 17 | `preview_edit_layout` | `Signal<bool>` | `false` | `toggle_preview_edit_layout` | `preview.rs` | User toggle |
| 18 | `preview_only` | `Signal<bool>` | `false` | `set_preview_only` | `studio_page.rs`, `mutate_active_effect`, `set_target`, `reset_to_preset_default` | User toggle |
| 19 | `draft_config` | `Signal<Option<AppConfig>>` | `None` | `mutate_active_effect`, `set_preview_only`, `apply_draft_to_hardware`, `discard_draft`, `reset_to_preset_default`, `apply_preset` | `effective_studio_config`, `has_pending_draft`, `refresh_frame_if_needed` | Sandbox edits |
| 20 | `draft_anim_time` | `Signal<f32>` | `0.0` | `refresh_frame_if_needed` (`+= 1.0 / 30.0`) | `refresh_frame_if_needed`, `force_refresh_frame`, `apply_refresh_completion` | Gated 30 FPS (sandbox only) |
| 21 | `show_tuning_tutorial` | `Signal<bool>` | `false` | `toggle_tuning_tutorial` | `studio_page.rs` | User toggle |
| 22 | `is_refreshing` | `Signal<bool>` | `false` | `refresh_devices`, `apply_refresh_completion` | `controls.rs::refresh_devices_button` | On refresh |
| 23 | `pawnio_install_stage` | `Signal<PawnIoInstallStage>` | `PawnIoInstallStage::Idle` | `set_pawnio_enabled`, `install_pawnio_async`, `uninstall_pawnio_async` | `settings_page.rs` (progress pill, live 6px cyan progress bar + `format_progress_suffix()`, retry/uninstall buttons), `devices_page.rs` (banner + live progress bar) | Streamed ~10 Hz / 50 ms drain during setup/uninstall |
| 24 | `pawnio_driver_detected` | `Signal<bool>` | `pawnio_installer::is_driver_installed()` | `set_pawnio_enabled`, `install_pawnio_async`, `uninstall_pawnio_async`, `apply_refresh_completion` | `settings_page.rs` (1-click Uninstall Driver button) | On setup/uninstall/refresh |
| 25 | `hotkey_recording` | `Signal<bool>` | `false` | `set_hotkey_recording`, `set_global_hotkey`, `clear_global_hotkey`, `reset_global_hotkey`, `set_page` | `settings_page.rs` (shortcut recorder), `lib.rs` (pauses OS hotkey during capture) | User click / keydown |
| 26 | `hotkey_status` | `Signal<HotkeyBindStatus>` | `Disabled` if `cfg.global_hotkey` is empty else `Active` (reconciled by `lib.rs` hotkey effect) | `set_hotkey_bind_status`, `set_global_hotkey` (resets before OS re-bind so consecutive conflicts still notify) | `settings_page.rs` (conflict warning tint & hint) | On startup / shortcut re-bind |

---

## 3. Frequency Split & Ironclad NSH Main-Thread Rules

### Low-Frequency vs High-Frequency Split

1. **Low-Frequency Signals** (`config`, `status`, `telemetry`, `asus_conflict`):
   - Polled at `1 Hz` (`refresh_status_and_telemetry()`) and `5 s` (`refresh_asus_conflict()`), with equality guards (`if s.status.get_untracked() != next_status`) so identical snapshots emit zero reactive invalidations.
   - Topology changes (`cur_cfg.zones != engine_cfg.zones`) reconcile `target` automatically if the selected zone vanished, update `s.config`, and call `force_refresh_frame()`.
2. **High-Frequency Frame Signal** (`frame: Signal<LiveFrameSnapshot>`):
   - Polled at `33 ms` (`refresh_frame_if_needed()`), guarded by **4 strict gates**:
     1. `s.main_open.get_untracked() == true`
     2. `s.page.get_untracked() == AppPage::Studio`
     3. `!live_cfg.preview_collapsed`
     4. Active config (or pending `draft_config`) satisfies `.needs_animation() == true`
   - Only `interactive_chassis_canvas()` in `src/ui/preview.rs` and the gated live motion/audio strips in `src/ui/studio_page.rs` (skipped when powered off or `EffectMode::Off`) subscribe to `s.frame`. All other pages (`presets_page`, `devices_page`, `settings_page`, `about_page`) and the collapsed header ribbon never read `s.frame`.
   - For immediate visual responsiveness on Static/Off edits, preset applications, power toggles, or expanding the preview, `store::force_refresh_frame()` computes `render_sync_frame(...)` synchronously on the UI thread with 0 ms latency.

### The Ironclad NSH Main-Thread Signal Mutation Rule

> **NEVER read or mutate any NSH `Signal` (or call `store::state()`) from a background `std::thread`.**

NSH `0.10.1` reactive tracking state is thread-local to the UI main thread. Calling `.get()` or `.set()` on a `Signal` from `aura-hid-engine`, `aura-telemetry`, `aura-win32-tray`, `aura-refresh`, `aura-pawnio-setup`, or `aura-pawnio-uninstall` causes undefined reactive behavior or panics. Always use one of the three verified cross-thread bridges:

1. **Snapshot `Mutex` + UI `set_interval`**: Background thread writes to `Mutex<Snapshot>`; UI thread polls and diffs inside `app_shell` (`33 ms` / `1 s`).
2. **Command Queue `Mutex<VecDeque<T>>` + UI `set_interval`**: Background Win32 thread pushes enum commands; UI thread drains every `80 ms` (`lib.rs`).
3. **One-Shot / Streaming `mpsc::channel` + `Owner::detached()` + `batch(...)`**: Blocking task runs on a named `std::thread`, sends stage updates/results over `mpsc`, and UI thread consumes them asynchronously inside `Owner::detached().run(|| spawn(async move { ... }))` and coalesces all signal updates in `batch(|| ...)`.

### Optional PawnIO Toggle, Auto-Install & Uninstall Bridge (`store.rs`)

Toggling **Settings -> PawnIO** calls `store::set_pawnio_enabled(enabled: bool)`:
1. Calls `AuraEngine::global().set_pawnio_enabled(enabled)`, which updates `AppConfig.pawnio_enabled`, marks the debounced `config.json` save dirty, and notifies `TelemetryService::global().set_pawnio_enabled(enabled)`.
2. When `enabled == true`:
   - Checks `pawnio_installer::needs_auto_install()` (pure file stat, zero DLL load).
   - If `true` (missing `PawnIOLib.dll` or missing required `.bin` modules), invokes `store::install_pawnio_async()`, which spawns `"aura-pawnio-setup"` and streams `PawnIoInstallStage` updates (`DownloadingDriver(DownloadProgress)` -> `InstallingDriver` -> `DownloadingModules(DownloadProgress)` -> `Idle` / `Failed`) over `mpsc`. On the UI thread, the `Owner::detached()` consumer polls every `50 ms` (`PAWNIO_UI_POLL_STEP`), drains **all** queued `PawnIoInstallEvent::Stage` messages per tick so progress bars never lag, and applies the latest state inside a single `batch(...)` — driving the live `6px` animated cyan progress bar (`.transition_all().duration(140.0).ease_out()`) and `tabular_nums()` suffix (`format_progress_suffix()`) in both `settings_page.rs` and `devices_page.rs`. On success, it calls `TelemetryService::reset_pawnio_probe()`, waits up to 2 s for `poll_seq()` to advance, and shows `ToastPawnIoInstallSuccess`.
   - If `false` (already installed), calls `TelemetryService::reset_pawnio_probe()`, refreshes `s.telemetry` immediately (plus a detached 160 ms follow-up refresh), and shows `ToastPawnIoEnabled`.
3. When `enabled == false`, `TelemetryService` resets `TelemetrySnapshot.pawnio_state = PawnIoState::Disabled` immediately, `aura-telemetry` calls `pawnio_close` + `FreeLibrary` on wake, and the UI displays `ToastPawnIoDisabled`.
4. Clicking **Uninstall Driver** calls `store::uninstall_pawnio_async()`, which immediately sets `pawnio_enabled = false` and `pawnio_install_stage = Uninstalling`, waits for `TelemetryService::disable_pawnio_and_wait_unload(Duration::from_secs(2))` on `"aura-pawnio-uninstall"` so `PawnIOLib.dll` is unloaded cleanly, executes `pawnio_installer::uninstall_pawnio()`, refreshes telemetry, updates `pawnio_driver_detected`, and shows `ToastPawnIoUninstallDone`.
5. On process boot, `AuraEngine::global()` syncs `config.pawnio_enabled` into `TelemetryService::global().set_pawnio_enabled(...)` so saved user opt-in persists across restarts while fresh installs always start `false` (zero download, zero DLL load).

### Read-Only BIOS / SuperIO Fan Curves & About External Actions Bridge (`TelemetryService` / `store.rs`)

- **Motherboard Fan Duty %, Idle Headers & Merged BIOS Curves (`devices_page.rs`)**:
  - `MotherboardFanTelemetry` carries `{ name, rpm, duty_pct: Option<u8> }`, and `TelemetrySnapshot.idle_fan_headers: Vec<String>` carries BIOS-configured 0 RPM motherboard headers reported by Nuvoton SuperIO.
  - `TelemetrySnapshot.bios_fan_profiles: Vec<BiosFanProfile>` is populated on `aura-telemetry` **once at startup / first active poll** and **re-merged only on `TelemetryService::refresh_now()`**, PawnIO toggle/reprobe, or PawnIO transitioning to `Connected` (combining pure user-mode ASUS WMI profiles with read-only Nuvoton SmartFan IV profiles via `merge_bios_and_superio_profiles()`). Steady 1 Hz telemetry ticks perform zero BIOS WMI or SmartFan bank reads.
  - Inside `src/ui/devices_page.rs`, `motherboard_fans_card()` renders active pump/fan tiles (with `duty_pct` pills and pump badges), an optional compact muted `idle_fan_headers` strip, and `bios_fan_curves_section()` in a responsive 2-column grid (`1-col` when `content_w < 740.0`). Each curve card displays a `72px` pure `SourceOver` Direct2D `canvas()` (`bios_fan_curve_canvas()` plotting `20°C..100°C` x `0%..100%` with an optional live CPU temperature marker from `cpu_temp_c` + `sample_curve_duty()`), live matching header RPM/duty % badge, and temperature -> duty pill chips. Neither `bios_fan_curve_canvas()` nor any other widget on `devices_page.rs` subscribes to `s.frame`.
- **About Page Native Actions (`store::open_external_url` & `store::copy_repo_url`)**:
  - `store::open_external_url(url)` validates an `https://` scheme allow-list (rejecting control characters and whitespace) and invokes Win32 `ShellExecuteW("open", ...)` directly on the UI thread with zero console window flash for the dedicated **About** page (`src/ui/about_page.rs`) GitHub, Releases, Issues, and Author links.
  - `store::copy_repo_url()` copies `GITHUB_REPO_URL` (`https://github.com/Awoodwhale/aura-studio`) as `CF_UNICODETEXT` via Win32 clipboard APIs (`OpenClipboard` / `EmptyClipboard` / `GlobalAlloc` / `SetClipboardData` + RAII `CloseClipboard` guard) and publishes a localized `ToastRepoUrlCopied` confirmation on `s.toast_msg`.

### Typography Synchronization, Local Font Import & Startup Bootstrap (`lib.rs`, `store.rs`, `ui/fonts.rs`)

- **Reactive Global Font & Scale Sync (`src/lib.rs`)**: A `computed`-memoized `effect` in `App` reads `(store::resolved_font_stack(), store::font_scale_pct())` (firing only when typography actually changes), clones the active token set inside `untracked(|| (*tokens()).clone())`, writes `next.set_font(nsh_core::element::FONT_SANS, stack)`, and calls `set_tokens(next)` plus `set_font_scale(Some(scale))`. Reading `tokens()` untracked guarantees zero subscription loops while updating every text element immediately.
- **Direct2D Canvas Font Sync**: `store::canvas_font_spec(weight, size_px)` reads `s.config.get()` and delegates to `ui::fonts::canvas_font_spec(...)`, keeping `preview.rs` and `devices_page.rs` Direct2D `Painter::font(...)` calls reactive to preset and custom font switches.
- **System Font Selection & Local File Import (`src/store.rs`)**:
  - `set_custom_system_font(family)` sanitizes the family name (`fonts::sanitize_font_family_name`), sets `font_preset = FontPreset::Custom`, `custom_font_family = Some(clean)`, and clears `custom_font_path = None` via `AuraEngine::global().update_config(...)`.
  - `import_custom_font_file()` runs inside `Owner::detached().run(|| spawn(async move { ... }))`, opens the native Windows file dialog via `pick_paths(OpenDialog::files()...)` filtered to `ttf`/`otf`/`ttc`/`woff`/`woff2`, enforces `1..=MAX_CUSTOM_FONT_BYTES` (`64 MiB`), registers the raw bytes with NSH DirectWrite via `register_font(bytes).await`, sanitizes the returned family name, and persists `font_preset = FontPreset::Custom`, `custom_font_family`, and `custom_font_path`. Cancellation exits silently; I/O or font parse errors display `ToastFontImportFailed`.
- **Startup Custom Font Bootstrap**: `App` calls `store::bootstrap_custom_font_on_startup()` on boot. Only when `font_preset == FontPreset::Custom` and `custom_font_path` exists within the `64 MiB` guard does a detached async task read the bytes and call `register_font(bytes).await`; missing or moved files log a warning and fall back cleanly without blocking boot.

### Reactive Global Lighting Hotkey (`lib.rs`, `settings_page.rs`, `tray_win32.rs`, `config.rs`)

- **Canonical Shortcut Format & Capture (`src/engine/config.rs`)**: `AppConfig.global_hotkey` stores an NSH-compatible lowercase canonical string (default `"ctrl+alt+l"`, `""` = disabled). `capture_hotkey_from_key_event()` maps DOM physical key `code` (preferred on Windows so `Ctrl+Alt+<letter>` control chars and shifted digits map cleanly) with `key` fallback into canonical tokens, requiring at least one modifier (`Ctrl`/`Alt`/`Shift`/`Win`) or a standalone `F1`–`F24` key; `Esc` cancels capture and `Backspace`/`Delete` disables the shortcut.
- **Live OS Re-Binding (`src/lib.rs`)**: A `computed`-memoized `effect` in `App` tracks `(store::is_hotkey_recording(), store::global_hotkey())` so unrelated lighting edits never churn `RegisterHotKey`. Whenever the shortcut changes, is disabled, or the user enters recording mode, NSH automatically runs the previous effect cleanup (`unregister_global_shortcut`) so the currently bound combo can be re-recorded cleanly without triggering a lighting toggle. When not recording and non-empty, `register_global_shortcut(&hotkey, store::toggle_power)` runs under a monotonic generation guard and awaits its `Answer<bool>` to set `HotkeyBindStatus::Active` or `HotkeyBindStatus::Conflict` (surfacing a warning toast and amber indicator if another application already owns the OS hotkey).
- **Dynamic Display Sync**: Both the Win32 tray menu (`tray_win32.rs`, via `format_global_hotkey_compact()`) and the dedicated About page (`about_page.rs`, via `store::global_hotkey_display()`) read the live configured shortcut dynamically.

### Custom Preset Inline Rename (`engine/mod.rs`, `store.rs`, `ui/presets_page.rs`)

- `AuraEngine::rename_preset(preset_id, new_name) -> RenamePresetOutcome` trims whitespace, strips control characters, caps length at `MAX_CUSTOM_PRESET_NAME_LEN` (`48` chars), rejects empty strings (`EmptyName`) and built-in/missing IDs (`NotEditable`), skips disk writes when unchanged (`Unchanged`), and marks `save_dirty_since` on `Renamed { config, name }` without interrupting active lighting frames.
- `store::rename_preset(id, new_name) -> bool` updates `s.config` and emits a localized toast on success or empty input, returning `false` only on `EmptyName` so the inline `input()` in `presets_page.rs` stays open for correction.

---

## 4. Persistent Configuration Schema (`%APPDATA%\AuraStudio\config.json`)

Defined in `src/engine/config.rs`, saved via `serde_json::to_string_pretty` with **300 ms debounced writes** (`SAVE_DEBOUNCE`) on `aura-hid-engine` and a synchronous flush in `AuraEngine::shutdown()`.

### Top-Level `AppConfig` Fields

| Field | Rust Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `master_power` | `bool` | `true` | Global lighting power switch (configurable global hotkey / titlebar / tray). |
| `sync_all` | `bool` | `true` | When `true`, all zones run `global_effect`; when `false`, each zone runs its own `ZoneConfig::effect`. |
| `global_effect` | `EffectConfig` | First built-in preset (`aurora-borealis`) | Synced rig effect parameters. |
| `zones` | `Vec<ZoneConfig>` | `[]` (reconciled on boot) | Active lighting zones across all discovered controllers. |
| `active_preset_id` | `Option<String>` | `Some("aurora-borealis")` | Currently unmodified whole-rig or dual-zone preset ID (`None` after manual edits). |
| `active_gpu_preset_id` | `Option<String>` | `None` | Currently unmodified GPU-exclusive preset ID (`None` after manual GPU edits or Sync All). |
| `last_preset_id` | `Option<String>` | `Some("aurora-borealis")` | **Reset baseline**: remembers the most recent whole-rig/dual-zone preset even after manual tweaks clear `active_preset_id`. |
| `last_gpu_preset_id` | `Option<String>` | `None` | **GPU reset baseline**: remembers the most recent GPU-exclusive preset for 1-click `Reset Default`. |
| `presets` | `Vec<Preset>` | 128 built-in presets + user custom presets | Rebuilt idempotently on every `from_json_str()`. |
| `launch_minimized` | `bool` | `true` | Legacy/preference flag paired with `--minimized` autostart. |
| `close_behavior` | `CloseBehavior` | `MinimizeToTray` | `MinimizeToTray` or `QuitApp`. |
| `language` | `Language` | `Auto` | `Auto`, `ZhCn`, `EnUs`, `ZhTw`, `JaJp`. |
| `theme` | `AppTheme` | `Dark` | `System`, `Dark`, `Light`. |
| `font_preset` | `FontPreset` | `ModernSans` | Curated UI typeface preset (`ModernSans`, `NotoSans`, `TechGeometric`, `DevMono`, `EditorialSerif`, `Custom`). |
| `font_scale` | `FontScalePreset` | `Standard` | Legacy discrete UI text size preset (`Compact` 92%, `Standard` 100%, `Comfortable` 108%, `Large` 115%). |
| `font_scale_pct` | `Option<u16>` | `None` (`skip_serializing_if = "Option::is_none"`) | Continuous global UI text scale percentage (`80..=135`, step `1%`); overrides `font_scale` when set. |
| `global_hotkey` | `String` | `"ctrl+alt+l"` | Canonical global lighting power toggle shortcut (`""` disables OS hotkey registration). |
| `custom_font_family` | `Option<String>` | `None` (`skip_serializing_if = "Option::is_none"`) | Active sanitized custom system or imported font family name when `font_preset == Custom`. |
| `custom_font_path` | `Option<String>` | `None` (`skip_serializing_if = "Option::is_none"`) | Local disk path to a user-imported `.ttf`/`.otf`/`.ttc`/`.woff`/`.woff2` font re-registered via `register_font` on startup. |
| `gamma_correction` | `bool` | `true` | Enables hardware-only `GAMMA_22_LUT` perceptual curve. |
| `demo_mode` | `bool` | `false` | Forces `[VirtualDemoController, VirtualDemoGpuController]`. |
| `pawnio_enabled` | `bool` | `false` | Opt-in toggle for official signed PawnIO hardware telemetry (`src/telemetry/pawnio.rs`, `pawnio_installer.rs`). When `false`, Aura Studio never downloads, installs, loads `PawnIOLib.dll`, or touches `\\.\PawnIO`. Turning ON triggers automatic download, Authenticode verification, and UAC-confirmed install if driver or `.bin` modules are missing. |
| `preview_collapsed` | `bool` | `false` | Collapses 3D preview into 44pt ambient ribbon. |
| `sidebar_collapsed` | `bool` | `false` | Collapses left rail (`220px <-> 64px`). |
| `chassis_proportions` | `ChassisProportions` | `{ width: 0.64, height: 0.88 }` | User-resized 3D chassis proportions (`width ∈ [0.58, 1.35]`, `height ∈ [0.78, 1.32]`). |
| `saved_zone_profiles` | `Vec<ZoneConfig>` | `[]` (`skip_serializing_if = "Vec::is_empty"`) | Persistent cache of user zone settings across controller swaps & Demo Mode toggles. |

### Key Nested Structures

- **`EffectConfig`**: `mode` (14 `EffectMode` variants), `primary` / `secondary` / `tertiary` (`Rgb { r, g, b }`), `brightness` (`0..=100`), `speed` (`1..=100`), `reverse`, `scale` (`20..=200`, default `100`), `zone_phase` (`0..=100`, default `18`, forced `0` on pulsing presets), `smoothness` (`0..=100`, default `65`), `temp_source` (`TempSource::Gpu | CpuLoad`), `cool_c` (`38`), `hot_c` (`82`), `audio_sensitivity` (`20..=200`, default `100`).
- **`ZoneConfig`**: `id` (`"argb-0"`, `"mb-fixed"`, `"gpu-0-rgb"`, `"demo-gpu-rgb"`, etc.), `controller_id`, `hw_channel`, `name`, `kind` (`ZoneKind`), `enabled`, `device_count` (`0..=8`), `led_count` (`1..=max_leds`), `max_leds` (default `120`), `parallel_units` (default `true` for addressable case fans; `false` for GPU/fixed), `effect`, optional `layout: Option<ChassisSlotLayout>` (`{ x: 0.08..=0.92, y: 0.10..=0.90, mount: ChassisMount }`).
- **`Preset`**: `id`, `name`, `vibe_tags`, `sync_all`, `global_effect`, `gpu_only`, `gpu_effect: Option<EffectConfig>`, `zone_effects: Vec<(String, EffectConfig)>`, plus deprecated `channel_effects` (`skip_serializing_if = "Vec::is_empty"`).

### Migration, Healing & Reconciliation Invariants

1. **Lossless v1 -> v2 Migration (`AppConfig::from_json_str`)**:
   - Strips leading UTF-8 BOM (`\u{FEFF}`) before JSON parsing.
   - Extracts legacy top-level `channels: Vec<LegacyChannelConfig>` (removing key before struct deserialization) and converts it into `zones` (`id = "argb-{direct_channel}"`, `kind = ZoneKind::CaseFan`, `device_count = fan_count.min(8)`, `parallel_units = parallel_fans`).
   - Migrates legacy `Preset::channel_effects` into `zone_effects` keyed by `"argb-{i}"`, then clears `channel_effects`.
   - Normalizes `global_hotkey` on load (invalid or bare non-Fn strings fall back to `"ctrl+alt+l"`, while `""` remains disabled) and clamps `font_scale_pct` (`80..=135`), `chassis_proportions`, and `zone.layout` with NaN/Inf guards.
   - **Rule**: Every new field added to `AppConfig`, `EffectConfig`, `ZoneConfig`, or `Preset` MUST have `#[serde(default)]`.
2. **Idempotent Built-in Preset Refresh (`128` Built-ins)**:
   - Filters loaded `presets` to retain only user custom presets (`!p.is_builtin()`, ensuring `"Custom"` vibe tag).
   - Prepends the canonical 128 built-in presets (`PRESET_CATALOG`: 7 `PresetScenario`s including 50 in `PresetScenario::Gpu`) in exact catalog order, then appends custom presets.
   - Clears obsolete or dangling `active_preset_id`, `active_gpu_preset_id`, `last_preset_id`, and `last_gpu_preset_id` (including deprecated v1 IDs in `BUILTIN_V1_PRESET_IDS` and legacy v2 IDs in `LEGACY_V2_PRESET_IDS`).
   - Backfills `last_preset_id` from `active_preset_id` (and `last_gpu_preset_id` from `active_gpu_preset_id`) when upgrading older configs that lacked `last_*` fields.
3. **`ZoneKind::Gpu` Enforcement & Mojibake Healing**:
   - Both `from_json_str()` and `reconcile_with_topologies()` enforce `ZoneKind::Gpu` (and `device_count = 1`, `parallel_units = false` during reconciliation) on any zone with `id.starts_with("gpu-")` or `id == "demo-gpu-rgb"`.
   - `sanitize_zone_name()` detects empty strings, replacement chars (`\u{FFFD}`), `?`, Private Use Area characters (`\u{E000}..=\u{F8FF}`), or known GBK mojibake glyphs and heals them to clean defaults (`"Motherboard"`, `"GPU RGB"`, `"ARGB N"`).
4. **`saved_zone_profiles` Preference Cache (`reconcile_with_topologies`)**:
   - Before replacing `self.zones` with newly discovered controller topologies (e.g., when toggling Demo Mode or unplugging/reconnecting hardware), every active zone is snapshotted by `zone.id` into `saved_zone_profiles`.
   - Discovered descriptors restore saved custom names, LED counts, device counts, enabled flags, layouts, and per-zone effects from `self.zones` or `self.saved_zone_profiles` automatically, ensuring zero user settings loss across hardware swaps.
