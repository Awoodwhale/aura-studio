//! Pure-math 14-effect RGB rendering engine + 3-stop palette studio + perceptual Gamma 2.2 LUT.
//!
//! Shared by both the live UI sRGB preview and the physical hardware HID driver.
//! Perceptual Gamma 2.2 (`apply_gamma_22`) is applied ONLY on hardware HID output so physical
//! WS2812B LEDs match the sRGB screen preview accurately at 0% extra CPU cost.

use std::f32::consts::{PI, TAU};

use crate::engine::config::{EffectConfig, EffectMode, Rgb, TempSource};

/// Precomputed 256-entry perceptual Gamma 2.2 LUT with WLED linear low-end toe
/// (`SRGB_BLACK = 0.0009`, `gamma = 2.2`).
#[rustfmt::skip]
pub const GAMMA_22_LUT: [u8; 256] = [
      0,   0,   0,   0,   0,   0,   0,   0,   0,   0,   0,   0,   1,   1,   1,   1,
      1,   1,   1,   1,   1,   1,   1,   2,   2,   2,   2,   2,   2,   2,   3,   3,
      3,   3,   3,   3,   4,   4,   4,   4,   5,   5,   5,   5,   6,   6,   6,   6,
      7,   7,   7,   8,   8,   8,   9,   9,   9,  10,  10,  10,  11,  11,  12,  12,
     12,  13,  13,  14,  14,  15,  15,  16,  16,  16,  17,  17,  18,  19,  19,  20,
     20,  21,  21,  22,  22,  23,  24,  24,  25,  25,  26,  27,  27,  28,  29,  29,
     30,  31,  31,  32,  33,  33,  34,  35,  36,  36,  37,  38,  39,  40,  40,  41,
     42,  43,  44,  44,  45,  46,  47,  48,  49,  50,  51,  51,  52,  53,  54,  55,
     56,  57,  58,  59,  60,  61,  62,  63,  64,  65,  66,  67,  68,  69,  71,  72,
     73,  74,  75,  76,  77,  78,  80,  81,  82,  83,  84,  85,  87,  88,  89,  90,
     92,  93,  94,  95,  97,  98,  99, 101, 102, 103, 105, 106, 107, 109, 110, 112,
    113, 114, 116, 117, 119, 120, 122, 123, 124, 126, 127, 129, 131, 132, 134, 135,
    137, 138, 140, 141, 143, 145, 146, 148, 150, 151, 153, 154, 156, 158, 160, 161,
    163, 165, 166, 168, 170, 172, 173, 175, 177, 179, 181, 183, 184, 186, 188, 190,
    192, 194, 196, 197, 199, 201, 203, 205, 207, 209, 211, 213, 215, 217, 219, 221,
    223, 225, 227, 229, 231, 234, 236, 238, 240, 242, 244, 246, 248, 251, 253, 255,
];

/// Apply perceptual Gamma 2.2 correction to an RGB frame (for physical WS2812B LED output ONLY).
pub fn apply_gamma_22(leds: &[[u8; 3]]) -> Vec<[u8; 3]> {
    leds.iter()
        .map(|&[r, g, b]| {
            [
                GAMMA_22_LUT[r as usize],
                GAMMA_22_LUT[g as usize],
                GAMMA_22_LUT[b as usize],
            ]
        })
        .collect()
}

/// Dynamic per-frame rendering context supplied to `render_effect`.
#[derive(Debug, Clone, Copy, Default)]
pub struct RenderContext {
    pub time_s: f64,
    pub zone_index: usize,
    pub temp_c: Option<f32>,
    pub cpu_load_pct: f32,
    pub audio_peak: f32,
}

