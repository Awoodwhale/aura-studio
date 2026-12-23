# Aura Studio Engineering Documentation

Welcome to the engineering documentation hub for **Aura Studio** — a native Rust + Direct2D (`NSH 0.10.1`) Windows ARGB lighting console and hardware telemetry app (pure user-mode by default, with optional opt-in PawnIO telemetry).

All specifications in this directory are verified directly against the Rust source tree (`src/`), build configuration (`Cargo.toml`, `build.rs`), and operational scripts (`scripts/`).

---

## Documentation Index

| Document | Scope & Core Contents | Primary Codebase Mapping |
| :--- | :--- | :--- |
| **[architecture.md](architecture.md)** | Layered pure user-mode architecture, OS thread topology (`aura-hid-engine`, `aura-nvapi-i2c-*`, `aura-telemetry`, `aura-win32-tray`, plus transient `aura-refresh` and `aura-pawnio-*` workers), synchronization primitives, lock-ordering rules, module matrix, and startup/shutdown lifecycle. | `src/main.rs`, `src/lib.rs`, `src/engine/mod.rs`, `src/tray_win32.rs`, `src/telemetry/mod.rs`, `build.rs` |
| **[ui-design.md](ui-design.md)** | Adaptive Light/Dark/System token table (`DARK_PALETTE` / `LIGHT_PALETTE`), 40pt frameless titlebar, collapsible `220px <-> 64px` 5-page sidebar, responsive `content_w` breakpoints, typography & continuous `80%-135%` scale slider, Direct2D `< 1.5 ms/frame` `SourceOver` law, 3D perspective orbit chassis (Snow-White Light / Obsidian Dark) & hit-testing, `20°C..100°C` fan-curve plots, hotkey recorder, inline preset rename, dedicated `About` page, and 4-language i18n rules. | `src/ui/*`, `src/i18n.rs` |
| **[frontend-backend-protocol.md](frontend-backend-protocol.md)** | End-to-end interaction sequences (Live Sync vs Preview-Only Sandbox, async device refresh & streaming PawnIO setup via `mpsc` + `Owner::detached()`, reactive global hotkey binding, Win32 Tray -> UI 80ms bridge), complete 26-signal `AppStore` inventory, custom preset inline rename, high/low-frequency split, NSH main-thread Signal mutation law, and `%APPDATA%\AuraStudio\config.json` schema & migration reference. | `src/store.rs`, `src/lib.rs`, `src/tray_win32.rs`, `src/engine/mod.rs`, `src/engine/config.rs`, `src/engine/presets_catalog.rs` |
| **[hardware-protocols.md](hardware-protocols.md)** | ASUS Aura USB `0xEC` 65-byte HID packet protocol & `LightingService` guard, NVIDIA NVAPI I2C (`nvapi64.dll`, 64-byte `NvI2cInfoV3`, `0x51` / `0x49` fingerprints & live-RAM streaming), single-LED GPU lockstep math, user-mode telemetry (NVML, DXGI/ADL2, WASAPI, HWiNFO64 SM2, LHM/OHM WMI, read-only ASUS BIOS Q-Fan WMI via `wmiacpi.sys`), optional opt-in PawnIO (`PawnIOLib.dll` ABI, 10-point `NCT6701D` SmartFan IV curves, streaming auto-installer & 1-click uninstaller), anti-cheat safety, and new `RgbController` guide. | `src/hal/*`, `src/telemetry/*`, `src/engine/effects.rs`, `src/engine/asus_guard.rs`, `scripts/switch_from_asus.ps1` |
| **[AGENTS.md](../AGENTS.md)** | Canonical developer & AI coding agent handbook: engineering invariants, PowerShell 5.1 build/test/install workflow, non-intrusive `--minimized` QA rules, and extension checklists. | Repository root (`CLAUDE.md` points here via `@AGENTS.md`) |
| **[README.md](../README.md)** | End-user overview, screenshots, quickstart, sensor setup (HWiNFO64 / LHM WMI / optional PawnIO), and FAQ. Also available in [Simplified Chinese](../README.zh-CN.md), [Traditional Chinese](../README.zh-TW.md), and [Japanese](../README.ja.md). | Repository root |

---

## Audience Reading Map

Choose your entry path based on your role or current task:

```mermaid
flowchart LR
    START["Start Here (docs/README.md)"]

    NEW["New Contributors"]
    UI["UI Designers & Canvas Engineers"]
    HW["Hardware & Telemetry Authors"]
    AI["AI Coding Agents"]

    START --> NEW
    START --> UI
    START --> HW
    START --> AI

    NEW --> A1["1. AGENTS.md"] --> A2["2. architecture.md"] --> A3["3. frontend-backend-protocol.md"]
    UI --> U1["1. ui-design.md"] --> U2["2. frontend-backend-protocol.md"]
    HW --> H1["1. hardware-protocols.md"] --> H2["2. architecture.md"]
    AI --> C1["1. CLAUDE.md / AGENTS.md"] --> C2["2. Task-Specific docs/*.md"]
```

