# UI/UX Design System & 3D Chassis Rendering Spec

Aura Studio uses a native **NSH `0.10.1` + Direct2D** desktop UI with adaptive Light/Dark surfaces, animated 5-page sidebar transitions, and a `< 1.5 ms/frame` interactive pure-Rust 3D perspective orbit PC chassis preview (Snow-White build in Light Mode, Obsidian build in Dark Mode).

---

## 1. Adaptive Light / Dark / System Design Tokens (`src/ui/theme.rs`)

### Theme Architecture

- **User Setting**: `AppConfig::theme` (`AppTheme::System` | `AppTheme::Dark` [default] | `AppTheme::Light`), persisted in `config.json` and synchronized via `effect(|| set_color_scheme(appearance))` in `src/lib.rs`.
- **Zero-Overhead Element Switching**: All views, cards, borders, text, buttons, and inline SVGs consume `AdaptiveColor` helpers (`theme::bg_*()`, `theme::border_*()`, `theme::text_*()`, `theme::accent_*()`, `theme::adaptive(light_hex, dark_hex)`). Because NSH resolves `AdaptiveColor` natively per appearance, switching themes updates the entire tree without recreating elements.
- **Mixing Dynamic LED Colors**: When a reactive color branch returns either a live hardware RGB value or a theme token, wrap the live `Rgba` via `theme::solid(rgb_u8(r, g, b))`.
- **Inside `canvas()` Painters**: Read `nsh_core::prelude::dark()` or `theme::current_palette()` (`palette_for(dark())`).

### Complete Token Table (`ThemePalette` + Semantic Helpers)

| Token / Accessor | Obsidian Dark (`DARK_PALETTE`) | Daylight Porcelain (`LIGHT_PALETTE`) | Semantic Role |
| :--- | :--- | :--- | :--- |
| `bg_app()` | `#0B0E14` | `#F3F5F9` | Root viewport canvas background |
| `bg_titlebar()` | `#0D1119` | `#F8FAFC` | Unified 40pt frameless titlebar |
| `bg_sidebar()` | `#0E121B` | `#EAEFF6` | Collapsible left navigation rail |
| `bg_card()` | `#131823` | `#FFFFFF` | Primary content cards (`12px` radius, hairline border) |
| `bg_surface()` | `#181F2E` | `#F1F5F9` | Inset controls, pills, input fields, segmented bar tracks |
| `bg_elevated()` | `#1E2738` | `#E6ECF5` | Secondary buttons, tooltips, raised containers |
| `bg_hover()` | `#222D42` | `#E2E8F0` | Pointer hover surface tint |
| `bg_active()` | `#1A293D` | `#DCEEFB` | Active nav item & selected segmented tab fill |
| `bg_track()` | `#242F44` | `#CBD5E1` | Slider & switch inactive track |
| `border_subtle()` | `#1E2636` | `#E2E8F0` | Card hairlines, dividers, titlebar/sidebar seams |
| `border_default()` | `#2A354A` | `#CBD5E1` | Interactive control outlines, active nav borders |
| `border_strong()` | `#3B4A66` | `#94A3B8` | Hover outlines, color preview swatches |
| `text_primary()` | `#F1F5F9` | `#0F172A` | Headings, active labels, KPI numbers (`tabular_nums`) |
| `text_secondary()` | `#94A3B8` | `#475569` | Subtitles, inactive nav labels, descriptions |
| `text_muted()` | `#64748B` | `#64748B` | Hints, disabled badges, tertiary metadata |
| `accent_cyan()` | `#38BDF8` | `#0284C7` | Primary brand/selection accent, active nav bar, sliders |
| `accent_cyan_bright()` | `#00E5FF` | `#0EA5E9` | Primary hover border & active highlight |
| `accent_cyan_dim()` | `#10283B` | `#E0F2FE` | Primary pill/button soft fill |
| `accent_cyan_hover()` | `#13334D` | `#BAE6FD` | Primary button hover fill |
| `accent_violet()` | `#8B5CF6` | `#7C3AED` | Ambient category, Presets linkage pill, Virtual Demo dot |
| `accent_violet_dim()` | `#1F1838` | `#EDE9FE` | Violet badge/button soft fill |
| `accent_pink()` | `#EC4899` | `#DB2777` | Dynamic effect category accent |
| `accent_emerald()` | `#10B981` | `#059669` | Connected device dot, master power live dot, Reactive category |
| `accent_emerald_dim()` | `#0D2B22` | `#D1FAE5` | Healthy status badge fill |
| `accent_amber()` | `#F59E0B` | `#D97706` | Preview Sandbox mode, ASUS conflict warning, disconnected dot |
| `accent_warn_dim()` | `#2A1F0D` | `#FEF3C7` | Pending draft strip & conflict banner background |
| `accent_danger()` | `#F43F5E` | `#E11D48` | Destructive actions & thermal over-limit warning |
| `accent_danger_dim()` | `#2E141D` | `#FFE4E6` | Danger badge background |
| `text_on_primary()` | `#06121E` | `#FFFFFF` | High-contrast text on solid `accent_cyan()` CTAs |

