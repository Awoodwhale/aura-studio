//! Safe, zero-bloat native NVIDIA GPU RGB driver via dynamic `nvapi64.dll` I2C.
//!
//! Dynamically loads `nvapi64.dll` via `LoadLibraryW` and resolves `nvapi_QueryInterface`
//! with zero third-party crates and zero kernel/Ring-0 drivers. Every GPU probe is protected
//! by a strict PCI ID + read-only MCU register fingerprint gate before any I2C write is ever
//! attempted.
//!
//! Supported protocols (100 kHz I2C on GPU Port 1):
//! - **Gainward / GALAX v2 (`0x51`)**: Verified on Gainward RTX 5070 Ti (`10DE:2C05`,
//!   `10B0:205C`) and GALAX Blackwell/Ada `0x51` MCUs. Streams directly to live RGB RAM
//!   (`reg 0x02..0x04`) and NEVER writes flash save (`0x40 = 0x5A`).
//! - **Palit / Global Gainward v2 (`0x49`)**: Strictly gated to Palit (`1569:*`) and
//!   Gainward (`10B0:*`) v2 cards passing the read-only `0x49` MCU fingerprint (`r00 == 0x00`
//!   and `rE0 < 0x05`).

use std::ffi::c_void;
use std::sync::{Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{FreeLibrary, HMODULE};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::core::{PCSTR, w};

use crate::hal::{
    DeviceDiagnostics, DeviceTopology, RgbController, ZoneCapability, ZoneDescriptor, ZoneKind,
};

const NVAPI_OK: i32 = 0;
const NVAPI_MAX_PHYSICAL_GPUS: usize = 64;

// Verified nvapi_QueryInterface IDs
const NVAPI_ID_INITIALIZE: u32 = 0x0150_E828;
const NVAPI_ID_UNLOAD: u32 = 0xD22B_DD7E;
const NVAPI_ID_ENUM_PHYSICAL_GPUS: u32 = 0xE5AC_921F;
const NVAPI_ID_GPU_GET_FULL_NAME: u32 = 0xCEEE_8E9F;
const NVAPI_ID_GPU_GET_PCI_IDENTIFIERS: u32 = 0x2DDF_B66E;
const NVAPI_ID_I2C_READ_EX: u32 = 0x4D7B_0709;
const NVAPI_ID_I2C_WRITE_EX: u32 = 0x283A_C65A;

// PCI Vendor / SubVendor IDs
pub const NVIDIA_VENDOR_ID: u16 = 0x10DE;
pub const GAINWARD_SUB_VENDOR_ID: u16 = 0x10B0;
pub const PALIT_SUB_VENDOR_ID: u16 = 0x1569;

// Known GALAX Blackwell sub-device IDs using NVIDIA sub-vendor 0x10DE
const GALAX_RTX_5070TI_SUB_DEV: u16 = 0x205C;
const GALAX_RTX_5080_SUB_DEV: u16 = 0x2096;

// NVAPI I2C constants — CRITICAL: 100 kHz (4) is required on Blackwell RTX 5070 Ti;
// NEVER use 0 (NVAPI_I2C_SPEED_DEFAULT)!
const NVAPI_I2C_SPEED_DEPRECATED: u32 = 0xFFFF;
pub const NVAPI_I2C_SPEED_100KHZ: u32 = 4;
const NVAPI_I2C_PORT_GPU_RGB: u8 = 1;

// 7-bit I2C slave addresses
const I2C_ADDR_GAINWARD_GALAX_V2: u8 = 0x51;
const I2C_ADDR_PALIT_V2: u8 = 0x49;

// Protocol 1: Gainward / GALAX v2 (0x51) registers
const GW_REG_RGB_START: u8 = 0x02;
const GW_REG_SYNC: u8 = 0x27;
const GW_REG_CTRL_2B: u8 = 0x2B;
const GW_REG_BRIGHTNESS: u8 = 0x2D;
const GW_REG_MODE: u8 = 0x30;
const GW_MODE_STATIC_DIRECT: u8 = 0x01;
const GW_MODE_OFF: u8 = 0x19;
const GW_BRIGHTNESS_MAX: u8 = 0x03;

// Protocol 2: Palit / Global Gainward v2 (0x49) registers
const PALIT_V2_REG_CONTROL: u8 = 0x60;
const PALIT_V2_REG_RED: u8 = 0x6C;
const PALIT_V2_REG_GREEN: u8 = 0x6D;
const PALIT_V2_REG_BLUE: u8 = 0x6E;
const PALIT_V2_REG_BRIGHTNESS: u8 = 0x6F;
const PALIT_V2_REG_MODE: u8 = 0xE0;
const PALIT_V2_CTRL_OFF: u8 = 0x00;
const PALIT_V2_CTRL_DIRECT: u8 = 0x01;
const PALIT_V2_MODE_STATIC: u8 = 0x00;

/// Match the 30 FPS (33.3 ms) AuraEngine fan cadence on a dedicated non-blocking I2C thread
/// so GPU color transitions stay visually locked to the case fans without stalling USB HID frames.
const MIN_I2C_WRITE_INTERVAL: Duration = Duration::from_millis(33);

/// Exact x64 `NV_I2C_INFO_V3` structure passed to `NvAPI_I2CReadEx` / `NvAPI_I2CWriteEx`.
///
/// Layout on x64 Windows (`size_of::<NvI2cInfoV3>() == 64`):
/// - `0x00`: `version: u32` (`(3 << 16) | 64 = 0x0003_0040`)
/// - `0x04`: `display_mask: u32`
/// - `0x08`: `is_ddc_port: u8`
/// - `0x09`: `i2c_dev_address: u8` (`addr7 << 1`)
/// - `0x10`: `i2c_reg_address: *mut u8`
/// - `0x18`: `reg_addr_size: u32`
/// - `0x20`: `data: *mut u8`
/// - `0x28`: `size: u32`
/// - `0x2C`: `i2c_speed: u32` (`0xFFFF`)
/// - `0x30`: `i2c_speed_khz: u32` (`4 = NVAPI_I2C_SPEED_100KHZ`)
/// - `0x34`: `port_id: u8` (`1`)
/// - `0x38`: `is_port_id_set: u32` (`1`)
#[repr(C)]
pub struct NvI2cInfoV3 {
    pub version: u32,
    pub display_mask: u32,
    pub is_ddc_port: u8,
    pub i2c_dev_address: u8,
    pub i2c_reg_address: *mut u8,
    pub reg_addr_size: u32,
    pub data: *mut u8,
    pub size: u32,
    pub i2c_speed: u32,
    pub i2c_speed_khz: u32,
    pub port_id: u8,
    pub is_port_id_set: u32,
}

/// Struct version token for [`NvI2cInfoV3`]: `(3 << 16) | 64 = 0x0003_0040`.
pub const NV_I2C_INFO_VER3: u32 = (3 << 16) | (std::mem::size_of::<NvI2cInfoV3>() as u32);

/// Unpacked PCI Vendor / Device / SubVendor / SubDevice IDs returned by
/// `NvAPI_GPU_GetPCIIdentifiers`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PciIdentifiers {
    pub vendor_id: u16,
    pub device_id: u16,
    pub sub_vendor_id: u16,
    pub sub_device_id: u16,
}

