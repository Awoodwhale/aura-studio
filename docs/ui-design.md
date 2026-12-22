# UI/UX Design System & 3D Chassis Rendering Spec

Aura Studio uses a native **NSH `0.10.1` + Direct2D** desktop UI with adaptive Light/Dark surfaces, animated sidebar transitions, and a `< 1.5 ms/frame` interactive 3D aquarium PC chassis preview.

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
- **Global Text Size Scale (`FontScalePreset`)**: `Compact` (`92%`), `Standard` (`100%`, default), `Comfortable` (`108%`), and `Large` (`115%`), applied live across the entire tree via `set_font_scale(Some(scale.factor()))`.
- **Live Typography Specimen Preview**: A surface preview strip at the top of the Typography card renders a localized headline and tabular telemetry body string (`AIO_PUMP 1,692 RPM · 46.5°C · #00F0FF`) in the currently active global font and scale.
- **Custom System Fonts & Local File Import**:
  - **System Font Picker**: `fonts::list_installed_system_fonts()` enumerates Windows DirectWrite families once into a `OnceLock` cache, excludes vertical `@`-prefixed, symbol, icon, novelty, and legacy bitmap-era faces, and pins curated modern/CJK/developer fonts to the top. The collapsible picker provides live case-insensitive search (capped at 60 chips inside a `210pt` `scroll()` view), rendering each chip in its own real typeface.
  - **Local File Import**: Supports `.ttf`, `.otf`, `.ttc`, `.woff`, and `.woff2` files up to `64 MiB` (`MAX_CUSTOM_FONT_BYTES`) via native `pick_paths` and dynamic `register_font(bytes)`.
- **DirectWrite CJK Weight Hierarchy**: Standard UI emphasis (headings, navigation items, buttons, badges, effect tiles, and card labels) uses `FontWeight::MEDIUM` (`500`) instead of `FontWeight::SEMIBOLD` (`600`). Because `Noto Sans SC` omits a `600` face, DirectWrite snaps `600` up to `700` bold and bloats 12-14px CJK strokes, whereas `500` resolves cleanly to `500` Medium on `Noto Sans SC` and `600` SemiBold on `Segoe UI Variable Text`. `FontWeight::BOLD` (`700`) is reserved exclusively for pure-numeric telemetry KPI readouts and pure-Latin brand wordmarks (`Aura Studio`, `GEFORCE RTX`).
- **Dynamic Canvas Fonts**: All Direct2D `canvas()` labels (`preview.rs` 3D chassis labels, resize proportion pill, and `GEFORCE RTX` badge; `devices_page.rs` BIOS fan curve axis ticks) consume `store::canvas_font_spec(...)` so canvas text tracks typography changes live.

---

## 2. App Shell Layout & Responsive Specification

### Window Chrome & Unified 40pt Titlebar (`src/lib.rs`, `src/ui/titlebar.rs`)

- **Desktop Window**: Default `1240×820`, minimum `760×540`, `TitleBarStyle::Hidden`, `height = 40.0pt`, `TitleBarControls::System` (retains native Windows 11 rounded corners, shadow, resize borders, Aero Snap / Snap Layouts, and Segoe Fluent caption buttons).
- **Titlebar Anatomy (`40.0pt` tall, `border_b_1`)**:
  1. **Left Brand Lockup** (width tracks sidebar `220px <-> 64px` with `pl(9.0)`):
     - Fixed `46px` emblem slot (centered at `x = 32px`, aligning vertically with sidebar icons) renders `app_logo_image(24.0)` from compile-time embedded `assets/logo.png` (`256×256`, RFC 4648 Base64 cached in `OnceLock` `DATA_URI`).
     - `BrandName` (`text_sm`, `FontWeight::MEDIUM`) smoothly fades opacity (`180 ms`, ease-out) when collapsing to `64px`.
  2. **Center-Left Active Page Heading**: Current route label (`NavLightingStudio` / `NavPresets` / `NavDevicesFans` / `NavSettings`) in `text_sm` medium (`500`).
  3. **Right Quick Controls** (`.window_drag(false)`, placed immediately left of Win11 caption buttons):
     - **`active_mode_pill()`**: `h(26pt)`, `max_w(220pt)`, `rounded_full`, clicks navigate to `AppPage::Presets`. Displays active preset/mode icon (`13pt`) + live `7pt` primary color dot + localized active preset name or effect mode name (or `PreviewLightsOff` when powered off).
     - **`master_power_pill()`**: `h(26pt)`, `rounded_full`, toggles `store::toggle_power()`. Displays power icon (`13pt`) + `BtnMasterPower` + `6pt` status dot (`accent_emerald` when on, `text_muted` when off).

### Collapsible Left Navigation Sidebar (`src/ui/sidebar.rs`)

