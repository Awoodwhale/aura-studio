# Hardware Protocols, Telemetry Pipelines & Anti-Cheat Safety

By default (`pawnio_enabled = false`), every hardware write and sensor read in Aura Studio runs strictly in **Windows user mode** using Microsoft inbox drivers, official vendor user-mode DLLs, and read-only shared memory/WMI (including read-only ASUS BIOS Q-Fan curve queries through Microsoft inbox `wmiacpi.sys`). Users who want direct CPU temperature, Nuvoton SuperIO fan RPM/PWM duty %, and 10-point SmartFan IV hardware BIOS curves without running HWiNFO64 can opt into **PawnIO** in Settings: Aura Studio downloads (streaming live progress via `curl.exe --progress-meter`), Authenticode-verifies, and installs the official signed driver (via Windows UAC) and `.bin` sensor modules, with a 1-click **Uninstall Driver** button to remove it anytime. This document provides the byte-level protocol reference, ABI layouts, telemetry pipelines, BIOS Q-Fan WMI spec, optional PawnIO reader and installer specs, anti-cheat notes, and the developer guide for adding new lighting controllers.

---

## 1. ASUS Aura USB HID Protocol (`src/hal/aura_usb.rs`)

Communicates directly with onboard ASUS Aura USB controllers via Windows inbox `HidUsb.sys` (`setupapi.dll`, `hid.dll`, `CreateFileW` with `FILE_FLAG_OVERLAPPED`, `WriteFile`/`ReadFile` + `WaitForSingleObject` + `CancelIo` timeout protection).

### Supported VID / PID Allowlist (`ASUS_VID = 0x0B05`)

| Category | PIDs | Protocol Variant | Discovery & Usage Gate |
| :--- | :--- | :--- | :--- |
| **Mainboard `0xEC` (Gen1–Gen5 + AIO)** | `0x1BED` (Gen5 B850/X870/Z890), `0x1AA6` (Gen4 Z790/B760/X670), `0x19AF` (Gen3 Z690/B650/X670/Z790), `0x1939` (Gen2 B550/Z590), `0x18F3` (Gen1 X570/Z490), `0x1B29` (ROG Strix LC III AIO) | `AuraProtocol::MainboardEc` | `out_report_len == 65`. `0x19AF` MUST strictly match `UsagePage = 0xFF72, Usage = 0x00A1`; others prefer `0xFF72:0x00A1` and accept `usage_page >= 0xFF00`. |
| **Legacy Addressable `0xEC`** | `0x1867`, `0x1872`, `0x18A3`, `0x18A5` (X470/Z390 onboard), `0x1889` (ROG AURA Terminal) | `AuraProtocol::LegacyAddressableEc` | `out_report_len == 65`, `usage_page >= 0xFF00`. Uses `0x3B` effect opcode and skips Gen1 switch. |
| **Future-Proof Heuristic** | Any non-excluded `0x0B05:*` | `AuraProtocol::MainboardEc` | Requires **all** of: `UsagePage = 0xFF72`, `Usage = 0x00A1`, `65`-byte output report, product string containing `"AURA"`, valid `EC 82` (`AULA*` firmware reply), AND valid `EC B0` (`EC 30` reply). |
| **Explicitly Excluded (`EXCLUDED_PIDS`)** | `0x1A52` (ALC4080 USB Audio), `0x1B11` | Never probed | Rejected immediately in `classify_candidate()`. |

### 65-Byte HID Report Format (`REPORT_LEN = 65`, `REPORT_ID = 0xEC`)

#### Discovery & Arming Handshake

| Step | Outgoing Packet (`[u8; 65]`, zero-padded) | Expected Reply / Effect |
| :--- | :--- | :--- |
| **1. Firmware Query** | `[0xEC, 0x82, 0x00, ...]` | Reply `[0xEC, 0x02, <16-byte ASCII firmware in bytes 2..18>, ...]` (e.g. `AULA3-AR32-...`). |
| **2. Config Table** | `[0xEC, 0xB0, 0x00, ...]` | Reply `[0xEC, 0x30, .., cfg = resp[4..64]]`: `cfg[0x02]` = ARGB header count (`<= 16`), `cfg[0x1B]` = total fixed MB LEDs, `cfg[0x1D]` = 12V RGB headers. |
| **3. Per-Channel Probe (`ch = 0..16`, `MainboardEc`)** | `[0xEC, 0x31, ch, ...]` then `[0xEC, 0xB1, ...]` | Reply `r[1] == 0x31 && r[2] == ch && r[3] != 0`: `r[3] & 0xF0 == 0x20` -> ARGB channel `idx = r[3] & 0x0F`, `max_leds = r[5]`; `0x10` -> Fixed MB effect channel. |
| **4. Gen1 Direct Switch (`MainboardEc` only)** | `[0xEC, 0x52, 0x53, 0x00, 0x01, ...]` | Optional 80 ms read + `40 ms` settle delay before arming effect channels. |
| **5a. Arm Direct (`MainboardEc`)** | `[0xEC, 0x35, eff_ch, 0x00, 0x00, 0xFF, ...]` | Sent for **every** channel in `arm_effect_channels`, followed by `15 ms` settle delay. (`MODE_OFF = 0x00` disarms). |
| **5b. Arm Direct (`LegacyAddressableEc`)** | `[0xEC, 0x3B, eff_ch, 0x00, 0xFF, ...]` | Sent for every legacy channel, followed by `15 ms` settle delay. |

> **`AULA3-AR32` Fixed-Channel Fix**: Modern `AULA3-AR32` firmwares can report multiple `0x10` effect channels during the `EC 31/B1` scan. `AuraUsbController` preserves **every** reported `0x10` ID inside `arm_effect_channels` so Direct Mode arms all of them, while collapsing them into a single logical `mb-fixed` zone (`hw_channel = 0x04`).

#### Direct Mode RGB Frame Packet (`CMD_DIRECT = 0x40`)

Each call to `send_direct_frame(direct_channel, leds)` chunks up to `MAX_PROTOCOL_LEDS = 500` pixels into **20-LED packets** (`LEDS_PER_PACKET = 20`):

| Byte Offset | Field | Value / Bitmask |
| :--- | :--- | :--- |
| `0` | `report_id` | `0xEC` (`REPORT_ID`) |
| `1` | `command` | `0x40` (`CMD_DIRECT`) |
| `2` | `channel_flags` | `direct_channel` (`0..N` ARGB, `0x04` Fixed) `\| 0x80` (`DIRECT_APPLY_FLAG` — **last packet ONLY**) `\| 0x10` (`DIRECT_OFFSET_HIGH_FLAG` — when `offset >= 256`) |
| `3` | `offset_lo` | `(offset & 0xFF) as u8` |
| `4` | `led_count` | `count as u8` (`1..=20`) |
| `5..65` | `rgb_payload` | `count` packed `[R, G, B]` triplets at `5 + i*3`, `6 + i*3`, `7 + i*3` (remaining bytes `0x00`) |