/// Unpack raw 32-bit `dev_id` and `subsys_id` values from `NvAPI_GPU_GetPCIIdentifiers`.
///
/// - `raw_dev_id` low 16 bits = PCI Vendor (`0x10DE`), high 16 bits = PCI Device (`0x2C05`).
/// - `raw_subsys_id` low 16 bits = SubVendor (`0x10B0` / `0x1569` / `0x10DE`),
///   high 16 bits = SubDevice (`0x205C` / `0x2096` / `0xF323` / `0xF333`).
pub const fn unpack_pci_identifiers(raw_dev_id: u32, raw_subsys_id: u32) -> PciIdentifiers {
    PciIdentifiers {
        vendor_id: (raw_dev_id & 0xFFFF) as u16,
        device_id: (raw_dev_id >> 16) as u16,
        sub_vendor_id: (raw_subsys_id & 0xFFFF) as u16,
        sub_device_id: (raw_subsys_id >> 16) as u16,
    }
}

/// Verified NVAPI GPU I2C RGB protocol variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GpuRgbProtocol {
    /// Gainward / GALAX v2 (`0x51` @ 100 kHz, Port 1)
    GainwardGalaxV2,
    /// Palit / Global Gainward v2 (`0x49` @ 100 kHz, Port 1)
    PalitV2,
}

impl GpuRgbProtocol {
    pub const fn i2c_addr(self) -> u8 {
        match self {
            GpuRgbProtocol::GainwardGalaxV2 => I2C_ADDR_GAINWARD_GALAX_V2,
            GpuRgbProtocol::PalitV2 => I2C_ADDR_PALIT_V2,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            GpuRgbProtocol::GainwardGalaxV2 => "NVAPI I2C 0x51 (100 kHz)",
            GpuRgbProtocol::PalitV2 => "NVAPI I2C 0x49 (100 kHz)",
        }
    }
}

/// PCI gate for Protocol 1 (`0x51` Gainward / GALAX v2).
pub const fn is_eligible_0x51_pci(pci: PciIdentifiers) -> bool {
    pci.vendor_id == NVIDIA_VENDOR_ID
        && matches!(
            pci.sub_vendor_id,
            GAINWARD_SUB_VENDOR_ID | NVIDIA_VENDOR_ID | PALIT_SUB_VENDOR_ID
        )
}

/// Strict read-only MCU register fingerprint gate for Protocol 1 (`0x51` @ 100 kHz, Port 1).
///
/// Requires `r00 == 0x01` AND `r2D <= 0x03` AND (`r2F == 0x07` OR `[r05, r06, r07] == [0xFF, 0x00, 0x00]`).
pub const fn is_valid_0x51_fingerprint(r00: u8, r05_07: [u8; 3], r2d: u8, r2f: u8) -> bool {
    r00 == 0x01
        && r2d <= 0x03
        && (r2f == 0x07 || (r05_07[0] == 0xFF && r05_07[1] == 0x00 && r05_07[2] == 0x00))
}

/// PCI gate for Protocol 2 (`0x49` Palit / Global Gainward v2).
pub const fn is_eligible_0x49_pci(pci: PciIdentifiers) -> bool {
    if pci.vendor_id != NVIDIA_VENDOR_ID {
        return false;
    }
    match pci.sub_vendor_id {
        PALIT_SUB_VENDOR_ID => true,
        GAINWARD_SUB_VENDOR_ID => {
            let hi = pci.sub_device_id & 0xFF00;
            hi == 0xF200 || hi == 0xF300 || pci.sub_device_id == pci.device_id
        }
        _ => false,
    }
}

/// Strict read-only MCU register fingerprint gate for Protocol 2 (`0x49` @ 100 kHz, Port 1),
/// matching OpenRGB `TestForPalitGPUv2Controller`: `r00 == 0x00 && rE0 < 0x05`.
pub const fn is_valid_0x49_fingerprint(r00: u8, re0: u8) -> bool {
    r00 == 0x00 && re0 < 0x05
}

/// Resolve friendly AIB vendor string from unpacked PCI identifiers.
pub const fn vendor_name_for_pci(pci: PciIdentifiers) -> &'static str {
    match pci.sub_vendor_id {
        GAINWARD_SUB_VENDOR_ID => "Gainward",
        PALIT_SUB_VENDOR_ID => "Palit",
        NVIDIA_VENDOR_ID
            if matches!(
                pci.sub_device_id,
                GALAX_RTX_5070TI_SUB_DEV | GALAX_RTX_5080_SUB_DEV
            ) =>
        {
            "GALAX"
        }
        _ => "NVIDIA",
    }
}

fn strip_prefix_ignore_ascii_case<'a>(s: &'a str, prefix: &str) -> Option<&'a str> {
    if s.len() >= prefix.len() && s[..prefix.len()].eq_ignore_ascii_case(prefix) {
        Some(&s[prefix.len()..])
    } else {
        None
    }
}

