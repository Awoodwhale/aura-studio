//! Multi-vendor system, GPU, CPU, and cooling fan telemetry service.
//!
//! Pure user-mode by default (zero kernel drivers loaded):
//! - Live NVIDIA GPU telemetry via dynamically loaded `nvml.dll` (zero admin rights).
//! - Universal AMD Radeon (optional dynamic `atiadlxx.dll` ADL2 + DXGI) and Intel Arc / iGPU
//!   (Windows DXGI) GPU fallback when NVML is absent.
//! - Motherboard & case fan RPM + CPU temperature via HWiNFO64 Shared Memory (`SM2`) and
//!   LibreHardwareMonitor / OpenHardwareMonitor WMI.
//! - Read-only ASUS BIOS Q-Fan header policy & curve reader via standard Windows
//!   `root\wmi\ASUSManagement` (`wmiacpi.sys`, queried once at startup and on manual refresh).
//! - Optional opt-in PawnIO hardware telemetry (`pawnio_enabled = false` by default) via
//!   the user's installed signed `PawnIOLib.dll` and official signed `.bin` modules.
//! - CPU brand string (`ProcessorNameString`), logical core count, live CPU usage %
//!   (`GetSystemTimes`), and RAM usage (`GlobalMemoryStatusEx`).
//! - WASAPI `AudioPeakMeter` (`IAudioMeterInformation::GetPeakValue()`).
//! - 1 Hz background poller that pauses completely at 0% CPU when hidden to tray and
//!   no thermal-reactive effect is active.

pub mod audio;
pub mod bios_fan_curves;
pub mod cpu_mem;
pub mod gpu_fallback;
pub mod motherboard_fans;
pub mod nvml;
pub mod pawnio;
pub mod pawnio_installer;

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant};

pub use audio::AudioPeakMeter;
pub use bios_fan_curves::{BiosFanProfile, FanCurvePoint};
pub use motherboard_fans::{MotherboardFanTelemetry, MotherboardSensorsSnapshot};
pub use pawnio::PawnIoState;
pub use pawnio_installer::{DownloadProgress, PawnIoInstallStage};

const POLL_INTERVAL: Duration = Duration::from_secs(1);

