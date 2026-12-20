//! Zero-dependency dynamic NVIDIA NVML (`nvml.dll`) telemetry client.
//!
//! Dynamically loads `nvml.dll` via `LoadLibraryW` (with fallback to
//! `C:\Program Files\NVIDIA Corporation\NVSMI\nvml.dll`), requires zero Administrator
//! privileges and zero kernel drivers, gracefully degrades on AMD/Intel/headless systems,
//! and cleanly shuts down & unloads on `Drop`.

use std::ffi::c_void;

use windows::Win32::Foundation::{FreeLibrary, HMODULE};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::core::{PCSTR, w};

use crate::telemetry::{GpuFanTelemetry, GpuTelemetry};

const NVML_SUCCESS: i32 = 0;
const NVML_TEMPERATURE_GPU: u32 = 0;

#[repr(C)]
#[derive(Default, Copy, Clone)]
pub struct NvmlUtilization {
    pub gpu: u32,
    pub memory: u32,
}

#[repr(C)]
#[derive(Default, Copy, Clone)]
pub struct NvmlMemory {
    pub total: u64,
    pub free: u64,
    pub used: u64,
}

#[repr(C)]
#[derive(Default, Copy, Clone)]
pub struct NvmlFanSpeedInfo {
    pub version: u32,
    pub fan: u32,
    pub speed: u32,
}

pub const NVML_FAN_SPEED_INFO_V1: u32 =
    (1 << 24) | (std::mem::size_of::<NvmlFanSpeedInfo>() as u32);

type NvmlInitV2Fn = unsafe extern "C" fn() -> i32;
type NvmlShutdownFn = unsafe extern "C" fn() -> i32;
type NvmlGetDriverVerFn = unsafe extern "C" fn(*mut u8, u32) -> i32;
type NvmlGetCountV2Fn = unsafe extern "C" fn(*mut u32) -> i32;
type NvmlGetHandleV2Fn = unsafe extern "C" fn(u32, *mut *mut c_void) -> i32;
type NvmlGetNameFn = unsafe extern "C" fn(*mut c_void, *mut u8, u32) -> i32;
type NvmlGetTempFn = unsafe extern "C" fn(*mut c_void, u32, *mut u32) -> i32;
type NvmlGetNumFansFn = unsafe extern "C" fn(*mut c_void, *mut u32) -> i32;
type NvmlGetFanPctLegacyFn = unsafe extern "C" fn(*mut c_void, *mut u32) -> i32;
type NvmlGetFanPctV2Fn = unsafe extern "C" fn(*mut c_void, u32, *mut u32) -> i32;
type NvmlGetFanRpmFn = unsafe extern "C" fn(*mut c_void, *mut NvmlFanSpeedInfo) -> i32;
type NvmlGetUtilFn = unsafe extern "C" fn(*mut c_void, *mut NvmlUtilization) -> i32;
type NvmlGetPowerFn = unsafe extern "C" fn(*mut c_void, *mut u32) -> i32;
type NvmlGetPowerLimitFn = unsafe extern "C" fn(*mut c_void, *mut u32) -> i32;
type NvmlGetMemInfoFn = unsafe extern "C" fn(*mut c_void, *mut NvmlMemory) -> i32;

unsafe fn resolve_sym<T: Copy>(module: HMODULE, name_nul: &'static [u8]) -> Option<T> {
    let proc = unsafe { GetProcAddress(module, PCSTR(name_nul.as_ptr())) }?;
    Some(unsafe { std::mem::transmute_copy::<_, T>(&proc) })
}

fn c_buf_to_string(buf: &[u8]) -> String {
    let len = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
    String::from_utf8_lossy(&buf[..len]).trim().to_string()
}

/// Dynamic RAII handle to the local NVIDIA GPU via `nvml.dll`.
pub struct NvmlClient {
    module: HMODULE,
    device: *mut c_void,
    name: String,
    driver_version: String,
    fn_shutdown: NvmlShutdownFn,
    fn_get_temp: Option<NvmlGetTempFn>,
    fn_get_num_fans: Option<NvmlGetNumFansFn>,
    fn_get_fan_pct_legacy: Option<NvmlGetFanPctLegacyFn>,
    fn_get_fan_pct_v2: Option<NvmlGetFanPctV2Fn>,
    fn_get_fan_rpm: Option<NvmlGetFanRpmFn>,
    fn_get_util: Option<NvmlGetUtilFn>,
    fn_get_power: Option<NvmlGetPowerFn>,
    fn_get_power_limit: Option<NvmlGetPowerLimitFn>,
    fn_get_mem_info: Option<NvmlGetMemInfoFn>,
}