/// Build a clean human-friendly display name for a detected NVIDIA GPU controller
/// (e.g. `"NVIDIA GeForce RTX 5070 Ti"` + `"Gainward"` -> `"Gainward GeForce RTX 5070 Ti"`).
pub fn format_gpu_display_name(raw_name: &str, vendor: &str) -> String {
    let trimmed = raw_name.trim();
    if trimmed.is_empty() {
        return format!("{vendor} GPU");
    }
    if vendor == "NVIDIA" {
        return trimmed.to_string();
    }
    if let Some(rest) = strip_prefix_ignore_ascii_case(trimmed, "NVIDIA ") {
        return format!("{vendor} {}", rest.trim());
    }
    if strip_prefix_ignore_ascii_case(trimmed, vendor).is_some() {
        return trimmed.to_string();
    }
    format!("{vendor} {trimmed}")
}

/// Build a concise default zone label for a GPU lighting zone
/// (e.g. `"NVIDIA GeForce RTX 5070 Ti"` -> `"RTX 5070 Ti"`).
pub fn format_short_gpu_zone_name(raw_name: &str) -> String {
    let mut s = raw_name.trim();
    for prefix in ["NVIDIA ", "Gainward ", "Palit ", "GALAX ", "KFA2 "] {
        if let Some(rest) = strip_prefix_ignore_ascii_case(s, prefix) {
            s = rest.trim();
        }
    }
    if let Some(rest) = strip_prefix_ignore_ascii_case(s, "GeForce ") {
        s = rest.trim();
    }
    if s.is_empty() {
        "GPU RGB".to_string()
    } else {
        s.to_string()
    }
}

fn collapse_rgb(leds: &[[u8; 3]]) -> [u8; 3] {
    if leds.is_empty() {
        return [0, 0, 0];
    }
    if leds.len() == 1 {
        return leds[0];
    }
    let (mut r, mut g, mut b) = (0u32, 0u32, 0u32);
    for px in leds {
        r += px[0] as u32;
        g += px[1] as u32;
        b += px[2] as u32;
    }
    let n = leds.len() as u32;
    [
        ((r + n / 2) / n) as u8,
        ((g + n / 2) / n) as u8,
        ((b + n / 2) / n) as u8,
    ]
}

fn c_buf_to_string(buf: &[u8]) -> String {
    let len = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
    String::from_utf8_lossy(&buf[..len]).trim().to_string()
}

type NvApiQueryInterfaceFn = unsafe extern "C" fn(u32) -> *const c_void;
type NvApiInitializeFn = unsafe extern "C" fn() -> i32;
type NvApiUnloadFn = unsafe extern "C" fn() -> i32;
type NvApiEnumPhysicalGpusFn = unsafe extern "C" fn(*mut usize, *mut i32) -> i32;
type NvApiGpuGetFullNameFn = unsafe extern "C" fn(usize, *mut u8) -> i32;
type NvApiGpuGetPciIdentifiersFn =
    unsafe extern "C" fn(usize, *mut u32, *mut u32, *mut u32, *mut u32) -> i32;
type NvApiI2cReadExFn = unsafe extern "C" fn(usize, *mut NvI2cInfoV3, *mut u32) -> i32;
type NvApiI2cWriteExFn = unsafe extern "C" fn(usize, *mut NvI2cInfoV3, *mut u32) -> i32;

unsafe fn query_nvapi_fn<T: Copy>(qi: NvApiQueryInterfaceFn, id: u32) -> Option<T> {
    let ptr = unsafe { qi(id) };
    if ptr.is_null() {
        return None;
    }
    Some(unsafe { std::mem::transmute_copy::<*const c_void, T>(&ptr) })
}

/// Shared RAII handle to dynamically loaded `nvapi64.dll`.
///
/// Calls `NvAPI_Unload` + `FreeLibrary` cleanly when the last `Arc` reference drops.
struct NvApiLibrary {
    module: HMODULE,
    i2c_lock: Mutex<()>,
    fn_unload: NvApiUnloadFn,
    fn_enum_gpus: NvApiEnumPhysicalGpusFn,
    fn_get_full_name: NvApiGpuGetFullNameFn,
    fn_get_pci_ids: NvApiGpuGetPciIdentifiersFn,
    fn_i2c_read_ex: NvApiI2cReadExFn,
    fn_i2c_write_ex: NvApiI2cWriteExFn,
}

unsafe impl Send for NvApiLibrary {}
unsafe impl Sync for NvApiLibrary {}

impl Drop for NvApiLibrary {
    fn drop(&mut self) {
        unsafe {
            let _ = (self.fn_unload)();
            if !self.module.is_invalid() {
                let _ = FreeLibrary(self.module);
                self.module = HMODULE::default();
            }
        }
    }
}

impl NvApiLibrary {
    fn load() -> Result<Arc<Self>, String> {
        unsafe {
            let module = LoadLibraryW(w!("nvapi64.dll"))
                .map_err(|e| format!("nvapi64.dll unavailable: {e}"))?;

            let Some(raw_qi) = GetProcAddress(module, PCSTR(b"nvapi_QueryInterface\0".as_ptr()))
            else {
                let _ = FreeLibrary(module);
                return Err("nvapi_QueryInterface export not found in nvapi64.dll".to_string());
            };
            let qi: NvApiQueryInterfaceFn = std::mem::transmute_copy(&raw_qi);

            let Some(fn_init): Option<NvApiInitializeFn> = query_nvapi_fn(qi, NVAPI_ID_INITIALIZE)
            else {
                let _ = FreeLibrary(module);
                return Err("NvAPI_Initialize interface not found".to_string());
            };
            let Some(fn_unload): Option<NvApiUnloadFn> = query_nvapi_fn(qi, NVAPI_ID_UNLOAD) else {
                let _ = FreeLibrary(module);
                return Err("NvAPI_Unload interface not found".to_string());
            };
            let Some(fn_enum_gpus): Option<NvApiEnumPhysicalGpusFn> =
                query_nvapi_fn(qi, NVAPI_ID_ENUM_PHYSICAL_GPUS)
            else {
                let _ = FreeLibrary(module);
                return Err("NvAPI_EnumPhysicalGPUs interface not found".to_string());
            };
            let Some(fn_get_full_name): Option<NvApiGpuGetFullNameFn> =
                query_nvapi_fn(qi, NVAPI_ID_GPU_GET_FULL_NAME)
            else {
                let _ = FreeLibrary(module);
                return Err("NvAPI_GPU_GetFullName interface not found".to_string());
            };
            let Some(fn_get_pci_ids): Option<NvApiGpuGetPciIdentifiersFn> =
                query_nvapi_fn(qi, NVAPI_ID_GPU_GET_PCI_IDENTIFIERS)
            else {
                let _ = FreeLibrary(module);
                return Err("NvAPI_GPU_GetPCIIdentifiers interface not found".to_string());
            };
            let Some(fn_i2c_read_ex): Option<NvApiI2cReadExFn> =
                query_nvapi_fn(qi, NVAPI_ID_I2C_READ_EX)
            else {
                let _ = FreeLibrary(module);
                return Err("NvAPI_I2CReadEx interface not found".to_string());
            };
            let Some(fn_i2c_write_ex): Option<NvApiI2cWriteExFn> =
                query_nvapi_fn(qi, NVAPI_ID_I2C_WRITE_EX)
            else {
                let _ = FreeLibrary(module);
                return Err("NvAPI_I2CWriteEx interface not found".to_string());
            };

            let status = fn_init();
            if status != NVAPI_OK {
                let _ = FreeLibrary(module);
                return Err(format!("NvAPI_Initialize failed with status {status}"));
            }

            Ok(Arc::new(Self {
                module,
                i2c_lock: Mutex::new(()),
                fn_unload,
                fn_enum_gpus,
                fn_get_full_name,
                fn_get_pci_ids,
                fn_i2c_read_ex,
                fn_i2c_write_ex,
            }))
        }
    }