#[derive(Debug, Clone, Default, PartialEq)]
pub struct GpuFanTelemetry {
    pub index: u32,
    pub duty_pct: Option<u32>,
    pub rpm: Option<u32>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct GpuTelemetry {
    pub name: String,
    pub vendor: String,
    pub driver_version: String,
    pub temp_c: Option<u32>,
    pub util_gpu_pct: Option<u32>,
    pub util_mem_pct: Option<u32>,
    pub power_w: Option<f32>,
    pub power_limit_w: Option<f32>,
    pub vram_used_mb: Option<u64>,
    pub vram_total_mb: Option<u64>,
    pub fans: Vec<GpuFanTelemetry>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct TelemetrySnapshot {
    pub cpu_name: String,
    pub cpu_cores: u32,
    pub cpu_usage_pct: f32,
    pub cpu_temp_c: Option<f32>,
    pub ram_used_mb: u64,
    pub ram_total_mb: u64,
    pub ram_load_pct: u32,
    pub gpu: Option<GpuTelemetry>,
    pub motherboard_fans: Vec<MotherboardFanTelemetry>,
    pub idle_fan_headers: Vec<String>,
    pub fan_sensor_source: Option<String>,
    pub bios_fan_profiles: Vec<BiosFanProfile>,
    pub pawnio_state: PawnIoState,
    pub audio_peak: f32,
}

enum GpuBackend {
    Nvml(nvml::NvmlClient),
    Fallback(gpu_fallback::GpuFallbackClient),
    None,
}

impl GpuBackend {
    fn open() -> Self {
        if let Some(nvml) = nvml::NvmlClient::open() {
            return GpuBackend::Nvml(nvml);
        }
        if let Some(fallback) = gpu_fallback::GpuFallbackClient::open() {
            return GpuBackend::Fallback(fallback);
        }
        GpuBackend::None
    }

    fn poll(&self) -> Option<GpuTelemetry> {
        match self {
            GpuBackend::Nvml(c) => Some(c.poll()),
            GpuBackend::Fallback(c) => Some(c.poll()),
            GpuBackend::None => None,
        }
    }
}

struct ControlState {
    active_polling: bool,
    refresh_requested: bool,
    bios_refresh_requested: bool,
    pawnio_enabled: bool,
    pawnio_reprobe_requested: bool,
    shutdown: bool,
}

/// Global 1 Hz background telemetry poller with 0% CPU tray-idle pausing.
pub struct TelemetryService {
    ctrl: Mutex<ControlState>,
    wake_cv: Condvar,
    snapshot: Mutex<TelemetrySnapshot>,
    pawnio_active: AtomicBool,
    poll_seq: AtomicU64,
}

static GLOBAL_TELEMETRY: OnceLock<Arc<TelemetryService>> = OnceLock::new();

impl TelemetryService {
    pub fn global() -> Arc<Self> {
        GLOBAL_TELEMETRY
            .get_or_init(|| {
                let cpu_name = cpu_mem::read_cpu_name();
                let cpu_cores = cpu_mem::cpu_logical_cores();
                let (ram_used_mb, ram_total_mb, ram_load_pct) = cpu_mem::read_memory_status();
                let initial = TelemetrySnapshot {
                    cpu_name,
                    cpu_cores,
                    cpu_usage_pct: 0.0,
                    cpu_temp_c: None,
                    ram_used_mb,
                    ram_total_mb,
                    ram_load_pct,
                    gpu: None,
                    motherboard_fans: Vec::new(),
                    idle_fan_headers: Vec::new(),
                    fan_sensor_source: None,
                    bios_fan_profiles: Vec::new(),
                    pawnio_state: PawnIoState::Disabled,
                    audio_peak: 0.0,
                };
                let start_minimized =
                    std::env::args().any(|a| a.eq_ignore_ascii_case("--minimized"));
                let svc = Arc::new(Self {
                    ctrl: Mutex::new(ControlState {
                        active_polling: !start_minimized,
                        refresh_requested: !start_minimized,
                        bios_refresh_requested: false,
                        pawnio_enabled: false,
                        pawnio_reprobe_requested: false,
                        shutdown: false,
                    }),
                    wake_cv: Condvar::new(),
                    snapshot: Mutex::new(initial),
                    pawnio_active: AtomicBool::new(false),
                    poll_seq: AtomicU64::new(0),
                });
                Self::spawn_worker(Arc::clone(&svc));
                svc
            })
            .clone()
    }

    /// Read the most recent telemetry snapshot (cheap mutex clone).
    pub fn snapshot(&self) -> TelemetrySnapshot {
        self.snapshot.lock().unwrap().clone()
    }

    /// Enable or pause the 1 Hz background polling loop.
    /// When `active == false`, the telemetry thread blocks on a `Condvar` at 0% CPU.
    pub fn set_active_polling(&self, active: bool) {
        let changed = {
            let mut st = self.ctrl.lock().unwrap();
            let prev = st.active_polling;
            st.active_polling = active;
            if active && !prev {
                st.refresh_requested = true;
            }
            prev != active
        };
        if changed {
            self.wake_cv.notify_all();
        }
    }

    /// Enable or disable optional signed PawnIO hardware telemetry.
    ///
    /// Disabled by default (`false`). Enabling triggers an immediate probe and telemetry
    /// refresh; disabling immediately closes any open PawnIO handles and unloads `PawnIOLib.dll`.
    pub fn set_pawnio_enabled(&self, enabled: bool) {
        let changed = {
            let mut st = self.ctrl.lock().unwrap();
            let prev = st.pawnio_enabled;
            st.pawnio_enabled = enabled;
            if prev != enabled {
                st.refresh_requested = true;
            }
            prev != enabled
        };
        if !enabled {
            let mut snap = self.snapshot.lock().unwrap();
            snap.pawnio_state = PawnIoState::Disabled;
        }
        if changed {
            self.wake_cv.notify_all();
        }
    }

    /// Trigger an immediate telemetry poll on the worker thread, including a one-shot
    /// refresh of read-only BIOS fan curves.
    pub fn refresh_now(&self) {
        {
            let mut st = self.ctrl.lock().unwrap();
            st.refresh_requested = true;
            st.bios_refresh_requested = true;
        }
        self.wake_cv.notify_all();
    }

    /// Clear PawnIO's reprobe cooldown so newly installed driver or `.bin` modules connect
    /// immediately on the next poll without waiting 15 seconds.
    pub fn reset_pawnio_probe(&self) {
        {
            let mut st = self.ctrl.lock().unwrap();
            st.pawnio_reprobe_requested = true;
            st.refresh_requested = true;
        }
        self.wake_cv.notify_all();
    }

    /// Monotonic counter incremented after each completed telemetry poll pass.
    pub fn poll_seq(&self) -> u64 {
        self.poll_seq.load(Ordering::Acquire)
    }

    /// Disable PawnIO and wait (on a background thread) until the telemetry worker has
    /// closed all PawnIO handles and unloaded `PawnIOLib.dll` before invoking the uninstaller.
    pub fn disable_pawnio_and_wait_unload(&self, timeout: Duration) {
        self.set_pawnio_enabled(false);
        let deadline = Instant::now() + timeout;
        while self.pawnio_active.load(Ordering::Acquire) && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(20));
        }
    }

    /// Mirror the live audio peak amplitude (sampled by `AuraEngine` when `AudioReactive`
    /// is running) into `TelemetrySnapshot`.
    pub fn set_audio_peak(&self, peak: f32) {
        let mut snap = self.snapshot.lock().unwrap();
        snap.audio_peak = peak.clamp(0.0, 1.0);
    }

