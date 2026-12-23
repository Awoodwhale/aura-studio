//! Pure-Rust 3D math, orbit perspective camera, studio Lambertian lighting, and dual-theme
//! material system powering the native Direct2D 3D PC chassis visualizer.
//!
//! Coordinate System (Right-Handed World Space centered at the PC chassis origin):
//! - `+X`: Rear I/O wall (`-hx`) -> Front panoramic glass wall (`+hx`)
//! - `+Y`: Chassis base (`-hy`) -> Top radiator roof (`+hy`)
//! - `+Z`: Back motherboard wall (`-hz`) -> Near tempered glass window (`+hz`)

use std::f32::consts::TAU;

use nsh_core::prelude::Rgba;

use crate::engine::config::ChassisProportions;
use crate::ui::theme::{self, rgb_u8, rgba_u8};

/// Default front-right 3/4 panoramic hero azimuth (~ +24 deg).
pub const DEFAULT_YAW: f32 = 0.42;
/// Default slightly elevated product-photography pitch (~ +13 deg looking down).
pub const DEFAULT_PITCH: f32 = 0.23;
/// Minimum camera elevation (~ -37 deg, looking up at underside GPU fans).
pub const MIN_PITCH: f32 = -0.65;
/// Maximum camera elevation (~ +60 deg, looking down at top radiator roof).
pub const MAX_PITCH: f32 = 1.05;
/// Extruded chassis foot height below `-hy` in world units.
pub const FOOT_HEIGHT: f32 = 0.075;

// ===========================================================================
// 1. 3D Vector Math
// ===========================================================================

/// Lightweight 3D floating-point vector for pure-Rust software projection and lighting.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0, z: 0.0 };
    pub const X: Self = Self { x: 1.0, y: 0.0, z: 0.0 };
    pub const Y: Self = Self { x: 0.0, y: 1.0, z: 0.0 };
    pub const Z: Self = Self { x: 0.0, y: 0.0, z: 1.0 };
    pub const NEG_X: Self = Self { x: -1.0, y: 0.0, z: 0.0 };
    pub const NEG_Y: Self = Self { x: 0.0, y: -1.0, z: 0.0 };
    pub const NEG_Z: Self = Self { x: 0.0, y: 0.0, z: -1.0 };

    #[inline]
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    #[inline]
    pub fn add(self, o: Self) -> Self {
        Self::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }

    #[inline]
    pub fn sub(self, o: Self) -> Self {
        Self::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }

    #[inline]
    pub fn scale(self, s: f32) -> Self {
        Self::new(self.x * s, self.y * s, self.z * s)
    }

    #[inline]
    pub fn neg(self) -> Self {
        Self::new(-self.x, -self.y, -self.z)
    }

    #[inline]
    pub fn dot(self, o: Self) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }

    #[inline]
    pub fn cross(self, o: Self) -> Self {
        Self::new(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }

    #[inline]
    pub fn length_sq(self) -> f32 {
        self.dot(self)
    }

    #[inline]
    pub fn length(self) -> f32 {
        self.length_sq().sqrt()
    }

    #[inline]
    pub fn normalize(self) -> Self {
        let len = self.length();
        if len > 1e-6 {
            self.scale(1.0 / len)
        } else {
            Self::Z
        }
    }

    #[inline]
    pub fn lerp(self, o: Self, t: f32) -> Self {
        Self::new(
            self.x + (o.x - self.x) * t,
            self.y + (o.y - self.y) * t,
            self.z + (o.z - self.z) * t,
        )
    }
}

/// Screen-space projection result for a 3D world point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProjectedPoint {
    pub x: f32,
    pub y: f32,
    /// Camera-space distance along the view axis (smaller = closer to viewer).
    pub depth: f32,
    /// Local pixel-per-world-unit perspective scale factor (`focal / depth`).
    pub scale: f32,
}

// ===========================================================================
// 2. Chassis World Proportions & Auto-Framed 3D Orbit Camera
// ===========================================================================

/// Compute balanced dual-chamber panoramic PC chassis world half-extents `(hx, hy, hz)`.
#[inline]
pub fn chassis_half_extents(props: ChassisProportions) -> Vec3 {
    let w = props.width.clamp(0.58, 1.35);
    let h = props.height.clamp(0.78, 1.32);
    let hx = 0.24 + 0.86 * w;
    let hy = 0.24 + 0.48 * h;
    let hz = 0.34 + 0.14 * h;
    Vec3::new(hx, hy, hz)
}

/// World-space Y height of the top PSU shroud deck inside `[-hy, +hy]`.
#[inline]
pub fn shroud_deck_y(half: Vec3) -> f32 {
    let shroud_h = (half.y * 2.0) * 0.145;
    -half.y + shroud_h
}

/// Shortest signed angular distance between two angles in radians (`[-PI, +PI]`).
#[inline]
pub fn angle_diff_rad(a: f32, b: f32) -> f32 {
    let d = (a - b).rem_euclid(TAU);
    if d > std::f32::consts::PI {
        d - TAU
    } else {
        d
    }
}

/// True when the orbit camera is effectively at the default 3/4 panoramic hero angle.
#[inline]
pub fn is_default_camera_view(yaw: f32, pitch: f32) -> bool {
    angle_diff_rad(yaw, DEFAULT_YAW).abs() < 0.015 && (pitch - DEFAULT_PITCH).abs() < 0.015
}

/// True when camera is close enough to default hero view for direct edge-resize handles.
#[inline]
pub fn is_near_default_camera_view(yaw: f32, pitch: f32) -> bool {
    angle_diff_rad(yaw, DEFAULT_YAW).abs() < 0.22 && (pitch - DEFAULT_PITCH).abs() < 0.18
}

