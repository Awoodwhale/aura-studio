<div align="center">

**[English](README.md)** · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md)

<br />

<img src="assets/logo.png" alt="Aura Studio Logo" width="112" />

<h1>Aura Studio</h1>

<p>
  <strong>Lightweight native Windows ARGB lighting console with pure user-mode defaults</strong><br />
  Built in Rust + Direct2D. No Electron, no bundled kernel driver, no fighting with game anti-cheat.
</p>

<p>
  <a href="https://github.com/Awoodwhale/aura-studio/releases/latest"><img src="https://img.shields.io/github/v/release/Awoodwhale/aura-studio?style=flat-square&color=06B6D4&label=Release" alt="Release" /></a>
  <img src="https://img.shields.io/badge/Rust-2024_Edition-EA580C?style=flat-square&logo=rust&logoColor=white" alt="Rust 2024" />
  <img src="https://img.shields.io/badge/Windows-10_%2F_11_x64-0078D4?style=flat-square&logo=windows&logoColor=white" alt="Windows 10/11" />
  <img src="https://img.shields.io/badge/UI-Direct2D_Native-06B6D4?style=flat-square" alt="Direct2D Native" />
  <img src="https://img.shields.io/badge/Default-Pure_User--Mode-10B981?style=flat-square" alt="Pure User-Mode Default" />
  <img src="https://img.shields.io/badge/Anti--Cheat-Safe_by_Default-22C55E?style=flat-square" alt="Anti-Cheat Safe by Default" />
  <img src="https://img.shields.io/badge/Presets-128_Built--in-8B5CF6?style=flat-square" alt="128 Built-in Presets" />
  <img src="https://img.shields.io/badge/UI_Languages-4-EC4899?style=flat-square" alt="4 Languages" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MITNC--1.0-6366F1?style=flat-square" alt="MITNC-1.0 License" /></a>
</p>

<p>
  <a href="#why">Why Aura Studio</a> ·
  <a href="#screenshots">Screenshots</a> ·
  <a href="#features">Features</a> ·
  <a href="#hardware">Hardware &amp; Sensors</a> ·
  <a href="#quickstart">Install &amp; Setup</a> ·
  <a href="#faq">FAQ</a> ·
  <a href="#dev">Architecture &amp; Docs</a>
</p>

<br />

<img src="docs/assets/hero-banner.jpg" alt="Aura Studio — Six ARGB fans and RTX GPU synced to Vaporwave Sunset" width="100%" />

<sub><em>Six ARGB case fans and an RTX GPU running the Vaporwave Sunset effect in sync.</em></sub>

<br /><br />

<img src="docs/screenshots/studio-dark.png" alt="Aura Studio Dark Mode — Lighting Studio" width="100%" />

<sub><em>Native Direct2D interface in Dark mode — interactive 360° 3D orbit chassis preview and 14 lighting modes.</em></sub>

</div>

---

<a id="why"></a>
## Why Aura Studio?

Most vendor RGB suites expect you to install hundreds of megabytes of software, leave 7–10 background services running, load Ring-0 kernel drivers that trigger game anti-cheat, and still fail to keep motherboard fans and the GPU breathing on the same beat.

**Aura Studio** replaces that with a single native **Rust + Direct2D** executable. No Electron or WebView2 runtime, no bundled `.sys` kernel driver, and near-zero background overhead when parked in the system tray.