### Curated 12 Designer Color Swatches (`COLOR_SWATCHES`)

| # | Name | RGB | Hex | # | Name | RGB | Hex |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| 1 | Aurora Cyan | `0, 229, 255` | `#00E5FF` | 7 | Solar Flame | `255, 107, 26` | `#FF6B1A` |
| 2 | Nordic Sky | `56, 189, 248` | `#38BDF8` | 8 | Amber Gold | `250, 204, 21` | `#FACC15` |
| 3 | Electric Blue | `59, 130, 246` | `#3B82F6` | 9 | Emerald Glow | `16, 185, 129` | `#10B981` |
| 4 | Phantom Violet | `139, 92, 246` | `#8B5CF6` | 10 | Mint Aurora | `52, 211, 153` | `#34D399` |
| 5 | Neon Pink | `236, 72, 153` | `#EC4899` | 11 | Glacier White | `240, 248, 255` | `#F0F8FF` |
| 6 | Crimson Rose | `244, 63, 94` | `#F43F5E` | 12 | Kyoto Warm | `255, 210, 157` | `#FFD29D` |

### Inline Vector Iconography (`src/ui/icons.rs`)

- Every icon is an inline Lucide-style `24×24` SVG using `stroke="currentColor"` (`svg_icon_adaptive` / `svg_icon_adaptive_reactive`), rendered via NSH's Direct2D SVG drawing cache on frame 1 with zero external runtime SVG files.

### Typography & Custom Font System (`src/ui/fonts.rs`, `src/ui/settings_page.rs`)

- **Default Modern Stack (`FontPreset::ModernSans`)**: Places `"Segoe UI Variable Text"`, `"Inter"`, `"HarmonyOS Sans SC"`, `"MiSans"`, and `"Noto Sans SC"` ahead of legacy fallbacks. `src/lib.rs` updates NSH's global `FONT_SANS` token reactively via `set_tokens(...)` (cloning existing tokens inside `untracked(...)` to avoid feedback loops), allowing `nsh-platform-windows` to build a native DirectWrite `IDWriteFontFallback` chain instead of falling back to `Microsoft YaHei UI`.
- **5 Curated Built-In Presets**: `ModernSans` (default, marked with an emerald `Recommended` pill), `NotoSans`, `TechGeometric` (`Bahnschrift` / DIN-style numerals), `DevMono` (`Cascadia Code` / `Cascadia Mono`), and `EditorialSerif` (`Noto Serif SC` + `Georgia`). In `settings_page.rs::typography_card()`, each preset card renders its title and description using its own `.font_family(fonts::preset_font_stack(preset))` stack so all five styles can be compared visually side-by-side.
- **Global Text Size Scale (`font_scale_pct` + `FontScalePreset`)**: Continuous **`80%`–`135%` slider** (`FONT_SCALE_MIN_PCT = 80`, `FONT_SCALE_MAX_PCT = 135`, step `1%`) paired with 4 quick preset pills (`Compact` `92%`, `Standard` `100%` [default], `Comfortable` `108%`, `Large` `115%`), applied live across the entire tree via `set_font_scale(Some(store::font_scale_factor()))`.
- **Live Typography Specimen Preview**: A surface preview strip at the top of the Typography card renders a localized headline and tabular telemetry body string (`AIO_PUMP 1,692 RPM · 46.5°C · #00F0FF`) in the currently active global font and scale.
- **Custom System Fonts & Local File Import**:
  - **System Font Picker**: `fonts::list_installed_system_fonts()` enumerates Windows DirectWrite families once into a `OnceLock` cache, excludes vertical `@`-prefixed, symbol, icon, novelty, and legacy bitmap-era faces, and pins curated modern/CJK/developer fonts to the top. The collapsible picker provides live case-insensitive search (capped at 60 chips inside a `210pt` `scroll()` view), rendering each chip in its own real typeface.
  - **Local File Import**: Supports `.ttf`, `.otf`, `.ttc`, `.woff`, and `.woff2` files up to `64 MiB` (`MAX_CUSTOM_FONT_BYTES`) via native `pick_paths` and dynamic `register_font(bytes)`.