/// Perspective 3D orbit camera that automatically frames any chassis size cleanly inside
/// the canvas across full 360-degree yaw and `-37..+60 deg` pitch without clipping.
#[derive(Debug, Clone, Copy)]
pub struct OrbitCamera {
    pub yaw: f32,
    pub pitch: f32,
    pub dist: f32,
    pub focal: f32,
    pub center_x: f32,
    pub center_y: f32,
    pub stage_w: f32,
    pub stage_h: f32,
    pub half_extents: Vec3,
    pub eye: Vec3,
    pub eye_dir: Vec3,
    pub right: Vec3,
    pub cam_up: Vec3,
    pub forward: Vec3,
}

impl OrbitCamera {
    /// Construct and auto-fit an orbit camera for `(stage_w, stage_h, half_extents, yaw, pitch)`.
    pub fn fit(
        stage_w: f32,
        stage_h: f32,
        half_extents: Vec3,
        yaw: f32,
        pitch: f32,
    ) -> Self {
        let w = stage_w.max(260.0);
        let h = stage_h.max(240.0);
        let pitch = pitch.clamp(MIN_PITCH, MAX_PITCH);
        let (sp, cp) = pitch.sin_cos();
        let (sy, cy) = yaw.sin_cos();

        let eye_dir = Vec3::new(cp * sy, sp, cp * cy);
        let forward = eye_dir.neg();
        let right = Vec3::new(cy, 0.0, -sy);
        let cam_up = Vec3::new(-sp * sy, cp, -sp * cy);

        let bound_r = Vec3::new(
            half_extents.x + 0.05,
            half_extents.y + FOOT_HEIGHT + 0.04,
            half_extents.z + 0.05,
        )
        .length();
        // ~32-degree studio product-photography lens distance (natural parallax, minimal distortion)
        let dist = (bound_r * 4.55).max(3.6);
        let eye = eye_dir.scale(dist);

        let center_x = w * 0.5;
        let center_y = h * 0.49;
        let avail_w = (w * 0.5 - 20.0).max(80.0);
        let avail_h = (center_y - 16.0).min(h - center_y - 16.0).max(60.0);

        // Baseline hero focal keeps 360-degree horizontal turntable orbits rock-steady with zero zoom-pumping
        let r_xz = (half_extents.x * half_extents.x + half_extents.z * half_extents.z).sqrt() + 0.04;
        let hero_half_y = (half_extents.y + FOOT_HEIGHT * 0.55) * 0.968 + r_xz * 0.250;
        let near_d_hero = (dist - r_xz * 0.62).max(1.2);
        let focal_hero = (avail_h * near_d_hero / hero_half_y.max(0.2))
            .min(avail_w * near_d_hero / r_xz.max(0.2));

        // Exact 8-corner safety clamp guarantees zero overflow at steep pitches or narrow widths
        let pad_x = half_extents.x + 0.05;
        let pad_y_top = half_extents.y + 0.045;
        let pad_y_bot = -(half_extents.y + FOOT_HEIGHT + 0.035);
        let pad_z = half_extents.z + 0.05;

        let mut max_ux = 1e-4_f32;
        let mut max_uy = 1e-4_f32;
        for &sx in &[-pad_x, pad_x] {
            for &sy_c in &[pad_y_bot, pad_y_top] {
                for &sz in &[-pad_z, pad_z] {
                    let pt = Vec3::new(sx, sy_c, sz);
                    let d = (dist - pt.dot(eye_dir)).max(0.45);
                    let ux = pt.dot(right).abs() / d;
                    let uy = pt.dot(cam_up).abs() / d;
                    if ux > max_ux {
                        max_ux = ux;
                    }
                    if uy > max_uy {
                        max_uy = uy;
                    }
                }
            }
        }
        let focal_safe = (avail_w / max_ux).min(avail_h / max_uy);
        let focal = focal_hero.min(focal_safe).max(80.0);

        Self {
            yaw,
            pitch,
            dist,
            focal,
            center_x,
            center_y,
            stage_w: w,
            stage_h: h,
            half_extents,
            eye,
            eye_dir,
            right,
            cam_up,
            forward,
        }
    }

    /// Project a 3D world point to 2D canvas coordinates plus depth & perspective scale.
    #[inline]
    pub fn project(&self, p: Vec3) -> ProjectedPoint {
        let depth = (self.dist - p.dot(self.eye_dir)).max(0.25);
        let scale = self.focal / depth;
        let x = self.center_x + p.dot(self.right) * scale;
        let y = self.center_y - p.dot(self.cam_up) * scale;
        ProjectedPoint { x, y, depth, scale }
    }

    /// Shorthand projecting a 3D point directly to screen `(x, y)`.
    #[inline]
    pub fn project_xy(&self, p: Vec3) -> (f32, f32) {
        let pr = self.project(p);
        (pr.x, pr.y)
    }

    /// Project a 3D quad `[Vec3; 4]` directly to screen-space vertices.
    #[inline]
    pub fn project_quad(&self, pts: [Vec3; 4]) -> [(f32, f32); 4] {
        [
            self.project_xy(pts[0]),
            self.project_xy(pts[1]),
            self.project_xy(pts[2]),
            self.project_xy(pts[3]),
        ]
    }

    /// Exact perspective facing cosine `dot(outward_normal, normalize(eye - face_center))`.
    /// Positive means the camera sees the front/outward side of the plane.
    #[inline]
    pub fn face_facing(&self, face_center: Vec3, outward_normal: Vec3) -> f32 {
        outward_normal.dot(self.eye.sub(face_center).normalize())
    }

