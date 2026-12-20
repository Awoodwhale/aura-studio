//! Background lighting engine thread + Windows Sleep/Wake & USB Reconnect watcher.
//!
//! - Uses 0% CPU when Static / Off (blocks on Condvar until config changes or system wakes).
//! - Streams smooth 30 FPS Direct frames when animated.
//! - Shares exact live RGB frame snapshot with the NSH Direct2D Canvas visualizer.

pub mod asus_guard;
pub mod autostart;
pub mod config;
pub mod effects;

use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant};

use crate::engine::config::{AppConfig, Preset};
use crate::engine::effects::render_channel;
use crate::hid::AuraDevice;

const TARGET_FPS: u64 = 30;
const FRAME_INTERVAL: Duration = Duration::from_millis(1000 / TARGET_FPS);
/// Clear up to 120 LEDs when led_count changes or turns off so trailing physical LEDs never stay lit.
const HARDWARE_PAD_LEDS: usize = 120;

#[derive(Debug, Clone, PartialEq)]
pub struct LiveSnapshot {
    pub connected: bool,
    pub device_name: String,
    pub firmware: String,
    pub vid_pid: String,
    pub last_error: Option<String>,
    pub channel_frames: [Vec<[u8; 3]>; 3],
    pub frame_seq: u64,
    pub anim_time: f32,
}

impl Default for LiveSnapshot {
    fn default() -> Self {
        Self {
            connected: false,
            device_name: "AURA LED Controller".to_string(),
            firmware: "检测中...".to_string(),
            vid_pid: "0B05:1BED".to_string(),
            last_error: None,
            channel_frames: [vec![[0; 3]; 20], vec![[0; 3]; 20], vec![[0; 3]; 20]],
            frame_seq: 0,
            anim_time: 0.0,
        }
    }
}

struct EngineState {
    config: AppConfig,
    dirty: bool,
    reconnect_requested: bool,
    shutdown: bool,
    /// When true, pads the next write to 120 LEDs to wipe any leftover higher-index LEDs.
    pad_next_frame: bool,
}

pub struct AuraEngine {
    state: Mutex<EngineState>,
    wake_cv: Condvar,
    snapshot: Mutex<LiveSnapshot>,
}

static GLOBAL_ENGINE: OnceLock<Arc<AuraEngine>> = OnceLock::new();

impl AuraEngine {
    pub fn global() -> Arc<Self> {
        GLOBAL_ENGINE
            .get_or_init(|| {
                let initial_cfg = AppConfig::load();
                let engine = Arc::new(Self {
                    state: Mutex::new(EngineState {
                        config: initial_cfg,
                        dirty: true,
                        reconnect_requested: true,
                        shutdown: false,
                        pad_next_frame: true,
                    }),
                    wake_cv: Condvar::new(),
                    snapshot: Mutex::new(LiveSnapshot::default()),
                });
                Self::spawn_worker(Arc::clone(&engine));
                engine
            })
            .clone()
    }

    pub fn config(&self) -> AppConfig {
        self.state.lock().unwrap().config.clone()
    }

    pub fn snapshot(&self) -> LiveSnapshot {
        self.snapshot.lock().unwrap().clone()
    }

    pub fn update_config<F: FnOnce(&mut AppConfig)>(&self, f: F) -> AppConfig {
        let updated = {
            let mut st = self.state.lock().unwrap();
            let old_counts = [
                st.config.channels[0].led_count,
                st.config.channels[1].led_count,
                st.config.channels[2].led_count,
            ];
            let old_enabled = [
                st.config.channels[0].enabled,
                st.config.channels[1].enabled,
                st.config.channels[2].enabled,
            ];
            f(&mut st.config);
            let new_counts = [
                st.config.channels[0].led_count,
                st.config.channels[1].led_count,
                st.config.channels[2].led_count,
            ];
            let new_enabled = [
                st.config.channels[0].enabled,
                st.config.channels[1].enabled,
                st.config.channels[2].enabled,
            ];
            if new_counts != old_counts || new_enabled != old_enabled || !st.config.master_power {
                st.pad_next_frame = true;
            }
            st.dirty = true;
            st.config.clone()
        };
        let _ = updated.save();
        self.wake_cv.notify_all();
        updated
    }

    pub fn apply_preset(&self, preset_id: &str) -> AppConfig {
        self.update_config(|cfg| {
            if let Some(p) = cfg.presets.iter().find(|p| p.id == preset_id).cloned() {
                cfg.master_power = p.global_effect.mode != config::EffectMode::Off;
                cfg.sync_all = p.sync_all;
                cfg.global_effect = p.global_effect;
                for i in 0..3 {
                    cfg.channels[i].effect = p.channel_effects[i].clone();
                }
                cfg.active_preset_id = Some(p.id);
            }
        })
    }