    fn enum_physical_gpus(&self) -> Result<Vec<usize>, String> {
        let mut handles = [0usize; NVAPI_MAX_PHYSICAL_GPUS];
        let mut count: i32 = 0;
        let status = unsafe { (self.fn_enum_gpus)(handles.as_mut_ptr(), &mut count) };
        if status != NVAPI_OK {
            return Err(format!("NvAPI_EnumPhysicalGPUs failed ({status})"));
        }
        let n = (count.max(0) as usize).min(NVAPI_MAX_PHYSICAL_GPUS);
        Ok(handles[..n].to_vec())
    }

    fn get_full_name(&self, gpu: usize) -> String {
        let mut buf = [0u8; 64];
        let status = unsafe { (self.fn_get_full_name)(gpu, buf.as_mut_ptr()) };
        if status == NVAPI_OK {
            let name = c_buf_to_string(&buf);
            if !name.is_empty() {
                return name;
            }
        }
        "NVIDIA GPU".to_string()
    }

    fn get_pci_identifiers(&self, gpu: usize) -> Result<PciIdentifiers, String> {
        let mut dev_id = 0u32;
        let mut subsys_id = 0u32;
        let mut rev_id = 0u32;
        let mut ext_dev_id = 0u32;
        let status = unsafe {
            (self.fn_get_pci_ids)(
                gpu,
                &mut dev_id,
                &mut subsys_id,
                &mut rev_id,
                &mut ext_dev_id,
            )
        };
        if status != NVAPI_OK {
            return Err(format!("NvAPI_GPU_GetPCIIdentifiers failed ({status})"));
        }
        Ok(unpack_pci_identifiers(dev_id, subsys_id))
    }

    fn build_i2c_info(addr7: u8, reg_ptr: *mut u8, data_ptr: *mut u8, size: u32) -> NvI2cInfoV3 {
        // Zero-initialize all bytes (including struct padding) before setting fields.
        let mut info: NvI2cInfoV3 = unsafe { std::mem::zeroed() };
        info.version = NV_I2C_INFO_VER3;
        info.display_mask = 0;
        info.is_ddc_port = 0;
        info.i2c_dev_address = addr7 << 1;
        info.i2c_reg_address = reg_ptr;
        info.reg_addr_size = 1;
        info.data = data_ptr;
        info.size = size;
        info.i2c_speed = NVAPI_I2C_SPEED_DEPRECATED;
        info.i2c_speed_khz = NVAPI_I2C_SPEED_100KHZ;
        info.port_id = NVAPI_I2C_PORT_GPU_RGB;
        info.is_port_id_set = 1;
        info
    }

    fn i2c_read_reg_u8(&self, gpu: usize, addr7: u8, reg: u8) -> Result<u8, String> {
        let _guard = self.i2c_lock.lock().unwrap();
        let mut reg_buf = reg;
        let mut val = 0u8;
        let mut info = Self::build_i2c_info(addr7, &mut reg_buf, &mut val, 1);
        let mut unknown = 0u32;
        let status = unsafe { (self.fn_i2c_read_ex)(gpu, &mut info, &mut unknown) };
        if status != NVAPI_OK {
            return Err(format!(
                "NvAPI_I2CReadEx(0x{addr7:02X}, reg 0x{reg:02X}) failed ({status})"
            ));
        }
        Ok(val)
    }

    fn i2c_write_bytes(&self, gpu: usize, addr7: u8, reg: u8, bytes: &[u8]) -> Result<(), String> {
        if bytes.is_empty() || bytes.len() > 32 {
            return Err(format!("Invalid I2C payload length: {}", bytes.len()));
        }
        let _guard = self.i2c_lock.lock().unwrap();
        let mut buf = [0u8; 32];
        buf[..bytes.len()].copy_from_slice(bytes);

        let mut last_status = NVAPI_OK;
        for attempt in 0..2 {
            let mut reg_buf = reg;
            let mut info =
                Self::build_i2c_info(addr7, &mut reg_buf, buf.as_mut_ptr(), bytes.len() as u32);
            let mut unknown = 0u32;
            last_status = unsafe { (self.fn_i2c_write_ex)(gpu, &mut info, &mut unknown) };
            if last_status == NVAPI_OK {
                return Ok(());
            }
            if attempt == 0 {
                thread::sleep(Duration::from_millis(2));
            }
        }
        Err(format!(
            "NvAPI_I2CWriteEx(0x{addr7:02X}, reg 0x{reg:02X}, len {}) failed ({last_status})",
            bytes.len()
        ))
    }

    fn i2c_write_reg_u8(&self, gpu: usize, addr7: u8, reg: u8, val: u8) -> Result<(), String> {
        self.i2c_write_bytes(gpu, addr7, reg, &[val])
    }
}