    /// Compute the exact 2D Jacobian affine matrix `[a, b, c, d, 0, 0]` and projected
    /// `(sx, sy, depth)` mapping local 2D plane coordinates `(lx, ly)` of radius `local_r`
    /// onto a 3D plane spanned by `(u_axis, v_axis)` of world radius `world_r` at `center`.
    ///
    /// Apply via `painter.save().translate(sx, sy).transform(mat)` so any circular 120mm
    /// fan, GPU face, AIO ring, or badge typography conforms seamlessly to any 3D orientation.
    #[inline]
    pub fn project_plane_affine(
        &self,
        center: Vec3,
        u_axis: Vec3,
        v_axis: Vec3,
        local_r: f32,
        world_r: f32,
    ) -> ([f32; 6], f32, f32, f32) {
        let p0 = self.project(center);
        let inv_d = 1.0 / p0.depth.max(0.25);
        let cx_cam = center.dot(self.right);
        let cy_cam = center.dot(self.cam_up);
        let k = (world_r / local_r.max(1e-4)) * p0.scale;

        let du_e = u_axis.dot(self.eye_dir) * inv_d;
        let dv_e = v_axis.dot(self.eye_dir) * inv_d;

        let a = k * (u_axis.dot(self.right) + cx_cam * du_e);
        let b = -k * (u_axis.dot(self.cam_up) + cy_cam * du_e);
        let c = k * (v_axis.dot(self.right) + cx_cam * dv_e);
        let d = -k * (v_axis.dot(self.cam_up) + cy_cam * dv_e);

        ([a, b, c, d, 0.0, 0.0], p0.x, p0.y, p0.depth)
    }

    /// Variant of [`Self::project_plane_affine`] that rejects near-singular grazing planes
    /// (`|det| < 0.03`) and normalizes negative-determinant flips so local 2D graphics stay upright.
    #[inline]
    pub fn project_plane_upright(
        &self,
        center: Vec3,
        u_axis: Vec3,
        v_axis: Vec3,
        local_r: f32,
        world_r: f32,
    ) -> Option<([f32; 6], f32, f32)> {
        let (mut mat, sx, sy, _) =
            self.project_plane_affine(center, u_axis, v_axis, local_r, world_r);
        let det = mat[0] * mat[3] - mat[1] * mat[2];
        if !det.is_finite() || det.abs() < 0.03 {
            return None;
        }
        if det < 0.0 {
            mat[0] = -mat[0];
            mat[1] = -mat[1];
        }
        Some((mat, sx, sy))
    }

    /// Map normalized interior coordinates `(nx ∈ [0.08..0.92], ny ∈ [0.10..0.90])` to 3D world space.
    #[inline]
    pub fn norm_to_world(&self, nx: f32, ny: f32, z: f32) -> Vec3 {
        let u = ((nx.clamp(0.08, 0.92) - 0.08) / 0.84).clamp(0.0, 1.0);
        let v = ((ny.clamp(0.10, 0.90) - 0.10) / 0.80).clamp(0.0, 1.0);
        let deck_y = shroud_deck_y(self.half_extents);
        let y_top = self.half_extents.y - 0.07;
        let y_bot = deck_y + 0.05;
        let wx = -self.half_extents.x * 0.90 + u * (self.half_extents.x * 1.80);
        let wy = y_top - v * (y_top - y_bot);
        Vec3::new(wx, wy, z)
    }

    /// Project normalized interior coordinates `(nx, ny)` on the mid-chamber plane `z = 0` to screen `(sx, sy)`.
    #[inline]
    pub fn norm_to_screen(&self, nx: f32, ny: f32) -> (f32, f32) {
        self.project_xy(self.norm_to_world(nx, ny, 0.0))
    }

    /// Exact perspective ray-plane intersection mapping screen `(sx, sy)` back to normalized `(nx, ny)`
    /// on the `z = 0` interior plane (with graceful fallback when viewing nearly edge-on).
    #[inline]
    pub fn screen_to_norm(&self, sx: f32, sy: f32) -> (f32, f32) {
        let ux = (sx - self.center_x) / self.focal.max(1.0);
        let uy = -(sy - self.center_y) / self.focal.max(1.0);
        let ray = self
            .forward
            .add(self.right.scale(ux))
            .add(self.cam_up.scale(uy));

        let hit = if ray.z.abs() > 0.08 && self.eye.z.abs() > 0.12 {
            let t = -self.eye.z / ray.z;
            if t > 0.2 {
                self.eye.add(ray.scale(t))
            } else {
                self.right.scale(ux * self.dist).add(self.cam_up.scale(uy * self.dist))
            }
        } else {
            // Edge-on fallback: project directly onto camera-aligned plane through origin
            self.right.scale(ux * self.dist).add(self.cam_up.scale(uy * self.dist))
        };

        let deck_y = shroud_deck_y(self.half_extents);
        let y_top = self.half_extents.y - 0.07;
        let y_bot = deck_y + 0.05;
        let span_x = (self.half_extents.x * 1.80).max(0.1);
        let span_y = (y_top - y_bot).max(0.1);

        let u = ((hit.x + self.half_extents.x * 0.90) / span_x).clamp(0.0, 1.0);
        let v = ((y_top - hit.y) / span_y).clamp(0.0, 1.0);
        (0.08 + u * 0.84, 0.10 + v * 0.80)
    }
}

// ===========================================================================
// 3. Studio 3-Point Lambertian Directional Lighting & Color Utilities
// ===========================================================================

/// Extract `[r, g, b]` bytes from a 24-bit `0xRRGGBB` literal.
#[inline]
pub const fn unpack_rgb(hex: u32) -> [u8; 3] {
    [
        ((hex >> 16) & 0xFF) as u8,
        ((hex >> 8) & 0xFF) as u8,
        (hex & 0xFF) as u8,
    ]
}

/// Average RGB brightness `0..=255` for a 24-bit `0xRRGGBB` color.
#[inline]
pub const fn rgb_luminance(hex: u32) -> u8 {
    let [r, g, b] = unpack_rgb(hex);
    (((r as u16) + (g as u16) + (b as u16)) / 3) as u8
}

