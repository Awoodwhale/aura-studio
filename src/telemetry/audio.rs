//! Zero-buffer WASAPI default render endpoint peak meter (`IAudioMeterInformation`).
//!
//! Designed to live on the `aura-hid-engine` thread and be sampled at 30 FPS **only**
//! while `AudioReactive` mode is active. Lazily initializes COM and the default render
//! endpoint (`eRender`, `eConsole`), recovers gracefully from endpoint switches or missing
//! audio hardware, and never panics.

use std::time::{Duration, Instant};

use windows::Win32::Foundation::{RPC_E_CHANGED_MODE, S_FALSE, S_OK};
use windows::Win32::Media::Audio::Endpoints::IAudioMeterInformation;
use windows::Win32::Media::Audio::{
    IMMDeviceEnumerator, MMDeviceEnumerator, eConsole, eRender,
};
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize,
};

const REPROBE_COOLDOWN: Duration = Duration::from_secs(2);
const ATTACK_TAU_SECS: f32 = 0.020; // 20 ms fast attack
const DECAY_TAU_SECS: f32 = 0.180; // 180 ms smooth decay

/// Lazy WASAPI master peak meter for `AudioReactive` lighting.
pub struct AudioPeakMeter {
    com_attempted: bool,
    com_ready: bool,
    com_owned: bool,
    enumerator: Option<IMMDeviceEnumerator>,
    meter: Option<IAudioMeterInformation>,
    last_probe_attempt: Option<Instant>,
    smoothed_peak: f32,
}

impl Default for AudioPeakMeter {
    fn default() -> Self {
        Self::new()
    }
}

impl AudioPeakMeter {
    pub fn new() -> Self {
        Self {
            com_attempted: false,
            com_ready: false,
            com_owned: false,
            enumerator: None,
            meter: None,
            last_probe_attempt: None,
            smoothed_peak: 0.0,
        }
    }

    /// Release endpoint interfaces and reset the envelope when `AudioReactive` is inactive.
    pub fn reset(&mut self) {
        self.meter = None;
        self.smoothed_peak = 0.0;
    }

    fn ensure_com(&mut self) -> bool {
        if self.com_attempted {
            return self.com_ready;
        }
        self.com_attempted = true;
        unsafe {
            let hr = CoInitializeEx(None, COINIT_MULTITHREADED);
            if hr == S_OK || hr == S_FALSE {
                self.com_ready = true;
                self.com_owned = true;
            } else if hr == RPC_E_CHANGED_MODE {
                // Thread already initialized COM in STA mode; WASAPI calls still work.
                self.com_ready = true;
                self.com_owned = false;
            } else {
                log::warn!("CoInitializeEx failed for AudioPeakMeter: {:?}", hr);
                self.com_ready = false;
                self.com_owned = false;
            }
        }
        self.com_ready
    }

    fn ensure_meter(&mut self) -> bool {
        if self.meter.is_some() {
            return true;
        }
        if let Some(last) = self.last_probe_attempt {
            if last.elapsed() < REPROBE_COOLDOWN {
                return false;
            }
        }
        self.last_probe_attempt = Some(Instant::now());

        if !self.ensure_com() {
            return false;
        }

        unsafe {
            if self.enumerator.is_none() {
                match CoCreateInstance::<_, IMMDeviceEnumerator>(
                    &MMDeviceEnumerator,
                    None,
                    CLSCTX_ALL,
                ) {
                    Ok(en) => self.enumerator = Some(en),
                    Err(_) => return false,
                }
            }

            let Some(ref en) = self.enumerator else {
                return false;
            };
            let Ok(device) = en.GetDefaultAudioEndpoint(eRender, eConsole) else {
                return false;
            };
            let Ok(meter) = device.Activate::<IAudioMeterInformation>(CLSCTX_ALL, None) else {
                return false;
            };
            self.meter = Some(meter);
            true
        }
    }

    /// Sample instantaneous stereo master peak (`0.0..=1.0`). Returns `0.0` if no audio
    /// endpoint is active or audio is silent.
    pub fn sample_raw_peak(&mut self) -> f32 {
        if !self.ensure_meter() {
            return 0.0;
        }
        let res = unsafe {
            self.meter
                .as_ref()
                .map(|m| m.GetPeakValue())
                .unwrap_or(Ok(0.0))
        };
        match res {
            Ok(v) if v.is_finite() => v.clamp(0.0, 1.0),
            Ok(_) => 0.0,
            Err(_) => {
                // Endpoint invalidated / unplugged; drop and lazily re-acquire after cooldown.
                self.meter = None;
                0.0
            }
        }
    }

    /// Sample attack/decay-smoothed audio peak (`0.0..=1.0`) for butter-smooth LED reactivity.
    pub fn sample_smoothed(&mut self, dt_secs: f32) -> f32 {
        let raw = self.sample_raw_peak();
        let dt = dt_secs.clamp(0.001, 0.25);
        let tau = if raw > self.smoothed_peak {
            ATTACK_TAU_SECS
        } else {
            DECAY_TAU_SECS
        };
        let alpha = (1.0 - (-dt / tau).exp()).clamp(0.0, 1.0);
        self.smoothed_peak += (raw - self.smoothed_peak) * alpha;
        if self.smoothed_peak < 0.0005 {
            self.smoothed_peak = 0.0;
        }
        self.smoothed_peak.clamp(0.0, 1.0)
    }
}

impl Drop for AudioPeakMeter {
    fn drop(&mut self) {
        // Release all COM interfaces BEFORE calling CoUninitialize.
        self.meter = None;
        self.enumerator = None;
        if self.com_owned {
            unsafe {
                CoUninitialize();
            }
            self.com_owned = false;
        }
    }
}