/// Shared 1-slot latest-wins mailbox between `AuraEngine` and the dedicated GPU I2C thread.
struct GpuI2cSlot {
    desired_rgb: Option<[u8; 3]>,
    force_off: bool,
    connected: bool,
    last_error: Option<String>,
    shutdown: bool,
}

struct GpuI2cMailbox {
    state: Mutex<GpuI2cSlot>,
    wake_cv: Condvar,
}

/// Internal hardware session owned exclusively by the dedicated `aura-nvapi-i2c` thread.
struct GpuI2cSession {
    lib: Arc<NvApiLibrary>,
    gpu_handle: usize,
    protocol: GpuRgbProtocol,
    initialized: bool,
    is_hw_off: bool,
    last_rgb: Option<[u8; 3]>,
    last_write_at: Option<Instant>,
}

/// Physical NVIDIA GPU RGB controller driven over NVAPI I2C (Port 1 @ 100 kHz)
/// on a dedicated non-blocking 30 FPS latest-wins worker thread.
pub struct NvApiGpuController {
    topology: DeviceTopology,
    mailbox: Arc<GpuI2cMailbox>,
    worker: Option<JoinHandle<()>>,
    last_submitted_rgb: Option<[u8; 3]>,
}

impl Drop for NvApiGpuController {
    fn drop(&mut self) {
        {
            let mut st = self.mailbox.state.lock().unwrap();
            st.shutdown = true;
        }
        self.mailbox.wake_cv.notify_all();
        if let Some(handle) = self.worker.take() {
            let _ = handle.join();
        }
    }
}

impl GpuI2cSession {
    fn init_direct_mode(&mut self) -> Result<(), String> {
        match self.protocol {
            GpuRgbProtocol::GainwardGalaxV2 => {
                // Explicitly disable external 5V ARGB sync, arm live RAM Static/Direct mode
                // at max hardware brightness so Aura Studio scales RGB smoothly (0..=100%).
                // NEVER write 0x40 = 0x5A (MCU flash save).
                self.lib
                    .i2c_write_reg_u8(self.gpu_handle, I2C_ADDR_GAINWARD_GALAX_V2, GW_REG_SYNC, 0x00)?;
                self.lib
                    .i2c_write_reg_u8(self.gpu_handle, I2C_ADDR_GAINWARD_GALAX_V2, GW_REG_CTRL_2B, 0x00)?;
                self.lib.i2c_write_reg_u8(
                    self.gpu_handle,
                    I2C_ADDR_GAINWARD_GALAX_V2,
                    GW_REG_BRIGHTNESS,
                    GW_BRIGHTNESS_MAX,
                )?;
                self.lib.i2c_write_reg_u8(
                    self.gpu_handle,
                    I2C_ADDR_GAINWARD_GALAX_V2,
                    GW_REG_MODE,
                    GW_MODE_STATIC_DIRECT,
                )?;
            }
            GpuRgbProtocol::PalitV2 => {
                self.lib.i2c_write_reg_u8(
                    self.gpu_handle,
                    I2C_ADDR_PALIT_V2,
                    PALIT_V2_REG_MODE,
                    PALIT_V2_MODE_STATIC,
                )?;
                self.lib.i2c_write_reg_u8(
                    self.gpu_handle,
                    I2C_ADDR_PALIT_V2,
                    PALIT_V2_REG_CONTROL,
                    PALIT_V2_CTRL_DIRECT,
                )?;
                self.lib.i2c_write_reg_u8(
                    self.gpu_handle,
                    I2C_ADDR_PALIT_V2,
                    PALIT_V2_REG_BRIGHTNESS,
                    0xFF,
                )?;
            }
        }
        self.initialized = true;
        self.is_hw_off = false;
        Ok(())
    }

    fn write_hw_off(&mut self) -> Result<(), String> {
        match self.protocol {
            GpuRgbProtocol::GainwardGalaxV2 => {
                self.lib
                    .i2c_write_reg_u8(self.gpu_handle, I2C_ADDR_GAINWARD_GALAX_V2, GW_REG_SYNC, 0x00)?;
                self.lib.i2c_write_reg_u8(
                    self.gpu_handle,
                    I2C_ADDR_GAINWARD_GALAX_V2,
                    GW_REG_MODE,
                    GW_MODE_OFF,
                )?;
            }
            GpuRgbProtocol::PalitV2 => {
                self.lib.i2c_write_reg_u8(
                    self.gpu_handle,
                    I2C_ADDR_PALIT_V2,
                    PALIT_V2_REG_MODE,
                    PALIT_V2_MODE_STATIC,
                )?;
                self.lib.i2c_write_reg_u8(
                    self.gpu_handle,
                    I2C_ADDR_PALIT_V2,
                    PALIT_V2_REG_CONTROL,
                    PALIT_V2_CTRL_OFF,
                )?;
            }
        }
        self.initialized = true;
        self.is_hw_off = true;
        self.last_rgb = Some([0, 0, 0]);
        self.last_write_at = Some(Instant::now());
        Ok(())
    }

    fn write_live_rgb(&mut self, rgb: [u8; 3]) -> Result<(), String> {
        if self.is_hw_off || !self.initialized {
            self.init_direct_mode()?;
        }
        match self.protocol {
            GpuRgbProtocol::GainwardGalaxV2 => {
                // Single 3-byte I2C burst write to reg 0x02..0x04 (live RAM only).
                self.lib.i2c_write_bytes(
                    self.gpu_handle,
                    I2C_ADDR_GAINWARD_GALAX_V2,
                    GW_REG_RGB_START,
                    &rgb,
                )?;
            }
            GpuRgbProtocol::PalitV2 => {
                self.lib
                    .i2c_write_reg_u8(self.gpu_handle, I2C_ADDR_PALIT_V2, PALIT_V2_REG_RED, rgb[0])?;
                self.lib.i2c_write_reg_u8(
                    self.gpu_handle,
                    I2C_ADDR_PALIT_V2,
                    PALIT_V2_REG_GREEN,
                    rgb[1],
                )?;
                self.lib.i2c_write_reg_u8(
                    self.gpu_handle,
                    I2C_ADDR_PALIT_V2,
                    PALIT_V2_REG_BLUE,
                    rgb[2],
                )?;
            }
        }
        self.last_rgb = Some(rgb);
        self.last_write_at = Some(Instant::now());
        Ok(())
    }