/// Real-time 3-point photography-studio Lambertian shading returning `[r, g, b]`.
///
/// Uses a warm-neutral top-front-right softbox key light, a cool soft left fill bounce,
/// and a subtle back-top architectural rim light so every face smoothly transitions in
/// brightness as the user orbits the chassis 360 degrees.
#[inline]
pub fn shade_rgb_u8(base_hex: u32, normal: Vec3, is_dark: bool) -> [u8; 3] {
    let n = normal.normalize();

    // Normalized 3-point studio light directions
    const KEY_DIR: Vec3 = Vec3::new(0.5035, 0.6592, 0.5588);
    const FILL_DIR: Vec3 = Vec3::new(-0.8027, 0.3122, 0.5082);
    const RIM_DIR: Vec3 = Vec3::new(-0.3446, 0.5416, -0.7670);

    let key = n.dot(KEY_DIR).max(0.0);
    let fill = n.dot(FILL_DIR).max(0.0);
    let rim = n.dot(RIM_DIR).max(0.0);

    let (amb, kg, fg, rg) = if is_dark {
        (
            [0.46_f32, 0.48, 0.54],
            [0.68_f32, 0.67, 0.65],
            [0.24_f32, 0.27, 0.32],
            [0.22_f32, 0.25, 0.30],
        )
    } else {
        // Tuned for Snow-White powder-coated steel: bright luminous whites on lit planes,
        // refined cool-porcelain tonal steps on angled & shadowed planes.
        (
            [0.76_f32, 0.78, 0.81],
            [0.30_f32, 0.29, 0.27],
            [0.10_f32, 0.11, 0.13],
            [0.09_f32, 0.10, 0.11],
        )
    };

    let [br, bg, bb] = unpack_rgb(base_hex);
    let ch = |base: u8, i: usize| -> u8 {
        (base as f32 * (amb[i] + kg[i] * key + fg[i] * fill + rg[i] * rim))
            .round()
            .clamp(0.0, 255.0) as u8
    };
    [ch(br, 0), ch(bg, 1), ch(bb, 2)]
}

/// Real-time 3D studio Lambertian shaded opaque `Rgba`.
#[inline]
pub fn shade_rgb(base_hex: u32, normal: Vec3, is_dark: bool) -> Rgba {
    let [r, g, b] = shade_rgb_u8(base_hex, normal, is_dark);
    rgb_u8(r, g, b)
}

/// Real-time 3D studio Lambertian shaded `Rgba` with explicit alpha.
#[inline]
pub fn shade_rgb_alpha(base_hex: u32, normal: Vec3, is_dark: bool, alpha: u8) -> Rgba {
    let [r, g, b] = shade_rgb_u8(base_hex, normal, is_dark);
    rgba_u8(r, g, b, alpha)
}

/// Enhance RGB diffuser color contrast on pure Snow-White surfaces in Light Mode so
/// bright cyan, yellow, pastel, and glacier-white LEDs remain vivid and razor-sharp.
#[inline]
pub fn enhance_led_for_theme(col: [u8; 3], is_dark: bool) -> [u8; 3] {
    if is_dark {
        return col;
    }
    let rf = col[0] as f32 / 255.0;
    let gf = col[1] as f32 / 255.0;
    let bf = col[2] as f32 / 255.0;
    let max_c = rf.max(gf).max(bf);
    let min_c = rf.min(gf).min(bf);
    let luma = 0.299 * rf + 0.587 * gf + 0.114 * bf;

    // Very pale / near-white LEDs get a subtle glacier-sky contrast shift on white frames
    if (max_c - min_c) < 0.14 && luma > 0.78 {
        return [
            ((rf * 0.72) * 255.0).round() as u8,
            ((gf * 0.86) * 255.0).round() as u8,
            ((bf * 0.98) * 255.0).round() as u8,
        ];
    }

    // Mildly boost chroma and gently anchor highlight ceiling so pastels pop cleanly on white
    let boost = 1.24;
    let scale = if luma > 0.72 { 0.88 } else { 0.95 };
    let adj = |v: f32| -> u8 {
        let sat = luma + (v - luma) * boost;
        (sat * scale * 255.0).round().clamp(0.0, 255.0) as u8
    };
    [adj(rf), adj(gf), adj(bf)]
}

// ===========================================================================
// 4. Dual-Theme Chassis Material System (Obsidian Black vs Snow-White Build)
// ===========================================================================

/// Complete 3D PBR-inspired material palette for the PC chassis stage and all hardware.
#[derive(Debug, Clone, Copy)]
pub struct ChassisMaterials {
    pub is_dark: bool,
    // Studio cyclorama & rotating turntable
    pub bg_center: u32,
    pub bg_mid: u32,
    pub bg_edge: u32,
    pub floor_top: u32,
    pub floor_bot: u32,
    pub horizon_rgba: [u8; 4],
    pub turntable_ring_rgba: [u8; 4],
    pub turntable_tick_rgba: [u8; 4],
    pub turntable_fill_rgba: [u8; 4],
    pub floor_shadow_alpha: u8,
    pub floor_rgb_bounce_alpha: u8,
    // Chassis outer panels & interior chamber
    pub case_exterior: u32,
    pub case_roof: u32,
    pub case_feet: u32,
    pub case_interior: u32,
    pub case_interior_deep: u32,
    pub grommet_trough: u32,
    pub grommet_fill: u32,
    pub shroud_top: u32,
    pub shroud_side: u32,
    pub frame_stroke: [u8; 4],
    pub interior_stroke: [u8; 4],
    pub mesh_slot_rgba: [u8; 4],
    pub mesh_rim_rgba: [u8; 4],
    pub io_port_dark: u32,
    // ATX Motherboard
    pub mb_pcb: u32,
    pub mb_vrm: u32,
    pub mb_socket: u32,
    pub mb_dimm_slot: u32,
    pub mb_pcie: u32,
    pub mb_chipset: u32,
    // 120mm Fans
    pub fan_frame_top: u32,
    pub fan_frame_mid: u32,
    pub fan_frame_bot: u32,
    pub fan_depth_collar: u32,
    pub fan_cavity: u32,
    pub fan_blade_off: [u8; 4],
    pub fan_hub_hi: u32,
    pub fan_hub_mid: u32,
    pub fan_hub_lo: u32,
    pub fan_ring_track: u32,
    pub fan_ring_outer_stroke: [u8; 4],
    pub fan_strut: u32,
    pub fan_screw_rgba: [u8; 4],
    pub radiator_bar: u32,
    // RTX GPU (Horizontal & Vertical)
    pub gpu_shroud: u32,
    pub gpu_backplate: u32,
    pub gpu_heatsink: u32,
    pub gpu_underside: u32,
    pub gpu_recess: u32,
    pub gpu_bracket: u32,
    pub gpu_vent_rgba: [u8; 4],
    pub gpu_cable: u32,
    pub gpu_cable_hi: [u8; 4],
    pub gpu_fin_rgba: [u8; 4],
    pub gpu_fan_well: u32,
    pub gpu_fan_spoke_off: [u8; 4],
    pub gpu_off_bar: u32,
    pub gpu_badge_off: [u8; 4],
    // AIO Pump, DDR5 RAM, LED Strip
    pub aio_collar: u32,
    pub aio_cap_hi: u32,
    pub aio_cap_lo: u32,
    pub aio_mirror_well: u32,
    pub aio_tube: u32,
    pub aio_tube_hi: [u8; 4],
    pub ram_body: u32,
    pub ram_off_bar: u32,
    pub strip_housing: u32,
    pub strip_cap: u32,
    pub strip_off: u32,
    // Tempered Glass
    pub glass_tint: [u8; 4],
    pub glass_sheen_alpha: u8,
    pub glass_seam_rgba: [u8; 4],
    pub glass_bezel_stroke: [u8; 4],
    // Interactive overlays & floating zone pills
    pub accent_hex: u32,
    pub accent_rgb: [u8; 3],
    pub pill_bg: [u8; 4],
    pub pill_border: [u8; 4],
    pub pill_text: u32,
}