    /// Stop the background telemetry thread cleanly (called on application exit).
    pub fn shutdown(&self) {
        {
            let mut st = self.ctrl.lock().unwrap();
            st.shutdown = true;
        }
        self.wake_cv.notify_all();
    }

    fn spawn_worker(svc: Arc<Self>) {
        thread::Builder::new()
            .name("aura-telemetry".to_string())
            .spawn(move || {
                let mut cpu = cpu_mem::CpuUsageSampler::new();
                let gpu_backend = GpuBackend::open();
                let mut mb_fans = motherboard_fans::MotherboardFanReader::new();
                let mut pawnio = pawnio::PawnIoReader::disabled();
                let mut bios_loaded = false;
                let mut bios_synced_with_pawnio = false;

                loop {
                    let (should_poll, force_probe, bios_refresh, pawnio_enabled, pawnio_reprobe) = {
                        let mut st = svc.ctrl.lock().unwrap();
                        while !st.active_polling
                            && !st.refresh_requested
                            && !st.bios_refresh_requested
                            && !st.pawnio_reprobe_requested
                            && !st.shutdown
                        {
                            st = svc.wake_cv.wait(st).unwrap();
                        }
                        if st.shutdown {
                            break;
                        }
                        let forced = st.refresh_requested;
                        let bios_req = st.bios_refresh_requested;
                        let reprobe = st.pawnio_reprobe_requested;
                        st.refresh_requested = false;
                        st.bios_refresh_requested = false;
                        st.pawnio_reprobe_requested = false;
                        (true, forced, bios_req, st.pawnio_enabled, reprobe)
                    };

                    let pawnio_toggled = pawnio.is_enabled() != pawnio_enabled;
                    if pawnio_toggled {
                        pawnio.set_enabled(pawnio_enabled);
                    }
                    if pawnio_reprobe {
                        pawnio.force_reprobe();
                    }
                    svc.pawnio_active.store(pawnio.is_enabled(), Ordering::Release);

                    if should_poll {
                        let cpu_usage_pct = cpu.sample();
                        let (ram_used_mb, ram_total_mb, ram_load_pct) =
                            cpu_mem::read_memory_status();
                        let gpu = gpu_backend.poll();
                        let mb = if pawnio_enabled {
                            let pawnio_snap =
                                pawnio.poll(force_probe || pawnio_toggled || pawnio_reprobe);
                            let pawnio_complete = pawnio_snap
                                .as_ref()
                                .is_some_and(|s| !s.fans.is_empty() && s.cpu_temp_c.is_some());
                            if pawnio_complete {
                                pawnio_snap.unwrap_or_default()
                            } else {
                                let usermode = mb_fans.poll(force_probe);
                                motherboard_fans::merge_pawnio_and_usermode(pawnio_snap, usermode)
                            }
                        } else {
                            mb_fans.poll(force_probe)
                        };
                        let pawnio_state = pawnio.state().clone();
                        let pawnio_connected =
                            matches!(pawnio_state, PawnIoState::Connected { .. });
                        let need_bios_update = !bios_loaded
                            || bios_refresh
                            || pawnio_toggled
                            || pawnio_reprobe
                            || (pawnio_connected != bios_synced_with_pawnio);
                        let updated_bios_profiles = if need_bios_update {
                            bios_loaded = true;
                            bios_synced_with_pawnio = pawnio_connected;
                            let wmi_profiles = bios_fan_curves::read_bios_fan_profiles();
                            let superio_profiles = if pawnio_enabled && pawnio_connected {
                                pawnio.read_bios_curves()
                            } else {
                                Vec::new()
                            };
                            Some(bios_fan_curves::merge_bios_and_superio_profiles(
                                wmi_profiles,
                                superio_profiles,
                            ))
                        } else {
                            None
                        };

                        {
                            let mut snap = svc.snapshot.lock().unwrap();
                            snap.cpu_usage_pct = cpu_usage_pct;
                            snap.cpu_temp_c = mb.cpu_temp_c;
                            snap.ram_used_mb = ram_used_mb;
                            snap.ram_total_mb = ram_total_mb;
                            snap.ram_load_pct = ram_load_pct;
                            snap.gpu = gpu;
                            snap.motherboard_fans = mb.fans;
                            snap.idle_fan_headers = mb.idle_headers;
                            snap.fan_sensor_source = mb.source;
                            if let Some(profiles) = updated_bios_profiles {
                                snap.bios_fan_profiles = profiles;
                            }
                            snap.pawnio_state = pawnio_state;
                        }
                        svc.poll_seq.fetch_add(1, Ordering::Release);
                    }

                    let st = svc.ctrl.lock().unwrap();
                    if st.shutdown {
                        break;
                    }
                    if st.active_polling
                        && !st.refresh_requested
                        && !st.bios_refresh_requested
                        && !st.pawnio_reprobe_requested
                    {
                        let _ = svc.wake_cv.wait_timeout(st, POLL_INTERVAL);
                    }
                }
            })
            .expect("spawn aura-telemetry thread");
    }
}