    fn run_worker(mut self, mailbox: Arc<GpuI2cMailbox>) {
        loop {
            let (target_rgb, force_off) = {
                let mut st = mailbox.state.lock().unwrap();
                while !st.shutdown && st.desired_rgb.is_none() && !st.force_off {
                    st = mailbox.wake_cv.wait(st).unwrap();
                }
                if st.shutdown {
                    break;
                }

                // Pace consecutive live RGB writes to MIN_I2C_WRITE_INTERVAL (33ms / 30 FPS)
                // while always letting hardware Off pass immediately and letting newer frames
                // replace stale ones inside the wait window.
                if !st.force_off && st.desired_rgb != Some([0, 0, 0]) {
                    if let Some(last) = self.last_write_at {
                        let elapsed = last.elapsed();
                        if elapsed < MIN_I2C_WRITE_INTERVAL {
                            let rem = MIN_I2C_WRITE_INTERVAL - elapsed;
                            let (guard, _) = mailbox.wake_cv.wait_timeout(st, rem).unwrap();
                            st = guard;
                            if st.shutdown {
                                break;
                            }
                            if !st.force_off
                                && st.desired_rgb != Some([0, 0, 0])
                                && last.elapsed() < MIN_I2C_WRITE_INTERVAL
                            {
                                continue;
                            }
                        }
                    }
                }

                let off = st.force_off;
                st.force_off = false;
                let rgb = st.desired_rgb.take();
                (rgb, off)
            };

            let write_res = if force_off || target_rgb == Some([0, 0, 0]) {
                if !force_off && self.initialized && self.is_hw_off {
                    Ok(())
                } else {
                    self.write_hw_off()
                }
            } else if let Some(rgb) = target_rgb {
                if self.initialized && !self.is_hw_off && self.last_rgb == Some(rgb) {
                    Ok(())
                } else {
                    self.write_live_rgb(rgb)
                }
            } else {
                Ok(())
            };

            if let Err(err) = write_res {
                let mut st = mailbox.state.lock().unwrap();
                st.connected = false;
                st.last_error = Some(err);
                break;
            }
        }
    }
}

impl NvApiGpuController {
    fn probe_gpu(
        lib: &Arc<NvApiLibrary>,
        gpu_idx: usize,
        gpu_handle: usize,
    ) -> Option<Self> {
        let pci = match lib.get_pci_identifiers(gpu_handle) {
            Ok(p) => p,
            Err(err) => {
                log::debug!("NVAPI GPU #{gpu_idx}: {err}");
                return None;
            }
        };

        let raw_name = lib.get_full_name(gpu_handle);
        let protocol = Self::detect_protocol(lib, gpu_idx, gpu_handle, pci)?;

        let vendor = vendor_name_for_pci(pci);
        let display_name = format_gpu_display_name(&raw_name, vendor);
        let short_zone_name = format_short_gpu_zone_name(&raw_name);
        let addr = protocol.i2c_addr();

        let topology = DeviceTopology {
            controller_id: format!("nvapi-gpu-{gpu_idx}"),
            display_name,
            vendor: vendor.to_string(),
            is_virtual: false,
            diagnostics: DeviceDiagnostics {
                vid: pci.vendor_id,
                pid: pci.device_id,
                firmware: format!("Subsys {:04X}:{:04X}", pci.sub_vendor_id, pci.sub_device_id),
                protocol: protocol.label().to_string(),
                device_path: format!("nvapi://gpu-{gpu_idx}/i2c-p1-0x{addr:02X}"),
                channel_summary: "1 RGB Zone (Direct I2C 30 Hz Sync)".to_string(),
            },
            zones: vec![ZoneDescriptor {
                id: format!("gpu-{gpu_idx}-rgb"),
                hw_channel: 0,
                default_name: short_zone_name,
                kind: ZoneKind::Gpu,
                capability: ZoneCapability::FixedMultiLed {
                    led_count: 1,
                    rgb_12v_headers: 0,
                },
            }],
        };

        log::info!(
            "NVAPI GPU RGB detected: {} ({:04X}:{:04X}, subsys {:04X}:{:04X}) via {}",
            topology.display_name,
            pci.vendor_id,
            pci.device_id,
            pci.sub_vendor_id,
            pci.sub_device_id,
            protocol.label()
        );

        let mailbox = Arc::new(GpuI2cMailbox {
            state: Mutex::new(GpuI2cSlot {
                desired_rgb: None,
                force_off: false,
                connected: true,
                last_error: None,
                shutdown: false,
            }),
            wake_cv: Condvar::new(),
        });

        let session = GpuI2cSession {
            lib: Arc::clone(lib),
            gpu_handle,
            protocol,
            initialized: false,
            is_hw_off: false,
            last_rgb: None,
            last_write_at: None,
        };
        let worker_mailbox = Arc::clone(&mailbox);
        let worker = thread::Builder::new()
            .name(format!("aura-nvapi-i2c-{gpu_idx}"))
            .spawn(move || session.run_worker(worker_mailbox))
            .ok()?;

        Some(Self {
            topology,
            mailbox,
            worker: Some(worker),
            last_submitted_rgb: None,
        })
    }