- **DirectWrite CJK Weight Hierarchy**: Standard UI emphasis (headings, navigation items, buttons, badges, effect tiles, and card labels) uses `FontWeight::MEDIUM` (`500`) instead of `FontWeight::SEMIBOLD` (`600`). Because `Noto Sans SC` omits a `600` face, DirectWrite snaps `600` up to `700` bold and bloats 12-14px CJK strokes, whereas `500` resolves cleanly to `500` Medium on `Noto Sans SC` and `600` SemiBold on `Segoe UI Variable Text`. `FontWeight::BOLD` (`700`) is reserved exclusively for pure-numeric telemetry KPI readouts and pure-Latin brand wordmarks (`Aura Studio`, `GEFORCE RTX`).
- **Dynamic Canvas Fonts**: All Direct2D `canvas()` labels (`preview.rs` 3D chassis labels, resize proportion pill, and `GEFORCE RTX` badge; `devices_page.rs` BIOS fan curve axis ticks) consume `store::canvas_font_spec(...)` so canvas text tracks typography changes live.

---

## 2. App Shell Layout & Responsive Specification

### Window Chrome & Unified 40pt Titlebar (`src/lib.rs`, `src/ui/titlebar.rs`)

- **Desktop Window**: Default `1240×820`, minimum `760×540`, centered on the primary display work area (`WindowPosition::Center`), `TitleBarStyle::Hidden`, `height = 40.0pt`, `TitleBarControls::System` (retains native Windows 11 rounded corners, shadow, resize borders, Aero Snap / Snap Layouts, and Segoe Fluent caption buttons).
- **Titlebar Anatomy (`40.0pt` tall, `border_b_1`)**:
  1. **Left Brand Lockup** (width tracks sidebar `220px <-> 64px` with `pl(9.0)`):
     - Fixed `46px` emblem slot (centered at `x = 32px`, aligning vertically with sidebar icons) renders `app_logo_image(24.0)` from compile-time embedded `assets/logo.png` (`256×256`, RFC 4648 Base64 cached in `OnceLock` `DATA_URI`).
     - `BrandName` (`text_sm`, `FontWeight::MEDIUM`) smoothly fades opacity (`180 ms`, ease-out) when collapsing to `64px`.
  2. **Center-Left Active Page Heading**: Current route label (`NavLightingStudio` / `NavPresets` / `NavDevicesFans` / `NavSettings` / `NavAbout`) in `text_sm` medium (`500`).
  3. **Right Quick Controls** (`.window_drag(false)`, placed immediately left of Win11 caption buttons):
     - **`active_mode_pill()`**: `h(26pt)`, `max_w(220pt)`, `rounded_full`, clicks navigate to `AppPage::Presets`. Displays active preset/mode icon (`13pt`) + live `7pt` primary color dot + localized active preset name or effect mode name (or `PreviewLightsOff` when powered off).
     - **`master_power_pill()`**: `h(26pt)`, `rounded_full`, toggles `store::toggle_power()`. Displays power icon (`13pt`) + `BtnMasterPower` + `6pt` status dot (`accent_emerald` when on, `text_muted` when off).

### Collapsible Left Navigation Sidebar (`src/ui/sidebar.rs`)

- **Geometry**: `SIDEBAR_EXPANDED_W = 220.0` <-> `SIDEBAR_COLLAPSED_W = 64.0`. Persisted in `AppConfig::sidebar_collapsed`.
- **Layout Animation Curves (`toggle_sidebar_animated()`)**: Invokes `animate_layout(LayoutAnimation { ... })` immediately before calling `store::toggle_sidebar_collapsed()`:
  - **`update`** (width resize): `LayoutCurve::EaseInEaseOut`, **`240.0 ms`**
  - **`create`** (incoming footer controls): `LayoutCurve::EaseOut`, `LayoutProperty::Opacity`, **`210.0 ms`**, `delay_ms: 45.0`
  - **`delete`** (outgoing footer controls): `LayoutCurve::EaseIn`, `LayoutProperty::Opacity`, **`140.0 ms`**, `delay_ms: 0.0`