// Owned exclusively by the single telemetry background worker thread.
unsafe impl Send for NvmlClient {}

impl Drop for NvmlClient {
    fn drop(&mut self) {
        unsafe {
            let _ = (self.fn_shutdown)();
            if !self.module.is_invalid() {
                let _ = FreeLibrary(self.module);
                self.module = HMODULE::default();
            }
        }
    }
}

impl NvmlClient {
    /// Attempt to dynamically load `nvml.dll`, initialize NVML, and bind GPU #0.
    /// Returns `None` gracefully on non-NVIDIA systems or when NVML is unavailable.
    pub fn open() -> Option<Self> {
        unsafe {
            let module = LoadLibraryW(w!("nvml.dll"))
                .or_else(|_| {
                    LoadLibraryW(w!(
                        "C:\\Program Files\\NVIDIA Corporation\\NVSMI\\nvml.dll"
                    ))
                })
                .ok();

            let Some(module) = module else {
                log::info!("NVML library not found; GPU telemetry disabled");
                return None;
            };

            let Some(fn_init): Option<NvmlInitV2Fn> = resolve_sym(module, b"nvmlInit_v2\0") else {
                let _ = FreeLibrary(module);
                return None;
            };
            let Some(fn_shutdown): Option<NvmlShutdownFn> =
                resolve_sym(module, b"nvmlShutdown\0")
            else {
                let _ = FreeLibrary(module);
                return None;
            };
            let Some(fn_get_count): Option<NvmlGetCountV2Fn> =
                resolve_sym(module, b"nvmlDeviceGetCount_v2\0")
            else {
                let _ = FreeLibrary(module);
                return None;
            };
            let Some(fn_get_handle): Option<NvmlGetHandleV2Fn> =
                resolve_sym(module, b"nvmlDeviceGetHandleByIndex_v2\0")
            else {
                let _ = FreeLibrary(module);
                return None;
            };

            if fn_init() != NVML_SUCCESS {
                log::info!("nvmlInit_v2 returned non-zero; GPU telemetry disabled");
                let _ = FreeLibrary(module);
                return None;
            }

            let mut count = 0u32;
            if fn_get_count(&mut count) != NVML_SUCCESS || count == 0 {
                log::info!("NVML reported 0 NVIDIA GPUs; GPU telemetry disabled");
                let _ = fn_shutdown();
                let _ = FreeLibrary(module);
                return None;
            }

            let mut device: *mut c_void = std::ptr::null_mut();
            if fn_get_handle(0, &mut device) != NVML_SUCCESS || device.is_null() {
                let _ = fn_shutdown();
                let _ = FreeLibrary(module);
                return None;
            }

            let fn_get_driver: Option<NvmlGetDriverVerFn> =
                resolve_sym(module, b"nvmlSystemGetDriverVersion\0");
            let fn_get_name: Option<NvmlGetNameFn> = resolve_sym(module, b"nvmlDeviceGetName\0");

            let driver_version = if let Some(f) = fn_get_driver {
                let mut buf = [0u8; 80];
                if f(buf.as_mut_ptr(), buf.len() as u32) == NVML_SUCCESS {
                    c_buf_to_string(&buf)
                } else {
                    String::new()
                }
            } else {
                String::new()
            };

            let name = if let Some(f) = fn_get_name {
                let mut buf = [0u8; 96];
                if f(device, buf.as_mut_ptr(), buf.len() as u32) == NVML_SUCCESS {
                    c_buf_to_string(&buf)
                } else {
                    "NVIDIA GPU".to_string()
                }
            } else {
                "NVIDIA GPU".to_string()
            };

            let fn_get_power_limit =
                resolve_sym::<NvmlGetPowerLimitFn>(module, b"nvmlDeviceGetEnforcedPowerLimit\0")
                    .or_else(|| {
                        resolve_sym::<NvmlGetPowerLimitFn>(
                            module,
                            b"nvmlDeviceGetPowerManagementLimit\0",
                        )
                    });

            log::info!("NVML initialized: {} (Driver {})", name, driver_version);

            Some(Self {
                module,
                device,
                name,
                driver_version,
                fn_shutdown,
                fn_get_temp: resolve_sym(module, b"nvmlDeviceGetTemperature\0"),
                fn_get_num_fans: resolve_sym(module, b"nvmlDeviceGetNumFans\0"),
                fn_get_fan_pct_legacy: resolve_sym(module, b"nvmlDeviceGetFanSpeed\0"),
                fn_get_fan_pct_v2: resolve_sym(module, b"nvmlDeviceGetFanSpeed_v2\0"),
                fn_get_fan_rpm: resolve_sym(module, b"nvmlDeviceGetFanSpeedRPM\0"),
                fn_get_util: resolve_sym(module, b"nvmlDeviceGetUtilizationRates\0"),
                fn_get_power: resolve_sym(module, b"nvmlDeviceGetPowerUsage\0"),
                fn_get_power_limit,
                fn_get_mem_info: resolve_sym(module, b"nvmlDeviceGetMemoryInfo\0"),
            })
        }
    }