/// Resolve the complete material set for Obsidian Black Dark Mode (`true`) or
/// Pure Snow-White Panoramic Light Mode (`false`).
pub const fn materials_for(is_dark: bool) -> ChassisMaterials {
    if is_dark {
        ChassisMaterials {
            is_dark: true,
            bg_center: 0x121A2B,
            bg_mid: 0x0A0E17,
            bg_edge: 0x06090F,
            floor_top: 0x0E1422,
            floor_bot: 0x06080E,
            horizon_rgba: [148, 163, 184, 24],
            turntable_ring_rgba: [148, 163, 184, 34],
            turntable_tick_rgba: [148, 163, 184, 52],
            turntable_fill_rgba: [15, 23, 42, 68],
            floor_shadow_alpha: 142,
            floor_rgb_bounce_alpha: 46,
            case_exterior: 0x1E2738,
            case_roof: 0x202A3D,
            case_feet: 0x182132,
            case_interior: 0x101624,
            case_interior_deep: 0x090D16,
            grommet_trough: 0x070B12,
            grommet_fill: 0x131B2B,
            shroud_top: 0x1A2334,
            shroud_side: 0x1D2637,
            frame_stroke: [148, 163, 184, 62],
            interior_stroke: [148, 163, 184, 34],
            mesh_slot_rgba: [5, 8, 14, 175],
            mesh_rim_rgba: [148, 163, 184, 36],
            io_port_dark: 0x090D16,
            mb_pcb: 0x0E131F,
            mb_vrm: 0x1A2438,
            mb_socket: 0x131B2B,
            mb_dimm_slot: 0x172133,
            mb_pcie: 0x2B3952,
            mb_chipset: 0x182235,
            fan_frame_top: 0x1F293C,
            fan_frame_mid: 0x131927,
            fan_frame_bot: 0x0B0F18,
            fan_depth_collar: 0x0D1320,
            fan_cavity: 0x060910,
            fan_blade_off: [30, 38, 54, 212],
            fan_hub_hi: 0x2A364F,
            fan_hub_mid: 0x141B29,
            fan_hub_lo: 0x0B0F18,
            fan_ring_track: 0x161E2E,
            fan_ring_outer_stroke: [148, 163, 184, 48],
            fan_strut: 0x151E2E,
            fan_screw_rgba: [148, 163, 184, 54],
            radiator_bar: 0x141B29,
            gpu_shroud: 0x1F293D,
            gpu_backplate: 0x232E44,
            gpu_heatsink: 0x171F30,
            gpu_underside: 0x121826,
            gpu_recess: 0x0B0F18,
            gpu_bracket: 0x2B374D,
            gpu_vent_rgba: [10, 14, 22, 185],
            gpu_cable: 0x161D2B,
            gpu_cable_hi: [148, 163, 184, 42],
            gpu_fin_rgba: [148, 163, 184, 42],
            gpu_fan_well: 0x060910,
            gpu_fan_spoke_off: [56, 70, 92, 180],
            gpu_off_bar: 0x1E2738,
            gpu_badge_off: [148, 163, 184, 145],
            aio_collar: 0x1B2538,
            aio_cap_hi: 0x26324B,
            aio_cap_lo: 0x0B101A,
            aio_mirror_well: 0x04060B,
            aio_tube: 0x151D2C,
            aio_tube_hi: [148, 163, 184, 38],
            ram_body: 0x182133,
            ram_off_bar: 0x202A3D,
            strip_housing: 0x121826,
            strip_cap: 0x28344A,
            strip_off: 0x1B2436,
            glass_tint: [148, 163, 184, 14],
            glass_sheen_alpha: 20,
            glass_seam_rgba: [186, 230, 253, 96],
            glass_bezel_stroke: [148, 163, 184, 82],
            accent_hex: theme::DARK_PALETTE.accent_cyan,
            accent_rgb: [56, 189, 248],
            pill_bg: [11, 16, 27, 224],
            pill_border: [148, 163, 184, 76],
            pill_text: 0xF1F5F9,
        }
    } else {
        // Pure Snow-White Panoramic Build framed against soft architectural cool-gray cyclorama
        ChassisMaterials {
            is_dark: false,
            bg_center: 0xEBF0F7,
            bg_mid: 0xE3EAF3,
            bg_edge: 0xDCE4F0,
            floor_top: 0xE2E8F0,
            floor_bot: 0xCBD5E1,
            horizon_rgba: [100, 116, 139, 54],
            turntable_ring_rgba: [100, 116, 139, 72],
            turntable_tick_rgba: [100, 116, 139, 96],
            turntable_fill_rgba: [255, 255, 255, 92],
            floor_shadow_alpha: 62,
            floor_rgb_bounce_alpha: 42,
            case_exterior: 0xFFFFFF,
            case_roof: 0xFFFFFF,
            case_feet: 0xF1F5F9,
            case_interior: 0xF8FAFC,
            case_interior_deep: 0xECF1F8,
            grommet_trough: 0xDCE4F0,
            grommet_fill: 0xCBD5E1,
            shroud_top: 0xF8FAFC,
            shroud_side: 0xFFFFFF,
            frame_stroke: [100, 116, 139, 105],
            interior_stroke: [100, 116, 139, 72],
            mesh_slot_rgba: [100, 116, 139, 102],
            mesh_rim_rgba: [148, 163, 184, 96],
            io_port_dark: 0x475569,
            mb_pcb: 0xE8EEF5,
            mb_vrm: 0xFFFFFF,
            mb_socket: 0xF1F5F9,
            mb_dimm_slot: 0xDCE4F0,
            mb_pcie: 0x94A3B8,
            mb_chipset: 0xF8FAFC,
            fan_frame_top: 0xFFFFFF,
            fan_frame_mid: 0xF1F5F9,
            fan_frame_bot: 0xE2E8F0,
            fan_depth_collar: 0xDDE5F0,
            fan_cavity: 0xDCE5F0,
            fan_blade_off: [244, 248, 253, 228],
            fan_hub_hi: 0xFFFFFF,
            fan_hub_mid: 0xF8FAFC,
            fan_hub_lo: 0xCBD5E1,
            fan_ring_track: 0xB8C5D6,
            fan_ring_outer_stroke: [100, 116, 139, 112],
            fan_strut: 0xE2E8F0,
            fan_screw_rgba: [100, 116, 139, 115],
            radiator_bar: 0xE2E8F0,
            gpu_shroud: 0xFFFFFF,
            gpu_backplate: 0xEEF3F9,
            gpu_heatsink: 0xD5DFE9,
            gpu_underside: 0xE2E8F0,
            gpu_recess: 0xE2E8F0,
            gpu_bracket: 0x94A3B8,
            gpu_vent_rgba: [51, 65, 85, 162],
            gpu_cable: 0xF8FAFC,
            gpu_cable_hi: [148, 163, 184, 132],
            gpu_fin_rgba: [100, 116, 139, 98],
            gpu_fan_well: 0xCBD5E1,
            gpu_fan_spoke_off: [248, 250, 252, 235],
            gpu_off_bar: 0xCBD5E1,
            gpu_badge_off: [71, 85, 105, 195],
            aio_collar: 0xE2E8F0,
            aio_cap_hi: 0xFFFFFF,
            aio_cap_lo: 0xDDE5F0,
            aio_mirror_well: 0x1E293B,
            aio_tube: 0xF8FAFC,
            aio_tube_hi: [148, 163, 184, 128],
            ram_body: 0xFFFFFF,
            ram_off_bar: 0xDCE4F0,
            strip_housing: 0xE2E8F0,
            strip_cap: 0xCBD5E1,
            strip_off: 0xF1F5F9,
            glass_tint: [255, 255, 255, 18],
            glass_sheen_alpha: 54,
            glass_seam_rgba: [255, 255, 255, 215],
            glass_bezel_stroke: [100, 116, 139, 118],
            accent_hex: theme::LIGHT_PALETTE.accent_cyan,
            accent_rgb: [2, 132, 199],
            pill_bg: [255, 255, 255, 240],
            pill_border: [100, 116, 139, 135],
            pill_text: 0x0F172A,
        }
    }
}