- **Navigation Items (5 pages: `Studio`, `Presets`, `Devices`, `Settings`, `About`; `h(42.0)`, `rounded(9.0)`)**:
  - Active left indicator bar: `3×18px` pill in `accent_cyan`, `200 ms` opacity transition.
  - Fixed `46px` icon column (`17pt` SVG, dead-centered inside `64 - 16 = 48px` collapsed button).
  - Major-category typography: **`text_sm`** + `FontWeight::MEDIUM`, `180 ms` opacity fade on collapse.
  - Tooltip: `Placement::Right`, `delay(220.0 ms)` on every nav button and compact footer tile.
  - Settings amber dot (`7px`) appears automatically when `asus_conflict.has_lighting_conflict()` is true.
- **Footer Modes**:
  - **Expanded (`220px`)**: `quick_brightness_control()` slider (updates global & all zone brightnesses via `store::set_master_brightness`), `controller_status_chip()` (primary device name `+N` + status subtitle, clicks to Devices), and collapse button.
  - **Collapsed (`64px`)**: Compact brightness tile (`ICON_SUN` + `N%`), compact **`● x/x`** controller counter button (`controller_status_dot()` + `format_controller_ratio()` displaying `connected/total`, clicks to Devices, full names & status in hover tooltip), and expand button.

### Responsive `content_w` Breakpoint Matrix (Down to `760×540`)

`ui/mod.rs` measures the scroll viewport width via `.on_layout(|ev| store::set_content_w(ev.size.width.0))` (threshold `> 2.0pt` delta to avoid noise). Every page adapts automatically:

| File | UI Region | `content_w` Thresholds & Column / Spacing Rules |
| :--- | :--- | :--- |
| `src/ui/mod.rs` | Outer page padding | `< 680pt` -> `14pt` padding; `>= 680pt` -> `24pt` padding |
| `src/ui/studio_page.rs` | Effect Modes Grid (`14` modes) | `< 640pt` -> `2` cols; `< 880pt` -> `3` cols; `>= 880pt` -> `4` cols |
| `src/ui/studio_page.rs` | Inline Tuning Tutorial card | `< 680pt` -> `1` col; `>= 680pt` -> `2` cols |
| `src/ui/studio_page.rs` | Color Studio + Motion & Tuning deck | `< 780pt` -> `1` col (stacked); `>= 780pt` -> `2` cols (side-by-side) |
| `src/ui/presets_page.rs` | Curated 128-Preset Gallery (`responsive_preset_cols`) | `< 560pt` -> `2` cols; `< 840pt` -> `3` cols; `< 1260pt` -> `4` cols; `>= 1260pt` -> `5` cols |
| `src/ui/presets_page.rs` | Setup Recipes Grid (`8` recipes) | `< 700pt` -> `1` col; `>= 700pt` -> `2` cols |
| `src/ui/presets_page.rs` | Parameter Tips Grid (`5` tips) | `< 620pt` -> `1` col; `< 940pt` -> `2` cols; `>= 940pt` -> `3` cols |
| `src/ui/devices_page.rs` | GPU KPI Metric Tiles (Temp / Load / Power / VRAM) | `< 640pt` -> `2` cols (`2×2`); `>= 640pt` -> `4` cols |
| `src/ui/devices_page.rs` | Motherboard / Case Fan & AIO Pump Tiles (+ idle headers strip) | `< 620pt` -> `1` col; `>= 620pt` -> `2` cols |
| `src/ui/devices_page.rs` | BIOS / SuperIO Fan Curve Cards | `< 740pt` -> `1` col; `>= 740pt` -> `2` cols |
| `src/ui/devices_page.rs` | CPU & Memory Telemetry Cards | `< 680pt` -> `1` col; `>= 680pt` -> `2` cols |
| `src/ui/settings_page.rs` | Typography Curated Font Preset Cards (`5` presets) | `< 460pt` -> `1` col; `< 740pt` -> `2` cols; `>= 740pt` -> `3` cols |
| `src/ui/settings_page.rs` | Typography System Font Picker Grid (inside `210pt` scroll) | `< 500pt` -> `1` col; `< 760pt` -> `2` cols; `>= 760pt` -> `3` cols |
| `src/ui/about_page.rs` | Core Capabilities Grid (`6` cards, `capabilities_grid_cols`) | `< 580pt` -> `1` col; `< 860pt` -> `2` cols; `>= 860pt` -> `3` cols |
| `src/ui/about_page.rs` | Hardware Compatibility Matrix (`4` tiles, `compatibility_grid_cols`) | `< 640pt` -> `1` col; `>= 640pt` -> `2` cols |
| `src/ui/about_page.rs` | Bottom Project Details & Shortcuts Row (`bottom_details_grid_cols`) | `< 740pt` -> `1` col; `>= 740pt` -> `2` cols |