    /// Strict read-only protocol fingerprint gate — performs zero writes during detection.
    fn detect_protocol(
        lib: &NvApiLibrary,
        gpu_idx: usize,
        gpu_handle: usize,
        pci: PciIdentifiers,
    ) -> Option<GpuRgbProtocol> {
        // Protocol 1: Gainward / GALAX v2 (0x51 @ 100 kHz, Port 1)
        if is_eligible_0x51_pci(pci) {
            if let (Ok(r00), Ok(r05), Ok(r06), Ok(r07), Ok(r2d), Ok(r2f)) = (
                lib.i2c_read_reg_u8(gpu_handle, I2C_ADDR_GAINWARD_GALAX_V2, 0x00),
                lib.i2c_read_reg_u8(gpu_handle, I2C_ADDR_GAINWARD_GALAX_V2, 0x05),
                lib.i2c_read_reg_u8(gpu_handle, I2C_ADDR_GAINWARD_GALAX_V2, 0x06),
                lib.i2c_read_reg_u8(gpu_handle, I2C_ADDR_GAINWARD_GALAX_V2, 0x07),
                lib.i2c_read_reg_u8(gpu_handle, I2C_ADDR_GAINWARD_GALAX_V2, 0x2D),
                lib.i2c_read_reg_u8(gpu_handle, I2C_ADDR_GAINWARD_GALAX_V2, 0x2F),
            ) {
                if is_valid_0x51_fingerprint(r00, [r05, r06, r07], r2d, r2f) {
                    return Some(GpuRgbProtocol::GainwardGalaxV2);
                }
                log::debug!(
                    "NVAPI GPU #{gpu_idx} 0x51 fingerprint rejected: r00=0x{r00:02X} r05..07=[{r05:02X},{r06:02X},{r07:02X}] r2D=0x{r2d:02X} r2F=0x{r2f:02X}"
                );
            }
        }

        // Protocol 2: Palit / Global Gainward v2 (0x49 @ 100 kHz, Port 1)
        if is_eligible_0x49_pci(pci) {
            if let (Ok(r00), Ok(re0)) = (
                lib.i2c_read_reg_u8(gpu_handle, I2C_ADDR_PALIT_V2, 0x00),
                lib.i2c_read_reg_u8(gpu_handle, I2C_ADDR_PALIT_V2, PALIT_V2_REG_MODE),
            ) {
                if is_valid_0x49_fingerprint(r00, re0) {
                    return Some(GpuRgbProtocol::PalitV2);
                }
                log::debug!(
                    "NVAPI GPU #{gpu_idx} 0x49 fingerprint rejected: r00=0x{r00:02X} rE0=0x{re0:02X}"
                );
            }
        }

        None
    }
}

impl RgbController for NvApiGpuController {
    fn topology(&self) -> &DeviceTopology {
        &self.topology
    }

    fn is_connected(&self) -> bool {
        self.mailbox.state.lock().unwrap().connected
    }

    fn set_zone_frame(&mut self, zone_idx: usize, leds: &[[u8; 3]]) -> Result<(), String> {
        if zone_idx != 0 {
            return Ok(());
        }
        let rgb = collapse_rgb(leds);

        let mut st = self.mailbox.state.lock().unwrap();
        if !st.connected {
            return Err(st
                .last_error
                .clone()
                .unwrap_or_else(|| "NVAPI GPU I2C disconnected".to_string()));
        }

        if self.last_submitted_rgb == Some(rgb) {
            return Ok(());
        }
        self.last_submitted_rgb = Some(rgb);
        st.desired_rgb = Some(rgb);
        drop(st);
        self.mailbox.wake_cv.notify_one();
        Ok(())
    }

    fn set_all_off(&mut self) -> Result<(), String> {
        let mut st = self.mailbox.state.lock().unwrap();
        if !st.connected {
            return Err(st
                .last_error
                .clone()
                .unwrap_or_else(|| "NVAPI GPU I2C disconnected".to_string()));
        }
        self.last_submitted_rgb = Some([0, 0, 0]);
        st.desired_rgb = Some([0, 0, 0]);
        st.force_off = true;
        drop(st);
        self.mailbox.wake_cv.notify_one();
        Ok(())
    }
}

/// Discover all supported NVIDIA GPU RGB controllers via `nvapi64.dll` I2C.
///
/// Safely returns an empty list on AMD/Intel/headless systems or when no GPU passes
/// the strict PCI + read-only MCU register fingerprint gate.
pub fn open_all() -> (Vec<Box<dyn RgbController>>, Vec<String>) {
    let lib = match NvApiLibrary::load() {
        Ok(lib) => lib,
        Err(err) => {
            log::info!("NVAPI GPU RGB probe skipped: {err}");
            return (Vec::new(), Vec::new());
        }
    };

    let gpu_handles = match lib.enum_physical_gpus() {
        Ok(handles) => handles,
        Err(err) => {
            log::info!("NVAPI GPU enumeration skipped: {err}");
            return (Vec::new(), Vec::new());
        }
    };

    let mut controllers: Vec<Box<dyn RgbController>> = Vec::new();
    let notices: Vec<String> = Vec::new();

    for (gpu_idx, gpu_handle) in gpu_handles.into_iter().enumerate() {
        if let Some(ctrl) = NvApiGpuController::probe_gpu(&lib, gpu_idx, gpu_handle) {
            controllers.push(Box::new(ctrl));
        }
    }

    (controllers, notices)
}

#[cfg(test)]
mod tests {
    use std::mem::{align_of, offset_of, size_of};

    use super::*;

    #[test]
    fn nv_i2c_info_v3_x64_layout_matches_nvapi_abi() {
        assert_eq!(size_of::<NvI2cInfoV3>(), 64);
        assert_eq!(align_of::<NvI2cInfoV3>(), 8);
        assert_eq!(NV_I2C_INFO_VER3, 0x0003_0040);

        assert_eq!(offset_of!(NvI2cInfoV3, version), 0);
        assert_eq!(offset_of!(NvI2cInfoV3, display_mask), 4);
        assert_eq!(offset_of!(NvI2cInfoV3, is_ddc_port), 8);
        assert_eq!(offset_of!(NvI2cInfoV3, i2c_dev_address), 9);
        assert_eq!(offset_of!(NvI2cInfoV3, i2c_reg_address), 16);
        assert_eq!(offset_of!(NvI2cInfoV3, reg_addr_size), 24);
        assert_eq!(offset_of!(NvI2cInfoV3, data), 32);
        assert_eq!(offset_of!(NvI2cInfoV3, size), 40);
        assert_eq!(offset_of!(NvI2cInfoV3, i2c_speed), 44);
        assert_eq!(offset_of!(NvI2cInfoV3, i2c_speed_khz), 48);
        assert_eq!(offset_of!(NvI2cInfoV3, port_id), 52);
        assert_eq!(offset_of!(NvI2cInfoV3, is_port_id_set), 56);
    }