| Area | Typical Vendor RGB Suites | Aura Studio |
| :--- | :--- | :--- |
| **Footprint & background load** | Hundreds of MB to several GB; 7–10 persistent services, telemetry, and scheduled tasks | **Single standalone executable**; pauses UI & telemetry timers while hidden in the tray |
| **Kernel drivers & anti-cheat** | Commonly ship `WinRing0` / `AsIO3` Ring-0 drivers that conflict with anti-cheat or cause BSODs | **Pure user-mode by default** (`pawnio_enabled = false`), zero Ring-0 driver loaded; safe for ACE, Vanguard, FACEIT, EAC, and BattlEye |
| **UI runtime** | Heavy WebView / Electron wrapper; slow cold start and sluggish color pickers | **Native Rust + Direct2D**; instant open, stops canvas redraws when collapsed or off-tab |
| **Multi-device timing** | Motherboard headers and GPU drift out of phase during breathing/pulse effects | **Shared 30 FPS clock**; all 128 built-in presets lock phase between case fans and GPU |
| **Editing workflow** | Blind guessing over "Channel 1 / Channel 2", hard to undo bad tweaks | **360° 3D orbit chassis preview**, **Preview-Only Sandbox**, and **1-click Reset Default** |
| **Mixed hardware** | Separate motherboard and GPU apps fighting over control | **ASUS Aura USB motherboards + supported NVIDIA RTX GPUs** in one console, plus built-in Demo Mode |

---

<a id="screenshots"></a>
## Screenshots

### Light & Dark Themes (Lighting Studio)

Supports **Dark**, **Light**, and **Follow System** themes with a centered Windows 11 frameless window (`40pt` titlebar) and a collapsible `64px` icon rail. The pure-Rust 3D orbit chassis automatically switches between an **Obsidian Black** build in Dark Mode and a **Snow-White panoramic** build in Light Mode.

<table>
  <tr>
    <td align="center" width="50%">
      <img src="docs/screenshots/studio-dark.png" alt="Aura Studio Dark Mode — Lighting Studio" width="100%" /><br />
      <sub><strong>Dark Mode</strong> · Low-glare workspace with Obsidian 3D orbit chassis and 14 effect modes</sub>
    </td>
    <td align="center" width="50%">
      <img src="docs/screenshots/studio-light.png" alt="Aura Studio Light Mode — Lighting Studio" width="100%" /><br />
      <sub><strong>Light Mode</strong> · High-contrast daylight palette with Snow-White panoramic 3D build</sub>
    </td>
  </tr>
</table>

### Preset Gallery (128 Built-in Themes & Tuning Guide)

Includes **128 built-in presets** across 7 categories (**78 whole-rig / fan / dual-zone** + **50 GPU-exclusive RTX** themes) plus a built-in **Lighting Guide** with 8 tested recipes and 5 tuning tips. Every pulsing preset locks phase across fans and GPU, and custom presets support **inline renaming**.

<div align="center">
  <img src="docs/screenshots/presets.png" alt="Aura Studio Preset Gallery" width="100%" /><br />
  <sub><strong>Presets Page</strong> · Live palette swatches, category filters, GPU-only apply, and custom preset save &amp; inline rename</sub>
</div>

### Devices, AIO Pump & Read-Only BIOS Fan Curves

<table>
  <tr>
    <td align="center" width="50%">
      <img src="docs/screenshots/devices.png" alt="Aura Studio Devices and Live Cooling Telemetry" width="100%" /><br />
      <sub><strong>Devices &amp; Live Cooling</strong> · Non-admin RTX GPU telemetry, live <code>AIO_PUMP</code> &amp; chassis fan RPM/PWM %, and detected idle headers</sub>
    </td>
    <td align="center" width="50%">
      <img src="docs/screenshots/devices-curves.png" alt="Aura Studio Read-Only BIOS Q-Fan Curves" width="100%" /><br />
      <sub><strong>Read-Only BIOS Fan Curves</strong> · Full 10-point Nuvoton SmartFan IV &amp; ASUS BIOS Q-Fan <code>20°C–100°C</code> plots with live CPU temperature crosshair</sub>
    </td>
  </tr>
</table>

### Typography, Settings & Dedicated About Page

<table>
  <tr>
    <td align="center" width="50%">
      <img src="docs/screenshots/settings.png" alt="Aura Studio Typography and Settings" width="100%" /><br />
      <sub><strong>General &amp; Typography</strong> · Theme, 4 languages, customizable global hotkey recorder, 5 curated font presets, <code>80%–135%</code> scale slider, and custom font import</sub>
    </td>
    <td align="center" width="50%">
      <img src="docs/screenshots/settings-about.png" alt="Aura Studio Dedicated About Page" width="100%" /><br />
      <sub><strong>Dedicated About Page</strong> · Standalone 5th sidebar page with version &amp; telemetry status pills, quick GitHub / Releases / Issues links, 6 capability cards, and hardware compatibility matrix</sub>
    </td>
  </tr>