---

## 3. Direct2D Canvas Performance Law (`< 1.5 ms/frame`)

1. **Strictly `SourceOver` Fast Path**:
   - All `canvas()` painters (`preview.rs`, `studio_page.rs`, `presets_page.rs`, `devices_page.rs`) MUST render exclusively using vector polygons, rounded rects, arcs, ellipses, and linear/radial `CanvasGradient`s under default `SourceOver` compositing.
   - **FORBIDDEN inside `canvas()`**: `Composite::Lighter` (additive blending) and `.shadow()` (Gaussian blur filter). On Windows 11 Direct2D, either causes multi-millisecond GPU stalls and DWM frame drops.
2. **On-Demand Canvas Redraw Discipline**:
   - `presets_page.rs`, `devices_page.rs`, `settings_page.rs`, `about_page.rs`, and `draw_collapsed_ambient_ribbon()` (`preview.rs`) MUST NEVER read `s.frame` (`LiveFrameSnapshot`).
   - `store::refresh_frame_if_needed()` early-returns unless `main_open && page == AppPage::Studio && !preview_collapsed && needs_animation()`.
   - When the window hides to tray, `app_shell` unmounts and automatically cancels all `set_interval` UI timers.
3. **Anti-Stall Collapsible Canvas Pattern**:
   - **NEVER** wrap `canvas()` inside NSH `collapsible().reveal(true)` (causes clip-rect and layout stalls when returning to the Studio tab).
   - Always mount `canvas()` inside an outer card `view()` gated by `when(move || !store::preview_collapsed(), ...)` and persist the last measured width in `store::state().preview_stage_w` (default `920.0`).

---

## 4. 3D Interactive Aquarium PC Chassis Specification (`src/ui/preview.rs` & `src/ui/preview_3d.rs`)

### Pure-Rust 3D Perspective Orbit Camera & Studio Lighting (`src/ui/preview_3d.rs`)

The chassis stage runs a pure-Rust native Direct2D 3D perspective engine (zero WebView2, zero external 3D runtime):

- **Right-Handed World Space** centered at the chassis origin `[-hx..+hx, -hy..+hy, -hz..+hz]`:
  - `+X`: Rear I/O wall (`-hx`) to Front panoramic glass wall (`+hx`)
  - `+Y`: Chassis base (`-hy`) to Top radiator roof (`+hy`)
  - `+Z`: Back motherboard wall (`-hz`) to Near tempered glass window (`+hz`)
- **`OrbitCamera::fit(stage_w, stage_h, half_extents, yaw, pitch)`**:
  - Default hero view: `DEFAULT_YAW = 0.42 rad` (`+24°`), `DEFAULT_PITCH = 0.23 rad` (`+13°`).
  - Full unconstrained `360°` yaw and clamped `pitch ∈ [-0.65, +1.05] rad` (`-37°..+60°`).
  - Auto-frames all 8 chassis corners plus extruded feet across widths (`260..1280pt`) and all `ChassisProportions` (`COMPACT`, `MID_TOWER`, `WIDE_SHOWCASE`) with zero zoom-pumping during horizontal turntable spins.
  - **`project_plane_affine`** / **`project_plane_upright`** (`|det| >= 0.03` grazing-angle guard + orientation normalization) compute the exact 2D Jacobian affine matrix `[a, b, c, d, 0, 0]` so 120mm fans, AIO rings, and the GPU `GEFORCE RTX` badge conform seamlessly to any 3D face orientation (falling back to 3D edge-on geometry at grazing angles).
  - **`shade_rgb(base_hex, normal, is_dark)`** applies 3-point studio Lambertian directional lighting (top-front-right key, cool left fill, rear-top rim) so faces smoothly shift tone while orbiting.