- **Geometry**: `SIDEBAR_EXPANDED_W = 220.0` <-> `SIDEBAR_COLLAPSED_W = 64.0`. Persisted in `AppConfig::sidebar_collapsed`.
- **Layout Animation Curves (`toggle_sidebar_animated()`)**: Invokes `animate_layout(LayoutAnimation { ... })` immediately before calling `store::toggle_sidebar_collapsed()`:
  - **`update`** (width resize): `LayoutCurve::EaseInEaseOut`, **`240.0 ms`**
  - **`create`** (incoming footer controls): `LayoutCurve::EaseOut`, `LayoutProperty::Opacity`, **`210.0 ms`**, `delay_ms: 45.0`
  - **`delete`** (outgoing footer controls): `LayoutCurve::EaseIn`, `LayoutProperty::Opacity`, **`140.0 ms`**, `delay_ms: 0.0`
- **Navigation Items (`h(42.0)`, `rounded(9.0)`)**:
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
| `src/ui/presets_page.rs` | Curated 86-Preset Gallery (`responsive_preset_cols`) | `< 560pt` -> `2` cols; `< 840pt` -> `3` cols; `< 1260pt` -> `4` cols; `>= 1260pt` -> `5` cols |
| `src/ui/presets_page.rs` | Setup Recipes Grid (`8` recipes) | `< 700pt` -> `1` col; `>= 700pt` -> `2` cols |
| `src/ui/presets_page.rs` | Parameter Tips Grid (`5` tips) | `< 620pt` -> `1` col; `< 940pt` -> `2` cols; `>= 940pt` -> `3` cols |
| `src/ui/devices_page.rs` | GPU KPI Metric Tiles (Temp / Load / Power / VRAM) | `< 640pt` -> `2` cols (`2×2`); `>= 640pt` -> `4` cols |
| `src/ui/devices_page.rs` | Motherboard / Case Fan & AIO Pump Tiles (+ idle headers strip) | `< 620pt` -> `1` col; `>= 620pt` -> `2` cols |
| `src/ui/devices_page.rs` | BIOS / SuperIO Fan Curve Cards | `< 740pt` -> `1` col; `>= 740pt` -> `2` cols |
| `src/ui/devices_page.rs` | CPU & Memory Telemetry Cards | `< 680pt` -> `1` col; `>= 680pt` -> `2` cols |
| `src/ui/settings_page.rs` | Typography Curated Font Preset Cards (`5` presets) | `< 460pt` -> `1` col; `< 740pt` -> `2` cols; `>= 740pt` -> `3` cols |
| `src/ui/settings_page.rs` | Typography System Font Picker Grid (inside `210pt` scroll) | `< 500pt` -> `1` col; `< 760pt` -> `2` cols; `>= 760pt` -> `3` cols |
| `src/ui/settings_page.rs` | About Showcase Core Highlights Grid (`4` tiles) | `< 620pt` -> `1` col; `>= 620pt` -> `2` cols |

---

## 3. Direct2D Canvas Performance Law (`< 1.5 ms/frame`)

1. **Strictly `SourceOver` Fast Path**:
   - All `canvas()` painters (`preview.rs`, `studio_page.rs`, `presets_page.rs`) MUST render exclusively using vector polygons, rounded rects, arcs, ellipses, and linear/radial `CanvasGradient`s under default `SourceOver` compositing.
   - **FORBIDDEN inside `canvas()`**: `Composite::Lighter` (additive blending) and `.shadow()` (Gaussian blur filter). On Windows 11 Direct2D, either causes multi-millisecond GPU stalls and DWM frame drops.
2. **Zero-Idle GPU Redraw Discipline**:
   - `presets_page.rs`, `devices_page.rs`, `settings_page.rs`, and `draw_collapsed_ambient_ribbon()` (`preview.rs`) MUST NEVER read `s.frame` (`LiveFrameSnapshot`).
   - `store::refresh_frame_if_needed()` early-returns unless `main_open && page == AppPage::Studio && !preview_collapsed && needs_animation()`.
   - When the window hides to tray, `app_shell` unmounts and automatically cancels all `set_interval` UI timers.
3. **Anti-Stall Collapsible Canvas Pattern**:
   - **NEVER** wrap `canvas()` inside NSH `collapsible().reveal(true)` (causes clip-rect and layout stalls when returning to the Studio tab).
   - Always mount `canvas()` inside an outer card `view()` gated by `when(move || !store::preview_collapsed(), ...)` and persist the last measured width in `store::state().preview_stage_w` (default `920.0`).

---

## 4. 3D Interactive Aquarium PC Chassis Specification (`src/ui/preview.rs`)

### Oblique Cabinet Projection & `ChassisMetrics`