### Channel Mapping, `parallel_units`, Gamma 2.2 & Zero-Padding

- **Deterministic Zone Sorting**: Addressable headers (`argb-0`, `argb-1`, ...) are exposed first sorted by `direct_channel`, followed by `mb-fixed` (`0x04`) when `fixed_leds > 0`. Onboard motherboard PIDs (all except external `0x1889` and AIO `0x1B29`) resolve their friendly display name from `HKLM\HARDWARE\DESCRIPTION\System\BIOS\BaseBoardProduct`.
- **`parallel_units` Semantics**: Case fans connected to an ARGB splitter/hub mirror identical LED indices (`parallel_units: true` by default on `ZoneKind::CaseFan`). In the 3D chassis preview, all units in a parallel zone mirror the same `0..led_count` slice; daisy-chained units (`parallel_units: false`) partition the LED slice sequentially across units.
- **Hardware-Only Gamma 2.2**: `GAMMA_22_LUT` (`src/engine/effects.rs`, 256-entry perceptual curve with WLED low-end toe) is applied strictly inside `build_physical_hw_frame()` (`src/engine/mod.rs`) — never on sRGB UI previews.
- **Zero-Padding Guard (`HARDWARE_PAD_MAX = 120`)**: On LED count shrink, zone disable, or power-off, trailing higher-index LEDs are cleared by zero-padding up to `min(zone.max_leds, 120)` **ONLY** on `ZoneCapability::Addressable` zones with `max_leds > 1` — **NEVER** on `FixedMultiLed` or GPU zones.

### ASUS `LightingService` Conflict Guard & Reversible Switcher

- **Runtime Guard (`src/engine/asus_guard.rs`)**: Polls `sc.exe query` via `Command::creation_flags(CREATE_NO_WINDOW = 0x0800_0000)` (zero console flash, locale-independent parser matching `RUNNING` / `START_PENDING` / `STOP_PENDING` / `STOPPED` and numeric Win32 states `1..7`) for:
  - `LightingService` (direct USB HID `0B05:*` contention -> triggers `has_lighting_conflict()`)
  - `ArmouryCrateService` and `ROG Live Service` (`armoury_running`)