- **Automatic Dual-Theme Material System (`materials_for(is_dark)`)**:
  - **Light Mode (`is_dark == false`)**: Pure **Snow-White Panoramic Build** (`0xFFFFFF` / `0xF8FAFC` / `0xE2E8F0` powder-coated white chassis, silver-white ATX motherboard & VRM armor, pearl-white fan frames & frosted translucent blades, white RTX GPU shroud & silver backplate, white sleeved cables & AIO tubes) staged against a soft architectural cool-gray cyclorama (`0xEBF0F7` → `0xDCE4F0`) with `enhance_led_for_theme()` boosting pastel/white LED contrast on white frames.
  - **Dark Mode (`is_dark == true`)**: **Obsidian Black Panoramic Build** (`0x1E2738` / `0x101624` / `0x0B0F18`) against a deep obsidian studio vignette (`0x121A2B` → `0x06090F`).

### Default Compact Aquarium Rig & True 3D Depth Sorting

Three quick form-factor presets (`chassis_size_quick_pills()`) are persisted via `ChassisProportions`:
- **`COMPACT` (default)**: `width = 0.64`, `height = 0.88` (compact MATX panoramic aquarium tower)
- **`MID_TOWER`**: `width = 0.82`, `height = 1.05`
- **`WIDE_SHOWCASE`**: `width = 1.16`, `height = 1.08`

For a typical 6-fan + GPU rig (e.g., 1 rear exhaust fan + 5-fan splitter/hub bank + 1 NVIDIA GPU):
- **1 Rear Exhaust Fan** (`device_count <= 2`, slot 0): mounted flush on `-hx` interior wall.
- **5-Fan Auto-Split Bank** (`device_count >= 4`, slot 0): splits into **3 horizontal bottom-deck fans** on the PSU shroud deck + **2 right front-wall vertical intake fans** flush on `+hx`, all sharing unified physical 3D world radius (`~0.195`) with 25mm depth collars and double-sided/edge-on rendering.
- **Full 6-Face 3D RTX GPU** (`ZoneKind::Gpu`, slot 0): back-face culled extruded prism with top backplate vents, 3 underside spinning axial fans (visible when pitching down), sculpted front shroud with luminous ARGB lightbar + affine-projected `GEFORCE RTX` badge + 3D braided 12V-2x6 cable, right heatsink fins, and left PCIe bracket (toggleable to `GpuVertical` in layout edit footer).
- **Opaque Exterior/Interior Wall Flipping**: Orbiting behind the motherboard wall (`-Z`), rear I/O wall (`-X`), bottom plate (`-Y`), or PSU shroud fascia smoothly transitions from interior views to detailed exterior steel panels that occlude internal components; near-facing tempered glass panels (`+Z`, `+X`) render last with diagonal specular sheen and a chamfered pillarless seam.

### Pointer Interaction: 360° Orbit, Component Click, Camera HUD & Edit Layout

`interactive_chassis_stage` wraps `interactive_chassis_canvas` with a floating frosted bottom-right `camera_controls_hud` (memoized `33 ms` Auto-Orbit turntable toggle — off by default, automatically paused when minimized to tray, collapsed, or off-Studio — plus Reset View button and live degree readout while dragging):

1. **Priority 1 — Direct Chassis Edge / Corner Resize** (active when `can_use_resize_handles` is true — near hero view, never inverted from behind):
   - 3D projected segment hit-testing (`dist_to_segment`) on left, right, bottom, or bottom-right resize grips updates `live_props` at full frame rate and commits via `store::set_chassis_proportions()`.
2. **Priority 2 — 3D Orbit Drag vs. Component Click**:
   - In normal mode, pressing and dragging `>= 4.0pt` orbits `yaw` (`360°`) and `pitch` (`-37°..+60°`) smoothly (`Cursor::Grab` -> `Cursor::Grabbing`), automatically pausing Auto-Orbit.
   - Short clicks (`< 4.0pt` movement) run exact front-to-back 3D projected polygon hit-testing (`point_in_polygon`) to select `EditTarget::Zone(zone_id)` from any angle, or `EditTarget::Global` on empty space.
   - In `Edit Layout` mode (`store::preview_edit_layout()`), dragging a component converts screen coordinates via perspective ray-plane intersection (`cam.screen_to_norm`) and commits `ChassisSlotLayout` on release; dragging empty background still orbits the camera.