The chassis stage uses a deterministic right-receding oblique cabinet projection from normalized depth `z ∈ [0.0, 1.0]` (front glass to back motherboard wall):

```text
proj(x, y, z) = (ox + x + z * depth_x,  oy + y - z * depth_y)
```

Derived metrics in `ChassisMetrics::compute(stage_w, stage_h, props)`:

| Metric | Formula | Range / Default (`COMPACT`: `0.64 × 0.88`) |
| :--- | :--- | :--- |
| `BASE_STAGE_H`, `BASE_BODY_L` | Constants | `324.0pt`, `445.0pt` |
| `stage_h` (`stage_height_for_props`) | `(324.0 * props.height.clamp(0.78, 1.32)).clamp(256.0, 428.0)` | `285.12pt` (Compact) |
| `case_h` | `(stage_h - 76.0).clamp(176.0, 344.0)` | `176.0 .. 344.0pt` |
| `depth_x` | `(case_h * 0.25).clamp(42.0, 74.0)` | Oblique horizontal extrusion |
| `depth_y` | `(depth_x * 0.34).clamp(14.0, 25.0)` | Oblique vertical rise (~`18.8°`) |
| `body_l` | `(445.0 * props.width.clamp(0.58, 1.35)).clamp(232.0, stage_w - depth_x - 44.0)` | Scales smoothly with width preset or edge drag |
| `ox`, `oy` | `ox = (stage_w - (body_l + depth_x)) * 0.5`, `oy = 18.0 + depth_y` | Horizontally centered in stage |
| `shroud_h` | `(case_h * 0.135).clamp(26.0, 42.0)` | Lower PSU shroud height |
| Interior normalized space | `nx ∈ [0.08, 0.92]` -> `[left_x, right_x]`, `ny ∈ [0.10, 0.90]` -> `[top_y, bot_y]` | Exact invertible `norm_to_screen` / `screen_to_norm` |

### Unified 120mm Physical Fan Scale & Affine Perspective Matrices

To guarantee that rear, bottom-deck, top-radiator, and right-side-wall 120mm fans all appear physically identical in diameter (`< 0.5pt` tolerance enforced by unit test `all_components_stay_inside_canvas_across_widths_and_mounts`):

```rust
// Unified 120mm radius shared across every fan orientation:
fn standard_fan_radius(m: &ChassisMetrics) -> f32 {
    let by_h = (m.case_h * 0.112).clamp(21.0, 30.5);
    let by_depth = ((m.depth_x * 0.44) / 0.56).clamp(21.0, 30.5);
    by_h.min(by_depth)
}
```

| Matrix Constant / Function | 2D Affine `[a, b, c, d, e, f]` | Usage & Geometric Guarantee |
| :--- | :--- | :--- |
| `MATRIX_HORIZ_DECK` | `[0.96, 0.0, -0.44, 0.48, 0.0, 0.0]` | Horizontal top-radiator & bottom PSU-shroud deck fans. Unforeshortened X scale `0.96` matches vertical side-wall Y scale `0.96` 1:1. |
| `matrix_wall_side_angled(m)` | `[sx, -sx * slope, 0.0, 0.96, 0.0, 0.0]` where `sx = 0.56`, `slope = (depth_y / depth_x).clamp(0.24, 0.42)` | Rear exhaust (`FanRear`), front (`FanFront`), and right-side panoramic glass wall (`FanAutoSplitTopSide` group 1) fans aligned flush with the chassis oblique edge `(depth_x, -depth_y)`. |
| `MATRIX_IDENTITY` | `[1.0, 0.0, 0.0, 1.0, 0.0, 0.0]` | Flat motherboard-tray mounted fan bank (`FanSide`). |

### Default Compact Aquarium Rig & Painter's Z-Order

Three quick form-factor presets (`chassis_size_quick_pills()`) are persisted via `ChassisProportions`:
- **`COMPACT` (default)**: `width = 0.64`, `height = 0.88` (compact MATX panoramic aquarium tower)
- **`MID_TOWER`**: `width = 0.82`, `height = 1.05`
- **`WIDE_SHOWCASE`**: `width = 1.16`, `height = 1.08`

For a typical 6-fan + GPU rig (e.g., 1 rear exhaust fan + 5-fan splitter/hub bank + 1 NVIDIA GPU):
- **1 Rear Exhaust Fan** (`device_count <= 2`, slot 0): `FanRear` at `(0.09, 0.42)` using `matrix_wall_side_angled(m)`.
- **5-Fan Auto-Split Bank** (`device_count >= 4`, slot 0): `FanAutoSplitTopSide` anchored at `(0.46, 0.88)` splits into **3 horizontal bottom-deck fans** (`group = 0`, `MATRIX_HORIZ_DECK`) + **2 right side-wall vertical intake fans** (`group = 1`, `matrix_wall_side_angled(m)`, centered flush on the right oblique wall `z = 0.50`).
- **Mid Horizontal GPU** (`ZoneKind::Gpu`, slot 0): `GpuHorizontal` at `(0.41, 0.56)` (toggleable to `GpuVertical` in layout edit footer).