#[inline]
fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    if (edge1 - edge0).abs() < 1e-6 {
        return if x >= edge1 { 1.0 } else { 0.0 };
    }
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
fn smootherstep(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

#[inline]
fn ease_blend(t: f32, smoothness: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let s = smoothness.clamp(0.0, 1.0);
    t + (smootherstep(t) - t) * s
}

/// Sample a 3-stop linear palette (`primary` at 0.0 -> `secondary` at 0.5 -> `tertiary` at 1.0)
/// with `smoothness` controlling linear <-> smootherstep easing.
pub fn sample_palette3(
    primary: Rgb,
    secondary: Rgb,
    tertiary: Rgb,
    u: f32,
    smoothness: f32,
) -> Rgb {
    let u = u.clamp(0.0, 1.0);
    if u <= 0.5 {
        let t = ease_blend(u * 2.0, smoothness);
        lerp_rgb(primary, secondary, t)
    } else {
        let t = ease_blend((u - 0.5) * 2.0, smoothness);
        lerp_rgb(secondary, tertiary, t)
    }
}

/// Sample a seamless cyclic 3-stop palette (`primary -> secondary -> tertiary -> primary`).
pub fn sample_palette3_cyclic(
    primary: Rgb,
    secondary: Rgb,
    tertiary: Rgb,
    u: f32,
    smoothness: f32,
) -> Rgb {
    let u = u.rem_euclid(1.0);
    let seg = u * 3.0;
    if seg < 1.0 {
        lerp_rgb(primary, secondary, ease_blend(seg, smoothness))
    } else if seg < 2.0 {
        lerp_rgb(secondary, tertiary, ease_blend(seg - 1.0, smoothness))
    } else {
        lerp_rgb(tertiary, primary, ease_blend(seg - 2.0, smoothness))
    }
}

#[inline]
fn hash_f32(n: u32) -> f32 {
    let mut x = n.wrapping_mul(0x27D4_EB2D);
    x ^= x >> 15;
    x = x.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 13;
    (x & 0x00FF_FFFF) as f32 / 16_777_215.0
}

/// Render `led_count` sRGB pixels for any of the 14 studio effects.
pub fn render_effect(cfg: &EffectConfig, led_count: usize, ctx: &RenderContext) -> Vec<[u8; 3]> {
    let n = led_count.clamp(1, 500);
    let mut out = vec![[0u8; 3]; n];
    let bright = (cfg.brightness as f32 / 100.0).clamp(0.0, 1.0);
    if bright <= 0.0 || cfg.mode == EffectMode::Off {
        return out;
    }

    // Speed 1..=100 mapped to cycles/sec (0.08 Hz .. 1.60 Hz)
    let speed_hz = 0.08 + (cfg.speed.clamp(1, 100) as f32 / 100.0) * 1.52;
    let dir = if cfg.reverse { -1.0f32 } else { 1.0f32 };
    let scale = (cfg.scale.clamp(20, 200) as f32) / 100.0;
    let zone_phase = (ctx.zone_index as f32) * (cfg.zone_phase.min(100) as f32 / 100.0);
    let smoothness = (cfg.smoothness.min(100) as f32) / 100.0;

    // Wrap phase in f64 before casting to f32 so multi-week uptimes never lose precision.
    let phase = (ctx.time_s * speed_hz as f64).rem_euclid(4096.0) as f32;
    let t = phase * dir + zone_phase;

    match cfg.mode {
        EffectMode::Off => {}

        EffectMode::Static => {
            let c = cfg.primary.scale(bright).to_array();
            for px in &mut out {
                *px = c;
            }
        }

        EffectMode::Breathing => {
            let cycle = (phase * 0.5 + zone_phase * 0.5).rem_euclid(2.0);
            let use_secondary = cycle >= 1.0 && cfg.secondary != cfg.primary;
            let local = cycle.fract();
            let raw_wave = 0.5 - 0.5 * (local * TAU).cos();
            let shaped = ease_blend(raw_wave, smoothness);
            let breath = 0.06 + 0.94 * shaped;
            let base = if use_secondary {
                cfg.secondary
            } else {
                cfg.primary
            };
            let c = base.scale(bright * breath).to_array();
            for px in &mut out {
                *px = c;
            }
        }

        EffectMode::ColorCycle => {
            let hue = (phase * 0.18 * dir + zone_phase * 0.25).rem_euclid(1.0);
            let c = hsv_to_rgb(hue, 1.0, bright);
            for px in &mut out {
                *px = c;
            }
        }

        EffectMode::AuroraSilk => {
            // 3-octave smooth harmonic field mapped through the 3-stop palette
            // with gentle aurora curtain-shimmer luma modulation (0.72..1.0).
            let ts = phase * dir * 1.4;
            let zp = zone_phase * TAU;
            if n == 1 {
                // Single-LED GPU lightbar: lock cleanly to the exact fundamental aurora tempo
                // (`ts = phase * 1.4`) without high-frequency 2.1x harmonic beating.
                let x = 0.5 * TAU * scale + zp;
                let h = 0.82 * (x + ts).sin() + 0.18 * (0.5 * x - 0.5 * ts).sin();
                let u_raw = (h * 0.5 + 0.5).clamp(0.0, 1.0);
                let u = u_raw + (smoothstep(0.06, 0.94, u_raw) - u_raw) * smoothness;
                let shimmer = 0.84 + 0.16 * (0.5 + 0.5 * (x + 0.7 * ts).sin());
                let c = sample_palette3(cfg.primary, cfg.secondary, cfg.tertiary, u, smoothness);
                out[0] = c.scale(bright * shimmer).to_array();
            } else {
                for (i, px) in out.iter_mut().enumerate() {
                    let x = (i as f32 / n as f32) * TAU * scale + zp;
                    let h = (x + ts).sin()
                        + 0.5 * (1.9 * x - 1.3 * ts).sin()
                        + 0.25 * (3.1 * x + 2.1 * ts).sin();
                    let u_raw = ((h / 1.75) * 0.5 + 0.5).clamp(0.0, 1.0);
                    let u = smoothstep(0.05, 0.95, u_raw);
                    let u = u_raw + (u - u_raw) * smoothness;
                    let shimmer = 0.72 + 0.28 * (0.5 + 0.5 * (0.85 * x + 1.7 * ts).sin());
                    let c = sample_palette3(cfg.primary, cfg.secondary, cfg.tertiary, u, smoothness);
                    *px = c.scale(bright * shimmer).to_array();
                }
            }
        }

        EffectMode::GradientFlow => {
            for (i, px) in out.iter_mut().enumerate() {
                let frac = if n == 1 {
                    0.5 * scale
                } else {
                    (i as f32 / n as f32) * scale
                };
                let u = (frac - t * 0.35).rem_euclid(1.0);
                let c = sample_palette3_cyclic(
                    cfg.primary,
                    cfg.secondary,
                    cfg.tertiary,
                    u,
                    smoothness,
                );
                *px = c.scale(bright).to_array();
            }
        }

        EffectMode::PlasmaFlow => {
            // 3-wave spatial-temporal interference for liquid iridescent flow.
            let ts = phase * dir * 1.6;
            let zp = zone_phase * TAU;
            if n == 1 {
                // Single-LED GPU lightbar: lock to exact fundamental plasma cadence (`ts`)
                // with gentle secondary tide so transitions stay silky and speed-matched to fans.
                let x = 0.5 * TAU * scale;
                let v = 0.78 * (x + ts + zp).sin() + 0.22 * (0.5 * ts - zp).sin();
                let u_lin = (v * 0.5 + 0.5).clamp(0.0, 1.0);
                let u_cos = 0.5 - 0.5 * (u_lin * PI).cos();
                let u = u_lin + (u_cos - u_lin) * smoothness;
                let c = sample_palette3(cfg.primary, cfg.secondary, cfg.tertiary, u, smoothness);
                out[0] = c.scale(bright).to_array();
            } else {
                for (i, px) in out.iter_mut().enumerate() {
                    let x = (i as f32 / n as f32) * TAU * scale;
                    let v = (x + ts).sin()
                        + (1.6 * x - 0.85 * ts).sin()
                        + (0.55 * x + 1.45 * ts + zp).sin();
                    let u_lin = ((v / 3.0) * 0.5 + 0.5).clamp(0.0, 1.0);
                    let u_cos = 0.5 - 0.5 * (u_lin * PI).cos();
                    let u = u_lin + (u_cos - u_lin) * smoothness;
                    let c = sample_palette3(cfg.primary, cfg.secondary, cfg.tertiary, u, smoothness);
                    *px = c.scale(bright).to_array();
                }
            }
        }

        EffectMode::Starlight => {
            let floor = cfg.tertiary.scale(bright * 0.18);
            let zone_salt = (ctx.zone_index as f32) * 13.37;
            let exponent = 2.0 + (1.0 - smoothness) * 2.5;
            let zp = zone_phase * TAU;
            if n == 1 {
                // Single-LED GPU lightbar: dual gentle starlight glints over a twilight floor
                // aligned cleanly to the zero-phase crest so the GPU shimmers in tempo with fans.
                let s1 = 0.5 + 0.5 * (phase * 0.85 * scale.sqrt() * dir + zp).sin();
                let s2 = 0.5 + 0.5 * (phase * 1.32 * scale.sqrt() * dir + zp).sin();
                let glint = (s1.powf(1.6 + (1.0 - smoothness) * 1.4) * 0.65
                    + s2.powf(2.0 + (1.0 - smoothness) * 1.4) * 0.55)
                    .clamp(0.0, 1.0);
                let base_floor = cfg.tertiary.scale(bright * 0.28);
                let star_color = lerp_rgb(cfg.secondary, cfg.primary, glint);
                out[0] = lerp_rgb(base_floor, star_color.scale(bright), glint).to_array();
            } else {
                for (i, px) in out.iter_mut().enumerate() {
                    let idx_f = i as f32 + zone_salt;
                    let seed = (idx_f * 1.618_034 + 0.37).fract() * TAU;
                    let freq = (0.65 + ((i * 7 + ctx.zone_index * 5 + 3) % 11) as f32 * 0.11)
                        * scale.sqrt();
                    let s = (phase * freq * dir + seed + zp).sin();
                    let glint = if s > 0.30 {
                        ((s - 0.30) / 0.70).clamp(0.0, 1.0).powf(exponent)
                    } else {
                        0.0
                    };
                    let star_color = lerp_rgb(cfg.secondary, cfg.primary, glint);
                    let c = lerp_rgb(floor, star_color.scale(bright), glint);
                    *px = c.to_array();
                }
            }
        }

        EffectMode::RainbowWave => {
            for (i, px) in out.iter_mut().enumerate() {
                let frac = if n == 1 {
                    0.5 * scale
                } else {
                    (i as f32 / n as f32) * scale
                };
                let hue = (frac - t * 0.45).rem_euclid(1.0);
                *px = hsv_to_rgb(hue, 1.0, bright);
            }
        }

        EffectMode::NeonPulse => {
            // Shared synchronized rhythmic pulse envelope across GPU (n == 1) and multi-LED fans
            // (n > 1): cycle 0..1 = primary neon surge, cycle 1..2 = secondary neon surge,
            // fast smooth attack (0..0.22) -> crisp peak at 0.22 -> smooth decay (0.22..1.0).
            let pulse_cycle = (phase * 0.65 * dir + zone_phase).rem_euclid(2.0);
            let use_secondary = pulse_cycle >= 1.0;
            let local = if cfg.reverse {
                1.0 - pulse_cycle.fract()
            } else {
                pulse_cycle.fract()
            };
            let attack_end = 0.22;
            let raw_env = if local < attack_end {
                smoothstep(0.0, attack_end, local)
            } else {
                let decay_t = (1.0 - (local - attack_end) / (1.0 - attack_end)).clamp(0.0, 1.0);
                decay_t.powf(1.35 + (1.0 - smoothness) * 1.65)
            };
            let pulse_env = 0.06 + 0.94 * raw_env;

            let active_color = if use_secondary {
                cfg.secondary
            } else {
                cfg.primary
            };
            let accent_color = if use_secondary {
                cfg.primary
            } else {
                cfg.secondary
            };

            if n == 1 {
                // Single-LED GPU lightbar: rises from the shared ambient floor to peak in the
                // active pulse color using the exact same `pulse_env` as multi-LED fans.
                let ambient = cfg.tertiary.scale(bright * 0.16);
                let pulse = active_color.scale(bright * pulse_env);
                out[0] = [
                    ambient.r.saturating_add(pulse.r),
                    ambient.g.saturating_add(pulse.g),
                    ambient.b.saturating_add(pulse.b),
                ];
            } else {
                // Multi-LED fans: counter-traveling twin neon energy beams sweeping around the
                // ring, modulated directly by the exact same `pulse_env` over the shared ambient
                // floor so fans keep spatial ring motion while igniting/peaking/fading in lockstep
                // with the GPU.
                let pos_a = (phase * 0.65 * dir + zone_phase).rem_euclid(1.0);
                let pos_b = (-phase * 0.58 * dir + 0.5 - zone_phase * 0.5).rem_euclid(1.0);
                let sigma = 0.055 + smoothness * 0.145;
                let inv_sigma = 1.0 / sigma;
                let ambient = cfg.tertiary.scale(bright * 0.14);

                for (i, px) in out.iter_mut().enumerate() {
                    let u = ((i as f32 / n as f32) * scale).rem_euclid(1.0);
                    let da_raw = (u - pos_a).abs();
                    let da = da_raw.min(1.0 - da_raw);
                    let db_raw = (u - pos_b).abs();
                    let db = db_raw.min(1.0 - db_raw);

                    let ea = (-(da * inv_sigma) * (da * inv_sigma)).exp();
                    let eb = (-(db * inv_sigma) * (db * inv_sigma)).exp();

                    let (active_beam, accent_beam) = if use_secondary { (eb, ea) } else { (ea, eb) };
                    let ca = active_color.scale(bright * pulse_env * (0.28 + 0.72 * active_beam));
                    let cb = accent_color.scale(bright * pulse_env * (0.45 * accent_beam));
                    *px = [
                        ambient.r.saturating_add(ca.r).saturating_add(cb.r),
                        ambient.g.saturating_add(ca.g).saturating_add(cb.g),
                        ambient.b.saturating_add(ca.b).saturating_add(cb.b),
                    ];
                }
            }
        }

        EffectMode::Comet => {
            if n == 1 {
                // Single-LED GPU lightbar: lock peak surge cleanly to `lap == 0.0` (matching LED 0
                // head arrival on multi-LED fans) with C1-continuous trailing decay and pre-arrival
                // smooth rise (zero discontinuous flash snap).
                let lap = (t * 0.72).rem_euclid(1.0);
                let u = if cfg.reverse {
                    (1.0 - lap).rem_euclid(1.0)
                } else {
                    lap
                };
                let rise_len = 0.18;
                let decay_end = 1.0 - rise_len;
                let surge = if u <= decay_end {
                    let decay_t = (1.0 - u / decay_end).clamp(0.0, 1.0);
                    smoothstep(0.0, 1.0, decay_t).powf(0.85 + (1.0 - smoothness) * 1.15)
                } else {
                    smoothstep(decay_end, 1.0, u)
                };
                let ambient = cfg.tertiary.scale(bright * 0.22);
                let head_mix = lerp_rgb(cfg.secondary, cfg.primary, surge);
                let comet = head_mix.scale(bright * surge);
                out[0] = [
                    ambient.r.saturating_add(comet.r),
                    ambient.g.saturating_add(comet.g),
                    ambient.b.saturating_add(comet.b),
                ];
            } else {
                let head = (t * 0.72).rem_euclid(1.0) * n as f32;
                let tail_frac = (0.30 + smoothness * 0.35) / scale.sqrt().max(0.5);
                let min_tail = 3.0_f32.min(n as f32);
                let tail_len = (n as f32 * tail_frac).clamp(min_tail, n as f32);
                let ambient = cfg.tertiary.scale(bright * 0.12);

                for (i, px) in out.iter_mut().enumerate() {
                    let mut dist = head - i as f32;
                    if cfg.reverse {
                        dist = -dist;
                    }
                    dist = dist.rem_euclid(n as f32);
                    let tail = if dist < tail_len {
                        let norm = 1.0 - (dist / tail_len);
                        norm * norm * norm
                    } else {
                        0.0
                    };
                    let head_mix = lerp_rgb(cfg.secondary, cfg.primary, tail);
                    let comet = head_mix.scale(bright * tail);
                    *px = [
                        ambient.r.saturating_add(comet.r),
                        ambient.g.saturating_add(comet.g),
                        ambient.b.saturating_add(comet.b),
                    ];
                }
            }
        }

        EffectMode::CyberFire => {
            if n == 1 {
                // Single-LED GPU lightbar: smooth rolling hearth ember bed matched to fan flame
                // cadence without high-frequency un-diffused spark jitter.
                let zp = zone_phase * TAU;
                let ember_ticks = ctx.time_s * (3.5 + speed_hz as f64 * 5.5);
                let tick0 = ember_ticks.floor() as u32;
                let tick1 = tick0.wrapping_add(1);
                let frac_tick = ease_blend((ember_ticks - ember_ticks.floor()) as f32, smoothness);
                let zone_seed = (ctx.zone_index as u32).wrapping_mul(7919);
                let s0 = hash_f32(zone_seed.wrapping_add(tick0.wrapping_mul(97)));
                let s1 = hash_f32(zone_seed.wrapping_add(tick1.wrapping_mul(97)));
                let spark = s0 + (s1 - s0) * frac_tick;

                let wave = 0.5
                    + 0.5
                        * ((-phase * 1.8 * dir + zp).sin() * 0.65
                            + (-phase * 3.1 * dir + 1.2).sin() * 0.35);
                let h = (0.28 + wave * 0.46 + spark * 0.24).clamp(0.24, 0.98);
                let c = if h < 0.60 {
                    lerp_rgb(cfg.tertiary, cfg.secondary, (h - 0.24) / 0.36)
                } else {
                    lerp_rgb(cfg.secondary, cfg.primary, (h - 0.60) / 0.38)
                };
                out[0] = c.scale(bright).to_array();
            } else {
                // Lightweight deterministic 1D thermal heat-field (Fire2012-inspired cooling,
                // spark injection, and neighbor diffusion) mapped through:
                // Black -> Tertiary (ember) -> Secondary (flame) -> Primary (hot core).
                let fire_ticks = ctx.time_s * (6.0 + speed_hz as f64 * 16.0);
                let tick0 = fire_ticks.floor() as u32;
                let tick1 = tick0.wrapping_add(1);
                let frac_tick = ease_blend((fire_ticks - fire_ticks.floor()) as f32, smoothness);
                let zone_seed = (ctx.zone_index as u32).wrapping_mul(7919);

                let mut heat = vec![0.0f32; n];
                for (i, slot) in heat.iter_mut().enumerate() {
                    let norm = i as f32 / (n.max(2) - 1) as f32;
                    let pos = if cfg.reverse { 1.0 - norm } else { norm };
                    // Natural cooling away from the heat source, modulated by spatial scale
                    let cooling = (pos * 0.85 * scale.sqrt()).clamp(0.0, 0.92);
                    let wave = 0.5
                        + 0.5
                            * ((pos * TAU * 1.4 * scale - phase * 2.8 + zone_phase * TAU).sin()
                                * 0.65
                                + (pos * TAU * 3.1 * scale - phase * 4.9).sin() * 0.35);

                    let idx_seed = (i as u32).wrapping_mul(31).wrapping_add(zone_seed);
                    let s0 = hash_f32(idx_seed.wrapping_add(tick0.wrapping_mul(97)));
                    let s1 = hash_f32(idx_seed.wrapping_add(tick1.wrapping_mul(97)));
                    let spark_noise = s0 + (s1 - s0) * frac_tick;

                    // Strongest embers near the base + leaping flame tongues upward
                    let base_boost = (1.0 - pos).powf(1.6) * 0.45;
                    let h = (base_boost + wave * 0.52 + spark_noise * 0.42 - cooling * 0.58)
                        .clamp(0.0, 1.0);
                    *slot = h;
                }

                // 2-pass neighbor diffusion controlled by `smoothness`
                let diff = 0.14 + smoothness * 0.16;
                let mut diffused = heat.clone();
                for _ in 0..2 {
                    for i in 0..n {
                        let prev = heat[if i == 0 { 0 } else { i - 1 }];
                        let curr = heat[i];
                        let next = heat[(i + 1).min(n - 1)];
                        diffused[i] =
                            (curr * (1.0 - 2.0 * diff) + (prev + next) * diff).clamp(0.0, 1.0);
                    }
                    heat.copy_from_slice(&diffused);
                }

                for (i, px) in out.iter_mut().enumerate() {
                    let h = heat[i];
                    let c = if h < 0.25 {
                        lerp_rgb(Rgb::BLACK, cfg.tertiary, h / 0.25)
                    } else if h < 0.65 {
                        lerp_rgb(cfg.tertiary, cfg.secondary, (h - 0.25) / 0.40)
                    } else {
                        lerp_rgb(cfg.secondary, cfg.primary, (h - 0.65) / 0.35)
                    };
                    *px = c.scale(bright).to_array();
                }
            }
        }

        EffectMode::TemperatureSync => {
            let cool = cfg.cool_c as f32;
            let hot = (cfg.hot_c as f32).max(cool + 1.0);

            let (u, over_hot) = match cfg.temp_source {
                TempSource::Gpu => {
                    if let Some(temp) = ctx.temp_c {
                        (((temp - cool) / (hot - cool)).clamp(0.0, 1.0), temp > hot)
                    } else {
                        // Graceful demo thermal curve when GPU temperature sensor is absent.
                        let demo_u = (0.5 + 0.42 * ((ctx.time_s * 0.35) as f32).sin()).clamp(0.0, 1.0);
                        (demo_u, false)
                    }
                }
                TempSource::CpuLoad => {
                    let load = ctx.cpu_load_pct.clamp(0.0, 100.0);
                    ((load / 100.0).clamp(0.0, 1.0), load >= 92.0)
                }
            };

            let base_color =
                sample_palette3(cfg.primary, cfg.secondary, cfg.tertiary, u, smoothness);
            let warn_pulse = if over_hot {
                0.60 + 0.40 * (0.5 + 0.5 * ((ctx.time_s * 6.0) as f32).sin())
            } else {
                1.0
            };

            for (i, px) in out.iter_mut().enumerate() {
                let frac = (i as f32 / n as f32) * TAU * scale;
                let shimmer = if n == 1 {
                    0.95 + 0.05 * (-phase * 1.2 + zone_phase * TAU).sin()
                } else {
                    0.93 + 0.07 * (frac - phase * 1.2 + zone_phase * TAU).sin()
                };
                *px = base_color.scale(bright * warn_pulse * shimmer).to_array();
            }
        }

        EffectMode::AudioReactive => {
            let sens = (cfg.audio_sensitivity.clamp(20, 200) as f32) / 100.0;
            let level = (ctx.audio_peak * sens).clamp(0.0, 1.0);
            let edge = 0.06 + smoothness * 0.18;
            let idle_shimmer =
                0.10 + 0.04 * (0.5 + 0.5 * (phase * 0.7 + zone_phase * TAU).sin());

            if n == 1 {
                // Single-LED GPU lightbar: proportional energy response across the 3-stop palette
                // regardless of `reverse` (reverse flips the palette progression direction).
                let energy = (idle_shimmer + (1.0 - idle_shimmer) * level.powf(0.85)).clamp(0.0, 1.0);
                let palette_u = if cfg.reverse { 1.0 - level } else { level };
                let c = sample_palette3(
                    cfg.primary,
                    cfg.secondary,
                    cfg.tertiary,
                    palette_u,
                    smoothness,
                );
                out[0] = c.scale(bright * energy).to_array();
            } else {
                for (i, px) in out.iter_mut().enumerate() {
                    let center_dist = ((i as f32 + 0.5) / n as f32 - 0.5).abs() * 2.0;
                    let d = if cfg.reverse {
                        1.0 - center_dist
                    } else {
                        center_dist
                    };
                    let fill = smoothstep(level + edge, level - edge, d);
                    let energy = (idle_shimmer
                        + (1.0 - idle_shimmer) * fill * (0.25 + 0.75 * level))
                        .clamp(0.0, 1.0);
                    let palette_u = (d * scale.min(1.5)).clamp(0.0, 1.0);
                    let c = sample_palette3(
                        cfg.primary,
                        cfg.secondary,
                        cfg.tertiary,
                        palette_u,
                        smoothness,
                    );
                    *px = c.scale(bright * energy).to_array();
                }
            }
        }
    }

    out
}

/// Legacy single-channel convenience wrapper delegating to [`render_effect`].
pub fn render_channel(
    cfg: &EffectConfig,
    led_count: usize,
    t_secs: f32,
    phase_offset: f32,
) -> Vec<[u8; 3]> {
    let ctx = RenderContext {
        time_s: (t_secs + phase_offset) as f64,
        ..Default::default()
    };
    render_effect(cfg, led_count, &ctx)
}

/// Convert HSV (`h` in 0..1, `s` in 0..1, `v` in 0..1) to `[r, g, b]`.
pub fn hsv_to_rgb(h: f32, s: f32, v: f32) -> [u8; 3] {
    let h = h.rem_euclid(1.0) * 6.0;
    let i = h.floor() as u32;
    let f = h - i as f32;
    let p = v * (1.0 - s);
    let q = v * (1.0 - s * f);
    let t = v * (1.0 - s * (1.0 - f));
    let (r, g, b) = match i % 6 {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    };
    [
        (r * 255.0).round().clamp(0.0, 255.0) as u8,
        (g * 255.0).round().clamp(0.0, 255.0) as u8,
        (b * 255.0).round().clamp(0.0, 255.0) as u8,
    ]
}

/// Convert RGB to HSV `(h 0..360, s 0..100, v 0..100)`.
pub fn rgb_to_hsv(rgb: Rgb) -> (f32, f32, f32) {
    let r = rgb.r as f32 / 255.0;
    let g = rgb.g as f32 / 255.0;
    let b = rgb.b as f32 / 255.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;

    let h = if delta == 0.0 {
        0.0
    } else if max == r {
        60.0 * (((g - b) / delta).rem_euclid(6.0))
    } else if max == g {
        60.0 * (((b - r) / delta) + 2.0)
    } else {
        60.0 * (((r - g) / delta) + 4.0)
    };
    let s = if max == 0.0 { 0.0 } else { delta / max };
    (h, s * 100.0, max * 100.0)
}

pub fn lerp_rgb(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    Rgb {
        r: (a.r as f32 + (b.r as f32 - a.r as f32) * t).round() as u8,
        g: (a.g as f32 + (b.g as f32 - a.g as f32) * t).round() as u8,
        b: (a.b as f32 + (b.b as f32 - a.b as f32) * t).round() as u8,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::config::{AppConfig, builtin_presets};
    use crate::hal::{RgbController, VirtualDemoController};

    #[test]
    fn all_14_effects_never_panic_on_edge_led_counts() {
        for &mode in EffectMode::ALL {
            for &led_count in &[0usize, 1, 2, 3, 20, 120] {
                for &reverse in &[false, true] {
                    let cfg = EffectConfig {
                        mode,
                        primary: Rgb::new(0, 229, 255),
                        secondary: Rgb::new(255, 42, 133),
                        tertiary: Rgb::new(30, 27, 75),
                        brightness: 90,
                        speed: 65,
                        reverse,
                        scale: 120,
                        zone_phase: 25,
                        smoothness: 75,
                        ..EffectConfig::default()
                    };
                    let ctx = RenderContext {
                        time_s: 1.75,
                        zone_index: 3,
                        temp_c: Some(54.0),
                        cpu_load_pct: 32.0,
                        audio_peak: 0.6,
                    };
                    let frame = render_effect(&cfg, led_count, &ctx);
                    assert_eq!(
                        frame.len(),
                        led_count.clamp(1, 500),
                        "mode={mode:?} led_count={led_count}"
                    );
                }
            }
        }
    }

    #[test]
    fn gamma_22_lut_monotonic_and_bounded() {
        assert_eq!(GAMMA_22_LUT[0], 0);
        assert_eq!(GAMMA_22_LUT[255], 255);
        assert!(GAMMA_22_LUT[128] >= 50 && GAMMA_22_LUT[128] <= 62);
        for i in 0..255 {
            assert!(
                GAMMA_22_LUT[i] <= GAMMA_22_LUT[i + 1],
                "LUT must be monotonic at index {i}: {} > {}",
                GAMMA_22_LUT[i],
                GAMMA_22_LUT[i + 1]
            );
        }
        let corrected = apply_gamma_22(&[[0, 128, 255]]);
        assert_eq!(corrected, vec![[0, GAMMA_22_LUT[128], 255]]);
    }

    #[test]
    fn sample_palette3_hits_exact_stops() {
        let p = Rgb::new(255, 0, 0);
        let s = Rgb::new(0, 255, 0);
        let t = Rgb::new(0, 0, 255);
        assert_eq!(sample_palette3(p, s, t, 0.0, 0.5), p);
        assert_eq!(sample_palette3(p, s, t, 0.5, 0.5), s);
        assert_eq!(sample_palette3(p, s, t, 1.0, 0.5), t);
        let q = sample_palette3(p, s, t, 0.25, 0.0);
        assert_eq!(q, Rgb::new(128, 128, 0));
    }

    #[test]
    fn all_14_effects_render_valid_frames() {
        assert_eq!(EffectMode::ALL.len(), 14);
        let ctx = RenderContext {
            time_s: 1.75,
            zone_index: 1,
            temp_c: Some(64.0),
            cpu_load_pct: 42.0,
            audio_peak: 0.65,
        };
        for &mode in EffectMode::ALL {
            let cfg = EffectConfig {
                mode,
                ..EffectConfig::default()
            };
            let frame = render_effect(&cfg, 24, &ctx);
            assert_eq!(frame.len(), 24, "mode {mode:?} returned wrong length");
            if mode == EffectMode::Off {
                assert!(frame.iter().all(|&px| px == [0, 0, 0]));
            } else {
                assert!(
                    frame.iter().any(|&px| px != [0, 0, 0]),
                    "mode {mode:?} rendered all black unexpectedly"
                );
            }
        }
    }

    #[test]
    fn temperature_sync_reacts_to_cool_and_hot_bounds() {
        let cfg = EffectConfig {
            mode: EffectMode::TemperatureSync,
            primary: Rgb::new(0, 229, 255),
            secondary: Rgb::new(245, 158, 11),
            tertiary: Rgb::new(255, 46, 84),
            brightness: 100,
            cool_c: 38,
            hot_c: 82,
            temp_source: TempSource::Gpu,
            ..EffectConfig::default()
        };
        let cool_frame = render_effect(
            &cfg,
            8,
            &RenderContext {
                time_s: 0.0,
                temp_c: Some(38.0),
                ..Default::default()
            },
        );
        let hot_frame = render_effect(
            &cfg,
            8,
            &RenderContext {
                time_s: 0.0,
                temp_c: Some(82.0),
                ..Default::default()
            },
        );
        // Cool frame is cyan-dominant (b > r); hot frame is crimson-dominant (r > b).
        assert!(cool_frame[0][2] > cool_frame[0][0]);
        assert!(hot_frame[0][0] > hot_frame[0][2]);
    }

    #[test]
    fn audio_reactive_expands_from_center_on_peak() {
        let cfg = EffectConfig {
            mode: EffectMode::AudioReactive,
            brightness: 100,
            audio_sensitivity: 100,
            ..EffectConfig::default()
        };
        let silent = render_effect(
            &cfg,
            20,
            &RenderContext {
                time_s: 1.0,
                audio_peak: 0.0,
                ..Default::default()
            },
        );
        let loud = render_effect(
            &cfg,
            20,
            &RenderContext {
                time_s: 1.0,
                audio_peak: 0.95,
                ..Default::default()
            },
        );
        let sum_silent: u32 = silent.iter().map(|p| p[0] as u32 + p[1] as u32 + p[2] as u32).sum();
        let sum_loud: u32 = loud.iter().map(|p| p[0] as u32 + p[1] as u32 + p[2] as u32).sum();
        assert!(sum_loud > sum_silent * 3);
    }

    #[test]
    fn single_led_gpu_effects_are_continuous_and_match_fan_cadence() {
        let base_cfg = EffectConfig {
            mode: EffectMode::Comet,
            primary: Rgb::new(0, 240, 255),
            secondary: Rgb::new(255, 42, 133),
            tertiary: Rgb::new(27, 11, 46),
            brightness: 92,
            speed: 55,
            scale: 110,
            zone_phase: 0,
            smoothness: 55,
            ..EffectConfig::default()
        };

        // 1. Comet on 1-LED GPU must never hard-snap > 75 RGB units across a 33ms step
        let mut prev = render_effect(
            &base_cfg,
            1,
            &RenderContext {
                time_s: 0.0,
                ..Default::default()
            },
        )[0];
        let mut max_step = 0i16;
        for frame_i in 1..=90 {
            let cur = render_effect(
                &base_cfg,
                1,
                &RenderContext {
                    time_s: frame_i as f64 / 30.0,
                    ..Default::default()
                },
            )[0];
            for ch in 0..3 {
                max_step = max_step.max((cur[ch] as i16 - prev[ch] as i16).abs());
            }
            prev = cur;
        }
        assert!(
            max_step < 85,
            "1-LED Comet had an abrupt flash discontinuity: max_step={max_step}"
        );

        // 2. NeonPulse on 1-LED GPU must stay visibly lit across the whole cycle (never blacked out)
        let neon_cfg = EffectConfig {
            mode: EffectMode::NeonPulse,
            ..base_cfg.clone()
        };
        let mut min_sum = u32::MAX;
        for frame_i in 0..60 {
            let px = render_effect(
                &neon_cfg,
                1,
                &RenderContext {
                    time_s: frame_i as f64 / 30.0,
                    ..Default::default()
                },
            )[0];
            min_sum = min_sum.min(px[0] as u32 + px[1] as u32 + px[2] as u32);
        }
        assert!(
            min_sum >= 20,
            "1-LED NeonPulse dropped too dark during cycle: min_sum={min_sum}"
        );

        // 3. AudioReactive on 1-LED GPU must still light up brightly even when `reverse = true`
        let audio_rev = EffectConfig {
            mode: EffectMode::AudioReactive,
            reverse: true,
            ..base_cfg
        };
        let rev_loud = render_effect(
            &audio_rev,
            1,
            &RenderContext {
                time_s: 1.0,
                audio_peak: 0.9,
                ..Default::default()
            },
        )[0];
        assert!(
            (rev_loud[0] as u32 + rev_loud[1] as u32 + rev_loud[2] as u32) > 180,
            "1-LED reversed AudioReactive unexpectedly stayed dark: {rev_loud:?}"
        );
    }

    #[test]
    fn flashing_effects_sync_gpu_and_fans_in_lockstep_at_zero_phase() {
        fn frame_luma(frame: &[[u8; 3]]) -> f64 {
            let sum: f64 = frame
                .iter()
                .map(|px| 0.2126 * px[0] as f64 + 0.7152 * px[1] as f64 + 0.0722 * px[2] as f64)
                .sum();
            sum / frame.len() as f64
        }

        fn pearson_corr(xs: &[f64], ys: &[f64]) -> f64 {
            assert_eq!(xs.len(), ys.len());
            let n = xs.len() as f64;
            let mean_x = xs.iter().sum::<f64>() / n;
            let mean_y = ys.iter().sum::<f64>() / n;
            let mut cov = 0.0;
            let mut var_x = 0.0;
            let mut var_y = 0.0;
            for (&x, &y) in xs.iter().zip(ys.iter()) {
                let dx = x - mean_x;
                let dy = y - mean_y;
                cov += dx * dy;
                var_x += dx * dx;
                var_y += dy * dy;
            }
            cov / (var_x.sqrt() * var_y.sqrt())
        }

        let steps = 120usize;
        let dt = 6.0 / steps as f64; // 0.05s per frame over t = 0.0..6.0s

        for mode in [EffectMode::Breathing, EffectMode::NeonPulse] {
            let cfg = EffectConfig {
                mode,
                primary: Rgb::new(0, 240, 255),
                secondary: Rgb::new(255, 42, 133),
                tertiary: Rgb::new(27, 11, 46),
                brightness: 92,
                speed: 55,
                scale: 110,
                zone_phase: 0,
                smoothness: 55,
                reverse: false,
                ..EffectConfig::default()
            };

            let mut fan0_curve = Vec::with_capacity(steps);
            let mut fan1_curve = Vec::with_capacity(steps);
            let mut gpu_curve = Vec::with_capacity(steps);

            for step in 0..steps {
                let t = step as f64 * dt;
                let fan0 = render_effect(
                    &cfg,
                    20,
                    &RenderContext {
                        time_s: t,
                        zone_index: 0,
                        ..Default::default()
                    },
                );
                let fan1 = render_effect(
                    &cfg,
                    20,
                    &RenderContext {
                        time_s: t,
                        zone_index: 1,
                        ..Default::default()
                    },
                );
                let gpu = render_effect(
                    &cfg,
                    1,
                    &RenderContext {
                        time_s: t,
                        zone_index: 2,
                        ..Default::default()
                    },
                );
                assert_eq!(
                    fan0, fan1,
                    "{mode:?}: fan zones 0 and 1 diverged at zone_phase=0 (t={t:.2}s)"
                );
                fan0_curve.push(frame_luma(&fan0));
                fan1_curve.push(frame_luma(&fan1));
                gpu_curve.push(frame_luma(&gpu));
            }

            // High normalized brightness correlation across the full 6s trace
            let corr = pearson_corr(&fan0_curve, &gpu_curve);
            assert!(
                corr >= 0.92,
                "{mode:?}: expected GPU/fan brightness correlation >= 0.92, got {corr:.4}"
            );
            assert!((pearson_corr(&fan0_curve, &fan1_curve) - 1.0).abs() < 1e-9);

            // First-cycle peak and trough timestamps must match within 1 frame (<= 0.05s)
            // Also verify every local peak/trough across the 6s window aligns within 1 frame.
            let first_cycle_len = 36usize; // covers > 1 full beat at speed=55
            let fan_peak_idx = (0..first_cycle_len)
                .max_by(|&a, &b| fan0_curve[a].total_cmp(&fan0_curve[b]))
                .unwrap();
            let gpu_peak_idx = (0..first_cycle_len)
                .max_by(|&a, &b| gpu_curve[a].total_cmp(&gpu_curve[b]))
                .unwrap();
            let peak_delta_s = (fan_peak_idx as f64 - gpu_peak_idx as f64).abs() * dt;
            assert!(
                peak_delta_s <= 0.05 + 1e-9,
                "{mode:?}: peak brightness mismatch fan={:.2}s vs gpu={:.2}s (delta={peak_delta_s:.3}s)",
                fan_peak_idx as f64 * dt,
                gpu_peak_idx as f64 * dt
            );

            let fan_trough_idx = (0..first_cycle_len)
                .min_by(|&a, &b| fan0_curve[a].total_cmp(&fan0_curve[b]))
                .unwrap();
            let gpu_trough_idx = (0..first_cycle_len)
                .min_by(|&a, &b| gpu_curve[a].total_cmp(&gpu_curve[b]))
                .unwrap();
            let trough_delta_s = (fan_trough_idx as f64 - gpu_trough_idx as f64).abs() * dt;
            assert!(
                trough_delta_s <= 0.05 + 1e-9,
                "{mode:?}: dark-trough mismatch fan={:.2}s vs gpu={:.2}s (delta={trough_delta_s:.3}s)",
                fan_trough_idx as f64 * dt,
                gpu_trough_idx as f64 * dt
            );

            // Verify global peak and global trough across all 120 samples also align within 1 frame
            // (for modes with distinct primary/secondary peaks, check every GPU local extremum has
            // a matching fan local extremum within <= 1 frame).
            let gpu_min = gpu_curve.iter().copied().fold(f64::INFINITY, f64::min);
            let gpu_max = gpu_curve.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            let span = gpu_max - gpu_min;
            for i in 1..(steps - 1) {
                if gpu_curve[i] >= gpu_curve[i - 1]
                    && gpu_curve[i] >= gpu_curve[i + 1]
                    && gpu_curve[i] > gpu_min + span * 0.5
                {
                    let win_lo = i.saturating_sub(2);
                    let win_hi = (i + 2).min(steps - 1);
                    let fan_local_peak = (win_lo..=win_hi)
                        .max_by(|&a, &b| fan0_curve[a].total_cmp(&fan0_curve[b]))
                        .unwrap();
                    let delta = (fan_local_peak as f64 - i as f64).abs() * dt;
                    assert!(
                        delta <= 0.05 + 1e-9,
                        "{mode:?}: local peak at t={:.2}s misaligned with fan peak at t={:.2}s",
                        i as f64 * dt,
                        fan_local_peak as f64 * dt
                    );
                }
                if gpu_curve[i] <= gpu_curve[i - 1]
                    && gpu_curve[i] <= gpu_curve[i + 1]
                    && gpu_curve[i] < gpu_min + span * 0.25
                {
                    let win_lo = i.saturating_sub(2);
                    let win_hi = (i + 2).min(steps - 1);
                    let fan_local_trough = (win_lo..=win_hi)
                        .min_by(|&a, &b| fan0_curve[a].total_cmp(&fan0_curve[b]))
                        .unwrap();
                    let delta = (fan_local_trough as f64 - i as f64).abs() * dt;
                    assert!(
                        delta <= 0.05 + 1e-9,
                        "{mode:?}: local trough at t={:.2}s misaligned with fan trough at t={:.2}s",
                        i as f64 * dt,
                        fan_local_trough as f64 * dt
                    );
                }
            }
        }

        // Comet peak on n == 1 GPU aligns cleanly to lap == 0.0 (matching LED 0 arrival on n == 20 fans)
        let comet_cfg = EffectConfig {
            mode: EffectMode::Comet,
            primary: Rgb::new(255, 195, 0),
            secondary: Rgb::new(255, 77, 0),
            tertiary: Rgb::new(42, 8, 0),
            brightness: 95,
            speed: 58,
            scale: 100,
            zone_phase: 0,
            smoothness: 50,
            reverse: false,
            ..EffectConfig::default()
        };
        let comet_fan_0 = render_effect(
            &comet_cfg,
            20,
            &RenderContext {
                time_s: 0.0,
                zone_index: 0,
                ..Default::default()
            },
        );
        let comet_gpu_0 = render_effect(
            &comet_cfg,
            1,
            &RenderContext {
                time_s: 0.0,
                zone_index: 2,
                ..Default::default()
            },
        );
        // At t = 0.0 (lap == 0.0), both fan LED 0 and 1-LED GPU must be at full peak surge!
        assert!(frame_luma(&comet_fan_0[..1]) > 180.0);
        assert!(frame_luma(&comet_gpu_0) > 180.0);

        // Verify all factory NeonPulse and Breathing presets from PRESET_CATALOG stay in lockstep
        for meta in crate::engine::presets_catalog::PRESET_CATALOG {
            if !matches!(meta.mode, EffectMode::Breathing | EffectMode::NeonPulse) {
                continue;
            }
            let cfg = meta.effect_config();
            assert_eq!(cfg.zone_phase, 0, "preset {} must have zone_phase=0", meta.id);
            let mut fan_curve = Vec::with_capacity(steps);
            let mut gpu_curve = Vec::with_capacity(steps);
            for step in 0..steps {
                let t = step as f64 * dt;
                let fan = render_effect(
                    &cfg,
                    20,
                    &RenderContext {
                        time_s: t,
                        zone_index: 0,
                        ..Default::default()
                    },
                );
                let gpu = render_effect(
                    &cfg,
                    1,
                    &RenderContext {
                        time_s: t,
                        zone_index: 2,
                        ..Default::default()
                    },
                );
                fan_curve.push(frame_luma(&fan));
                gpu_curve.push(frame_luma(&gpu));
            }
            let corr = pearson_corr(&fan_curve, &gpu_curve);
            assert!(
                corr >= 0.92,
                "Factory preset '{}' ({:?}) GPU/fan brightness correlation dropped to {corr:.4}",
                meta.id,
                meta.mode
            );
        }
    }

    #[test]
    fn v1_config_migrates_losslessly_to_v2() {
        let v1_json = r#"{
            "master_power": true,
            "sync_all": false,
            "global_effect": {
                "mode": "GradientFlow",
                "primary": { "r": 0, "g": 229, "b": 255 },
                "secondary": { "r": 139, "g": 92, "b": 246 },
                "brightness": 85,
                "speed": 45,
                "reverse": false
            },
            "channels": [
                {
                    "direct_channel": 0,
                    "name": "ARGB 1 (空口)",
                    "enabled": false,
                    "fan_count": 0,
                    "led_count": 20,
                    "parallel_fans": true,
                    "effect": {
                        "mode": "Off",
                        "primary": { "r": 0, "g": 0, "b": 0 },
                        "secondary": { "r": 0, "g": 0, "b": 0 },
                        "brightness": 0,
                        "speed": 30,
                        "reverse": false
                    }
                },
                {
                    "direct_channel": 1,
                    "name": "Rear Fan",
                    "enabled": true,
                    "fan_count": 1,
                    "led_count": 20,
                    "parallel_fans": true,
                    "effect": {
                        "mode": "Static",
                        "primary": { "r": 255, "g": 128, "b": 0 },
                        "secondary": { "r": 0, "g": 0, "b": 0 },
                        "brightness": 70,
                        "speed": 30,
                        "reverse": false
                    }
                },
                {
                    "direct_channel": 2,
                    "name": "Main Fans x5",
                    "enabled": true,
                    "fan_count": 5,
                    "led_count": 24,
                    "parallel_fans": true,
                    "effect": {
                        "mode": "Comet",
                        "primary": { "r": 255, "g": 38, "b": 68 },
                        "secondary": { "r": 255, "g": 140, "b": 0 },
                        "brightness": 90,
                        "speed": 55,
                        "reverse": true
                    }
                }
            ],
            "active_preset_id": "custom-999",
            "presets": [
                {
                    "id": "aurora",
                    "name": "极光流光",
                    "sync_all": true,
                    "global_effect": {
                        "mode": "GradientFlow",
                        "primary": { "r": 0, "g": 229, "b": 255 },
                        "secondary": { "r": 139, "g": 92, "b": 246 },
                        "brightness": 85,
                        "speed": 45,
                        "reverse": false
                    },
                    "channel_effects": [
                        { "mode": "Static", "primary": { "r": 0, "g": 0, "b": 0 }, "secondary": { "r": 0, "g": 0, "b": 0 }, "brightness": 50, "speed": 20, "reverse": false },
                        { "mode": "Static", "primary": { "r": 0, "g": 0, "b": 0 }, "secondary": { "r": 0, "g": 0, "b": 0 }, "brightness": 50, "speed": 20, "reverse": false },
                        { "mode": "Static", "primary": { "r": 0, "g": 0, "b": 0 }, "secondary": { "r": 0, "g": 0, "b": 0 }, "brightness": 50, "speed": 20, "reverse": false }
                    ]
                },
                {
                    "id": "custom-999",
                    "name": "My Desk Glow",
                    "sync_all": false,
                    "global_effect": {
                        "mode": "Static",
                        "primary": { "r": 10, "g": 20, "b": 30 },
                        "secondary": { "r": 40, "g": 50, "b": 60 },
                        "brightness": 60,
                        "speed": 25,
                        "reverse": false
                    },
                    "channel_effects": [
                        { "mode": "Off", "primary": { "r": 0, "g": 0, "b": 0 }, "secondary": { "r": 0, "g": 0, "b": 0 }, "brightness": 0, "speed": 20, "reverse": false },
                        { "mode": "Static", "primary": { "r": 10, "g": 20, "b": 30 }, "secondary": { "r": 40, "g": 50, "b": 60 }, "brightness": 60, "speed": 25, "reverse": false },
                        { "mode": "Comet", "primary": { "r": 10, "g": 20, "b": 30 }, "secondary": { "r": 40, "g": 50, "b": 60 }, "brightness": 80, "speed": 50, "reverse": false }
                    ]
                }
            ],
            "launch_minimized": true,
            "close_behavior": "MinimizeToTray",
            "language": "ZhCn"
        }"#;

        let mut cfg = AppConfig::from_json_str(v1_json).expect("v1 migration must succeed");
        assert_eq!(cfg.zones.len(), 3);
        assert_eq!(cfg.zones[0].id, "argb-0");
        assert!(!cfg.zones[0].enabled);
        assert_eq!(cfg.zones[2].id, "argb-2");
        assert_eq!(cfg.zones[2].device_count, 5);
        assert_eq!(cfg.zones[2].led_count, 24);
        assert!(cfg.gamma_correction);
        assert!(!cfg.demo_mode);
        assert_eq!(cfg.global_effect.tertiary, Rgb::new(0x1E, 0x1B, 0x4B));
        assert_eq!(cfg.global_effect.scale, 100);
        // 86 curated v3 built-ins + 1 preserved custom preset
        assert_eq!(builtin_presets().len(), 86);
        assert_eq!(cfg.presets.len(), 87);
        assert_eq!(cfg.active_preset_id.as_deref(), Some("custom-999"));
        let custom = cfg.presets.iter().find(|p| p.id == "custom-999").unwrap();
        assert_eq!(custom.zone_effects.len(), 3);
        assert_eq!(custom.zone_effects[2].0, "argb-2");

        // Reconciling with Demo Mode and back preserves argb-2 user customizations
        let demo = VirtualDemoController::new();
        cfg.reconcile_with_topology(demo.topology());
        assert_eq!(cfg.zones.len(), 3);
        assert_eq!(cfg.zones[0].id, "demo-fans");
        assert_eq!(cfg.zones[0].device_count, 3);
        assert_eq!(cfg.zones[2].id, "demo-strip");
        assert_eq!(cfg.zones[2].led_count, 24);
        assert!(cfg.saved_zone_profiles.iter().any(|z| z.id == "argb-2" && z.device_count == 5));
    }
}