- **New Contributors**: Start with [AGENTS.md](../AGENTS.md) for toolchain and verification commands (`cargo check --all-targets`, `cargo test --lib`), then read [architecture.md](architecture.md) to understand the multi-threaded runtime and pure user-mode design boundary.
- **UI / UX Designers & Canvas Engineers**: Read [ui-design.md](ui-design.md) before touching any file under `src/ui/` or `src/i18n.rs`. Pay strict attention to the `SourceOver`-only Direct2D law and responsive `content_w` breakpoints.
- **Hardware & Telemetry Protocol Authors**: Read [hardware-protocols.md](hardware-protocols.md) before implementing or modifying any `RgbController` or sensor provider. Every hardware write must pass strict identity & read-only fingerprint gates, and the default build path must remain 100% pure user-mode (with PawnIO strictly opt-in and off by default).
- **AI Coding Agents**: Entry points are [AGENTS.md](../AGENTS.md) and [CLAUDE.md](../CLAUDE.md) (which expands `@AGENTS.md`). Consult the pre-modification reading matrix in `AGENTS.md` before editing UI, state/IPC, or HAL/telemetry code.

---

## Visual Assets & Directory Layout

Runtime binary assets live at repository root `assets/`, while documentation visuals live under `docs/assets/` and `docs/screenshots/`:

```text
aura-studio/
├── assets/                                # Runtime assets embedded into aura-studio.exe
│   ├── icon.ico                           # Win32 Resource ID 1 (build.rs -> Explorer, taskbar, tray_win32.rs)
│   └── logo.png                           # 256x256 PNG embedded via include_bytes! (src/ui/titlebar.rs & src/ui/about_page.rs)
└── docs/
    ├── README.md                          # This engineering documentation hub
    ├── architecture.md                    # Layered architecture, threads, locks & lifecycle
    ├── ui-design.md                       # Adaptive theme tokens, shell spec & 3D orbit chassis math
    ├── frontend-backend-protocol.md       # UI <-> Backend sequences, 26 AppStore signals & config.json schema
    ├── hardware-protocols.md              # ASUS HID, NVAPI I2C, telemetry, BIOS curves, optional PawnIO & anti-cheat
    ├── assets/
    │   └── hero-banner.jpg                # 1344x756 (16:9) hero visual banner
    └── screenshots/
        ├── studio-dark.png                # Native Direct2D capture: Lighting Studio (Dark)
        ├── studio-light.png               # Native Direct2D capture: Lighting Studio (Light)
        ├── presets.png                    # Native Direct2D capture: 128-Preset Gallery
        ├── devices.png                    # Native Direct2D capture: Devices & Live Cooling Telemetry
        ├── devices-curves.png             # Native Direct2D capture: Read-Only BIOS & SmartFan IV Fan Curves
        ├── settings.png                   # Native Direct2D capture: General & Typography Settings
        └── settings-about.png             # Native Direct2D capture: Diagnostics & About Showcase
```

---

## Documentation Maintenance Checklist

Whenever a pull request or feature change modifies core behavior, update the corresponding specification in the same commit:

| Code Change Area | Required Documentation Updates |
| :--- | :--- |
| New OS thread, timer interval, `Mutex`/`Condvar`, or startup/shutdown flow | Update [architecture.md](architecture.md) (thread table, concurrency diagram, lock-ordering rules) and [AGENTS.md](../AGENTS.md). |
| New color token in `src/ui/theme.rs`, sidebar/titlebar change, breakpoint change, or 3D chassis projection/hit-test change | Update [ui-design.md](ui-design.md) (palette table, breakpoints, projection/matrix formulas, UX state diagrams). |
| New `AppStore` signal, `TrayCommand`, `config.json` field, preset count/catalog change, or migration rule | Update [frontend-backend-protocol.md](frontend-backend-protocol.md) (signal inventory, sequence diagrams, schema tables) and [AGENTS.md](../AGENTS.md). |
| New `RgbController`, USB PID/packet change, NVAPI I2C register/fingerprint change, or telemetry provider change | Update [hardware-protocols.md](hardware-protocols.md) (packet/register tables, ABI layout, telemetry pipeline, anti-cheat table) and [README.md](../README.md) hardware matrix. |
| Visual UI overhaul affecting screenshots | Regenerate affected `docs/screenshots/*.png` captures (non-intrusively via `PrintWindow`) and verify links in [README.md](../README.md) and this hub. |

### Formatting & Quality Standards

1. **Source-of-Truth Verification**: Every file path, struct name, enum variant, constant, hex color, byte offset, and USB/PCI/I2C address cited in `docs/` MUST be verified directly against the live codebase.
2. **GitHub-Safe Mermaid Diagrams**: Use only standard `flowchart TB/TD/LR`, `sequenceDiagram`, and `stateDiagram-v2`. Quote node labels containing parentheses, brackets, slashes, colons, or CJK punctuation, and never place HTML tags inside Mermaid labels.
3. **Language & Terminology Rules**: All files under `docs/` and `AGENTS.md` must stay 100% English (zero CJK characters, including inside Mermaid labels). Only root `README*.md` files are localized (`README.md`, `README.zh-CN.md`, `README.zh-TW.md`, `README.ja.md`). Document only verified protocols and sensor providers (`NVML`, `DXGI`, `ADL2`, `WASAPI`, `HWiNFO64 SM2`, `LibreHardwareMonitor`/`OpenHardwareMonitor` WMI, and optional opt-in `PawnIO`).
