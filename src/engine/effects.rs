//! Pure-math RGB frame generator shared by both the USB HID driver and the live UI Canvas.

use std::f32::consts::TAU;

use crate::engine::config::{EffectConfig, EffectMode, Rgb};

/// Render `led_count` RGB pixels for a given effect and elapsed time `t_secs`.
/// Always returns `led_count` items, and pads trailing LEDs to black if `hardware_pad > led_count`.
pub fn render_channel(
    cfg: &EffectConfig,
    led_count: usize,
    t_secs: f32,
    phase_offset: f32,
) -> Vec<[u8; 3]> {
    let n = led_count.clamp(1, 120);
    let mut out = vec![[0u8; 3]; n];
    let bright = (cfg.brightness as f32 / 100.0).clamp(0.0, 1.0);
    if bright <= 0.0 || cfg.mode == EffectMode::Off {
        return out;
    }

    // Speed 1..=100 mapped to cycles/sec (0.08 Hz .. 1.6 Hz)
    let speed_hz = 0.08 + (cfg.speed.clamp(1, 100) as f32 / 100.0) * 1.52;
    let dir = if cfg.reverse { -1.0f32 } else { 1.0f32 };
    let t = t_secs * speed_hz * dir + phase_offset;

    match cfg.mode {
        EffectMode::Off => {}
        EffectMode::Static => {
            let c = cfg.primary.scale(bright).to_array();
            for px in &mut out {
                *px = c;
            }
        }
        EffectMode::RainbowWave => {
            for (i, px) in out.iter_mut().enumerate() {
                let frac = i as f32 / n as f32;
                let hue = (frac - t * 0.45).rem_euclid(1.0);
                *px = hsv_to_rgb(hue, 1.0, bright);
            }
        }
        EffectMode::GradientFlow => {
            for (i, px) in out.iter_mut().enumerate() {
                let frac = i as f32 / n as f32;
                let wave = 0.5 + 0.5 * ((frac - t * 0.4) * TAU).cos();
                *px = lerp_rgb(cfg.primary, cfg.secondary, wave)
                    .scale(bright)
                    .to_array();
            }
        }
        EffectMode::Breathing => {
            // Smooth dual-color breathing cycle: 0..1 primary, 1..2 secondary
            let cycle = (t_secs * speed_hz * 0.5).rem_euclid(2.0);
            let use_secondary = cycle >= 1.0 && cfg.secondary != cfg.primary;
            let local = cycle.fract();
            // Ease in/out sine curve with tiny dark floor
            let breath = 0.06 + 0.94 * (0.5 - 0.5 * (local * TAU).cos());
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
        EffectMode::Comet => {
            let head = (t * 0.75).rem_euclid(1.0) * n as f32;
            let tail_len = (n as f32 * 0.48).max(4.0);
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
                // Subtle ambient glow from secondary color + blazing comet head from primary
                let ambient = cfg.secondary.scale(bright * 0.14);
                let comet = cfg.primary.scale(bright * tail);
                *px = [
                    ambient.r.saturating_add(comet.r),
                    ambient.g.saturating_add(comet.g),
                    ambient.b.saturating_add(comet.b),
                ];
            }
        }
        EffectMode::Starlight => {
            let base = cfg.secondary.scale(bright * 0.22);
            for (i, px) in out.iter_mut().enumerate() {
                // Deterministic per-LED twinkle phase using golden-ratio hash
                let seed = ((i as f32 * 1.618_034 + 0.37).fract()) * TAU;
                let freq = 0.7 + ((i * 7 + 3) % 11) as f32 * 0.11;
                let s = (t_secs * speed_hz * freq + seed).sin();
                let glint = if s > 0.35 {
                    let g = (s - 0.35) / 0.65;
                    g * g * g
                } else {
                    0.0
                };
                let c = lerp_rgb(base, cfg.primary.scale(bright), glint);
                *px = c.to_array();
            }
        }
        EffectMode::ColorCycle => {
            let hue = (t_secs * speed_hz * 0.18).rem_euclid(1.0);
            let c = hsv_to_rgb(hue, 1.0, bright);
            for px in &mut out {
                *px = c;
            }
        }
    }

    out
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
