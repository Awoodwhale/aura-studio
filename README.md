# Aura Studio

A fast, lightweight, native Windows ARGB lighting studio written in **Rust + NSH (Direct2D / Direct3D 11)** — designed as a clean, zero-bloat replacement for heavy motherboard RGB suites.

---

## Highlights

- **Zero Motherboard Bloatware & Zero Ring-0 Drivers**: Communicates directly with onboard ASUS Aura USB HID controllers using standard Windows inbox `HidUsb.sys` — no `LightingService`, no `ArmouryCrateService`, no `AsIO3.sys`, no `WinRing0`.
- **Universal Multi-Controller Hardware Abstraction**:
  - **Motherboard ARGB**: Automatically discovers ASUS Aura USB Gen1–Gen5 motherboards (`VID 0x0B05`: `0x18F3`, `0x1939`, `0x19AF`, `0x1AA6`, `0x1BED`, `0x1B29`, legacy `0x1867`/`0x1872`/`0x18A3`/`0x18A5`/`0x1889`, plus heuristic discovery) across AMD (AM4 / AM5) and Intel platforms.
  - **NVIDIA GPU RGB (Zero-Bloat `nvapi64.dll` I2C)**: Native user-mode I2C control (`100 kHz`) for Gainward / GALAX (`0x51`) and Palit / Gainward Phoenix (`0x49`) RTX GPUs (live-verified on Gainward GeForce RTX 5070 Ti `10B0:205C`) — sync seamlessly with motherboard fans or tune GPU lighting independently.
  - Built-in **Virtual Demo Mode** (Motherboard + Virtual GPU) so anyone can explore and test the full studio without compatible RGB hardware attached.
  - Per-zone universal topology editor (`Case Fan`, `LED Strip`, `AIO Pump`, `Motherboard`, `RAM`, `GPU`, `Custom`) with live LED count calibration and visual fan count.
- **14 Studio Lighting Effects, 20 Designer Presets & Interactive Lighting Guide**:
  - **Essential**: Static, Breathing, Color Cycle, Off
  - **Ambient**: Aurora Silk, Gradient Flow, Plasma Flow, Starlight
  - **Dynamic**: Rainbow Wave, Neon Pulse, Comet, Cyber Fire
  - **Reactive**: Temperature Sync (GPU temp / CPU load), Audio Reactive (native WASAPI hardware peak meter)
  - **20 Curated Scenario Presets** across Gaming, Work & Focus, Cinema, Ambient, Minimal, and Reactive — plus **6 One-Click Setup Recipes** and a **5-Parameter Sweet-Spot Guide** teaching users how to dial in zero-glare, high-harmony lighting.
  - 3-stop palette interpolation, interactive 2D HSB Color Picker + Hue bar + Hex input, Wave Density, Zone Phase stagger, Smoothness, and Perceptual **Gamma 2.2** hardware LUT correction.
- **Native Multi-Vendor Cooling Telemetry**:
  - **NVIDIA GPUs** (via official driver `nvml.dll`): real-time temperature, **per-fan independent RPM & duty %**, GPU load, power draw, VRAM usage.
  - **AMD Radeon & Intel GPUs**: automatic fallback via AMD ADL (`atiadlxx.dll`) and standard Windows DXGI.
  - **System**: real-time CPU model/cores/load (`GetSystemTimes`) and memory usage.
- **Modern Frameless SaaS Desktop Experience**:
  - Unified 40pt frameless Windows 11 titlebar preserving native rounded corners, DWM shadow, Aero Snap, and Snap Layouts.
  - Collapsible Direct2D vector hardware preview with smart idle pausing (zero idle GPU redraws when collapsed, static, or on other pages).
  - Native Win32 system tray (`Shell_NotifyIconW`) with configurable close behavior (**Hide to Tray** / **Quit Directly**), ~11 MB background footprint, autostart `--minimized`, global hotkey (`Ctrl+Alt+L`), and 4 languages (`简体中文` / `English` / `繁體中文` / `日本語`).

---

## Building & Installing (Windows 10 / 11)

### Prerequisites
- Rust toolchain (`rustup` + MSVC build tools)

### Build & Test
```powershell
cargo test --lib
cargo build --release
```

### Install Locally (Per-User Standard Path + Start Menu Shortcut)
```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\install_aura_studio.ps1 -Launch
```
Installs to `%LOCALAPPDATA%\Programs\AuraStudio\aura-studio.exe` and creates a Start Menu shortcut.

### Reversible ASUS Background Service Switcher
If ASUS `LightingService` / Armoury Crate is currently claiming the HID controller:
```powershell
# Disable LightingService only (reversible)
powershell -ExecutionPolicy Bypass -File .\scripts\switch_from_asus.ps1 -Mode DisableLightingOnly

# Or disable all ASUS background services & scheduled tasks (reversible)
powershell -ExecutionPolicy Bypass -File .\scripts\switch_from_asus.ps1 -Mode DisableAllAsus

# Restore original Windows service states at any time
powershell -ExecutionPolicy Bypass -File .\scripts\switch_from_asus.ps1 -Mode RestoreAll
```

---

## Architecture

```text
src/
├── hal/          # Universal RgbController trait, multi-PID ASUS Aura USB HID driver, Virtual Demo controller
├── telemetry/    # Safe user-mode NVML / AMD ADL / DXGI GPU telemetry, CPU/RAM, WASAPI audio peak meter
├── engine/       # Persistent v2 config (+ v1 migration), 14 lighting effects + Gamma 2.2 LUT, background HID worker, ASUS guard, autostart
├── tray_win32.rs # Immortal Win32 Shell_NotifyIconW host + sleep/resume & USB arrival watcher
├── i18n.rs       # 4-language localization catalog (zh-CN, en-US, zh-TW, ja-JP)
├── store.rs      # Reactive NSH application store with smart gated frame polling
└── ui/           # Frameless titlebar, SaaS sidebar, Direct2D collapsible visualizer, Studio / Presets / Devices / Settings pages
```