**Shared Solver & Painter's Order (`compute_zone_placements`)**: Both rendering and hit-testing consume the exact same `Vec<ResolvedZonePlacement>` sorted back-to-front by `(z_order, zone_index)`:
1. `Motherboard` (`z_order = 1`)
2. `Ram` (`z_order = 2`)
3. `CaseFan` (`z_order = 3`)
4. `AioPump` (`z_order = 4`)
5. `LedStrip` (`z_order = 5`)
6. `GpuHorizontal` / `GpuVertical` (`z_order = 6`)

### Pointer Hit-Testing: Edge Resize & Drag-to-Reposition

`interactive_chassis_canvas` handles pointer events in strict priority order:

1. **Priority 1 — Direct Chassis Edge / Corner Resize (active anytime)**:
   - `hit_test_resize_edge(&m, mx, my)` checks:
     - `ResizeEdge::BottomRight`: within `±16.0pt` of `(ox + body_l + depth_x * 0.72, oy + case_h - depth_y * 0.25)` -> `Cursor::NwseResize`
     - `ResizeEdge::Left`: within `±13.0pt` of `ox` -> `Cursor::EwResize`
     - `ResizeEdge::Right`: within `±13.0pt` of `ox + body_l + depth_x` -> `Cursor::EwResize`
     - `ResizeEdge::Bottom`: within `±12.0pt` of `oy + case_h` -> `Cursor::NsResize`
   - Dragging updates local `live_props` (`ChassisProportions::clamped(next_w, next_h)`) at full frame rate; releasing commits via `store::set_chassis_proportions()`.
2. **Priority 2 — Component Selection & Layout Dragging**:
   - `hit_test_placements(&placements, mx, my)` iterates `placements.iter().rev()` (front-to-back) across each placement's `hit_boxes`.
   - Clicking a component selects `EditTarget::Zone(zone_id)`; clicking empty studio background selects `EditTarget::Global`.
   - When `store::preview_edit_layout()` is active (`Cursor::Grab` -> `Cursor::Grabbing`), dragging converts screen coordinates via `m.screen_to_norm(mx - off_x, my - off_y)` into `live_drag_pos`, and releasing persists `ChassisSlotLayout::clamped(nx, ny, mount)` via `store::set_zone_layout()`.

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

### Devices Cooling Cards & Settings -> About Open-Source Showcase

- **AIO Pump, PWM Duty & Idle Headers (`src/ui/devices_page.rs`)**:
  - `mb_fan_tile()` distinguishes pump headers (`AIO_PUMP`, `W_PUMP+`) with `ICON_AIO_PUMP`, a compact cyan `TelemetryPumpBadge` pill, and a cyan-to-violet bar (`ICON_FAN` and emerald-to-cyan for fans). When `MotherboardFanTelemetry.duty_pct` is present, it displays an adaptive `{pct}%` pill beside `{rpm} RPM` and drives the bar directly from PWM duty % (falling back to RPM ratio when absent).
  - Underneath the active fan grid (or standalone when all detected headers sit at 0 RPM), `idle_fan_headers_strip()` lists `TelemetrySnapshot.idle_fan_headers` as compact muted `{hdr} · 0 RPM` pills (`bg_surface()` + `border_subtle()`).
  - `bios_fan_curves_section()` renders merged WMI + SuperIO profiles, switches its header badge to `BiosFanSuperIoBadge` whenever hardware curves (`header_id >= 100`) are present, uses `ICON_AIO_PUMP` / `ICON_FAN`, and attaches a live `{rpm} RPM` (or `{rpm} RPM · {pct}%`) pill in each curve card's metadata row when a matching active header is spinning.
- **Settings -> About Open-Source Showcase (`src/ui/settings_page.rs::about_card`)**:
  - Hero header with `48pt` embedded emblem, version + Open-Source pills, tagline, and quick action buttons (`GitHub`, `Releases`, `Issues`) powered by `store::open_external_url()`.
  - Responsive 2-column (`1-col` `< 620pt`) 4-tile core highlights grid covering Pure Rust engine, ARGB + GPU sync, 3D aquarium preview, and Anti-Cheat safe user-mode architecture.
  - Structured project info table with author link (`@Awoodwhale`), clickable repository link paired with a 1-click Copy URL button (`store::copy_repo_url()`), runtime stack summary, and live telemetry mode indicator (User-Mode vs PawnIO).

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