---

## 5. Core UX Flows & 4-Language i18n Rules

### Preview-Only Sandbox State Machine

```mermaid
stateDiagram-v2
    [*] --> LiveSync: Default startup (preview_only = false, draft = None)

    LiveSync --> LiveSync: Edit color, mode, or slider -> AuraEngine update and HW write
    LiveSync --> SandboxClean: Toggle Preview-Only ON

    SandboxClean --> SandboxDirty: Studio edit or Reset Default -> draft_config populated
    SandboxClean --> LiveSync: Toggle Preview-Only OFF

    SandboxDirty --> SandboxDirty: Further Studio edits -> local 30 FPS draft preview (0 HW writes)
    SandboxDirty --> SandboxClean: Click Apply to Hardware -> commit draft to AuraEngine
    SandboxDirty --> SandboxClean: Click Discard -> drop draft and refresh live frame
    SandboxDirty --> SandboxClean: Reset Default matches live config -> draft cleared
    SandboxDirty --> LiveSync: Toggle Preview-Only OFF -> discard draft and resume Live Sync
    SandboxDirty --> SandboxClean: Apply Preset from Presets or Tray -> commit preset and clear draft
```

### Color Studio 3-Stop Palette & 1-Click Reset Default

- **3-Stop Interactive Gradient Bar (`draw_palette3_bar`, `30pt` tall)**: Clicking the left / middle / right third (`frac < 0.33`, `< 0.67`, else) sets `store::set_color_slot(0 | 1 | 2)`. Slot tabs (`color_slot_tab`) automatically dim stops unused by the current `EffectMode` (`uses_primary_color`, `uses_secondary_color`, `uses_tertiary_color`).
- **NSH `color_picker()` Suite**: 2D HSB `color_area` (`144pt` tall) + `ColorSpace::Hsb` `ColorChannel::Hue` `color_slider` (`20pt`) + `#RRGGBB` `color_field` (`104×28pt`) + tabular `R · G · B` readout + 12 `COLOR_SWATCHES`.
- **1-Click Reset Default (`reset_preset_default_pill()`)**:
  - Highlighted in `accent_cyan` whenever `store::is_modified_from_preset_default()` returns `true` (comparing current scope effect and dual-zone GPU effect against the resolved canonical preset).
  - Resolves target baseline in priority order: for GPU zone `active_gpu_preset_id -> last_gpu_preset_id -> active_preset_id -> last_preset_id`; for Global/non-GPU `active_preset_id -> last_preset_id`; falls back to `EffectConfig::default()`.
  - Works identically in both Live Sync and Preview-Only Sandbox (clearing `draft_config` automatically if reset matches `live_cfg`).

### Async Spinning Refresh Device Button (`src/ui/controls.rs::refresh_devices_button`)

- Shared by `devices_page.rs` header and `settings_page.rs` Hardware Diagnostics card.
- Triggers `store::refresh_devices()` and switches icon wrapper via `when(store::is_refreshing, ...)` between `.animate_spin()` (border tinted `accent_cyan`) and `.animate_none()`.
- Backed by a `450 ms` minimum spin floor (`MIN_REFRESH_SPIN_DURATION`) so fast reconnects still give clear visual feedback without flickering.

### Devices Cooling Cards, Custom Preset Rename, Hotkey Recorder & Dedicated About Page

- **AIO Pump, PWM Duty, Idle Headers & `20°C..100°C` Curve Plots (`src/ui/devices_page.rs`)**:
  - `mb_fan_tile()` distinguishes pump headers (`AIO_PUMP`, `W_PUMP+`) with `ICON_AIO_PUMP`, a compact cyan `TelemetryPumpBadge` pill, and a cyan-to-violet bar (`ICON_FAN` and emerald-to-cyan for fans). When `MotherboardFanTelemetry.duty_pct` is present, it displays an adaptive `{pct}%` pill beside `{rpm} RPM` and drives the bar directly from PWM duty % (falling back to RPM ratio when absent).
  - Underneath the active fan grid (or standalone when all detected headers sit at 0 RPM), `idle_fan_headers_strip()` lists `TelemetrySnapshot.idle_fan_headers` as compact muted `{hdr} · 0 RPM` pills (`bg_surface()` + `border_subtle()`).
  - `bios_fan_curves_section()` renders merged WMI + 10-point Nuvoton SuperIO SmartFan IV profiles, switches its header badge to `BiosFanSuperIoBadge` whenever hardware curves (`header_id >= 100`) are present, uses `ICON_AIO_PUMP` / `ICON_FAN`, attaches a live `{rpm} RPM` (or `{rpm} RPM · {pct}%`) pill when a matching active header is spinning, and draws a `72px` pure `SourceOver` Direct2D plot across the full `20°C..100°C` x `0%..100%` domain (extending flat boundary fill horizontally while keeping node markers and point chips strictly on real BIOS control points).