- **Non-Destructive Stop**: `stop_lighting_service_now()` executes `sc.exe stop LightingService` (requires elevation; returns clear actionable guidance on Win32 error `5` Access Denied) and polls up to `25 × 150 ms = 3.75 s` for `STOPPED`.
- **100% Reversible PowerShell Switcher (`scripts/switch_from_asus.ps1`)**:
  - Never deletes binaries, service registrations, registry keys, or scheduled tasks.
  - Captures an original baseline snapshot to `%APPDATA%\AuraStudio\asus_switch_backup.json` before modifying anything.
  - Modes: `Status` (read-only, no admin), `DisableLightingOnly` (`LightingService` + `GameSDK Service`), `DisableAllAsus` (all 11 discovered ASUS services + `\ASUS\` scheduled tasks + `StartupApproved` Run entries; optional `-KeepFanControl` keeps `AsusFanControlService` & `asComSvc`), and `RestoreAll` (restores exact pre-change startup types including `delayed-auto`, tasks, and `StartupApproved` markers).

---

## 2. NVIDIA GPU RGB over NVAPI I2C (`src/hal/nvapi_gpu.rs`)

### Dynamic `nvapi64.dll` Loading

Loaded strictly on demand via `LoadLibraryW("nvapi64.dll")` and `GetProcAddress("nvapi_QueryInterface")` with RAII `NvAPI_Unload` + `FreeLibrary` in `Drop`. Gracefully returns empty on AMD/Intel/headless systems.

| Interface Name | `nvapi_QueryInterface` ID | Usage |
| :--- | :--- | :--- |
| `NvAPI_Initialize` | `0x0150_E828` | Initialize NVAPI session |
| `NvAPI_Unload` | `0xD22B_DD7E` | Clean teardown on `Drop` |
| `NvAPI_EnumPhysicalGPUs` | `0xE5AC_921F` | Enumerate up to `64` physical GPU handles |
| `NvAPI_GPU_GetFullName` | `0xCEEE_8E9F` | Friendly card model string |
| `NvAPI_GPU_GetPCIIdentifiers` | `0x2DDF_B66E` | Unpack `vendor_id`, `device_id`, `sub_vendor_id`, `sub_device_id` |
| `NvAPI_I2CReadEx` | `0x4D7B_0709` | Read-only MCU fingerprint probing |
| `NvAPI_I2CWriteEx` | `0x283A_C65A` | Live RGB RAM register streaming |

### Exact `NvI2cInfoV3` 64-Byte x64 Windows ABI Layout

Verified at test time by `nv_i2c_info_v3_x64_layout_matches_nvapi_abi` (`size_of == 64`, `align_of == 8`, `NV_I2C_INFO_VER3 = (3 << 16) | 64 = 0x0003_0040`, always zero-initialized via `std::mem::zeroed()`):

| Offset | Size | Field | Required Value |
| :--- | :--- | :--- | :--- |
| `0x00` | `4` | `version: u32` | `0x0003_0040` (`NV_I2C_INFO_VER3`) |
| `0x04` | `4` | `display_mask: u32` | `0` |
| `0x08` | `1` | `is_ddc_port: u8` | `0` |
| `0x09` | `1` | `i2c_dev_address: u8` | `addr7 << 1` (`0xA2` for `0x51`, `0x92` for `0x49`) |
| `0x0A` | `6` | *(zeroed padding)* | `0` |
| `0x10` | `8` | `i2c_reg_address: *mut u8` | Pointer to 1-byte register index |
| `0x18` | `4` | `reg_addr_size: u32` | `1` |
| `0x1C` | `4` | *(zeroed padding)* | `0` |
| `0x20` | `8` | `data: *mut u8` | Pointer to read/write payload buffer (`1..=32` bytes) |
| `0x28` | `4` | `size: u32` | Payload byte length |
| `0x2C` | `4` | `i2c_speed: u32` | `0xFFFF` (`NVAPI_I2C_SPEED_DEPRECATED`) |
| `0x30` | `4` | `i2c_speed_khz: u32` | **`4` (`NVAPI_I2C_SPEED_100KHZ` — NEVER `0`!)** |
| `0x34` | `1` | `port_id: u8` | `1` (`NVAPI_I2C_PORT_GPU_RGB`) |
| `0x35` | `3` | *(zeroed padding)* | `0` |
| `0x38` | `4` | `is_port_id_set: u32` | `1` |
| `0x3C` | `4` | *(trailing zeroed padding)* | `0` (total struct size = `64` bytes) |

### Dual-Gate Probing & Supported 100 kHz GPU Protocols

Zero I2C writes are ever attempted until **both** the PCI ID gate AND the read-only MCU register fingerprint gate succeed:

| Protocol | 7-Bit I2C Addr | PCI ID Gate (`vendor == 0x10DE`) | Read-Only Fingerprint Gate (Port 1 @ 100 kHz) | Direct Mode Init | Live RGB Write & Hardware Off |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Gainward / GALAX v2** (`GainwardGalaxV2`) | `0x51` | `sub_vendor ∈ {0x10B0, 0x10DE, 0x1569}` (verified Gainward RTX 5070 Ti `10DE:2C05` / `10B0:205C`, GALAX `10DE:205C` / `2096`) | `r00 == 0x01 && r2D <= 0x03 && (r2F == 0x07 \|\| [r05, r06, r07] == [0xFF, 0x00, 0x00])` | `0x27=0x00` (ext sync off), `0x2B=0x00`, `0x2D=0x03` (max hw brightness), `0x30=0x01` (Static/Direct) | **Live RAM burst**: 3 bytes `[R, G, B]` to `reg 0x02..0x04`. **Off**: `0x27=0x00`, `0x30=0x19`. **NEVER write `0x40 = 0x5A` (flash save)!** |
| **Palit / Global Gainward v2** (`PalitV2`) | `0x49` | `sub_vendor == 0x1569` OR (`sub_vendor == 0x10B0` AND `(sub_dev & 0xFF00) ∈ {0xF200, 0xF300}` OR `sub_dev == dev`) | `r00 == 0x00 && rE0 < 0x05` | `0xE0=0x00` (Static), `0x60=0x01` (Direct), `0x6F=0xFF` (brightness) | **Live write**: `0x6C=R`, `0x6D=G`, `0x6E=B`. **Off**: `0xE0=0x00`, `0x60=0x00`. |

### Dirty-Frame Throttling & Single-LED GPU Lockstep Sync

- **Non-Blocking 30 FPS Mailbox + 0 Writes/Sec Idle**:
  - `aura-hid-engine` deduplicates per-zone physical frames via `ManagedController::last_sent_frames` before calling `set_zone_frame()`.
  - `NvApiGpuController::set_zone_frame()` deduplicates against `last_submitted_rgb` and deposits into the 1-slot latest-wins `GpuI2cMailbox` without blocking.
  - `aura-nvapi-i2c-<N>` paces consecutive live writes to `MIN_I2C_WRITE_INTERVAL = 33 ms` (retaining immediate pass-through for `force_off` / `[0,0,0]`) with a single `2 ms` retry on transient NACK. Static GPU lighting emits **0 I2C transactions/sec** even while case fans animate at 30 FPS.
- **Lockstep Single-LED GPU (`n == 1`) vs Multi-LED Fans (`n > 1`)**:
  - All pulsing/flashing presets and recipes (`Breathing`, `NeonPulse`, `Comet`, `Starlight`, `AudioReactive`) enforce **`zone_phase: 0`**, and dual-zone pulsing presets match fan & GPU `speed` (verified by unit test `all_pulsing_presets_and_recipes_default_to_zero_zone_phase`).
  - Inside `src/engine/effects.rs::render_effect()`, `n == 1` branches share exact fundamental envelopes with `n > 1` fans: `NeonPulse` shares `pulse_env` (`attack_end = 0.22`), `Comet` peaks at `lap == 0.0` (`(t * 0.72).rem_euclid(1.0)`) with C1 smooth rise/decay, `AuroraSilk` locks to `ts = phase * 1.4`, and `PlasmaFlow` locks to `ts = phase * 1.6`.

---

## 3. Telemetry Pipelines (`src/telemetry/`)

```mermaid
flowchart LR
    subgraph GPU_SRC["GPU Telemetry (1 Hz on aura-telemetry)"]
        NVML["nvml.dll (Temp, Util, Power/Limit, VRAM, Per-Fan Duty & RPM)"]
        DXGI["DXGI + optional AMD atiadlxx.dll (Fallback for AMD/Intel)"]
    end

    subgraph SYS_SRC["CPU, RAM, Motherboard Fans & BIOS Curves (aura-telemetry)"]
        CPUMEM["Registry + GetSystemTimes + GlobalMemoryStatusEx (1 Hz)"]
        PAWN["Optional PawnIO (Opt-In Only, pawnio_enabled = true, 1 Hz)"]
        HWINFO["HWiNFO64 SM2 (HWiNFO_SENS_SM2, under 0.05 ms, 1 Hz)"]
        WMI["LHM / OHM WMI (LibreHardwareMonitor, 15s reprobe)"]
        BIOS["ASUS BIOS Q-Fan WMI (root/wmi ASUSManagement, Read-Only, Startup + Refresh)"]
    end

    subgraph AUD_SRC["Audio Peak (30 FPS on aura-hid-engine, AudioReactive only)"]
        WASAPI["WASAPI IAudioMeterInformation::GetPeakValue()"]
    end

    NVML -->|"Priority 1"| TEL_SNAP["TelemetrySnapshot Mutex"]
    DXGI -->|"Priority 2"| TEL_SNAP
    CPUMEM --> TEL_SNAP
    PAWN -.->|"Priority 1 when enabled"| TEL_SNAP
    HWINFO -->|"Default Priority 1 / Fallback"| TEL_SNAP
    WMI -->|"Default Priority 2 / Fallback"| TEL_SNAP
    BIOS -->|"One-shot on boot & Refresh"| TEL_SNAP
    WASAPI -->|"set_audio_peak()"| TEL_SNAP
```

### 3.1 NVIDIA NVML (`src/telemetry/nvml.rs`) & DXGI/ADL2 Fallback (`src/telemetry/gpu_fallback.rs`)

- **NVML (`nvml.dll`, fallback `C:\Program Files\NVIDIA Corporation\NVSMI\nvml.dll`)**:
  - Dynamically resolves `nvmlInit_v2`, `nvmlDeviceGetHandleByIndex_v2(0)`, `nvmlDeviceGetTemperature`, `nvmlDeviceGetUtilizationRates`, `nvmlDeviceGetPowerUsage`, `nvmlDeviceGetEnforcedPowerLimit` (fallback `nvmlDeviceGetPowerManagementLimit`), `nvmlDeviceGetMemoryInfo`.
  - **Per-Fan RPM & Zero-RPM Stop**: Uses `nvmlDeviceGetNumFans` (`<= 8` fans) + `nvmlDeviceGetFanSpeed_v2` (fallback `nvmlDeviceGetFanSpeed`) + `nvmlDeviceGetFanSpeedRPM` with `NvmlFanSpeedInfo { version: NVML_FAN_SPEED_INFO_V1 = (1 << 24) | 12, fan, speed }`. When `duty_pct == Some(0)` and `rpm.is_none()`, normalizes `rpm = Some(0)` so zero-RPM fan stop displays cleanly.
- **DXGI + AMD ADL2 Fallback**:
  - `CreateDXGIFactory1` enumerates up to 16 adapters, skips `DXGI_ADAPTER_FLAG_SOFTWARE`, and selects the adapter with highest `DedicatedVideoMemory` for `name`, `vendor` (`0x10DE` NVIDIA / `0x1002` AMD / `0x8086` Intel), and `vram_total_mb`.
  - On AMD adapters, optionally loads `atiadlxx.dll` (`ADL2_OverdriveN_Temperature_Get` edge temp, `ADL2_OverdriveN_PerformanceStatus_Get` load %, `ADL2_OverdriveN_FanControl_Get` % or RPM).

### 3.2 WASAPI Zero-Buffer Audio Peak (`src/telemetry/audio.rs`)

- Uses `IMMDeviceEnumerator::GetDefaultAudioEndpoint(eRender, eConsole)` -> `Activate::<IAudioMeterInformation>` -> `GetPeakValue()` (`0.0..=1.0`).
- Runs directly on `aura-hid-engine` at 30 FPS **only** when `AudioReactive` is active; applies exponential attack/decay smoothing (`ATTACK_TAU_SECS = 20 ms`, `DECAY_TAU_SECS = 180 ms`), reprobes unplugged endpoints after `REPROBE_COOLDOWN = 2 s`, and drops the COM meter immediately on `reset()`.

### 3.3 HWiNFO64 Shared Memory (`Global\HWiNFO_SENS_SM2`) & WMI Fallback (`src/telemetry/motherboard_fans.rs`)

- **Priority 1 — HWiNFO64 Shared Memory (`< 0.05 ms` per tick)**:
  - Opens read-only mapping via `OpenFileMappingW(FILE_MAP_READ, false, "Global\\HWiNFO_SENS_SM2")` (fallback `"HWiNFO_SENS_SM2"`), maps view via `MapViewOfFile`, verifies region length with `VirtualQuery` (capped at `HWINFO_MAX_MAP_BYTES = 16 MiB`), copies the 44-byte header first, validates bounds with checked arithmetic, snapshots into an owned `Vec<u8>`, unmaps/closes handles via RAII guards, and parses in safe Rust (`parse_hwinfo_sm2_bytes`).

| Structure | Byte Offset | Field | Validation / Semantics |
| :--- | :--- | :--- | :--- |
| **Header (`44` bytes)** | `0..4` | `magic: u32` | Must equal `0x5369_5748` (`"HWiS"` LE) or `0x4857_6953` (BE) |
| **Header** | `20..24`, `24..28`, `28..32` | `sensor_offset`, `sensor_elem_size`, `sensor_count` | Optional parent labels (`elem_size >= 264`, `count <= 1024`; orig `8..136`, user `136..264`) |
| **Header** | `32..36`, `36..40`, `40..44` | `reading_offset`, `reading_elem_size`, `reading_count` | Required: `elem_size ∈ [312, 4096]`, `count <= 4096`, `offset + size*count <= mapped_len` |
| **Reading Element (`>= 312` B)** | `0..4`, `4..8` | `t_reading: u32`, `sensor_idx: u32` | `1 = Temp`, `3 = Fan` (also matches unit `"RPM"` for AIO pumps reported as type `8`) |
| **Reading Element** | `12..140`, `140..268` | `label_orig`, `label_user` | Prefers non-empty `label_user` |
| **Reading Element** | `268..284`, `284..292` | `unit` (16 B), `value: f64` | Auto-converts `°F` -> `°C`; filters GPU fans, keeps `0..=15000 RPM` (max `12` fans, active RPM sorted before `0 RPM`); ranks CPU temp (`Tctl`/`Tdie`/`CPU Package` priority `4` > `CCD`/`Core Avg` `3` > `CPU` `2` > `Core` `1`, range `10..=125 °C`). |

- **Priority 2 — LibreHardwareMonitor / OpenHardwareMonitor WMI Fallback**:
  - Initializes thread COM (`COINIT_MULTITHREADED`) and connects to `root\LibreHardwareMonitor` (fallback `root\OpenHardwareMonitor`) with `CoSetProxyBlanket` (`RPC_C_AUTHN_WINNT`, `RPC_C_IMP_LEVEL_IMPERSONATE`).
  - Queries `SELECT Name, SensorType, Value, Parent FROM Sensor WHERE SensorType='Fan' OR SensorType='Temperature'` via `IWbemObjectAccess` (`WMI_NEXT_TIMEOUT_MS = 2000 ms`, capped at `2048` rows).
  - Rate-limited to `WMI_REPROBE_INTERVAL = 15 s` when absent so idle CPU stays near 0%; bypassed immediately when `force_probe == true` (manual Refresh or entering `Devices` page).

### 3.4 Read-Only ASUS BIOS Q-Fan Curve Reader (`src/telemetry/bios_fan_curves.rs`)

Aura Studio reads ASUS motherboard BIOS Q-Fan header policies and temperature-to-duty curves strictly in **pure user mode** using Win32 COM/WMI (`windows::Win32::System::Wmi`) against the standard Windows `root\wmi` class `ASUSManagement` (`ACPI\PNP0C14\AsusMbSwInterface_0`, exposed by Microsoft's inbox signed `wmiacpi.sys` driver — zero custom Ring-0 drivers, zero ASUS background services, and zero subprocesses):

- **Strict Read-Only Guardrail (Zero Writes)**:
  - Connects to `root\wmi` via `CoInitializeEx(COINIT_MULTITHREADED)` + `IWbemLocator::ConnectServer` + `CoSetProxyBlanket` (`RPC_C_AUTHN_WINNT`, `RPC_C_AUTHN_LEVEL_PKT_PRIVACY`, `RPC_C_IMP_LEVEL_IMPERSONATE`), queries `SELECT InstanceName FROM ASUSManagement`, and calls `IWbemServices::ExecMethod` + `IWbemObjectAccess`.
  - `exec_readonly_method()` enforces `method_name.starts_with("Get")` (with `debug_assert!` and runtime early return) — **`Set*` methods are strictly forbidden and never invoked**.
- **Read-Only WMI Methods (`FanType = 0..=7`)**:

| WMI Method | Input Parameters | Output Properties | Purpose & Behavior |
| :--- | :--- | :--- | :--- |
| `GetFanPolicy` | `FanType: UInt8` (`0..=7`) | `ErrorCode: UInt32`, `Mode: String`, `Profile: String`, `Source: String`, `LowLimit: UInt32` | Reads control mode (`PWM` / `DC` / `AUTO`), Q-Fan profile (`STANDARD` / `SILENT` / `TURBO` / `MANUAL` / `FULL SPEED`), thermal source (`CPU`, `Motherboard`, etc.; `resolve_temp_source()` defaults empty source on `FanType=0` to `"CPU"`), and minimum RPM warning limit (`LowLimit`). |
| `GetManualFanCurvePro` | `FanType: UInt8`, `Mode: String` (`curve_query_mode()`: `"PWM"` when policy mode is empty or `"AUTO"`) | `ErrorCode: UInt32`, `Point1Temp..Point8Temp: UInt8`, `Point1Duty..Point8Duty: UInt8` | Reads up to 8 `(temp_c, duty_pct)` BIOS curve points (verified live on `TUF GAMING B850M-PLUS WIFI7` `CPU_FAN`: `20°C->20%`, `30°C->26%`, `40°C->34%`, `50°C->45%`, `60°C->60%`, `67°C->80%`, `70°C->100%`, `100°C->100%`). |
| `GetManualFanCurve` | `FanType: UInt8`, `Mode: String` | `ErrorCode: UInt32`, `LowTemp`/`LowDuty`, `MidTemp`/`MidDuty`, `HighTemp`/`HighDuty` | Automatic 3-point fallback for older ASUS boards if `GetManualFanCurvePro` returns a non-zero `ErrorCode`. |

- **Header Mapping, Normalization & WMI + SuperIO Curve Merging**:
  - `fan_type_header_name()`: `0 -> CPU_FAN`, `1..=4 -> CHA_FAN1..CHA_FAN4`, `5 -> AIO_PUMP`, `6 -> W_PUMP+`, `7 -> CPU_OPT` (fallback `FAN_<id>`).
  - `normalize_curve_points(raw: &[(u8, u8)]) -> Vec<FanCurvePoint>`: rejects empty slices and all-zero dummy duty tables (common on `STANDARD`-managed chassis headers so pure user-mode UI shows `BiosFanPresetManagedHint` instead of fake `0%` curves), filters valid temperatures `1..=120 °C`, clamps duties `0..=100%`, sorts ascending by temperature, deduplicates identical temperatures by max duty, and collapses redundant intermediate trailing `100%` points while keeping both the first `100%` inflection point and the final endpoint.
  - `merge_bios_and_superio_profiles(wmi, superio)`: combines pure user-mode ASUS WMI profiles with read-only Nuvoton SmartFan IV hardware profiles when PawnIO is connected. Matches headers case-insensitively by `name`: preserves WMI policy metadata (`mode`, `profile`, `temp_source` with SuperIO fallback, `low_limit_rpm`) and keeps WMI curves when non-empty and at least as detailed as SuperIO (e.g., 8-point `CPU_FAN`), while backfilling SuperIO SmartFan IV curves onto headers whose WMI curves are empty (`CHA_FAN1..3` in `STANDARD` mode). Appends SuperIO-only headers missing from WMI (such as `AIO_PUMP`) using non-colliding `header_id >= 100` values, and sorts the merged list in cooling priority order (`AIO_PUMP` -> `W_PUMP+` -> `CPU_FAN` -> `CPU_OPT` -> `CHA_FAN1..` -> `FAN_1..`).
  - `sample_curve_duty(points, temp_c)`: linearly interpolates expected duty % along the curve for the live CPU temperature marker on the Devices Direct2D plot.
- **Zero 1 Hz Polling Cost & Graceful Degradation**:
  - `TelemetryService` populates `TelemetrySnapshot.bios_fan_profiles: Vec<BiosFanProfile>` **once at startup / first active poll** and re-merges **only on explicit `refresh_now()`**, PawnIO enable/disable/reprobe, or when PawnIO transitions into `Connected`. Steady 1 Hz telemetry ticks perform zero BIOS WMI or SmartFan bank reads.
  - Returns `Vec::new()` cleanly (zero panics or error spam) on non-ASUS motherboards, missing `ASUSManagement`, or `WBEM_E_ACCESS_DENIED`.

### 3.5 Optional Opt-In PawnIO Telemetry & Auto-Installer (`src/telemetry/pawnio.rs`, `src/telemetry/pawnio_installer.rs`)

Aura Studio never bundles any `.sys` kernel driver and never downloads, installs, or loads PawnIO unless the user explicitly opts in via **Settings -> PawnIO** (`AppConfig.pawnio_enabled = true`) or clicks **Auto-Install PawnIO**. When enabled, `aura-telemetry` activates `PawnIoReader` to read CPU temperature and Nuvoton SuperIO fan RPM via the official signed **PawnIO** driver (`namazso/PawnIO.Setup`) and signed bytecode modules (`namazso/PawnIO.Modules`):

- **Strict Off-by-Default Invariant**:
  - `PawnIoReader::disabled()` is completely inert while `enabled == false`: zero downloads, zero UAC prompts, zero `LoadLibraryW("PawnIOLib.dll")`, zero `\\.\PawnIO` open calls, and zero Win32 ISA/PCI mutex opens.
  - Presence checks (`is_driver_installed()`, `has_required_modules()`, `needs_auto_install()`) use pure filesystem `is_file()` checks over `pawnio::find_dll_path()` / `pawnio::find_module_path()` and `C:\Program Files\PawnIO\uninstall.exe` — never loading any DLL.
  - Toggling `pawnio_enabled` back to `false` immediately drops all loaded modules, calls `pawnio_close` + `FreeLibrary`, and resets `TelemetrySnapshot.pawnio_state = PawnIoState::Disabled`.
  - When enabled and the driver or modules are absent, re-probing is throttled to `PAWNIO_REPROBE_INTERVAL = 15 s`, bypassed immediately by toggle, manual Refresh, or `TelemetryService::reset_pawnio_probe()` -> `PawnIoReader::force_reprobe()` upon auto-install completion.

- **Zero-Friction Auto-Installer & 1-Click Uninstaller (`src/telemetry/pawnio_installer.rs`)**:
  - Uses zero extra crates — strictly `std`, `serde_json`, already-enabled `windows` features (`Win32_UI_Shell`, `Win32_System_Threading`, `Win32_System_Registry`), and inbox Windows tools (`curl.exe`, `tar.exe`, `powershell.exe`) spawned with `CREATE_NO_WINDOW` (`0x0800_0000`).
  - **Official Release Sources**:
    - `PAWNIO_SETUP_URL`: `https://github.com/namazso/PawnIO.Setup/releases/latest/download/PawnIO_setup.exe`
    - `PAWNIO_MODULES_API_URL`: `https://api.github.com/repos/namazso/PawnIO.Modules/releases/latest` (parses first HTTPS `.zip` asset via `extract_zip_url_from_release_json()`)
    - `PAWNIO_MODULES_FALLBACK_URL`: `https://github.com/namazso/PawnIO.Modules/releases/download/0.2.12/release_0_2_12.zip`
  - **Live Progress State Machine (`PawnIoInstallStage` & `DownloadProgress`)**:
    - `DownloadProgress { percent: Option<u8>, downloaded_bytes: u64, total_bytes: Option<u64>, speed_bps: Option<u64> }` (+ `effective_percent()` fallback from `downloaded_bytes / total_bytes`).
    - `PawnIoInstallStage`: `Idle`, `DownloadingDriver(DownloadProgress)`, `InstallingDriver`, `DownloadingModules(DownloadProgress)`, `Uninstalling`, `Failed(String)`.
    - Helper methods: `is_busy()` (`true` for the four active stages), `download_progress() -> Option<&DownloadProgress>`, `format_bytes_short(bytes)`, and `format_progress_suffix() -> Option<String>` (producing concise `tabular_nums()` readouts like `"48% · 1.6 / 3.3 MB · 1.8 MB/s"`, `"48% · 1.6 / 3.3 MB"`, or `"420 KB"`). Structured errors use `PawnIoSetupError::{Cancelled, Message(String)}`.
  - **Streaming Proxy-Resilient HTTPS Download (`download_file()`)**:
    - Spawns hidden `System32\curl.exe -fL --progress-meter --retry 2 --connect-timeout 10 --max-time 90 -o <dest> <url>` (`CREATE_NO_WINDOW`, `stdout(Stdio::null())`, `stderr(Stdio::piped())`; omits `-s` so curl emits live progress).
    - Emits an initial `DownloadProgress::default()` immediately, reads stderr incrementally splitting on `\r` and `\n`, parses both classic 12-column and curl 8.x 9..=12-token progress lines (`parse_curl_progress_line()` + `parse_curl_size()` using 1024-based `k`/`K`, `M`, `G`, `T` units), throttles emissions to `PROGRESS_THROTTLE = 100 ms` or whenever `percent` changes, and emits `percent: Some(100)` once `curl.exe` exits 0.
    - Environment proxies (`HTTPS_PROXY`, `HTTP_PROXY`, `ALL_PROXY`) are honored natively; if direct download fails with no env proxy set, `read_windows_registry_proxy()` reads `HKCU\Software\Microsoft\Windows\CurrentVersion\Internet Settings\ProxyServer` (even when `ProxyEnable == 0`, supporting local proxy clients), normalizes plain or multi-protocol strings (`http=...;https=...`, `socks=...`) via `parse_proxy_server_reg()`, resets progress to default, and retries with `--proxy`.
    - Metadata fetches (`fetch_text()` for `PAWNIO_MODULES_API_URL`) use silent `curl.exe -fsSL --retry 2 --connect-timeout 10 --max-time 60` with the same registry proxy fallback.
  - **Pre-Execution Binary & Authenticode Verification (`verify_downloaded_installer()`)**:
    1. Rejects files outside `100 KiB < size < 20 MiB` (`MIN_INSTALLER_BYTES`..`MAX_INSTALLER_BYTES`).
    2. Verifies Windows PE magic `b"MZ"` via `validate_pe_header()`.
    3. Runs hidden `System32\WindowsPowerShell\v1.0\powershell.exe` (`CREATE_NO_WINDOW`, passing the path via env var `AURA_PAWNIO_VERIFY_PATH`) to require `(Get-AuthenticodeSignature -LiteralPath $env:AURA_PAWNIO_VERIFY_PATH).Status -eq 'Valid'`. Setup is aborted if any check fails.
  - **Elevated UAC Execution & RAII Cleanup (`run_elevated_and_wait()`)**:
    - Launches via Win32 `ShellExecuteExW` (`SEE_MASK_NOCLOSEPROCESS`, `lpVerb = "runas"`, `lpParameters = "-install"`, `SW_SHOWNORMAL`), waits up to 5 minutes (`ELEVATED_WAIT_TIMEOUT_MS`) with `WaitForSingleObject`, inspects `GetExitCodeProcess`, maps `ERROR_CANCELLED` (`1223`) cleanly to `PawnIoSetupError::Cancelled`, closes the handle via `OwnedProcessHandle`, and removes `%TEMP%\AuraStudio\pawnio-install\` unconditionally via `TempDirGuard`.
  - **Signed Module Deployment (`ensure_signed_modules()`)**:
    - Downloads the modules ZIP, extracts it with hidden `System32\tar.exe -xf`, validates each binary's size (`65 B..=2 MiB`), and copies `AMDFamily17.bin`, `IntelMSR.bin`, and `LpcIO.bin` into `%APPDATA%\AuraStudio\pawnio\modules\`.
  - **1-Click Uninstall (`uninstall_pawnio()`)**:
    - Caller (`store::uninstall_pawnio_async()`) first disables `pawnio_enabled` and calls `TelemetryService::disable_pawnio_and_wait_unload(Duration::from_secs(2))` so `PawnIoReader` closes handles and unloads `PawnIOLib.dll` before uninstallation (preventing file-in-use locks).
    - Invokes `C:\Program Files\PawnIO\uninstall.exe` (or `PawnIO_setup.exe -uninstall`, also checking the directory containing `PawnIOLib.dll`) elevated via `run_elevated_and_wait()`.

- **Live Connection Status (`PawnIoState`)**:
  - `Disabled` (default)
  - `DriverNotInstalled` (`PawnIOLib.dll` not found or driver service inactive)
  - `ModulesMissing` (driver opened, but none of the signed `.bin` modules found on disk)
  - `Connected { version: String }` (packed version `(major << 16) | (minor << 8) | patch`)
  - `Error(String)` (e.g., `HRESULT_ERROR_ACCESS_DENIED` `0x8007_0005` when elevation is required)

- **Verified `PawnIOLib.dll` C ABI (`STDAPICALLTYPE` / `extern "system"`)**:
  - `HRESULT pawnio_version(PULONG version)`
  - `HRESULT pawnio_open(PHANDLE handle)`
  - `HRESULT pawnio_load(HANDLE handle, const UCHAR *blob, SIZE_T size)`
  - `HRESULT pawnio_execute(HANDLE handle, PCSTR name, const ULONG64 *in_buf, SIZE_T in_size, PULONG64 out_buf, SIZE_T out_size, PSIZE_T return_size)`
  - `HRESULT pawnio_close(HANDLE handle)`

- **Ordered Search Paths (`dll_search_paths()` & `module_search_dirs()`)**:
  - `PawnIOLib.dll`:
    1. `C:\Program Files\PawnIO\PawnIOLib.dll`
    2. `%LOCALAPPDATA%\PawnIO\PawnIOLib.dll`
    3. `%APPDATA%\AuraStudio\pawnio\PawnIOLib.dll`
    4. `<exe_dir>\PawnIOLib.dll`
  - Signed `.bin` modules (`MAX_MODULE_BYTES = 2 MiB`):
    1. `%APPDATA%\AuraStudio\pawnio\modules\`
    2. `<exe_dir>\pawnio\`
    3. `C:\Program Files\PawnIO\modules\`
    4. `%LOCALAPPDATA%\PawnIO\modules\`

- **Supported Official Signed Modules (`namazso/PawnIO.Modules`)**:

| Module File | Ioctls Used | Hardware Targets & Decoding |
| :--- | :--- | :--- |
| `AMDFamily17.bin` | `ioctl_read_smn` | AMD Zen Family 17h–1Ah SMN `THM_TCON_CUR_TMP` (`0x0005_9800`), checking bit 19 (`0x0008_0000`) and bits 17:16 (`0x0003_0000`) for the `-49 °C` Tctl offset. |
| `IntelMSR.bin` | `ioctl_read_msr` | Intel `IA32_PACKAGE_THERM_STATUS` (`0x01B1`), `IA32_THERM_STATUS` (`0x019C`), and `MSR_TEMPERATURE_TARGET` (`0x01A2`). |
| `LpcIO.bin` | `ioctl_select_slot`, `ioctl_find_bars`, `ioctl_pio_inb`/`outb`, `ioctl_superio_inb`/`inw`/`outb` | Nuvoton SuperIO on `0x2E`/`0x4E`: `NCT6779D` / `NCT6791D..NCT6799D` / `NCT6701D` (Bank 4 13-bit fan counters `0x4B0..0x4BA, 0x4CC`, live PWM duty registers `0x001..0xB09`, and read-only SmartFan IV banks `0x01..0x0B`) and `NCT6683D..NCT6687D` eSIO (16-bit RPM `0x140..0x14E` for `CPU_FAN`, `AIO_PUMP`, `CHA_FAN1..6`). |

- **SMBIOS Baseboard-Aware Nuvoton 7-Channel Header Mapping, PWM Duty & Idle Headers**:
  - Reads SMBIOS `BaseBoardManufacturer` and `BaseBoardProduct` directly from `HKLM\HARDWARE\DESCRIPTION\System\BIOS` via read-only `RegGetValueW` (zero driver, zero subprocess).
  - `nuvoton_fan_labels(manufacturer, product, fan_count)` maps banked 7-channel ASUS boards (`NCT6796DR`, `NCT6797D`, `NCT6798D`, `NCT6799D`, `NCT6701D`) accurately to `CHA_FAN1` (`0x4B0`), `CPU_FAN` (`0x4B2`), `CHA_FAN2` (`0x4B4`), `CHA_FAN3` (`0x4B6`), `CPU_OPT` (`0x4B8`), `W_PUMP+` (`0x4BA`), and **`AIO_PUMP` (`0x4CC`)** (swapping channels 5/6 on `B850M-PLUS II` boards; using 6-channel ASUS mapping on older 5/6-channel boards and generic `FAN_1..FAN_7` on non-ASUS boards).
  - **Live PWM Output Duty % (`MotherboardFanTelemetry.duty_pct`)**: Reads 8-bit PWM duty registers (`0x001, 0x003, 0x011, 0x013, 0x015, 0xA09, 0xB09` on modern 7-channel chips; `0x001, 0x003, 0x011, 0x013, 0x015, 0x017, 0x029` on pre-NCT6797 chips) and converts `0..=255` to `0..=100%` via `decode_nuvoton_pwm_duty_pct()`.
  - **Idle BIOS-Configured Headers (`TelemetrySnapshot.idle_fan_headers`)**: Inspects each banked channel's SmartFan control mode register `(bank << 8) | 0x02` on probe via `is_nuvoton_header_configured()`. Real BIOS-configured headers currently at `0 RPM` (such as `CPU_FAN`, `CPU_OPT`, `CHA_FAN3`) are emitted in `idle_fan_headers` without cluttering active fan cards, while unpopulated manual phantom channels (such as `W_PUMP+` on mATX boards) stay hidden.
  - **Read-Only Nuvoton SmartFan IV 10-Point Curve Decoding (`PawnIoReader::read_bios_curves()`)**: Strictly read-only (only selects bank `0x4E` and reads registers; never writes fan control registers). Scans `NCT679X_SMARTFAN_BANKS = [0x01, 0x02, 0x03, 0x08, 0x09, 0x0A, 0x0B]` reading temp source (`0x00`), mode (`0x02`), current PWM (`0x09`), base 4-point curve pairs `T1..T4` (`0x21..=0x24`) & `P1..P4` (`0x27..=0x2A`), extended control register `0x38` (bit 1 = `0x02` enables extended 10-point mode on modern 7-channel chips such as `NCT6799D` / `NCT6701D`), extended 6-point pairs `T5..T10` (`0x70..=0x75`) & `P5..P10` (`0x76..=0x7B`), and optional critical ramp (`0x35..=0x37`, excluding `125 °C` sentinels). SmartFan IV channels (`mode & 0x70 == 0x40`) emit full normalized `SMARTFAN` profiles (e.g., 8-point `20..100 °C` curves on `CPU_FAN`/`CHA_FAN1..3` and 6-point `40..100 °C` on `AIO_PUMP`) with `header_id = 100 + idx`; Manual channels (`0x00`) emit `MANUAL <pct>%` only when `rpm > 0`. In `devices_page.rs`, `draw_bios_fan_curve()` extends area fill and polyline horizontally across the full `20 °C..100 °C` range while keeping nodes and point chips strictly on real BIOS control points.

- **Bus Arbitration & Fallback Merge**:
  - Acquires standard Windows cross-process named mutexes (`Global\Access_PCI` and `Global\Access_ISABUS.HTP.Method`) during active SMN/LPC reads to avoid colliding with HWiNFO64 or LibreHardwareMonitor.
  - When `pawnio_enabled == true`, `TelemetryService` polls `PawnIoReader` first. If PawnIO returns both non-empty fans and `cpu_temp_c`, it reports `fan_sensor_source = Some("PawnIO")` directly. If either fans or CPU temp is missing, it polls pure user-mode `MotherboardFanReader` and merges missing fields (preserving `duty_pct` and `idle_headers`) via `motherboard_fans::merge_pawnio_and_usermode()`.

---

## 4. Anti-Cheat Safety Architecture (Pure User-Mode Default + Optional PawnIO)

Traditional motherboard RGB suites and hardware monitors bundle legacy **Ring-0 kernel drivers** (`WinRing0x64.sys`, `AsIO3.sys`, unsigned vendor SMBus/EC `.sys` drivers) that expose unrestricted physical memory, MSR, or I/O port access (a classic BYOVD attack vector). Modern kernel anti-cheat systems — **Tencent ACE (`SGuard64`)**, **Riot Vanguard**, **FACEIT Anti-Cheat**, **Easy Anti-Cheat (EAC)**, and **BattlEye** — block, kick, force-unload, or BSOD when those drivers are loaded.

Aura Studio ships **zero kernel drivers** and runs **100% pure user-mode by default** (`pawnio_enabled = false`):

| Function | Aura Studio Path | Kernel Driver Shipped? | Admin Rights Needed? | Anti-Cheat Impact |
| :--- | :--- | :--- | :--- | :--- |
| Motherboard ARGB | Windows inbox `HidUsb.sys` (`CreateFileW` / `hid.dll`) | **None** | No | Zero conflict |
| NVIDIA GPU RGB | Signed NVIDIA driver user-mode `nvapi64.dll` I2C API | **None** | No | Zero conflict |
| GPU Telemetry | Official `nvml.dll`, Windows DXGI, optional `atiadlxx.dll` | **None** | No | Zero conflict |
| CPU & RAM | Win32 Registry, `GetSystemTimes`, `GlobalMemoryStatusEx` | **None** | No | Zero conflict |
| Audio Reactivity | Windows inbox WASAPI `IAudioMeterInformation` | **None** | No | Zero conflict |
| MB Fans & CPU Temp (Default) | Read-only `OpenFileMappingW` (`HWiNFO64 SM2`) / WMI | **None** | No | Zero conflict |
| ASUS BIOS Q-Fan Curves (Default) | Read-only COM/WMI `root\wmi\ASUSManagement` via Windows inbox `wmiacpi.sys` (`Get*` methods only; startup + manual refresh) | **None** | No | Zero conflict |
| MB Fans & CPU Temp (Opt-In PawnIO) | Official signed `PawnIOLib.dll` + signed `.bin` modules (`pawnio_enabled = true`; auto-downloaded with live progress & Authenticode-verified on demand) | **None bundled** (on-demand UAC install; 1-click uninstall) | UAC for install/uninstall; reads may need admin | **OFF by default** (zero download, zero DLL load, zero contact when off). Signed restricted-module driver (not `WinRing0`), but still kernel-mode; keep **OFF** (or uninstall) for strict anti-cheat games. |
| ASUS Conflict Guard | Windows inbox `sc.exe query` (`CREATE_NO_WINDOW`) | **None** | Only to stop service | Zero conflict |

---

## 5. Developer Guide: Adding a New `RgbController` Backend

All physical and virtual lighting backends implement `pub trait RgbController: Send` in `src/hal/mod.rs`:

```rust
pub trait RgbController: Send {
    fn topology(&self) -> &DeviceTopology;
    fn is_connected(&self) -> bool;
    fn set_zone_frame(&mut self, zone_idx: usize, leds: &[[u8; 3]]) -> Result<(), String>;
    fn commit_frame(&mut self) -> Result<(), String> {
        Ok(())
    }
    fn pending_retry_after(&self) -> Option<std::time::Duration> {
        None
    }
    fn set_all_off(&mut self) -> Result<(), String>;
}
```

### Step-by-Step Implementation Checklist

1. **Create `src/hal/<vendor_bus>.rs`**:
   - Use **pure user-mode Win32 / inbox HID / official vendor user-mode DLL APIs only** (never add kernel drivers or arbitrary I/O port crates).
   - Gate discovery with **strict hardware identity** (USB `VID:PID` + `UsagePage:Usage` + report length, or PCI `Vendor:Device:SubVendor:SubDevice`) **plus a read-only firmware/MCU register fingerprint** before writing a single byte.
   - Stream strictly to **volatile RAM / Direct Mode** — never write persistent EEPROM/flash save opcodes on frame updates.
2. **Design Stable `DeviceTopology` & `ZoneDescriptor` IDs**:
   - Provide a deterministic `controller_id` (e.g. `"<vendor>-<bus>-<idx>"`) and stable per-zone `id`s (prefix GPU zones with `"gpu-"` and set `ZoneKind::Gpu` + `ZoneCapability::FixedMultiLed { led_count: 1, rgb_12v_headers: 0 }`).
   - Populate `DeviceDiagnostics` (`vid`, `pid`, `firmware`, `protocol`, `device_path`, `channel_summary`) for `Settings -> Hardware Diagnostics`.
3. **Isolate Slow or Contended Buses**:
   - Fast USB HID overlapped writes (`< 2 ms`) can execute directly in `set_zone_frame()`.
   - Slow buses (I2C, SMBus, serial) MUST use a dedicated named worker thread (like `aura-nvapi-i2c-<N>`) backed by a 1-slot latest-wins `Mutex` + `Condvar` mailbox and clean `Drop` shutdown join so `aura-hid-engine` stays locked at 30 FPS.
   - Implement `pending_retry_after()` if your driver defers rate-limited writes so `AuraEngine` schedules a bounded wake even in Static mode.
4. **Wire into `src/hal/mod.rs`**:
   - Add `pub mod <vendor_bus>;`, re-export your controller struct, and invoke its probe function inside `discover_all_controllers(prefer_demo: bool)`.
5. **Verify Config Reconciliation & Frame Handling**:
   - Confirm `AppConfig::reconcile_with_topologies()` preserves user settings for your new zone IDs and `build_physical_hw_frame()` applies Gamma 2.2 and `HARDWARE_PAD_MAX` padding appropriately (`Addressable` vs `FixedMultiLed`).
6. **Add Hardware-Free Unit Tests & Update Docs**:
   - Add unit tests for packet encoding, C ABI struct `size_of`/`align_of`/`offset_of`, PCI/HID candidate gates, and read-only fingerprint validators (mark any live hardware test `#[ignore]`).
   - Run `cargo check --all-targets` and `cargo test --lib` (0 warnings, 100% pass), then document the new protocol in this file and in `README.md`.