</table>

---

<a id="features"></a>
## Features

- **Interactive 360° 3D Orbit Chassis Preview**
  - Pure-Rust perspective 3D engine rendered natively on Direct2D: drag to orbit a full **360° yaw** and tilt **pitch** freely, toggle the floating **Auto-Orbit** turntable or **Reset View** in the corner HUD, and watch the chassis shift automatically between an **Obsidian build** (Dark Mode) and a **Snow-White panoramic build** (Light Mode).
  - Click any fan bank, AIO pump, LED strip, or GPU directly from any angle to edit that zone instead of guessing header numbers.
  - Toggle **Edit Layout** to drag components to match your physical case, switch fan mounts (top radiator, side/bottom/front intake, rear exhaust), and switch between horizontal and vertical GPU mounts.
  - Drag chassis edges to resize proportions freely, or pick one of three quick ratios (**Compact**, **Mid Tower**, **Wide Showcase**). Canvas redraws stop automatically when collapsed, off the Studio page, or set to Static/Off.

- **14 Lighting Effects & 128 Synced Presets**
  - **14 modes**:
    - *Base*: Static, Breathing, Color Cycle, Off
    - *Ambient*: Aurora Silk, Gradient Wave, Plasma Flow, Starlight
    - *Dynamic*: Rainbow Wave, Neon Pulse, Comet, Cyber Ember
    - *Reactive*: **Temperature Sync** (tracks GPU temp or CPU load), **Audio Reactive** (tracks system output peaks via Windows WASAPI)
  - **128 built-in presets**: **78 whole-rig, fan, and dual-zone** presets plus **50 GPU-exclusive RTX** presets (which update only the GPU by default, with a one-click option to sync the whole rig). Custom presets can be saved, **renamed inline**, or deleted directly in the gallery.

- **Color Studio, Preview Sandbox & 1-Click Reset**
  - 3-stop palette editing (Primary / Secondary / Accent), 2D HSB picker, hue bar, Hex input, 12 swatches, and a live waveform strip.
  - **Gamma 2.2 correction** is enabled by default for physical LEDs only (keeping on-screen previews accurate while preventing washed-out colors at low brightness).
  - Turn on **Preview-Only Sandbox** to experiment in the 3D preview without writing to hardware; click **Apply to Hardware** when ready or **Discard** to revert.
  - Click **Reset Default** anytime to restore the current preset's original colors and timing.

- **Pure User-Mode by Default, BIOS Q-Fan Readout & 1-Click Optional PawnIO**
  - By default (`pawnio_enabled = false`), Aura Studio uses only Windows inbox `HidUsb.sys`, NVIDIA `nvapi64.dll` / `nvml.dll`, DXGI / AMD ADL2, WASAPI, read-only HWiNFO64 Shared Memory / LHM WMI, and read-only ASUS BIOS Q-Fan WMI (`root\wmi\ASUSManagement` via inbox `wmiacpi.sys`). **Zero Ring-0 kernel driver is installed or loaded**, keeping it safe with Tencent ACE, Riot Vanguard, FACEIT, EAC, and BattlEye.
  - On supported ASUS motherboards, **Devices** displays **read-only BIOS Q-Fan curves** without admin rights (per-header PWM/DC/AUTO mode, profile, temp source, min RPM limit, and a `20°C–100°C` Direct2D temperature-to-duty plot — zero writes to BIOS, queried only at startup and on refresh). When PawnIO is enabled, it merges full **10-point Nuvoton `NCT6701D` SmartFan IV** hardware curves, maps ASUS `AIO_PUMP` headers accurately with live PWM duty %, and groups configured `0 RPM` headers into a compact idle strip.
  - Want direct CPU temperature and motherboard/case fan RPM without running HWiNFO64? Flip the **PawnIO** switch ON in **Settings** (or click **Auto-Install PawnIO**): Aura Studio automatically downloads the official signed `PawnIO_setup.exe` and `.bin` modules (`AMDFamily17.bin`, `IntelMSR.bin`, `LpcIO.bin`) with a **real-time download progress bar** (percentage, MB progress, and speed), verifies the Authenticode signature, and installs via a standard Windows UAC prompt. Settings also includes a 1-click **Uninstall Driver** button to remove PawnIO cleanly anytime.

