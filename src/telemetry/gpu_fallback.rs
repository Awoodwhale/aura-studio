//! Universal multi-vendor GPU telemetry fallback (AMD ADL2 + Windows DXGI).
//!
//! Used automatically whenever NVIDIA NVML (`nvml.dll`) is unavailable or reports 0 GPUs:
//! - Enumerates hardware display adapters via standard Windows DXGI (`CreateDXGIFactory1`,
//!   skipping `DXGI_ADAPTER_FLAG_SOFTWARE`) so AMD Radeon, Intel Arc / integrated graphics,
//!   and other GPUs always populate `name`, `vendor`, and `vram_total_mb`.
//! - On AMD systems, optionally loads `atiadlxx.dll` (AMD Display Library 2) dynamically
//!   with zero-crash optional symbols to read live GPU temperature, fan RPM/duty %, and
//!   GPU utilization without any kernel driver or Administrator privileges.

use std::ffi::{OsString, c_void};
use std::os::windows::ffi::OsStringExt;

use windows::Win32::Foundation::{FreeLibrary, HMODULE};
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE, IDXGIFactory1,
};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::core::{PCSTR, w};

use crate::telemetry::{GpuFanTelemetry, GpuTelemetry};

const ADL_OK: i32 = 0;
const ADL_ODN_TEMP_EDGE: i32 = 1;
const ADL_FAN_SPEED_MODE_PERCENT: i32 = 1;
const ADL_FAN_SPEED_MODE_RPM: i32 = 2;

unsafe extern "C" {
    fn malloc(size: usize) -> *mut c_void;
}

unsafe extern "system" fn adl_malloc_cb(size: i32) -> *mut c_void {
    if size <= 0 {
        return std::ptr::null_mut();
    }
    unsafe { malloc(size as usize) }
}

type AdlMallocFn = unsafe extern "system" fn(i32) -> *mut c_void;
type Adl2CreateFn = unsafe extern "C" fn(AdlMallocFn, i32, *mut *mut c_void) -> i32;
type Adl2DestroyFn = unsafe extern "C" fn(*mut c_void) -> i32;
type Adl2GetNumAdaptersFn = unsafe extern "C" fn(*mut c_void, *mut i32) -> i32;
type Adl2AdapterActiveGetFn = unsafe extern "C" fn(*mut c_void, i32, *mut i32) -> i32;
type Adl2OdnTempGetFn = unsafe extern "C" fn(*mut c_void, i32, i32, *mut i32) -> i32;
type Adl2OdnFanGetFn = unsafe extern "C" fn(*mut c_void, i32, *mut AdlOdnFanControl) -> i32;
type Adl2OdnPerfGetFn = unsafe extern "C" fn(*mut c_void, i32, *mut AdlOdnPerformanceStatus) -> i32;

#[repr(C)]
#[derive(Default, Copy, Clone)]
struct AdlOdnFanControl {
    mode: i32,
    fan_control_mode: i32,
    current_fan_speed_mode: i32,
    current_fan_speed: i32,
    target_temperature: i32,
    target_speed: i32,
    min_performance_clock: i32,
    min_fan_limit: i32,
}

#[repr(C)]
#[derive(Default, Copy, Clone)]
struct AdlOdnPerformanceStatus {
    core_clock: i32,
    memory_clock: i32,
    dcef_clock: i32,
    gfx_clock: i32,
    uvd_clock: i32,
    vce_clock: i32,
    gpu_activity_percent: i32,
    current_core_perf_level: i32,
    current_memory_perf_level: i32,
    current_dcef_perf_level: i32,
    current_gfx_perf_level: i32,
    uvd_perf_level: i32,
    vce_perf_level: i32,
    current_bus_speed: i32,
    current_bus_lanes: i32,
    max_bus_lanes: i32,
    vddc: i32,
    vddci: i32,
}

unsafe fn resolve_sym<T: Copy>(module: HMODULE, name_nul: &'static [u8]) -> Option<T> {
    let proc = unsafe { GetProcAddress(module, PCSTR(name_nul.as_ptr())) }?;
    Some(unsafe { std::mem::transmute_copy::<_, T>(&proc) })
}