// ===========================================================================
// 5. 3D Axis-Aligned Quads, Box Topology & 2D Hit-Testing Helpers
// ===========================================================================

/// Axis-aligned quad on a constant-`z` plane ordered `(x0,y1) -> (x1,y1) -> (x1,y0) -> (x0,y0)`.
#[inline]
pub const fn quad_xy(x0: f32, y0: f32, x1: f32, y1: f32, z: f32) -> [Vec3; 4] {
    [
        Vec3::new(x0, y1, z),
        Vec3::new(x1, y1, z),
        Vec3::new(x1, y0, z),
        Vec3::new(x0, y0, z),
    ]
}

/// Axis-aligned quad on a constant-`x` plane ordered `(y1,z0) -> (y1,z1) -> (y0,z1) -> (y0,z0)`.
#[inline]
pub const fn quad_yz(x: f32, y0: f32, y1: f32, z0: f32, z1: f32) -> [Vec3; 4] {
    [
        Vec3::new(x, y1, z0),
        Vec3::new(x, y1, z1),
        Vec3::new(x, y0, z1),
        Vec3::new(x, y0, z0),
    ]
}

/// Axis-aligned quad on a constant-`y` plane ordered `(x0,z0) -> (x1,z0) -> (x1,z1) -> (x0,z1)`.
#[inline]
pub const fn quad_xz(x0: f32, x1: f32, y: f32, z0: f32, z1: f32) -> [Vec3; 4] {
    [
        Vec3::new(x0, y, z0),
        Vec3::new(x1, y, z0),
        Vec3::new(x1, y, z1),
        Vec3::new(x0, y, z1),
    ]
}