- **Native Desktop Convenience, Custom Hotkey & Typography**
  - **Dark / Light / System** themes, **4 UI languages** (English, Simplified Chinese, Traditional Chinese, Japanese; auto-detects Windows locale), centered primary-display startup window, and a **dedicated About sidebar page** (5th navigation tab) with capability summary, hardware matrix, and quick GitHub / Releases / Issues links.
  - Default **Segoe UI Variable + Noto Sans SC** typography with crisp Medium-weight CJK rendering, **5 built-in font presets**, a **continuous `80%–135%` global font scale slider** alongside 4 quick presets (`92%` / `100%` / `108%` / `115%`), a searchable Windows system font picker, and local `.ttf` / `.otf` font import.
  - **Customizable global lighting hotkey** (default **`Ctrl + Alt + L`**): record any modifier combo or `F1–F24` key in **Settings → General** with live OS re-binding, conflict detection, and dynamic sync in the tray menu and About page.
  - Native Win32 system tray with quick preset switching, optional `--minimized` autostart, automatic recovery after sleep/wake or USB reconnect, and taskbar restart resilience.

---

<a id="hardware"></a>
## Supported Hardware & Sensors

| Category | Supported Hardware / Sources | Backend & Access Mode |
| :--- | :--- | :--- |
| **Motherboard ARGB** | **ASUS Aura USB HID controllers**<br>Verified on `TUF GAMING B850M-PLUS WIFI7` (`0B05:1BED`). Supports Gen1–Gen5 (`0x18F3`, `0x1939`, `0x19AF`, `0x1AA6`, `0x1BED`, `0x1B29`), legacy controllers (`0x1867`, `0x1872`, `0x18A3`, `0x18A5`, `0x1889`), and heuristic discovery for newer Aura boards. | Pure user-mode Win32 HID (`HidUsb.sys`). No ASUS `LightingService` or Armoury Crate required. |
| **GPU RGB** | **NVIDIA RTX GPUs** using Gainward / GALAX / Palit `0x51` and Palit / Gainward `0x49` I2C protocols (verified on Gainward RTX 5070 Ti `10B0:205C`). | Pure user-mode dynamic `nvapi64.dll` at 100 kHz I2C. Requires both PCI ID and read-only MCU register fingerprint match before writing; writes live RAM only (never flashes EEPROM). |
| **GPU Telemetry** | **NVIDIA** (temp, load, power, VRAM, per-fan RPM & zero-RPM detection)<br>**AMD Radeon / Intel** (basic info via DXGI; AMD edge temp, load, and fan RPM via ADL2) | Pure user-mode `nvml.dll` (no admin needed), falling back to Windows DXGI + dynamic `atiadlxx.dll`. |
| **CPU Temp & Case / Cooler Fans** | Motherboard CPU, AIO pump, and chassis fan headers + CPU package temp | **Default (pure user-mode)**: **HWiNFO64 Shared Memory** (`< 0.05 ms`, anti-cheat safe) or **LibreHardwareMonitor / OpenHardwareMonitor WMI**.<br>**Optional opt-in (`Settings → PawnIO`)**: Toggle ON to automatically download (with a real-time progress bar), Authenticode-verify, and install the official signed **PawnIO** driver (`PawnIO_setup.exe`) and signed `.bin` modules (`AMDFamily17.bin`, `IntelMSR.bin`, `LpcIO.bin`) for direct reads without HWiNFO64, with 1-click **Uninstall Driver** in Settings. |
| **BIOS Q-Fan Curves (Read-Only)** | Supported ASUS motherboards (`CPU_FAN`, `CHA_FAN1–4`, `AIO_PUMP`, `W_PUMP+`, etc.) | Pure user-mode read-only WMI (`root\wmi\ASUSManagement` via inbox `wmiacpi.sys`, no admin required, zero writes), merged with full 10-point Nuvoton `NCT6701D` SuperIO SmartFan IV hardware curves and live PWM duty % when PawnIO is enabled. |
| **No Hardware / Offline Tryout** | Any 64-bit Windows 10 / 11 PC | Built-in **Virtual Demo Mode** (3 motherboard ARGB zones + 1 virtual RTX 5070 Ti), enabled automatically if no supported controller is found or manually in Settings. |