    pub fn save_custom_preset(&self, name: String) -> AppConfig {
        let trimmed = name.trim();
        let label = if trimmed.is_empty() {
            "自定义方案".to_string()
        } else {
            trimmed.to_string()
        };
        self.update_config(|cfg| {
            let id = format!(
                "custom-{}",
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0)
            );
            let preset = Preset {
                id: id.clone(),
                name: label,
                sync_all: cfg.sync_all,
                global_effect: cfg.global_effect.clone(),
                channel_effects: [
                    cfg.channels[0].effect.clone(),
                    cfg.channels[1].effect.clone(),
                    cfg.channels[2].effect.clone(),
                ],
            };
            cfg.presets.push(preset);
            cfg.active_preset_id = Some(id);
        })
    }

    pub fn delete_preset(&self, preset_id: &str) -> AppConfig {
        self.update_config(|cfg| {
            cfg.presets.retain(|p| p.id != preset_id);
            if cfg.active_preset_id.as_deref() == Some(preset_id) {
                cfg.active_preset_id = None;
            }
        })
    }

    pub fn toggle_power(&self) -> AppConfig {
        self.update_config(|cfg| {
            cfg.master_power = !cfg.master_power;
        })
    }

    pub fn request_reconnect(&self) {
        {
            let mut st = self.state.lock().unwrap();
            st.reconnect_requested = true;
            st.dirty = true;
            st.pad_next_frame = true;
        }
        self.wake_cv.notify_all();
    }

    pub fn shutdown(&self) {
        {
            let mut st = self.state.lock().unwrap();
            st.shutdown = true;
        }
        self.wake_cv.notify_all();
    }

    fn spawn_worker(engine: Arc<Self>) {
        thread::Builder::new()
            .name("aura-hid-engine".to_string())
            .spawn(move || {
                let start = Instant::now();
                let mut device: Option<AuraDevice> = None;
                let mut last_reconnect_try = Instant::now() - Duration::from_secs(10);

                loop {
                    let (cfg, reconnect, pad_frame, shutdown) = {
                        let mut st = engine.state.lock().unwrap();
                        if st.shutdown {
                            break;
                        }
                        if !st.dirty && !st.reconnect_requested && !st.config.needs_animation() {
                            // Static / Off: wait quietly at 0% CPU until config changes or system wakes
                            if device.is_some() {
                                st = engine.wake_cv.wait(st).unwrap();
                            } else {
                                let (guard, _) = engine
                                    .wake_cv
                                    .wait_timeout(st, Duration::from_secs(3))
                                    .unwrap();
                                st = guard;
                            }
                            if st.shutdown {
                                break;
                            }
                        }
                        let reconnect = st.reconnect_requested;
                        let pad = st.pad_next_frame;
                        st.dirty = false;
                        st.reconnect_requested = false;
                        st.pad_next_frame = false;
                        (st.config.clone(), reconnect, pad, st.shutdown)
                    };

                    if shutdown {
                        break;
                    }

                    // Connect or reconnect to ASUS Aura USB HID controller
                    if (device.is_none() || reconnect)
                        && (reconnect || last_reconnect_try.elapsed() >= Duration::from_secs(2))
                    {
                        last_reconnect_try = Instant::now();
                        device = None;
                        match AuraDevice::open_first() {
                            Ok(dev) => {
                                let mut snap = engine.snapshot.lock().unwrap();
                                snap.connected = true;
                                snap.device_name = dev.info.product_name.clone();
                                snap.firmware = if dev.info.firmware.is_empty() {
                                    "AURA-USB".to_string()
                                } else {
                                    dev.info.firmware.clone()
                                };
                                snap.vid_pid =
                                    format!("{:04X}:{:04X}", dev.info.vid, dev.info.pid);
                                snap.last_error = None;
                                device = Some(dev);
                            }
                            Err(err) => {
                                let mut snap = engine.snapshot.lock().unwrap();
                                snap.connected = false;
                                snap.last_error = Some(err);
                            }
                        }
                    }

                    let t_secs = start.elapsed().as_secs_f32();
                    let mut preview_frames: [Vec<[u8; 3]>; 3] =
                        [Vec::new(), Vec::new(), Vec::new()];
                    let mut write_failed = false;

                    for ch_idx in 0..3 {
                        let ch_cfg = &cfg.channels[ch_idx];
                        let led_count = (ch_cfg.led_count as usize).clamp(1, HARDWARE_PAD_LEDS);
                        let eff = cfg.effective_effect(ch_idx);
                        let rendered = render_channel(&eff, led_count, t_secs, 0.0);

                        if let Some(ref dev) = device {
                            let res = if pad_frame || !ch_cfg.enabled || !cfg.master_power {
                                let mut padded = vec![[0u8; 3]; HARDWARE_PAD_LEDS];
                                if ch_cfg.enabled && cfg.master_power {
                                    let copy_n = rendered.len().min(HARDWARE_PAD_LEDS);
                                    padded[..copy_n].copy_from_slice(&rendered[..copy_n]);
                                }
                                dev.send_direct_frame(ch_cfg.direct_channel, &padded)
                            } else {
                                dev.send_direct_frame(ch_cfg.direct_channel, &rendered)
                            };
                            if let Err(e) = res {
                                write_failed = true;
                                let mut snap = engine.snapshot.lock().unwrap();
                                snap.connected = false;
                                snap.last_error = Some(format!("通信中断，自动重连中: {e}"));
                            }
                        }

                        preview_frames[ch_idx] = rendered;
                    }

                    if write_failed {
                        device = None;
                    }

                    {
                        let mut snap = engine.snapshot.lock().unwrap();
                        snap.channel_frames = preview_frames;
                        snap.frame_seq = snap.frame_seq.wrapping_add(1);
                        snap.anim_time = t_secs;
                    }

                    if cfg.needs_animation() {
                        let st = engine.state.lock().unwrap();
                        if !st.dirty && !st.shutdown && !st.reconnect_requested {
                            let _ = engine.wake_cv.wait_timeout(st, FRAME_INTERVAL);
                        }
                    }
                }
            })
            .expect("spawn aura-hid-engine thread");
    }
}