struct AmdAdlClient {
    module: HMODULE,
    context: *mut c_void,
    adapter_index: i32,
    fn_destroy: Adl2DestroyFn,
    fn_odn_temp: Option<Adl2OdnTempGetFn>,
    fn_odn_fan: Option<Adl2OdnFanGetFn>,
    fn_odn_perf: Option<Adl2OdnPerfGetFn>,
}

unsafe impl Send for AmdAdlClient {}

impl Drop for AmdAdlClient {
    fn drop(&mut self) {
        unsafe {
            if !self.context.is_null() {
                let _ = (self.fn_destroy)(self.context);
                self.context = std::ptr::null_mut();
            }
            if !self.module.is_invalid() {
                let _ = FreeLibrary(self.module);
                self.module = HMODULE::default();
            }
        }
    }
}

impl AmdAdlClient {
    fn open() -> Option<Self> {
        unsafe {
            let module = LoadLibraryW(w!("atiadlxx.dll")).ok()?;

            let Some(fn_create): Option<Adl2CreateFn> =
                resolve_sym(module, b"ADL2_Main_Control_Create\0")
            else {
                let _ = FreeLibrary(module);
                return None;
            };
            let Some(fn_destroy): Option<Adl2DestroyFn> =
                resolve_sym(module, b"ADL2_Main_Control_Destroy\0")
            else {
                let _ = FreeLibrary(module);
                return None;
            };
            let Some(fn_num_adapters): Option<Adl2GetNumAdaptersFn> =
                resolve_sym(module, b"ADL2_Adapter_NumberOfAdapters_Get\0")
            else {
                let _ = FreeLibrary(module);
                return None;
            };

            let mut context: *mut c_void = std::ptr::null_mut();
            if fn_create(adl_malloc_cb, 1, &mut context) != ADL_OK || context.is_null() {
                let _ = FreeLibrary(module);
                return None;
            }

            let mut count = 0i32;
            if fn_num_adapters(context, &mut count) != ADL_OK || count <= 0 {
                let _ = fn_destroy(context);
                let _ = FreeLibrary(module);
                return None;
            }

            let fn_active: Option<Adl2AdapterActiveGetFn> =
                resolve_sym(module, b"ADL2_Adapter_Active_Get\0");
            let mut adapter_index = 0i32;
            if let Some(f_act) = fn_active {
                for idx in 0..count.min(16) {
                    let mut active = 0i32;
                    if f_act(context, idx, &mut active) == ADL_OK && active != 0 {
                        adapter_index = idx;
                        break;
                    }
                }
            }

            Some(Self {
                module,
                context,
                adapter_index,
                fn_destroy,
                fn_odn_temp: resolve_sym(module, b"ADL2_OverdriveN_Temperature_Get\0"),
                fn_odn_fan: resolve_sym(module, b"ADL2_OverdriveN_FanControl_Get\0"),
                fn_odn_perf: resolve_sym(module, b"ADL2_OverdriveN_PerformanceStatus_Get\0"),
            })
        }
    }

    fn enrich(&self, gpu: &mut GpuTelemetry) {
        unsafe {
            if let Some(f_temp) = self.fn_odn_temp {
                let mut raw_t = 0i32;
                if f_temp(self.context, self.adapter_index, ADL_ODN_TEMP_EDGE, &mut raw_t)
                    == ADL_OK
                    && raw_t > 0
                {
                    let temp_c = if raw_t > 200 {
                        (raw_t / 1000) as u32
                    } else {
                        raw_t as u32
                    };
                    if temp_c <= 150 {
                        gpu.temp_c = Some(temp_c);
                    }
                }
            }

            if let Some(f_perf) = self.fn_odn_perf {
                let mut perf = AdlOdnPerformanceStatus::default();
                if f_perf(self.context, self.adapter_index, &mut perf) == ADL_OK
                    && (0..=100).contains(&perf.gpu_activity_percent)
                {
                    gpu.util_gpu_pct = Some(perf.gpu_activity_percent as u32);
                }
            }

            if let Some(f_fan) = self.fn_odn_fan {
                let mut fan = AdlOdnFanControl::default();
                if f_fan(self.context, self.adapter_index, &mut fan) == ADL_OK
                    && fan.current_fan_speed >= 0
                {
                    let (duty_pct, rpm) = match fan.current_fan_speed_mode {
                        ADL_FAN_SPEED_MODE_PERCENT => {
                            (Some((fan.current_fan_speed as u32).min(100)), None)
                        }
                        ADL_FAN_SPEED_MODE_RPM => (None, Some(fan.current_fan_speed as u32)),
                        _ => (None, None),
                    };
                    if duty_pct.is_some() || rpm.is_some() {
                        gpu.fans = vec![GpuFanTelemetry {
                            index: 0,
                            duty_pct,
                            rpm,
                        }];
                    }
                }
            }
        }
    }
}