---

<a id="quickstart"></a>
## Install & Setup

### Option A: Download Prebuilt Release (Recommended)

No Rust toolchain needed. Grab the latest build from [**GitHub Releases**](https://github.com/Awoodwhale/aura-studio/releases/latest):

- **Portable single EXE (`aura-studio-v1.2.0-windows-x64.exe`)**: Double-click and run.
- **Full ZIP package (`aura-studio-v1.2.0-windows-x64.zip`)**: Includes `aura-studio.exe`, documentation, installer script, and ASUS service switcher. Extract and run `aura-studio.exe` directly, or install to `%LOCALAPPDATA%\Programs\AuraStudio` with a Start Menu shortcut:

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\install_aura_studio.ps1 -Launch
```

> Release assets include `SHA256SUMS.txt`. Verify hashes in PowerShell with `Get-FileHash .\aura-studio-v1.2.0-windows-x64.exe -Algorithm SHA256`.

### Option B: Build from Source

Requirements: 64-bit Windows 10/11, Rust toolchain (`rustup`, Rust 2024 edition), and Visual Studio C++ Build Tools (MSVC).

```powershell
# 1. Run unit tests (no RGB hardware needed)
cargo test --lib

# 2. Build release binary (target\release\aura-studio.exe)
cargo build --release

# 3. Install to %LOCALAPPDATA%\Programs\AuraStudio and refresh Start Menu shortcut
powershell -ExecutionPolicy Bypass -File .\scripts\install_aura_studio.ps1

# Or install and launch immediately
powershell -ExecutionPolicy Bypass -File .\scripts\install_aura_studio.ps1 -Launch
```

Start silently in the system tray (no window shown; ideal for autostart):

```powershell
& "$env:LOCALAPPDATA\Programs\AuraStudio\aura-studio.exe" --minimized
```

> **Why install to `%LOCALAPPDATA%\Programs\AuraStudio`?**
> Running directly from `target\release\` breaks Start Menu / autostart paths after `cargo clean`, and binaries built inside restricted workspace folders can inherit a Low Integrity NTFS ACL that blocks reading `Global\HWiNFO_SENS_SM2`. `install_aura_studio.ps1` copies a fresh Medium Integrity binary into `%LOCALAPPDATA%\Programs\AuraStudio` and updates the Start Menu shortcut cleanly.

### Reading CPU Temp & Case Fan RPM

#### Method 1: Pure User-Mode via HWiNFO64 or LibreHardwareMonitor (Default, Anti-Cheat Safe)

- **HWiNFO64 (recommended)**:
  1. Launch **HWiNFO64** in **Sensors-only** mode.
  2. Open HWiNFO64 Settings and enable **Shared Memory Support** (works in both Free and Pro).
  3. In Aura Studio, open **Devices** and click **Refresh Devices** (`< 0.05 ms` read latency, zero kernel driver added by Aura Studio).
- **LibreHardwareMonitor / OpenHardwareMonitor**:
  - Keep it running in the background and click **Refresh Devices** on the **Devices** page; Aura Studio reads sensors automatically over WMI.

#### Method 2: Direct Read via Optional PawnIO (Off by Default, Automatic 1-Click Setup)

If you want CPU temperature and cooler/case fan RPM directly inside Aura Studio **without keeping HWiNFO64 running**, you don't have to download anything manually:

1. Open **Settings → PawnIO** and turn the switch **ON** (or click **Auto-Install PawnIO** in **Settings** or the **Devices** fan card).
2. If the driver or modules aren't on your system yet, Aura Studio automatically downloads the official signed `PawnIO_setup.exe` (`namazso/PawnIO.Setup`) with a live download progress bar (percent, MB transferred, and speed), verifies its PE header and Windows Authenticode signature, runs the installer after your Windows UAC confirmation, and deploys the official signed `.bin` sensor modules (`AMDFamily17.bin`, `IntelMSR.bin`, `LpcIO.bin` from `namazso/PawnIO.Modules`) to `%APPDATA%\AuraStudio\pawnio\modules\`.
3. Once finished, Aura Studio connects immediately and shows live CPU temp and motherboard/case fan RPM (falling back to HWiNFO64 / WMI if unavailable).
4. Want to go back anytime? Toggle PawnIO **OFF** to close all driver handles immediately, or click **Uninstall Driver** in **Settings** to cleanly remove PawnIO in one click.

> **Anti-cheat note:** PawnIO is **OFF by default** (`pawnio_enabled = false`), and Aura Studio bundles no `.sys` kernel driver. While OFF, Aura Studio downloads nothing, installs nothing, never loads `PawnIOLib.dll`, and never touches `\\.\PawnIO`. Although PawnIO is an official signed, restricted-module driver (unlike `WinRing0`), it is still a kernel driver—keep it **off** (or remove it with **Uninstall Driver**) if you play games protected by strict kernel anti-cheats (Tencent ACE, Riot Vanguard, FACEIT, EAC, BattlEye).

---

<a id="faq"></a>
## FAQ

<details>
<summary><strong>1. Why doesn't Aura Studio read CPU temps and case fan RPM directly out of the box?</strong></summary>
<br />

Windows blocks standard user-mode programs from accessing motherboard SuperIO sensor chips (such as Nuvoton NCT679x/NCT6687D) and CPU MSRs directly. Reading them directly requires a Ring-0 kernel driver, which many competitive game anti-cheats flag or block.

Aura Studio stays **pure user-mode by default** (`pawnio_enabled = false`) and reads CPU/fan data safely from HWiNFO64 Shared Memory or LibreHardwareMonitor WMI. If you prefer direct reads without running another monitor, toggle **Settings → PawnIO** on—Aura Studio automatically downloads, signature-verifies, and installs the official signed PawnIO driver and modules via Windows UAC, and gives you a 1-click **Uninstall Driver** button whenever you want it removed.

Note: if multiple case fans share a passive 3-way PWM splitter, only one fan connects the Pin 3 tachometer wire, so the motherboard header physically reports a single RPM for that group.

</details>

<details>
<summary><strong>2. HWiNFO64 vs LibreHardwareMonitor vs Optional PawnIO — which should I pick?</strong></summary>
<br />

- **Play games with strict anti-cheat (ACE, Vanguard, FACEIT, EAC, BattlEye)**: Leave PawnIO **off** and use **HWiNFO64 Shared Memory** (fastest, `< 0.05 ms`).
- **Already run LibreHardwareMonitor / OpenHardwareMonitor**: Leave PawnIO **off**; Aura Studio detects its WMI sensors automatically.
- **Want direct CPU temp + motherboard fan RPM with no second app running**: Turn on **Settings → PawnIO** (Aura Studio automatically downloads, Authenticode-verifies, and installs the official signed driver and `.bin` modules after UAC confirmation, with 1-click **Uninstall Driver** anytime).

</details>

<details>
<summary><strong>3. Lights flicker or fight with ASUS Armoury Crate / Aura Sync — how do I fix it cleanly?</strong></summary>
<br />

If ASUS Armoury Crate or Aura Sync is installed, its `LightingService` writes to the same USB HID controller at the same time as Aura Studio, causing flicker.

- **Quick runtime stop**: When Aura Studio detects the conflict, click **Stop LightingService** in the top warning banner (or in **Settings → Hardware Diagnostics**; stopping a Windows service requires admin rights).
- **Clean, 100% reversible switch (recommended)**: Run the bundled PowerShell script in an **Administrator** PowerShell window. It never uninstalls anything and saves your original service states to `%APPDATA%\AuraStudio\asus_switch_backup.json` before making changes:

```powershell
# Inspect current ASUS service status (read-only, no admin needed)
powershell -ExecutionPolicy Bypass -File .\scripts\switch_from_asus.ps1

# Disable only lighting conflict services (LightingService & GameSDK Service)
powershell -ExecutionPolicy Bypass -File .\scripts\switch_from_asus.ps1 -Mode DisableLightingOnly

# Disable all ASUS background services & tasks (BIOS Q-Fan still works; add -KeepFanControl to keep ASUS fan service)
powershell -ExecutionPolicy Bypass -File .\scripts\switch_from_asus.ps1 -Mode DisableAllAsus

# Restore every ASUS service and scheduled task to its exact original state
powershell -ExecutionPolicy Bypass -File .\scripts\switch_from_asus.ps1 -Mode RestoreAll
```

</details>

<details>
<summary><strong>4. Where are settings stored and how do I back them up?</strong></summary>
<br />

All settings—effects, custom presets, 3D chassis proportions and layout, LED counts, theme, typography & font scale, custom global hotkey, language, and the `pawnio_enabled` toggle—live in one plain JSON file:

```text
%APPDATA%\AuraStudio\config.json
```

Copy that file to back up or migrate to a new Windows install.

</details>

<details>
<summary><strong>5. Can I try Aura Studio without an ASUS motherboard or supported RTX GPU?</strong></summary>
<br />

Yes. Built-in **Virtual Demo Mode** simulates 3 motherboard ARGB zones plus an RTX 5070 Ti. It activates automatically when no compatible controller is detected, or you can toggle it anytime in **Settings → Rendering & Performance**.

</details>

---

<a id="dev"></a>
## Architecture & Engineering Docs

### System Overview

```mermaid
flowchart LR
    subgraph UI["Native Desktop Layer (Windows User-Mode)"]
        NSH["NSH Direct2D UI (3D Orbit Chassis & 5 Pages)"]
        TRAY["Win32 Tray + Global Hotkey"]
    end

    subgraph CORE["State & Lighting Engine"]
        STORE["AppStore Signals (Live Sync & Preview Sandbox)"]
        ENGINE["AuraEngine (30 FPS / Gamma 2.2 / 128 Presets)"]
    end

    subgraph HAL["Hardware Abstraction Layer (User-Mode)"]
        ASUS["ASUS Aura USB HID (HidUsb.sys)"]
        NVAPI["NVIDIA NVAPI I2C (nvapi64.dll)"]
        DEMO["Virtual Demo Controllers"]
    end

    subgraph TELEM["Telemetry (User-Mode Default + Optional PawnIO)"]
        GPU["NVML / DXGI / ADL2 (GPU Temp & Fans)"]
        AUDIO["WASAPI Peak Meter (Audio Reactive)"]
        SENS["HWiNFO64 SM2 / LHM WMI (Default)"]
        PAWN["Optional PawnIO (Off by Default, Auto-Setup)"]
    end

    NSH <--> STORE
    TRAY --> STORE
    STORE <--> ENGINE
    ENGINE --> ASUS
    ENGINE --> NVAPI
    ENGINE --> DEMO
    GPU --> ENGINE
    AUDIO --> ENGINE
    SENS --> ENGINE
    PAWN -.->|"Only if pawnio_enabled = true"| ENGINE
    ENGINE -.->|"1 Hz status & telemetry snapshot"| STORE
```

### Engineering Documentation

All engineering specs are written in English and verified directly against the Rust source:

| Document | Topics Covered |
| :--- | :--- |
| **[docs/README.md](docs/README.md)** | Documentation hub, reading paths, asset layout, and maintenance rules |
| **[docs/architecture.md](docs/architecture.md)** | Layered architecture, OS thread topology, sync primitives, lock order, and lifecycle |
| **[docs/ui-design.md](docs/ui-design.md)** | Light/Dark design tokens, Direct2D performance rules, 3D chassis math, and UX flows |
| **[docs/frontend-backend-protocol.md](docs/frontend-backend-protocol.md)** | UI/engine interaction flows, `AppStore` signal inventory, and `config.json` schema |
| **[docs/hardware-protocols.md](docs/hardware-protocols.md)** | ASUS HID & NVAPI I2C protocols, telemetry pipelines, optional PawnIO ABI, and anti-cheat notes |
| **[AGENTS.md](AGENTS.md)** | Contributor & AI agent handbook, hardware safety invariants, and build/QA workflow |

### Repository Layout

```text
aura-studio/
├── assets/
│   ├── icon.ico                     # App & tray icon (embedded as Win32 Resource ID 1)
│   └── logo.png                     # Titlebar & About logo (256x256 PNG)
├── docs/
│   ├── README.md                    # Engineering docs hub
│   ├── architecture.md              # Architecture, threads & lifecycle
│   ├── ui-design.md                 # Theme tokens, Direct2D rules & 3D chassis math
│   ├── frontend-backend-protocol.md # Signals, sandbox/refresh/tray flows & config.json schema
│   ├── hardware-protocols.md        # ASUS HID, NVAPI I2C, telemetry & optional PawnIO
│   ├── assets/
│   │   └── hero-banner.jpg          # Hero showcase render
│   └── screenshots/                 # Native Direct2D UI captures (Dark/Light, Presets, Devices, Settings)
├── scripts/
│   ├── install_aura_studio.ps1      # Install to %LOCALAPPDATA%\Programs\AuraStudio + Start Menu shortcut
│   └── switch_from_asus.ps1         # Reversible ASUS service & scheduled task switcher
├── src/
│   ├── main.rs                      # Windows GUI entrypoint (no console window)
│   ├── lib.rs                       # Root App component, tray bridge, customizable global hotkey, centered window, single-instance wake
│   ├── store.rs                     # Reactive AppStore (26 signals), sandbox, preset reset/rename, font scale, async refresh
│   ├── i18n.rs                      # 4-language translations (EN / zh-CN / zh-TW / JA) & OS locale detection
│   ├── tray_win32.rs                # Dedicated Win32 tray thread, dynamic hotkey menu, presets, power/USB reconnect
│   ├── hal/                         # ASUS Aura USB HID, NVIDIA NVAPI I2C, Virtual Demo controllers
│   ├── engine/                      # 30 FPS engine, 14 effects, Gamma 2.2 LUT, 128 presets, ASUS guard
│   ├── telemetry/                   # NVML/ADL2/DXGI, CPU/RAM, HWiNFO64 SM2, LHM WMI, ASUS BIOS Q-Fan WMI, WASAPI, optional PawnIO (incl. 10-pt SmartFan IV)
│   └── ui/                          # Frameless titlebar, collapsible sidebar, pure-Rust 3D orbit chassis (preview + preview_3d), 5 pages (incl. About)
├── build.rs                         # Win32 icon & PE version metadata embedding
├── Cargo.toml                       # Rust 2024 package manifest
├── LICENSE                          # MIT + NO CLAUDE License (MITNC-1.0)
├── README.md                        # English README (default)
├── README.zh-CN.md                  # Simplified Chinese README
├── README.zh-TW.md                  # Traditional Chinese README
├── README.ja.md                     # Japanese README
├── AGENTS.md                        # Contributor & AI agent engineering reference
└── CLAUDE.md                        # Agent pointer (@AGENTS.md)
```

---

## License

Aura Studio is licensed under the **[MIT + NO CLAUDE License (MITNC-1.0)](LICENSE)** (`LicenseRef-MITNC-1.0`). See [`LICENSE`](LICENSE) for full terms.

---

<div align="center">
  <sub>Built with <strong>Rust + Direct2D</strong> · Pure User-Mode by Default · Optional Signed PawnIO Opt-In · MITNC-1.0</sub>
</div>