    /// Sample live GPU temperature, fan duty/RPM, utilization, power, and VRAM.
    /// Any metric unsupported by the GPU/driver degrades cleanly to `None`.
    pub fn poll(&self) -> GpuTelemetry {
        unsafe {
            let temp_c = self.fn_get_temp.and_then(|f| {
                let mut val = 0u32;
                (f(self.device, NVML_TEMPERATURE_GPU, &mut val) == NVML_SUCCESS).then_some(val)
            });

            let (util_gpu_pct, util_mem_pct) = self
                .fn_get_util
                .and_then(|f| {
                    let mut util = NvmlUtilization::default();
                    (f(self.device, &mut util) == NVML_SUCCESS)
                        .then_some((Some(util.gpu), Some(util.memory)))
                })
                .unwrap_or((None, None));

            let power_w = self.fn_get_power.and_then(|f| {
                let mut mw = 0u32;
                (f(self.device, &mut mw) == NVML_SUCCESS).then_some(mw as f32 / 1000.0)
            });

            let power_limit_w = self.fn_get_power_limit.and_then(|f| {
                let mut mw = 0u32;
                (f(self.device, &mut mw) == NVML_SUCCESS).then_some(mw as f32 / 1000.0)
            });

            let (vram_used_mb, vram_total_mb) = self
                .fn_get_mem_info
                .and_then(|f| {
                    let mut mem = NvmlMemory::default();
                    (f(self.device, &mut mem) == NVML_SUCCESS).then_some((
                        Some(mem.used / (1024 * 1024)),
                        Some(mem.total / (1024 * 1024)),
                    ))
                })
                .unwrap_or((None, None));

            let mut fans = Vec::new();
            let mut num_fans = 0u32;
            let got_fan_count = self
                .fn_get_num_fans
                .map(|f| f(self.device, &mut num_fans) == NVML_SUCCESS)
                .unwrap_or(false);

            if got_fan_count && num_fans > 0 {
                for idx in 0..num_fans.min(8) {
                    let duty_pct = self.fn_get_fan_pct_v2.and_then(|f| {
                        let mut pct = 0u32;
                        (f(self.device, idx, &mut pct) == NVML_SUCCESS).then_some(pct)
                    });
                    let mut rpm = self.fn_get_fan_rpm.and_then(|f| {
                        let mut info = NvmlFanSpeedInfo {
                            version: NVML_FAN_SPEED_INFO_V1,
                            fan: idx,
                            speed: 0,
                        };
                        (f(self.device, &mut info) == NVML_SUCCESS).then_some(info.speed)
                    });
                    if duty_pct == Some(0) && rpm.is_none() {
                        rpm = Some(0);
                    }
                    fans.push(GpuFanTelemetry {
                        index: idx,
                        duty_pct,
                        rpm,
                    });
                }
            } else if let Some(f_legacy) = self.fn_get_fan_pct_legacy {
                let mut pct = 0u32;
                if f_legacy(self.device, &mut pct) == NVML_SUCCESS {
                    let mut rpm = self.fn_get_fan_rpm.and_then(|f| {
                        let mut info = NvmlFanSpeedInfo {
                            version: NVML_FAN_SPEED_INFO_V1,
                            fan: 0,
                            speed: 0,
                        };
                        (f(self.device, &mut info) == NVML_SUCCESS).then_some(info.speed)
                    });
                    if pct == 0 && rpm.is_none() {
                        rpm = Some(0);
                    }
                    fans.push(GpuFanTelemetry {
                        index: 0,
                        duty_pct: Some(pct),
                        rpm,
                    });
                }
            }

            GpuTelemetry {
                name: self.name.clone(),
                vendor: "NVIDIA".to_string(),
                driver_version: self.driver_version.clone(),
                temp_c,
                util_gpu_pct,
                util_mem_pct,
                power_w,
                power_limit_w,
                vram_used_mb,
                vram_total_mb,
                fans,
            }
        }
    }
}