    #[test]
    fn pci_identifier_unpacking_and_vendor_mapping() {
        // Gainward GeForce RTX 5070 Ti (10DE:2C05, Subsys 10B0:205C)
        let gainward = unpack_pci_identifiers(0x2C05_10DE, 0x205C_10B0);
        assert_eq!(gainward.vendor_id, 0x10DE);
        assert_eq!(gainward.device_id, 0x2C05);
        assert_eq!(gainward.sub_vendor_id, 0x10B0);
        assert_eq!(gainward.sub_device_id, 0x205C);
        assert!(is_eligible_0x51_pci(gainward));
        assert_eq!(vendor_name_for_pci(gainward), "Gainward");

        // GALAX RTX 5070 Ti / 5080 (Subsys 10DE:205C / 10DE:2096)
        let galax_5070ti = unpack_pci_identifiers(0x2C05_10DE, 0x205C_10DE);
        assert!(is_eligible_0x51_pci(galax_5070ti));
        assert_eq!(vendor_name_for_pci(galax_5070ti), "GALAX");

        let galax_5080 = unpack_pci_identifiers(0x2C02_10DE, 0x2096_10DE);
        assert!(is_eligible_0x51_pci(galax_5080));
        assert_eq!(vendor_name_for_pci(galax_5080), "GALAX");

        // Palit RTX 5070 Ti GamingPro (Subsys 1569:F322)
        let palit = unpack_pci_identifiers(0x2C05_10DE, 0xF322_1569);
        assert!(is_eligible_0x51_pci(palit));
        assert!(is_eligible_0x49_pci(palit));
        assert_eq!(vendor_name_for_pci(palit), "Palit");

        // Global Gainward RTX 5070 Ti Phoenix (Subsys 10B0:F323 / 10B0:F333)
        let gw_phoenix = unpack_pci_identifiers(0x2C05_10DE, 0xF323_10B0);
        let gw_phoenix_s = unpack_pci_identifiers(0x2C05_10DE, 0xF333_10B0);
        assert!(is_eligible_0x49_pci(gw_phoenix));
        assert!(is_eligible_0x49_pci(gw_phoenix_s));
        assert!(!is_eligible_0x49_pci(gainward)); // 0x205C is 0x51 protocol, not 0x49

        // Unrelated vendor (ASUS subsys 1043:89F4) must NOT pass either gate
        let asus_gpu = unpack_pci_identifiers(0x2C05_10DE, 0x89F4_1043);
        assert!(!is_eligible_0x51_pci(asus_gpu));
        assert!(!is_eligible_0x49_pci(asus_gpu));
        assert_eq!(vendor_name_for_pci(asus_gpu), "NVIDIA");
    }

    #[test]
    fn gainward_galax_0x51_fingerprint_validator() {
        // Passes with r00=0x01, r2D<=0x03, r2F=0x07
        assert!(is_valid_0x51_fingerprint(0x01, [0x00, 0x00, 0x00], 0x03, 0x07));
        assert!(is_valid_0x51_fingerprint(0x01, [0x12, 0x34, 0x56], 0x00, 0x07));
        // Passes with r00=0x01, r2D<=0x03, r05..07=[0xFF, 0x00, 0x00]
        assert!(is_valid_0x51_fingerprint(0x01, [0xFF, 0x00, 0x00], 0x02, 0x00));

        // Rejects wrong r00
        assert!(!is_valid_0x51_fingerprint(0x00, [0xFF, 0x00, 0x00], 0x03, 0x07));
        assert!(!is_valid_0x51_fingerprint(0xFF, [0xFF, 0x00, 0x00], 0x03, 0x07));
        // Rejects out-of-range brightness r2D > 0x03
        assert!(!is_valid_0x51_fingerprint(0x01, [0xFF, 0x00, 0x00], 0x04, 0x07));
        assert!(!is_valid_0x51_fingerprint(0x01, [0xFF, 0x00, 0x00], 0xFF, 0x07));
        // Rejects when neither r2F==0x07 nor r05..07==[0xFF, 0x00, 0x00]
        assert!(!is_valid_0x51_fingerprint(0x01, [0x00, 0x00, 0x00], 0x03, 0x06));
        assert!(!is_valid_0x51_fingerprint(0x01, [0xFF, 0x01, 0x00], 0x01, 0x00));
    }

    #[test]
    fn palit_0x49_fingerprint_validator() {
        assert!(is_valid_0x49_fingerprint(0x00, 0x00));
        assert!(is_valid_0x49_fingerprint(0x00, 0x04));
        assert!(!is_valid_0x49_fingerprint(0x00, 0x05));
        assert!(!is_valid_0x49_fingerprint(0x01, 0x00));
        assert!(!is_valid_0x49_fingerprint(0xFF, 0xFF));
    }

    #[test]
    fn gpu_name_formatting_and_rgb_collapse() {
        assert_eq!(
            format_gpu_display_name("NVIDIA GeForce RTX 5070 Ti", "Gainward"),
            "Gainward GeForce RTX 5070 Ti"
        );
        assert_eq!(
            format_gpu_display_name("NVIDIA GeForce RTX 5080", "GALAX"),
            "GALAX GeForce RTX 5080"
        );
        assert_eq!(
            format_gpu_display_name("NVIDIA GeForce RTX 5070 Ti", "NVIDIA"),
            "NVIDIA GeForce RTX 5070 Ti"
        );
        assert_eq!(
            format_short_gpu_zone_name("NVIDIA GeForce RTX 5070 Ti"),
            "RTX 5070 Ti"
        );
        assert_eq!(
            format_short_gpu_zone_name("Gainward GeForce RTX 5070 Ti"),
            "RTX 5070 Ti"
        );

        assert_eq!(collapse_rgb(&[]), [0, 0, 0]);
        assert_eq!(collapse_rgb(&[[12, 34, 56]]), [12, 34, 56]);
        assert_eq!(collapse_rgb(&[[0, 100, 200], [100, 200, 250]]), [50, 150, 225]);
    }

    #[test]
    #[ignore = "Read-only live NVAPI hardware probe (run manually with --ignored)"]
    fn live_nvapi_readonly_probe() {
        let (ctrls, notices) = open_all();
        println!("NVAPI controllers detected: {} (notices: {:?})", ctrls.len(), notices);
        for c in &ctrls {
            let t = c.topology();
            println!(
                "  id={} name={} vendor={} protocol={} fw={} path={} zones={:?}",
                t.controller_id,
                t.display_name,
                t.vendor,
                t.diagnostics.protocol,
                t.diagnostics.firmware,
                t.diagnostics.device_path,
                t.zones
            );
        }
    }
}