- **Custom Preset Inline Rename (`src/ui/presets_page.rs`)**:
  - User-created custom preset cards (`!preset.is_builtin()`) expose an inline pencil edit button alongside Delete. Clicking enters inline rename mode with an auto-focused `input()` (`max_length = 48` / `MAX_CUSTOM_PRESET_NAME_LEN`, `select_text_on_focus`), confirm checkmark (`Enter`), and cancel button (`Escape`), delegating to `store::rename_preset()`. Built-in presets are non-editable.
- **Interactive Global Hotkey Recorder (`src/ui/settings_page.rs::global_hotkey_row`)**:
  - Placed in **Settings -> General** (`KeyCapture::All` while `store::is_hotkey_recording()` is true, `KeyCapture::None` otherwise; cleans up recording state on unmount). Clicking focuses the keycap pill and pauses the active OS hotkey; pressing any modifier + key (or standalone `F1`–`F24`) validates and saves immediately via `capture_hotkey_from_key_event()` + `store::set_global_hotkey()`, `Esc` cancels, `Backspace`/`Delete` clears and disables, and dedicated Clear / Reset (`Ctrl + Alt + L`) buttons appear when applicable. OS registration conflicts highlight the keycap and hint in `accent_amber`.
- **Dedicated About Page (`src/ui/about_page.rs`, 5th Sidebar Route `AppPage::About`)**:
  - Hero showcase card (`max_w(940pt)`) with a `64pt` framed emblem (`54pt` `assets/logo.png`), compile-time `v<CARGO_PKG_VERSION>`, MITNC-1.0 License badge, `Rust + Direct2D` badge, live architecture pill (`User-Mode` vs `PawnIO`), and quick action buttons (`GitHub`, `Releases`, `Issues`, `Copy URL`) powered by `store::open_external_url()` / `store::copy_repo_url()`.
  - Responsive 6-card Core Capabilities grid (`1 / 2 / 3` cols) and 4-tile Hardware Compatibility Matrix (`1 / 2` cols).
  - Responsive 2-column bottom row pairing the Project Details table (author `woodwhale (@Awoodwhale)`, repo `Awoodwhale/aura-studio`, MITNC-1.0 license, `Rust 2024 · NSH · Direct2D`, version, `%APPDATA%\AuraStudio\config.json`) with the Shortcuts & Community card displaying the **live dynamic global hotkey chip** (`store::global_hotkey_display()`), 3D orbit tip, and Preview Sandbox tip.

### 4-Language Localization Rules (`src/i18n.rs` & `src/engine/presets_catalog.rs`)

- **Supported Locales**: `Language::Auto` + 4 concrete `ResolvedLang` variants:
  - `ZhCn` (`zh-CN`, Simplified Chinese)
  - `EnUs` (`en-US`, English)
  - `ZhTw` (`zh-TW`, Traditional Chinese)
  - `JaJp` (`ja-JP`, Japanese)
- **Locale Resolution (`detect_system_lang()`)**: Reads NSH ambient `locale()` when inside the runtime (avoiding stale overrides via `NSH_LOCALE_OVERRIDDEN` / `NSH_LOCALE_RESET_PENDING`), falling back to Win32 `GetUserPreferredUILanguages(MUI_LANGUAGE_NAME)` -> `GetUserDefaultLocaleName` -> `LC_ALL`/`LC_MESSAGES`/`LANG` -> `EnUs`.
- **Exhaustive Test Gates**:
  - Every new `TextKey` MUST be added to `TextKey::ALL` and translated cleanly in all 4 arms of `tr()`.
  - Every preset, setup recipe, and parameter tip in `presets_catalog.rs` uses 4-language `LocalizedText` and is checked by `cargo test --lib` for zero empty or garbled copy.