#[derive(Debug, Clone)]
struct DxgiAdapterInfo {
    name: String,
    vendor: String,
    vram_total_mb: Option<u64>,
}

fn vendor_from_pci_id(vendor_id: u32) -> &'static str {
    match vendor_id {
        0x10DE => "NVIDIA",
        0x1002 => "AMD",
        0x8086 => "Intel",
        _ => "Unknown",
    }
}

/// Enumerate primary hardware display adapter via Windows DXGI, skipping software adapters.
fn probe_primary_dxgi_adapter() -> Option<DxgiAdapterInfo> {
    unsafe {
        let factory: IDXGIFactory1 = CreateDXGIFactory1().ok()?;
        let mut best: Option<(u64, DxgiAdapterInfo)> = None;

        for idx in 0..16u32 {
            let Ok(adapter) = factory.EnumAdapters1(idx) else {
                break;
            };
            let Ok(desc) = adapter.GetDesc1() else {
                continue;
            };
            if (desc.Flags & (DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32)) != 0 {
                continue;
            }

            let len = desc
                .Description
                .iter()
                .position(|&c| c == 0)
                .unwrap_or(desc.Description.len());
            let name = OsString::from_wide(&desc.Description[..len])
                .to_string_lossy()
                .trim()
                .to_string();
            if name.is_empty() {
                continue;
            }

            let vram_bytes = desc.DedicatedVideoMemory as u64;
            let vram_mb = vram_bytes / (1024 * 1024);
            let info = DxgiAdapterInfo {
                name,
                vendor: vendor_from_pci_id(desc.VendorId).to_string(),
                vram_total_mb: (vram_mb > 0).then_some(vram_mb),
            };

            if best.as_ref().is_none_or(|(best_vram, _)| vram_bytes > *best_vram) {
                best = Some((vram_bytes, info));
            }
        }

        best.map(|(_, info)| info)
    }
}

/// Universal fallback GPU telemetry client for AMD Radeon, Intel Arc / iGPU, and other
/// non-NVML graphics adapters.
pub struct GpuFallbackClient {
    base: DxgiAdapterInfo,
    amd_adl: Option<AmdAdlClient>,
}

impl GpuFallbackClient {
    pub fn open() -> Option<Self> {
        let base = probe_primary_dxgi_adapter()?;
        let amd_adl = if base.vendor == "AMD" {
            AmdAdlClient::open()
        } else {
            None
        };
        log::info!(
            "DXGI fallback GPU detected: {} [{}] (AMD ADL2 active={})",
            base.name,
            base.vendor,
            amd_adl.is_some()
        );
        Some(Self { base, amd_adl })
    }

    pub fn poll(&self) -> GpuTelemetry {
        let mut telemetry = GpuTelemetry {
            name: self.base.name.clone(),
            vendor: self.base.vendor.clone(),
            driver_version: String::new(),
            temp_c: None,
            util_gpu_pct: None,
            util_mem_pct: None,
            power_w: None,
            power_limit_w: None,
            vram_used_mb: None,
            vram_total_mb: self.base.vram_total_mb,
            fans: Vec::new(),
        };

        if let Some(ref adl) = self.amd_adl {
            adl.enrich(&mut telemetry);
        }

        telemetry
    }
}