/// Return all 6 faces of an axis-aligned 3D box as `(face_center, outward_normal, quad)`.
#[inline]
pub fn box_faces(c: Vec3, h: Vec3) -> [(Vec3, Vec3, [Vec3; 4]); 6] {
    let (x0, x1) = (c.x - h.x, c.x + h.x);
    let (y0, y1) = (c.y - h.y, c.y + h.y);
    let (z0, z1) = (c.z - h.z, c.z + h.z);
    [
        (Vec3::new(c.x, y1, c.z), Vec3::Y, quad_xz(x0, x1, y1, z0, z1)),
        (Vec3::new(c.x, y0, c.z), Vec3::NEG_Y, quad_xz(x0, x1, y0, z1, z0)),
        (Vec3::new(c.x, c.y, z1), Vec3::Z, quad_xy(x0, y0, x1, y1, z1)),
        (Vec3::new(c.x, c.y, z0), Vec3::NEG_Z, quad_xy(x1, y0, x0, y1, z0)),
        (Vec3::new(x1, c.y, c.z), Vec3::X, quad_yz(x1, y0, y1, z1, z0)),
        (Vec3::new(x0, c.y, c.z), Vec3::NEG_X, quad_yz(x0, y0, y1, z0, z1)),
    ]
}

/// Shortest 2D Euclidean distance from point `(px, py)` to line segment `a..b`.
#[inline]
pub fn dist_to_segment(px: f32, py: f32, a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len_sq = dx * dx + dy * dy;
    let t = if len_sq > 1e-6 {
        (((px - a.0) * dx + (py - a.1) * dy) / len_sq).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let cx = a.0 + dx * t;
    let cy = a.1 + dy * t;
    ((px - cx) * (px - cx) + (py - cy) * (py - cy)).sqrt()
}

/// Standard ray-casting point-in-polygon hit-test for arbitrary projected 3D faces.
pub fn point_in_polygon(px: f32, py: f32, pts: &[(f32, f32)]) -> bool {
    let n = pts.len();
    if n < 3 {
        return false;
    }
    let mut inside = false;
    let mut j = n - 1;
    for i in 0..n {
        let (xi, yi) = pts[i];
        let (xj, yj) = pts[j];
        let intersects = ((yi > py) != (yj > py))
            && (px < (xj - xi) * (py - yi) / ((yj - yi) + 1e-12) + xi);
        if intersects {
            inside = !inside;
        }
        j = i;
    }
    inside
}

/// Compute tight 2D axis-aligned bounding box `(min_x, min_y, max_x, max_y)` for projected points.
pub fn quad_bounds(pts: &[(f32, f32)]) -> (f32, f32, f32, f32) {
    let Some(&(first_x, first_y)) = pts.first() else {
        return (0.0, 0.0, 0.0, 0.0);
    };
    pts[1..].iter().fold(
        (first_x, first_y, first_x, first_y),
        |(min_x, min_y, max_x, max_y), &(x, y)| {
            (min_x.min(x), min_y.min(y), max_x.max(x), max_y.max(y))
        },
    )
}

// ===========================================================================
// 6. Unit Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::PI;

    #[test]
    fn vec3_math_operations_are_exact() {
        let a = Vec3::new(1.0, 2.0, 3.0);
        let b = Vec3::new(4.0, -5.0, 6.0);
        assert_eq!(a.add(b), Vec3::new(5.0, -3.0, 9.0));
        assert_eq!(b.sub(a), Vec3::new(3.0, -7.0, 3.0));
        assert_eq!(a.scale(2.0), Vec3::new(2.0, 4.0, 6.0));
        assert!((a.dot(b) - 12.0).abs() < 1e-5);
        assert_eq!(Vec3::X.cross(Vec3::Y), Vec3::Z);
        assert_eq!(Vec3::Y.cross(Vec3::Z), Vec3::X);
        assert_eq!(Vec3::Z.cross(Vec3::X), Vec3::Y);
        assert!((Vec3::new(3.0, 4.0, 0.0).length() - 5.0).abs() < 1e-5);
        assert!((a.normalize().length() - 1.0).abs() < 1e-5);
        assert_eq!(a.lerp(b, 0.0), a);
        assert_eq!(a.lerp(b, 1.0), b);
    }

    #[test]
    fn orbit_camera_360_projection_is_finite_and_framed() {
        let test_props = [
            ChassisProportions::COMPACT,
            ChassisProportions::MID_TOWER,
            ChassisProportions::WIDE_SHOWCASE,
        ];
        for &props in &test_props {
            let half = chassis_half_extents(props);
            let h = (324.0 * props.height.clamp(0.78, 1.32)).clamp(256.0, 428.0);
            for &w in &[300.0_f32, 420.0, 720.0, 920.0, 1280.0] {
                for yaw_deg in (0..360).step_by(30) {
                    let yaw = (yaw_deg as f32).to_radians();
                    for &pitch in &[MIN_PITCH, -0.25, 0.0, DEFAULT_PITCH, 0.65, MAX_PITCH] {
                        let cam = OrbitCamera::fit(w, h, half, yaw, pitch);
                        for &sx in &[-half.x, half.x] {
                            for &sy in &[-half.y - FOOT_HEIGHT, half.y] {
                                for &sz in &[-half.z, half.z] {
                                    let p = cam.project(Vec3::new(sx, sy, sz));
                                    assert!(p.x.is_finite() && p.y.is_finite() && p.depth > 0.2);
                                    assert!(
                                        p.x >= 4.0 && p.x <= w - 4.0,
                                        "X out of bounds at w={w} yaw={yaw_deg} pitch={pitch}: x={}",
                                        p.x
                                    );
                                    assert!(
                                        p.y >= 4.0 && p.y <= h - 4.0,
                                        "Y out of bounds at h={h} yaw={yaw_deg} pitch={pitch}: y={}",
                                        p.y
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn project_plane_affine_is_invertible_and_accurate() {
        let half = chassis_half_extents(ChassisProportions::MID_TOWER);
        let cam = OrbitCamera::fit(920.0, 340.0, half, DEFAULT_YAW, DEFAULT_PITCH);
        let planes = [
            (Vec3::new(0.0, 0.0, half.z * 0.5), Vec3::X, Vec3::NEG_Y),
            (Vec3::new(half.x, 0.0, 0.0), Vec3::NEG_Z, Vec3::NEG_Y),
            (Vec3::new(0.0, shroud_deck_y(half), 0.0), Vec3::X, Vec3::NEG_Z),
        ];
        for (center, u, v) in planes {
            let (mat, sx, sy, depth) = cam.project_plane_affine(center, u, v, 24.0, 0.195);
            let det = mat[0] * mat[3] - mat[1] * mat[2];
            assert!(
                det.abs() > 0.05 && sx.is_finite() && sy.is_finite() && depth > 0.5,
                "affine matrix degenerate: mat={mat:?} det={det}"
            );
            // Verify local (+24, 0) maps close to exact 3D projected center + u * 0.195
            let exact_u = cam.project(center.add(u.scale(0.195)));
            let approx_ux = sx + mat[0] * 24.0;
            let approx_uy = sy + mat[1] * 24.0;
            assert!(
                (approx_ux - exact_u.x).abs() < 1.8 && (approx_uy - exact_u.y).abs() < 1.8,
                "affine U endpoint diverged: ({approx_ux}, {approx_uy}) vs ({}, {})",
                exact_u.x,
                exact_u.y
            );
        }
    }

    #[test]
    fn shade_rgb_produces_studio_directional_contrast() {
        for &is_dark in &[true, false] {
            let base = if is_dark { 0x243047 } else { 0xFFFFFF };
            let lit_top = shade_rgb_u8(base, Vec3::Y, is_dark);
            let shaded_bottom = shade_rgb_u8(base, Vec3::NEG_Y, is_dark);
            let lit_front = shade_rgb_u8(base, Vec3::Z, is_dark);
            let shaded_back = shade_rgb_u8(base, Vec3::NEG_Z, is_dark);

            let luma = |c: [u8; 3]| (c[0] as u16 + c[1] as u16 + c[2] as u16) / 3;
            assert!(
                luma(lit_top) > luma(shaded_bottom) + 20,
                "expected top brighter than underside (is_dark={is_dark}): top={lit_top:?} bot={shaded_bottom:?}"
            );
            assert!(
                luma(lit_front) > luma(shaded_back) + 8,
                "expected front brighter than back (is_dark={is_dark}): front={lit_front:?} back={shaded_back:?}"
            );
            let _ = shade_rgb(base, Vec3::X, is_dark);
        }
    }

    #[test]
    fn materials_for_light_and_dark_have_snow_white_vs_obsidian_luminance() {
        let light = materials_for(false);
        let dark = materials_for(true);

        for hex in [
            light.case_exterior,
            light.case_roof,
            light.case_interior,
            light.shroud_side,
            light.fan_frame_top,
            light.gpu_shroud,
        ] {
            assert!(
                rgb_luminance(hex) > 0xE0,
                "light snow-white material 0x{hex:06X} luminance {} <= 0xE0",
                rgb_luminance(hex)
            );
        }

        for hex in [
            dark.case_exterior,
            dark.case_roof,
            dark.case_interior,
            dark.shroud_side,
            dark.fan_frame_top,
            dark.gpu_shroud,
        ] {
            assert!(
                rgb_luminance(hex) < 0x30,
                "dark obsidian material 0x{hex:06X} luminance {} >= 0x30",
                rgb_luminance(hex)
            );
        }
    }

    #[test]
    fn point_in_polygon_and_quad_bounds_handle_rotated_quads() {
        // Diamond centered at (100, 100) with half-diagonal 40
        let diamond = [
            (100.0, 60.0),
            (140.0, 100.0),
            (100.0, 140.0),
            (60.0, 100.0),
        ];
        assert!(point_in_polygon(100.0, 100.0, &diamond));
        assert!(point_in_polygon(115.0, 100.0, &diamond));
        assert!(!point_in_polygon(135.0, 65.0, &diamond));
        assert!(!point_in_polygon(10.0, 10.0, &diamond));
        assert_eq!(quad_bounds(&diamond), (60.0, 60.0, 140.0, 140.0));

        // Exact shortest signed wrap-around angular distance across 0 / 2*PI seam
        assert!((angle_diff_rad(TAU - 0.1, 0.1) - (-0.2)).abs() < 1e-5);
        assert!((angle_diff_rad(0.1, TAU - 0.1) - 0.2).abs() < 1e-5);
        assert!((angle_diff_rad(PI * 1.9, 0.1) - (-0.1 * PI - 0.1)).abs() < 1e-5);

        // Segment distance and grazing-angle upright projection guard
        assert!((dist_to_segment(5.0, 3.0, (0.0, 0.0), (10.0, 0.0)) - 3.0).abs() < 1e-5);
        assert!((dist_to_segment(-3.0, 4.0, (0.0, 0.0), (10.0, 0.0)) - 5.0).abs() < 1e-5);

        let half = chassis_half_extents(ChassisProportions::MID_TOWER);
        let cam_side = OrbitCamera::fit(860.0, 340.0, half, PI * 0.5, 0.0);
        // Viewing a Z-aligned plane dead-on edge-on at yaw=90 deg, pitch=0 must be rejected cleanly
        assert!(
            cam_side
                .project_plane_upright(Vec3::ZERO, Vec3::X, Vec3::NEG_Y, 24.0, 0.15)
                .is_none()
        );
        // Viewing the same plane from the front 3/4 hero angle succeeds with positive determinant
        let cam_hero = OrbitCamera::fit(860.0, 340.0, half, DEFAULT_YAW, DEFAULT_PITCH);
        let (m, _, _) = cam_hero
            .project_plane_upright(Vec3::ZERO, Vec3::X, Vec3::NEG_Y, 24.0, 0.15)
            .expect("hero view plane should be invertible");
        assert!(m[0] * m[3] - m[1] * m[2] > 0.03);

        // Verify all 6 box_faces have unit outward normals matching face center offsets
        let faces = box_faces(Vec3::new(1.0, 2.0, 3.0), Vec3::new(0.5, 0.4, 0.3));
        for (fc, normal, quad) in faces {
            assert!((normal.length() - 1.0).abs() < 1e-5);
            assert!(fc.sub(Vec3::new(1.0, 2.0, 3.0)).dot(normal) > 0.25);
            for pt in quad {
                assert!((pt.sub(fc).dot(normal)).abs() < 1e-5);
            }
        }
    }
}
