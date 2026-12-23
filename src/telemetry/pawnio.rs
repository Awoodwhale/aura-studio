//! Optional hardware telemetry via the official signed PawnIO driver (`PawnIOLib.dll`).
//!
//! Disabled by default (`pawnio_enabled = false`) so Aura Studio stays 100% pure user-mode
//! and anti-cheat safe unless the user explicitly opts in from Settings.
//!
//! When disabled:
//! - Never calls `LoadLibraryW("PawnIOLib.dll")`.
//! - Never opens `\\.\PawnIO` or any kernel driver handle.
//! - Never opens ISA/PCI synchronization mutexes.
//!
//! When explicitly enabled by the user:
//! - Dynamically loads `PawnIOLib.dll` from standard installation directories.
//! - Loads official signed PawnIO `.bin` bytecode modules (`AMDFamily17.bin`, `IntelMSR.bin`,
//!   `LpcIO.bin`) when present on disk (no `.sys` kernel driver is bundled in this repository).
//! - Reads CPU temperature (AMD Zen Family 17h-1Ah SMN `THM_TCON_CUR_TMP` `0x00059800` or
//!   Intel MSR `0x1B1`/`0x19C` + `0x1A2`) and Nuvoton SuperIO fan tachometer RPMs
//!   (NCT6779D / NCT6791D..NCT6799D / NCT6701D / NCT6683D..NCT6687D).

use std::ffi::OsStr;
use std::fs;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{
    CloseHandle, FreeLibrary, HANDLE, HMODULE, WAIT_ABANDONED, WAIT_OBJECT_0,
};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW};
use windows::Win32::System::Threading::{
    CreateMutexW, OpenMutexW, ReleaseMutex, SYNCHRONIZATION_ACCESS_RIGHTS, WaitForSingleObject,
};
use windows::core::{PCSTR, PCWSTR, w};

use crate::telemetry::bios_fan_curves::{
    BiosFanProfile, FanCurvePoint, fan_header_sort_key, normalize_curve_points,
};
use crate::telemetry::motherboard_fans::{MotherboardFanTelemetry, MotherboardSensorsSnapshot};

/// Minimum time between missing-driver or missing-module re-probes during background polling.
const PAWNIO_REPROBE_INTERVAL: Duration = Duration::from_secs(15);

/// Maximum signed module binary size accepted from disk (2 MiB safety cap).
const MAX_MODULE_BYTES: usize = 2 * 1024 * 1024;

// Official PawnIO module filenames (`namazso/PawnIO.Modules`).
pub const MODULE_AMD_FAMILY17: &str = "AMDFamily17.bin";
pub const MODULE_INTEL_MSR: &str = "IntelMSR.bin";
pub const MODULE_LPC_IO: &str = "LpcIO.bin";

// AMD Family 17h-1Ah SMN thermal register constants.
const AMD_SMN_THM_TCON_CUR_TMP: u64 = 0x0005_9800;
const AMD_TEMP_RANGE_SEL_MASK: u32 = 0x0008_0000; // Bit 19: -49°C range offset
const AMD_TEMP_TJ_SEL_MASK: u32 = 0x0003_0000; // Bits 17:16 both set: -49°C offset on newer Zen

// Intel CPU thermal MSR addresses.
const INTEL_MSR_THERM_STATUS: u64 = 0x019C;
const INTEL_MSR_TEMPERATURE_TARGET: u64 = 0x01A2;
const INTEL_MSR_PACKAGE_THERM_STATUS: u64 = 0x01B1;

// Nuvoton SuperIO LPC constants.
const SUPERIO_CHIP_ID_REG: u8 = 0x20;
const SUPERIO_CHIP_REV_REG: u8 = 0x21;
const SUPERIO_LDN_SELECT_REG: u8 = 0x07;
const SUPERIO_IO_SPACE_LOCK_REG: u8 = 0x28;
const SUPERIO_IO_SPACE_LOCK_BIT: u8 = 0x10;
const SUPERIO_ACTIVATION_REG: u8 = 0x30;
const SUPERIO_BASE_ADDR_REG: u8 = 0x60;
const SUPERIO_ALT_BASE_ADDR_REG: u8 = 0x64;
const NUVOTON_HWM_LDN: u8 = 0x0B;
const NUVOTON_VENDOR_ID: u16 = 0x5CA3;
const NUVOTON_BANK_SELECT_REG: u8 = 0x4E;
const NUVOTON_VENDOR_ID_REG: u8 = 0x4F;
const NUVOTON_ESIO_PAGE_RELEASED: u8 = 0xFF;

// Nuvoton NCT6779D / NCT6791D..NCT6799D / NCT6701D 13-bit fan counter registers (Bank 4).
const NCT679X_FAN_COUNT_REGS: &[u16] = &[0x4B0, 0x4B2, 0x4B4, 0x4B6, 0x4B8, 0x4BA, 0x4CC];

// Nuvoton NCT6797D / NCT6798D / NCT6799D / NCT6701D / NCT6796DR live PWM output registers.
const NCT679X_PWM_OUT_REGS: &[u16] = &[0x001, 0x003, 0x011, 0x013, 0x015, 0xA09, 0xB09];
// Pre-NCT6797 banked Nuvoton chips (NCT6779D / NCT6791D..NCT6796D) live PWM output registers.
const NCT679X_LEGACY_PWM_OUT_REGS: &[u16] = &[0x001, 0x003, 0x011, 0x013, 0x015, 0x017, 0x029];

// Nuvoton BankedIndexed SmartFan IV control bank per channel (indices 0..7).
const NCT679X_SMARTFAN_BANKS: &[u8] = &[0x01, 0x02, 0x03, 0x08, 0x09, 0x0A, 0x0B];

// Verified ASUS Nuvoton BankedIndexed channel mappings (aligned with LibreHardwareMonitor & live SmartFan IV banks).
const ASUS_7CH_FAN_LABELS: &[&str] = &[
    "CHA_FAN1", "CPU_FAN", "CHA_FAN2", "CHA_FAN3", "CPU_OPT", "W_PUMP+", "AIO_PUMP",
];
const ASUS_B850M_PLUS_II_FAN_LABELS: &[&str] = &[
    "CHA_FAN1", "CPU_FAN", "CHA_FAN2", "CHA_FAN3", "CPU_OPT", "AIO_PUMP", "W_PUMP+",
];
const ASUS_6CH_FAN_LABELS: &[&str] = &[
    "CHA_FAN1", "CPU_FAN", "CHA_FAN2", "CHA_FAN3", "CPU_OPT", "AIO_PUMP",
];
const GENERIC_7CH_FAN_LABELS: &[&str] = &[
    "FAN_1", "FAN_2", "FAN_3", "FAN_4", "FAN_5", "FAN_6", "FAN_7",
];

// Nuvoton NCT6683D / NCT6686D / NCT6687D eSIO 16-bit RPM registers.
const NCT668X_FAN_RPM_REGS: &[u16] = &[0x140, 0x142, 0x144, 0x146, 0x148, 0x14A, 0x14C, 0x14E];
const NCT668X_FAN_LABELS: &[&str] = &[
    "CPU_FAN",
    "AIO_PUMP",
    "CHA_FAN1",
    "CHA_FAN2",
    "CHA_FAN3",
    "CHA_FAN4",
    "CHA_FAN5",
    "CHA_FAN6",
];

const NCT_MAX_FAN_COUNT: u32 = 0x1FFF;
const NCT_MIN_FAN_COUNT: u32 = 0x15;
const MAX_SANE_FAN_RPM: u32 = 15_000;
const MIN_SANE_CPU_TEMP_C: f32 = 10.0;
const MAX_SANE_CPU_TEMP_C: f32 = 125.0;

// Standard Win32 HRESULTs returned by PawnIOLib (`HRESULT_FROM_WIN32(...)`).
const HRESULT_ERROR_FILE_NOT_FOUND: u32 = 0x8007_0002;
const HRESULT_ERROR_PATH_NOT_FOUND: u32 = 0x8007_0003;
const HRESULT_ERROR_ACCESS_DENIED: u32 = 0x8007_0005;
const HRESULT_ERROR_SERVICE_NOT_ACTIVE: u32 = 0x8007_0426;

const SYNCHRONIZE_RIGHT: u32 = 0x0010_0000;

/// Live connection status of the optional PawnIO hardware telemetry backend.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum PawnIoState {
    #[default]
    Disabled,
    DriverNotInstalled,
    ModulesMissing,
    Connected { version: String },
    Error(String),
}

// ---------------------------------------------------------------------------
// Exact `PawnIOLib.dll` C ABI (`STDAPICALLTYPE` / `extern "system"`)
// ---------------------------------------------------------------------------

type PawnIoVersionFn = unsafe extern "system" fn(version: *mut u32) -> i32;
type PawnIoOpenFn = unsafe extern "system" fn(handle: *mut HANDLE) -> i32;
type PawnIoLoadFn =
    unsafe extern "system" fn(handle: HANDLE, blob: *const u8, size: usize) -> i32;
type PawnIoExecuteFn = unsafe extern "system" fn(
    handle: HANDLE,
    name: PCSTR,
    in_buf: *const u64,
    in_size: usize,
    out_buf: *mut u64,
    out_size: usize,
    return_size: *mut usize,
) -> i32;
type PawnIoCloseFn = unsafe extern "system" fn(handle: HANDLE) -> i32;

unsafe fn resolve_sym<T: Copy>(module: HMODULE, name_nul: &'static [u8]) -> Option<T> {
    let proc = unsafe { GetProcAddress(module, PCSTR(name_nul.as_ptr())) }?;
    Some(unsafe { std::mem::transmute_copy::<_, T>(&proc) })
}

fn to_wide_nul(path: &Path) -> Vec<u16> {
    OsStr::new(path)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

/// Ordered candidate locations searched for `PawnIOLib.dll` when PawnIO is enabled.
pub fn dll_search_paths() -> Vec<PathBuf> {
    let mut paths = Vec::with_capacity(4);
    paths.push(PathBuf::from(r"C:\Program Files\PawnIO\PawnIOLib.dll"));
    if let Some(local_app_data) = std::env::var_os("LOCALAPPDATA") {
        paths.push(
            PathBuf::from(local_app_data)
                .join("PawnIO")
                .join("PawnIOLib.dll"),
        );
    }
    if let Some(app_data) = std::env::var_os("APPDATA") {
        paths.push(
            PathBuf::from(app_data)
                .join("AuraStudio")
                .join("pawnio")
                .join("PawnIOLib.dll"),
        );
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            paths.push(dir.join("PawnIOLib.dll"));
        }
    }
    paths
}

/// Ordered candidate directories searched for official signed PawnIO `.bin` modules.
pub fn module_search_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::with_capacity(4);
    if let Some(app_data) = std::env::var_os("APPDATA") {
        dirs.push(
            PathBuf::from(app_data)
                .join("AuraStudio")
                .join("pawnio")
                .join("modules"),
        );
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            dirs.push(dir.join("pawnio"));
        }
    }
    dirs.push(PathBuf::from(r"C:\Program Files\PawnIO\modules"));
    if let Some(local_app_data) = std::env::var_os("LOCALAPPDATA") {
        dirs.push(PathBuf::from(local_app_data).join("PawnIO").join("modules"));
    }
    dirs
}

/// Locate the first existing `PawnIOLib.dll` on disk without loading it.
pub(crate) fn find_dll_path() -> Option<PathBuf> {
    dll_search_paths().into_iter().find(|p| p.is_file())
}

/// Locate an official signed PawnIO `.bin` module by filename across search directories.
pub(crate) fn find_module_path(filename: &str) -> Option<PathBuf> {
    for dir in module_search_dirs() {
        let candidate = dir.join(filename);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

fn read_module_blob(path: &Path) -> Result<Vec<u8>, String> {
    let meta = fs::metadata(path).map_err(|e| format!("Failed to stat module: {e}"))?;
    if meta.len() == 0 || meta.len() as usize > MAX_MODULE_BYTES {
        return Err("Invalid PawnIO module size".to_string());
    }
    fs::read(path).map_err(|e| format!("Failed to read module: {e}"))
}

/// Format PawnIO packed version `(major << 16) | (minor << 8) | patch`.
pub fn format_pawnio_version(packed: u32) -> String {
    let major = (packed >> 16) & 0xFF;
    let minor = (packed >> 8) & 0xFF;
    let patch = packed & 0xFF;
    format!("{major}.{minor}.{patch}")
}

// ---------------------------------------------------------------------------
// Pure Hardware Register Decoders (Unit-Tested Without Drivers)
// ---------------------------------------------------------------------------

/// Decode AMD Family 17h-1Ah SMN `THM_TCON_CUR_TMP` (`0x00059800`) into °C.
///
/// Bits `[31:21]` store raw temperature ticks in 0.125°C steps.
/// When range select bit 19 (`0x0008_0000`) is set, or `TJ_SEL[17:16]` is `0b11`
/// (`0x0003_0000`) on newer Zen parts, subtract 49.0°C per AMD PPR / Linux `k10temp`.
pub fn decode_amd_smn_temp_c(raw: u32) -> Option<f32> {
    if raw == 0 || raw == u32::MAX {
        return None;
    }
    let has_49c_offset = (raw & AMD_TEMP_RANGE_SEL_MASK) != 0
        || (raw & AMD_TEMP_TJ_SEL_MASK) == AMD_TEMP_TJ_SEL_MASK;
    let mut temp_c = ((raw >> 21) as f32) * 0.125;
    if has_49c_offset {
        temp_c -= 49.0;
    }
    (MIN_SANE_CPU_TEMP_C..=MAX_SANE_CPU_TEMP_C)
        .contains(&temp_c)
        .then_some(temp_c)
}

/// Decode Intel `IA32_THERM_STATUS` (`0x19C`) / `IA32_PACKAGE_THERM_STATUS` (`0x1B1`)
/// together with optional `MSR_TEMPERATURE_TARGET` (`0x1A2`) into °C.
///
/// - Bit 31 of `therm_status` must be set (reading valid).
/// - Bits `[22:16]` hold the digital readout delta below TjMax.
/// - Bits `[23:16]` of `temp_target` hold TjMax (defaults to 100°C when absent/unreadable).
pub fn decode_intel_msr_temp_c(therm_status: u64, temp_target: Option<u64>) -> Option<f32> {
    if (therm_status & 0x8000_0000) == 0 {
        return None;
    }
    let delta_t = ((therm_status >> 16) & 0x7F) as u32;
    let tj_max = temp_target
        .map(|msr| ((msr >> 16) & 0xFF) as u32)
        .filter(|&tj| (50..=125).contains(&tj))
        .unwrap_or(100);
    if delta_t >= tj_max {
        return None;
    }
    let temp_c = (tj_max - delta_t) as f32;
    (MIN_SANE_CPU_TEMP_C..=MAX_SANE_CPU_TEMP_C)
        .contains(&temp_c)
        .then_some(temp_c)
}

/// Decode a Nuvoton NCT6779D / NCT6791D..NCT6799D / NCT6701D 13-bit fan counter pair
/// (`high` at `reg`, `low` at `reg + 1`) into RPM.
///
/// Counter value is `(high << 5) | (low & 0x1F)`:
/// - `>= 0x1FFF` indicates a stopped or unconnected fan (`Some(0)`).
/// - `< 0x15` is below the valid hardware transfer threshold (`None`).
/// - Otherwise `RPM = round(1_350_000 / count)`.
pub fn decode_nuvoton_13bit_fan_rpm(high: u8, low: u8) -> Option<u32> {
    let count = ((high as u32) << 5) | ((low as u32) & 0x1F);
    if count >= NCT_MAX_FAN_COUNT {
        return Some(0);
    }
    if count < NCT_MIN_FAN_COUNT {
        return None;
    }
    let rpm = (1_350_000.0_f64 / count as f64).round() as u32;
    (rpm <= MAX_SANE_FAN_RPM).then_some(rpm)
}

/// Decode a Nuvoton NCT6683D / NCT6686D / NCT6687D eSIO 16-bit big-endian RPM register pair.
pub fn decode_nuvoton_esio_fan_rpm(high: u8, low: u8) -> Option<u32> {
    if high == 0xFF && low == 0xFF {
        return None;
    }
    let rpm = ((high as u32) << 8) | (low as u32);
    (rpm <= MAX_SANE_FAN_RPM).then_some(rpm)
}

/// Convert a raw Nuvoton 8-bit PWM register value (`0..=255`) into rounded duty percentage (`0..=100`).
pub fn decode_nuvoton_pwm_duty_pct(raw: u8) -> u8 {
    ((raw as u32 * 100 + 127) / 255).min(100) as u8
}

/// Map a Nuvoton SmartFan IV temperature source register (`(bank << 8) | 0x00`) to a concise label.
pub fn decode_nuvoton_temp_source(temp_src: u8) -> &'static str {
    match temp_src {
        0x10..=0x1F => "CPU",
        0x01 => "MB",
        0x02 => "CPU",
        _ => "Sensor",
    }
}

fn contains_ascii_ci(haystack: &str, needle: &str) -> bool {
    if needle.is_empty() {
        return true;
    }
    let h = haystack.as_bytes();
    let n = needle.as_bytes();
    if n.len() > h.len() {
        return false;
    }
    h.windows(n.len())
        .any(|w| w.iter().zip(n).all(|(a, b)| a.eq_ignore_ascii_case(b)))
}

/// Return true when SMBIOS baseboard manufacturer identifies an ASUS motherboard.
pub fn is_asus_board(manufacturer: &str) -> bool {
    contains_ascii_ci(manufacturer, "asus")
}

/// Select the accurate Nuvoton `BankedIndexed` fan header label table from SMBIOS baseboard
/// manufacturer, product model, and SuperIO fan channel count.
pub fn nuvoton_fan_labels(
    manufacturer: &str,
    product: &str,
    fan_count: usize,
) -> &'static [&'static str] {
    let table = if is_asus_board(manufacturer) {
        if contains_ascii_ci(product, "B850M-PLUS II") {
            ASUS_B850M_PLUS_II_FAN_LABELS
        } else if fan_count >= 7 {
            ASUS_7CH_FAN_LABELS
        } else {
            ASUS_6CH_FAN_LABELS
        }
    } else {
        GENERIC_7CH_FAN_LABELS
    };
    let n = fan_count.min(table.len());
    &table[..n]
}

/// Determine whether a Nuvoton `BankedIndexed` channel is a real BIOS-configured motherboard header
/// (so 0 RPM headers like `CPU_FAN`, `CHA_FAN3`, or `CPU_OPT` can be reported as idle headers
/// while unpopulated phantom channels such as `W_PUMP+` on mATX boards stay hidden).
pub fn is_nuvoton_header_configured(mode_reg: Option<u8>, label: &str, is_asus: bool) -> bool {
    if let Some(m) = mode_reg {
        let mode_bits = m & 0x70;
        if matches!(mode_bits, 0x10 | 0x20 | 0x40) {
            return true;
        }
    }
    if is_asus && matches!(label, "CPU_FAN" | "CPU_OPT" | "AIO_PUMP") {
        return true;
    }
    false
}

/// Number of base SmartFan IV curve points (`0x21..=0x24` temps, `0x27..=0x2A` PWMs).
const NUVOTON_SF4_BASE_POINTS: usize = 4;
/// Number of extended SmartFan IV curve points on modern 7-channel Nuvoton chips such as
/// NCT6799D / NCT6701D (`0x70..=0x75` temps, `0x76..=0x7B` PWMs, enabled by `0x38` bit 1).
const NUVOTON_SF4_EXT_POINTS: usize = 6;
/// Bit 1 of SmartFan IV bank register `0x38` enables the 6 extended points (`T5..T10`, `P5..P10`).
const NUVOTON_SF4_EXT_ENABLE_BIT: u8 = 0x02;

/// Pure read-only snapshot of one Nuvoton SmartFan IV channel bank's registers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RawSmartFanBank {
    pub channel_idx: usize,
    pub temp_src: u8,
    pub mode_reg: u8,
    pub cur_pwm: u8,
    /// Base SmartFan IV temperature points `T1..T4` (`0x21..=0x24`).
    pub temps: [u8; NUVOTON_SF4_BASE_POINTS],
    /// Base SmartFan IV PWM points `P1..P4` (`0x27..=0x2A`).
    pub pwms: [u8; NUVOTON_SF4_BASE_POINTS],
    /// Extended SmartFan IV control register (`0x38`; bit 1 = `0x02` enables `T5..T10`).
    pub ext_ctrl: u8,
    /// Extended SmartFan IV temperature points `T5..T10` (`0x70..=0x75`).
    pub ext_temps: [u8; NUVOTON_SF4_EXT_POINTS],
    /// Extended SmartFan IV PWM points `P5..P10` (`0x76..=0x7B`).
    pub ext_pwms: [u8; NUVOTON_SF4_EXT_POINTS],
    pub t_crit: u8,
    pub crit_en: u8,
    pub p_crit: u8,
    pub rpm: Option<u32>,
}

/// Decode one Nuvoton SmartFan IV bank register snapshot into a read-only [`BiosFanProfile`].
///
/// - Mode `0x40` (SmartFan IV): decodes the 4 base hardware `(T1..T4, P1..P4)` points plus
///   the 6 extended `(T5..T10, P5..P10)` points on modern Nuvoton chips (e.g. NCT6799D / NCT6701D)
///   when register `0x38` bit 1 (`0x02`) is set, then passes them through [`normalize_curve_points`]
///   (never appends sentinel `t_crit = 125°C / 127°C` since `normalize_curve_points` filters
///   `1..=120°C`).
/// - Mode `0x00` (Manual fixed duty): emits `MANUAL <duty>%` only when the channel is actively
///   spinning (`rpm > 0`) so unpopulated manual headers (e.g. unplugged `CPU_OPT` / phantom
///   `W_PUMP+`) do not clutter BIOS curves.
pub fn decode_nuvoton_smartfan_profile(
    label: &str,
    raw: RawSmartFanBank,
) -> Option<BiosFanProfile> {
    let mode_bits = raw.mode_reg & 0x70;
    let temp_source = decode_nuvoton_temp_source(raw.temp_src).to_string();
    let header_id = 100u8.saturating_add(raw.channel_idx as u8);

    match mode_bits {
        0x40 => {
            let mut raw_pts =
                Vec::with_capacity(NUVOTON_SF4_BASE_POINTS + NUVOTON_SF4_EXT_POINTS + 1);
            let mut max_t: u8 = 0;
            for i in 0..NUVOTON_SF4_BASE_POINTS {
                let t = raw.temps[i];
                if (1..=120).contains(&t) {
                    max_t = max_t.max(t);
                }
                raw_pts.push((t, decode_nuvoton_pwm_duty_pct(raw.pwms[i])));
            }
            // Modern Nuvoton chips (NCT6799D / NCT6701D) expose 6 extended SmartFan IV points at
            // 0x70..=0x75 (T5..T10) and 0x76..=0x7B (P5..P10) when register 0x38 bit 1 is set.
            // Reject floating 0xFF reads and stop at the first out-of-range or non-monotonic slot.
            let ext_enabled =
                raw.ext_ctrl != 0xFF && (raw.ext_ctrl & NUVOTON_SF4_EXT_ENABLE_BIT) != 0;
            if ext_enabled {
                let mut prev_t = max_t;
                for i in 0..NUVOTON_SF4_EXT_POINTS {
                    let t = raw.ext_temps[i];
                    if !(1..=120).contains(&t) || t < prev_t {
                        break;
                    }
                    prev_t = t;
                    max_t = max_t.max(t);
                    raw_pts.push((t, decode_nuvoton_pwm_duty_pct(raw.ext_pwms[i])));
                }
            }
            // Only consider a critical ramp point when explicitly enabled and strictly above
            // the highest curve point within 1..=120°C (never appends sentinel 125°C / 127°C).
            if raw.crit_en != 0
                && (1..=120).contains(&raw.t_crit)
                && raw.t_crit > max_t
                && raw.p_crit > 0
            {
                raw_pts.push((raw.t_crit, decode_nuvoton_pwm_duty_pct(raw.p_crit)));
            }
            let curve_points = normalize_curve_points(&raw_pts);
            if curve_points.is_empty() {
                return None;
            }
            Some(BiosFanProfile {
                header_id,
                name: label.to_string(),
                mode: "PWM".to_string(),
                profile: "SMARTFAN".to_string(),
                temp_source,
                low_limit_rpm: 0,
                curve_points,
            })
        }
        0x00 => {
            if !raw.rpm.is_some_and(|r| r > 0) {
                return None;
            }
            let cur_pct = decode_nuvoton_pwm_duty_pct(raw.cur_pwm);
            let curve_points = if cur_pct > 0 {
                vec![
                    FanCurvePoint {
                        temp_c: 20,
                        duty_pct: cur_pct,
                    },
                    FanCurvePoint {
                        temp_c: 100,
                        duty_pct: cur_pct,
                    },
                ]
            } else {
                Vec::new()
            };
            Some(BiosFanProfile {
                header_id,
                name: label.to_string(),
                mode: "PWM".to_string(),
                profile: format!("MANUAL {cur_pct}%"),
                temp_source,
                low_limit_rpm: 0,
                curve_points,
            })
        }
        _ => None,
    }
}

/// Pure read-only SMBIOS motherboard identity from Windows registry
/// (`HKLM\HARDWARE\DESCRIPTION\System\BIOS`). Zero drivers, zero subprocesses.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MotherboardIdentity {
    pub manufacturer: String,
    pub product: String,
}

fn read_bios_reg_string(value_name: PCWSTR) -> String {
    unsafe {
        let subkey = w!("HARDWARE\\DESCRIPTION\\System\\BIOS");
        let mut byte_len: u32 = 0;
        let err = RegGetValueW(
            HKEY_LOCAL_MACHINE,
            subkey,
            value_name,
            RRF_RT_REG_SZ,
            None,
            None,
            Some(&mut byte_len),
        );
        if err.is_err() || byte_len < 2 || byte_len > 4096 {
            return String::new();
        }
        let u16_len = (byte_len as usize).div_ceil(2);
        let mut buf = vec![0u16; u16_len];
        let mut actual_len = (buf.len() * 2) as u32;
        let err = RegGetValueW(
            HKEY_LOCAL_MACHINE,
            subkey,
            value_name,
            RRF_RT_REG_SZ,
            None,
            Some(buf.as_mut_ptr() as *mut std::ffi::c_void),
            Some(&mut actual_len),
        );
        if err.is_err() || actual_len < 2 {
            return String::new();
        }
        let count = ((actual_len as usize) / 2).min(buf.len());
        let trim_len = buf[..count].iter().position(|&c| c == 0).unwrap_or(count);
        String::from_utf16_lossy(&buf[..trim_len]).trim().to_string()
    }
}

/// Read SMBIOS `BaseBoardManufacturer` and `BaseBoardProduct` via read-only `RegGetValueW`.
pub fn read_motherboard_identity() -> MotherboardIdentity {
    MotherboardIdentity {
        manufacturer: read_bios_reg_string(w!("BaseBoardManufacturer")),
        product: read_bios_reg_string(w!("BaseBoardProduct")),
    }
}

// ---------------------------------------------------------------------------
// RAII Win32 Library, Driver Handle & Bus Mutex Wrappers
// ---------------------------------------------------------------------------

struct PawnIoApi {
    module: HMODULE,
    version: String,
    fn_open: PawnIoOpenFn,
    fn_load: PawnIoLoadFn,
    fn_execute: PawnIoExecuteFn,
    fn_close: PawnIoCloseFn,
}

unsafe impl Send for PawnIoApi {}

impl Drop for PawnIoApi {
    fn drop(&mut self) {
        if !self.module.is_invalid() {
            unsafe {
                let _ = FreeLibrary(self.module);
            }
            self.module = HMODULE::default();
        }
    }
}

impl PawnIoApi {
    fn load_from_system() -> Result<Self, PawnIoState> {
        let mut loaded_module: Option<HMODULE> = None;
        for path in dll_search_paths() {
            if !path.is_file() {
                continue;
            }
            let wide = to_wide_nul(&path);
            if let Ok(m) = unsafe { LoadLibraryW(PCWSTR(wide.as_ptr())) } {
                if !m.is_invalid() {
                    loaded_module = Some(m);
                    log::info!("Loaded PawnIOLib.dll from {}", path.display());
                    break;
                }
            }
        }

        let Some(module) = loaded_module else {
            return Err(PawnIoState::DriverNotInstalled);
        };

        let (fn_version, fn_open, fn_load, fn_execute, fn_close) = unsafe {
            let v: Option<PawnIoVersionFn> = resolve_sym(module, b"pawnio_version\0");
            let o: Option<PawnIoOpenFn> = resolve_sym(module, b"pawnio_open\0");
            let l: Option<PawnIoLoadFn> = resolve_sym(module, b"pawnio_load\0");
            let e: Option<PawnIoExecuteFn> = resolve_sym(module, b"pawnio_execute\0");
            let c: Option<PawnIoCloseFn> = resolve_sym(module, b"pawnio_close\0");
            match (v, o, l, e, c) {
                (Some(v), Some(o), Some(l), Some(e), Some(c)) => (v, o, l, e, c),
                _ => {
                    let _ = FreeLibrary(module);
                    return Err(PawnIoState::Error(
                        "PawnIOLib.dll is missing required exports".to_string(),
                    ));
                }
            }
        };

        let mut packed_ver = 0u32;
        let hr = unsafe { fn_version(&mut packed_ver) };
        let version = if hr >= 0 {
            format_pawnio_version(packed_ver)
        } else {
            "unknown".to_string()
        };

        Ok(Self {
            module,
            version,
            fn_open,
            fn_load,
            fn_execute,
            fn_close,
        })
    }

    fn open_handle(&self) -> Result<HANDLE, i32> {
        let mut handle = HANDLE::default();
        let hr = unsafe { (self.fn_open)(&mut handle) };
        if hr >= 0 && !handle.is_invalid() && !handle.0.is_null() {
            Ok(handle)
        } else {
            Err(hr)
        }
    }

    fn load_module(&self, handle: HANDLE, blob: &[u8]) -> Result<(), i32> {
        if blob.is_empty() || blob.len() > MAX_MODULE_BYTES {
            return Err(0x8007_0057u32 as i32); // E_INVALIDARG
        }
        let hr = unsafe { (self.fn_load)(handle, blob.as_ptr(), blob.len()) };
        if hr >= 0 { Ok(()) } else { Err(hr) }
    }

    fn execute(
        &self,
        handle: HANDLE,
        name_nul: &'static [u8],
        in_buf: &[u64],
        out_buf: &mut [u64],
    ) -> Result<usize, i32> {
        debug_assert!(name_nul.ends_with(&[0]));
        let mut returned: usize = 0;
        let in_ptr = if in_buf.is_empty() {
            std::ptr::null()
        } else {
            in_buf.as_ptr()
        };
        let out_ptr = if out_buf.is_empty() {
            std::ptr::null_mut()
        } else {
            out_buf.as_mut_ptr()
        };
        let hr = unsafe {
            (self.fn_execute)(
                handle,
                PCSTR(name_nul.as_ptr()),
                in_ptr,
                in_buf.len(),
                out_ptr,
                out_buf.len(),
                &mut returned,
            )
        };
        if hr >= 0 {
            Ok(returned.min(out_buf.len()))
        } else {
            Err(hr)
        }
    }

    fn close_handle(&self, handle: HANDLE) {
        if !handle.is_invalid() && !handle.0.is_null() {
            unsafe {
                let _ = (self.fn_close)(handle);
            }
        }
    }
}

struct OwnedBusMutex(Option<HANDLE>);

unsafe impl Send for OwnedBusMutex {}

impl Drop for OwnedBusMutex {
    fn drop(&mut self) {
        if let Some(h) = self.0.take() {
            if !h.is_invalid() {
                unsafe {
                    let _ = CloseHandle(h);
                }
            }
        }
    }
}

struct BusMutexGuard {
    handle: Option<HANDLE>,
}

impl Drop for BusMutexGuard {
    fn drop(&mut self) {
        if let Some(h) = self.handle.take() {
            unsafe {
                let _ = ReleaseMutex(h);
            }
        }
    }
}

impl OwnedBusMutex {
    fn open(name: PCWSTR) -> Self {
        let handle = unsafe {
            CreateMutexW(None, false, name)
                .or_else(|_| OpenMutexW(SYNCHRONIZATION_ACCESS_RIGHTS(SYNCHRONIZE_RIGHT), false, name))
                .ok()
                .filter(|h| !h.is_invalid())
        };
        Self(handle)
    }

    /// Acquire the named hardware bus mutex (e.g. `Global\Access_PCI` or
    /// `Global\Access_ISABUS.HTP.Method`). Returns `None` only when another process
    /// holds the mutex past `timeout_ms`; if no OS mutex handle is available, returns
    /// an unguarded token so single-reader polling still proceeds.
    fn lock(&self, timeout_ms: u32) -> Option<BusMutexGuard> {
        let Some(h) = self.0 else {
            return Some(BusMutexGuard { handle: None });
        };
        let wait = unsafe { WaitForSingleObject(h, timeout_ms) };
        if wait == WAIT_OBJECT_0 || wait == WAIT_ABANDONED {
            Some(BusMutexGuard { handle: Some(h) })
        } else {
            None
        }
    }
}

// ---------------------------------------------------------------------------
// Host CPU Vendor Detection & SuperIO Chip Models
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CpuVendor {
    Amd,
    Intel,
    Other,
}

fn detect_cpu_vendor() -> CpuVendor {
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    {
        #[cfg(target_arch = "x86_64")]
        let res = std::arch::x86_64::__cpuid(0);
        #[cfg(target_arch = "x86")]
        let res = std::arch::x86::__cpuid(0);

        if res.ebx == 0x6874_7541 && res.edx == 0x6974_6E65 && res.ecx == 0x444D_4163 {
            return CpuVendor::Amd;
        }
        if res.ebx == 0x756E_6547 && res.edx == 0x4965_6E69 && res.ecx == 0x6C65_746E {
            return CpuVendor::Intel;
        }
    }
    CpuVendor::Other
}

enum CpuModuleHandle {
    AmdSmn(HANDLE),
    IntelMsr {
        handle: HANDLE,
        cached_temp_target: Option<u64>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NuvotonAccessMode {
    BankedIndexed {
        fan_count: usize,
        is_modern_7ch: bool,
    },
    Esio {
        fan_count: usize,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct NuvotonChipSpec {
    mode: NuvotonAccessMode,
    is_nct6701d: bool,
    needs_io_unlock: bool,
}

fn identify_nuvoton_chip(chip_id: u8, revision: u8) -> Option<NuvotonChipSpec> {
    match chip_id {
        // NCT6779D
        0xC5 if (revision & 0xF0) == 0x60 => Some(NuvotonChipSpec {
            mode: NuvotonAccessMode::BankedIndexed {
                fan_count: 5,
                is_modern_7ch: false,
            },
            is_nct6701d: false,
            needs_io_unlock: false,
        }),
        // NCT6683D
        0xC7 if revision == 0x32 => Some(NuvotonChipSpec {
            mode: NuvotonAccessMode::Esio { fan_count: 8 },
            is_nct6701d: false,
            needs_io_unlock: false,
        }),
        // NCT6791D
        0xC8 if revision == 0x03 => Some(NuvotonChipSpec {
            mode: NuvotonAccessMode::BankedIndexed {
                fan_count: 6,
                is_modern_7ch: false,
            },
            is_nct6701d: false,
            needs_io_unlock: true,
        }),
        // NCT6792D / NCT6792DA
        0xC9 if matches!(revision, 0x11 | 0x13) => Some(NuvotonChipSpec {
            mode: NuvotonAccessMode::BankedIndexed {
                fan_count: 6,
                is_modern_7ch: false,
            },
            is_nct6701d: false,
            needs_io_unlock: true,
        }),
        // NCT6793D
        0xD1 if revision == 0x21 => Some(NuvotonChipSpec {
            mode: NuvotonAccessMode::BankedIndexed {
                fan_count: 6,
                is_modern_7ch: false,
            },
            is_nct6701d: false,
            needs_io_unlock: true,
        }),
        // NCT6795D
        0xD3 if revision == 0x52 => Some(NuvotonChipSpec {
            mode: NuvotonAccessMode::BankedIndexed {
                fan_count: 6,
                is_modern_7ch: false,
            },
            is_nct6701d: false,
            needs_io_unlock: true,
        }),
        // NCT6796D / NCT6796DR / NCT6797D / NCT6798D / NCT6686D
        0xD4 => match revision {
            0x23 => Some(NuvotonChipSpec {
                mode: NuvotonAccessMode::BankedIndexed {
                    fan_count: 6,
                    is_modern_7ch: false,
                },
                is_nct6701d: false,
                needs_io_unlock: true,
            }),
            0x2A | 0x2B | 0x51 => Some(NuvotonChipSpec {
                mode: NuvotonAccessMode::BankedIndexed {
                    fan_count: 7,
                    is_modern_7ch: true,
                },
                is_nct6701d: false,
                needs_io_unlock: true,
            }),
            0x40 | 0x41 => Some(NuvotonChipSpec {
                mode: NuvotonAccessMode::Esio { fan_count: 8 },
                is_nct6701d: false,
                needs_io_unlock: false,
            }),
            _ => None,
        },
        // NCT6687D / NCT6687DR
        0xD5 if revision == 0x92 => Some(NuvotonChipSpec {
            mode: NuvotonAccessMode::Esio { fan_count: 8 },
            is_nct6701d: false,
            needs_io_unlock: false,
        }),
        // NCT6799D / NCT6796DS / NCT6701D
        0xD8 => match revision {
            0x02 => Some(NuvotonChipSpec {
                mode: NuvotonAccessMode::BankedIndexed {
                    fan_count: 7,
                    is_modern_7ch: true,
                },
                is_nct6701d: false,
                needs_io_unlock: true,
            }),
            0x06 => Some(NuvotonChipSpec {
                mode: NuvotonAccessMode::BankedIndexed {
                    fan_count: 7,
                    is_modern_7ch: true,
                },
                is_nct6701d: true,
                needs_io_unlock: true,
            }),
            _ => None,
        },
        _ => None,
    }
}

struct NuvotonLpcSession {
    handle: HANDLE,
    base_addr: u16,
    mode: NuvotonAccessMode,
    fan_labels: &'static [&'static str],
    /// Bitmask of fan header indices that reported `> 0 RPM` at least once so stopped fans
    /// that drop to 0 RPM stay visible while unplugged motherboard headers stay hidden.
    seen_active_mask: u16,
    /// Bitmask of BankedIndexed channels that are real BIOS-configured headers (SmartFan IV /
    /// Cruise mode or primary ASUS headers like CPU_FAN / CPU_OPT / AIO_PUMP).
    bios_configured_mask: u16,
}

fn is_valid_superio_bar(addr: u16) -> bool {
    let base = addr & 0xFFF8;
    base >= 0x0100 && base <= 0xFFF0 && !(0x0CF8..=0x0CFF).contains(&base)
}

fn lpc_pio_inb(api: &PawnIoApi, handle: HANDLE, port: u16) -> Option<u8> {
    let mut out = [0u64; 1];
    let n = api
        .execute(handle, b"ioctl_pio_inb\0", &[port as u64], &mut out)
        .ok()?;
    (n == 1).then_some((out[0] & 0xFF) as u8)
}

fn lpc_pio_outb(api: &PawnIoApi, handle: HANDLE, port: u16, val: u8) -> bool {
    api.execute(
        handle,
        b"ioctl_pio_outb\0",
        &[port as u64, val as u64],
        &mut [],
    )
    .is_ok()
}

fn lpc_superio_inb(api: &PawnIoApi, handle: HANDLE, reg: u8) -> Option<u8> {
    let mut out = [0u64; 1];
    let n = api
        .execute(handle, b"ioctl_superio_inb\0", &[reg as u64], &mut out)
        .ok()?;
    (n == 1).then_some((out[0] & 0xFF) as u8)
}

fn lpc_superio_inw(api: &PawnIoApi, handle: HANDLE, reg: u8) -> Option<u16> {
    let mut out = [0u64; 1];
    let n = api
        .execute(handle, b"ioctl_superio_inw\0", &[reg as u64], &mut out)
        .ok()?;
    (n == 1).then_some((out[0] & 0xFFFF) as u16)
}

fn lpc_superio_outb(api: &PawnIoApi, handle: HANDLE, reg: u8, val: u8) -> bool {
    api.execute(
        handle,
        b"ioctl_superio_outb\0",
        &[reg as u64, val as u64],
        &mut [],
    )
    .is_ok()
}

fn read_nuvoton_banked(api: &PawnIoApi, handle: HANDLE, base: u16, reg_addr: u16) -> Option<u8> {
    let bank = (reg_addr >> 8) as u8;
    let reg = (reg_addr & 0xFF) as u8;
    let index_port = base + 5;
    let data_port = base + 6;
    if !lpc_pio_outb(api, handle, index_port, NUVOTON_BANK_SELECT_REG) {
        return None;
    }
    if !lpc_pio_outb(api, handle, data_port, bank) {
        return None;
    }
    if !lpc_pio_outb(api, handle, index_port, reg) {
        return None;
    }
    lpc_pio_inb(api, handle, data_port)
}

fn read_nuvoton_esio(api: &PawnIoApi, handle: HANDLE, base: u16, reg_addr: u16) -> Option<u8> {
    let page = (reg_addr >> 8) as u8;
    let index = (reg_addr & 0xFF) as u8;
    let bank_port = base + 4;
    let index_port = base + 5;
    let data_port = base + 6;

    // Wait briefly for eSIO page lock release (0xFF).
    for _ in 0..16 {
        if lpc_pio_inb(api, handle, bank_port) == Some(NUVOTON_ESIO_PAGE_RELEASED) {
            break;
        }
        thread::sleep(Duration::from_millis(1));
    }

    if !lpc_pio_outb(api, handle, bank_port, page) {
        return None;
    }
    let val = if lpc_pio_outb(api, handle, index_port, index) {
        lpc_pio_inb(api, handle, data_port)
    } else {
        None
    };
    let _ = lpc_pio_outb(api, handle, bank_port, NUVOTON_ESIO_PAGE_RELEASED);
    val
}

fn probe_nuvoton_superio(
    api: &PawnIoApi,
    lpc_blob: &[u8],
    isa_mutex: &OwnedBusMutex,
    board: &MotherboardIdentity,
) -> Result<Option<NuvotonLpcSession>, String> {
    let Some(_guard) = isa_mutex.lock(100) else {
        return Err("Timed out waiting for ISA bus mutex".to_string());
    };
    let handle = api
        .open_handle()
        .map_err(|hr| format!("pawnio_open failed for LpcIO (0x{:08X})", hr as u32))?;
    if let Err(hr) = api.load_module(handle, lpc_blob) {
        api.close_handle(handle);
        return Err(format!("Failed to load {MODULE_LPC_IO} (0x{:08X})", hr as u32));
    }

    for (slot, reg_port) in [(0u64, 0x2Eu16), (1u64, 0x4Eu16)] {
        if api
            .execute(handle, b"ioctl_select_slot\0", &[slot], &mut [])
            .is_err()
        {
            continue;
        }

        // Enter Winbond/Nuvoton extended function configuration mode (0x87 twice).
        if !lpc_pio_outb(api, handle, reg_port, 0x87) || !lpc_pio_outb(api, handle, reg_port, 0x87) {
            continue;
        }

        let chip_id = lpc_superio_inb(api, handle, SUPERIO_CHIP_ID_REG).unwrap_or(0xFF);
        let revision = lpc_superio_inb(api, handle, SUPERIO_CHIP_REV_REG).unwrap_or(0xFF);

        let Some(spec) = identify_nuvoton_chip(chip_id, revision) else {
            if chip_id != 0x00 && chip_id != 0xFF {
                let _ = lpc_pio_outb(api, handle, reg_port, 0xAA);
            }
            continue;
        };

        // Enumerate SuperIO BARs inside LpcIO.bin so HWM I/O ports become whitelisted.
        let bars_ok = api
            .execute(handle, b"ioctl_find_bars\0", &[], &mut [])
            .is_ok();
        if !bars_ok {
            let _ = lpc_pio_outb(api, handle, reg_port, 0xAA);
            continue;
        }

        let _ = lpc_superio_outb(api, handle, SUPERIO_LDN_SELECT_REG, NUVOTON_HWM_LDN);

        if spec.is_nct6701d {
            if lpc_superio_inb(api, handle, SUPERIO_ACTIVATION_REG) == Some(0x00) {
                let _ = lpc_superio_outb(api, handle, SUPERIO_ACTIVATION_REG, 0x01);
            }
        }

        let mut addr = lpc_superio_inw(api, handle, SUPERIO_BASE_ADDR_REG).unwrap_or(0);
        thread::sleep(Duration::from_millis(1));
        let mut verify = lpc_superio_inw(api, handle, SUPERIO_BASE_ADDR_REG).unwrap_or(0xFFFF);

        if spec.is_nct6701d && addr == verify && !is_valid_superio_bar(addr) {
            addr = lpc_superio_inw(api, handle, SUPERIO_ALT_BASE_ADDR_REG).unwrap_or(0);
            thread::sleep(Duration::from_millis(1));
            verify = lpc_superio_inw(api, handle, SUPERIO_ALT_BASE_ADDR_REG).unwrap_or(0xFFFF);
        }

        if addr == verify && spec.needs_io_unlock {
            if let Some(opts) = lpc_superio_inb(api, handle, SUPERIO_IO_SPACE_LOCK_REG) {
                if (opts & SUPERIO_IO_SPACE_LOCK_BIT) != 0 {
                    let _ = lpc_superio_outb(
                        api,
                        handle,
                        SUPERIO_IO_SPACE_LOCK_REG,
                        opts & !SUPERIO_IO_SPACE_LOCK_BIT,
                    );
                }
            }
        }

        // Always exit configuration mode before returning.
        let _ = lpc_pio_outb(api, handle, reg_port, 0xAA);

        if addr != verify || !is_valid_superio_bar(addr) {
            continue;
        }
        let base_addr = addr & 0xFFF8;

        // Verify Nuvoton Vendor ID (0x5CA3) on banked NCT67xx chips.
        if matches!(spec.mode, NuvotonAccessMode::BankedIndexed { .. }) {
            let hi = read_nuvoton_banked(api, handle, base_addr, 0x8000 | NUVOTON_VENDOR_ID_REG as u16)
                .unwrap_or(0);
            let lo = read_nuvoton_banked(api, handle, base_addr, NUVOTON_VENDOR_ID_REG as u16)
                .unwrap_or(0);
            let vendor = ((hi as u16) << 8) | (lo as u16);
            if vendor != NUVOTON_VENDOR_ID {
                continue;
            }
        }

        let is_asus = is_asus_board(&board.manufacturer);
        let (fan_labels, bios_configured_mask) = match spec.mode {
            NuvotonAccessMode::BankedIndexed { fan_count, .. } => {
                let labels = nuvoton_fan_labels(&board.manufacturer, &board.product, fan_count);
                let count = labels.len().min(NCT679X_SMARTFAN_BANKS.len());
                let mut configured_mask = 0u16;
                for idx in 0..count {
                    let bank = NCT679X_SMARTFAN_BANKS[idx] as u16;
                    let mode_reg =
                        read_nuvoton_banked(api, handle, base_addr, (bank << 8) | 0x02);
                    if is_nuvoton_header_configured(mode_reg, labels[idx], is_asus) {
                        configured_mask |= 1u16 << idx;
                    }
                }
                (labels, configured_mask)
            }
            NuvotonAccessMode::Esio { fan_count } => {
                let n = fan_count.min(NCT668X_FAN_LABELS.len());
                (&NCT668X_FAN_LABELS[..n], 0u16)
            }
        };

        log::info!(
            "PawnIO SuperIO detected Nuvoton chip 0x{:02X}{:02X} at base 0x{:04X} (board: {} {}, configured_mask=0x{:02X})",
            chip_id,
            revision,
            base_addr,
            board.manufacturer,
            board.product,
            bios_configured_mask
        );
        return Ok(Some(NuvotonLpcSession {
            handle,
            base_addr,
            mode: spec.mode,
            fan_labels,
            seen_active_mask: 0,
            bios_configured_mask,
        }));
    }

    api.close_handle(handle);
    Ok(None)
}

// ---------------------------------------------------------------------------
// Active Runtime Container (Dropped Immediately When Disabled)
// ---------------------------------------------------------------------------

struct PawnIoRuntime {
    api: PawnIoApi,
    cpu_mod: Option<CpuModuleHandle>,
    lpc_mod: Option<NuvotonLpcSession>,
    pci_mutex: OwnedBusMutex,
    isa_mutex: OwnedBusMutex,
}

impl Drop for PawnIoRuntime {
    fn drop(&mut self) {
        if let Some(cpu) = self.cpu_mod.take() {
            match cpu {
                CpuModuleHandle::AmdSmn(h) => self.api.close_handle(h),
                CpuModuleHandle::IntelMsr { handle, .. } => self.api.close_handle(handle),
            }
        }
        if let Some(lpc) = self.lpc_mod.take() {
            self.api.close_handle(lpc.handle);
        }
        // `self.api` drops last, calling `FreeLibrary(module)`.
    }
}

impl PawnIoRuntime {
    fn open() -> Result<Self, PawnIoState> {
        let api = PawnIoApi::load_from_system()?;

        // Probe driver availability with a lightweight open/close check before searching modules.
        match api.open_handle() {
            Ok(probe_handle) => api.close_handle(probe_handle),
            Err(hr) => {
                let code = hr as u32;
                return Err(match code {
                    HRESULT_ERROR_FILE_NOT_FOUND
                    | HRESULT_ERROR_PATH_NOT_FOUND
                    | HRESULT_ERROR_SERVICE_NOT_ACTIVE => PawnIoState::DriverNotInstalled,
                    HRESULT_ERROR_ACCESS_DENIED => PawnIoState::Error(
                        "Access denied opening PawnIO (Administrator privileges may be required)"
                            .to_string(),
                    ),
                    _ => PawnIoState::Error(format!("pawnio_open failed (0x{code:08X})")),
                });
            }
        }

        let pci_mutex = OwnedBusMutex::open(w!("Global\\Access_PCI"));
        let isa_mutex = OwnedBusMutex::open(w!("Global\\Access_ISABUS.HTP.Method"));

        let vendor = detect_cpu_vendor();
        let amd_path = find_module_path(MODULE_AMD_FAMILY17);
        let intel_path = find_module_path(MODULE_INTEL_MSR);
        let lpc_path = find_module_path(MODULE_LPC_IO);

        if amd_path.is_none() && intel_path.is_none() && lpc_path.is_none() {
            return Err(PawnIoState::ModulesMissing);
        }

        let mut last_load_err: Option<String> = None;

        let cpu_mod = match vendor {
            CpuVendor::Amd => amd_path.as_ref().and_then(|p| match read_module_blob(p) {
                Ok(blob) => match api.open_handle() {
                    Ok(handle) => match api.load_module(handle, &blob) {
                        Ok(()) => Some(CpuModuleHandle::AmdSmn(handle)),
                        Err(hr) => {
                            api.close_handle(handle);
                            last_load_err = Some(format!(
                                "Failed to load {MODULE_AMD_FAMILY17} (0x{:08X})",
                                hr as u32
                            ));
                            None
                        }
                    },
                    Err(hr) => {
                        last_load_err = Some(format!("pawnio_open failed (0x{:08X})", hr as u32));
                        None
                    }
                },
                Err(err) => {
                    last_load_err = Some(err);
                    None
                }
            }),
            CpuVendor::Intel => intel_path.as_ref().and_then(|p| match read_module_blob(p) {
                Ok(blob) => match api.open_handle() {
                    Ok(handle) => match api.load_module(handle, &blob) {
                        Ok(()) => {
                            let mut out = [0u64; 1];
                            let cached_temp_target = api
                                .execute(
                                    handle,
                                    b"ioctl_read_msr\0",
                                    &[INTEL_MSR_TEMPERATURE_TARGET],
                                    &mut out,
                                )
                                .ok()
                                .filter(|&n| n == 1)
                                .map(|_| out[0]);
                            Some(CpuModuleHandle::IntelMsr {
                                handle,
                                cached_temp_target,
                            })
                        }
                        Err(hr) => {
                            api.close_handle(handle);
                            last_load_err = Some(format!(
                                "Failed to load {MODULE_INTEL_MSR} (0x{:08X})",
                                hr as u32
                            ));
                            None
                        }
                    },
                    Err(hr) => {
                        last_load_err = Some(format!("pawnio_open failed (0x{:08X})", hr as u32));
                        None
                    }
                },
                Err(err) => {
                    last_load_err = Some(err);
                    None
                }
            }),
            CpuVendor::Other => None,
        };

        let board = read_motherboard_identity();
        let lpc_mod = lpc_path.as_ref().and_then(|p| match read_module_blob(p) {
            Ok(blob) => match probe_nuvoton_superio(&api, &blob, &isa_mutex, &board) {
                Ok(Some(sess)) => Some(sess),
                Ok(None) => {
                    if last_load_err.is_none() {
                        last_load_err = Some(
                            "No supported Nuvoton SuperIO sensor chip found on LPC ports 0x2E/0x4E"
                                .to_string(),
                        );
                    }
                    None
                }
                Err(err) => {
                    last_load_err = Some(err);
                    None
                }
            },
            Err(err) => {
                last_load_err = Some(err);
                None
            }
        });

        let expected_cpu_mod_present = match vendor {
            CpuVendor::Amd => amd_path.is_some(),
            CpuVendor::Intel => intel_path.is_some(),
            CpuVendor::Other => false,
        };
        if cpu_mod.is_none() && lpc_mod.is_none() {
            if !expected_cpu_mod_present && lpc_path.is_none() {
                return Err(PawnIoState::ModulesMissing);
            }
            return Err(match last_load_err {
                Some(err) => PawnIoState::Error(err),
                None => PawnIoState::ModulesMissing,
            });
        }

        Ok(Self {
            api,
            cpu_mod,
            lpc_mod,
            pci_mutex,
            isa_mutex,
        })
    }

    fn read_cpu_temp(&self) -> Option<f32> {
        match self.cpu_mod.as_ref()? {
            CpuModuleHandle::AmdSmn(handle) => {
                let _guard = self.pci_mutex.lock(25)?;
                let mut out = [0u64; 1];
                let n = self
                    .api
                    .execute(
                        *handle,
                        b"ioctl_read_smn\0",
                        &[AMD_SMN_THM_TCON_CUR_TMP],
                        &mut out,
                    )
                    .ok()?;
                if n != 1 {
                    return None;
                }
                decode_amd_smn_temp_c(out[0] as u32)
            }
            CpuModuleHandle::IntelMsr {
                handle,
                cached_temp_target,
            } => {
                let mut out = [0u64; 1];
                // Prefer package thermal status (0x1B1), fall back to core thermal status (0x19C).
                for msr in [INTEL_MSR_PACKAGE_THERM_STATUS, INTEL_MSR_THERM_STATUS] {
                    if let Ok(1) = self
                        .api
                        .execute(*handle, b"ioctl_read_msr\0", &[msr], &mut out)
                    {
                        if let Some(temp) = decode_intel_msr_temp_c(out[0], *cached_temp_target) {
                            return Some(temp);
                        }
                    }
                }
                None
            }
        }
    }

    fn read_fans(&mut self) -> (Vec<MotherboardFanTelemetry>, Vec<String>) {
        let Some(lpc) = self.lpc_mod.as_mut() else {
            return (Vec::new(), Vec::new());
        };
        let Some(_guard) = self.isa_mutex.lock(50) else {
            return (Vec::new(), Vec::new());
        };

        let mut fans = Vec::new();
        let mut idle_headers = Vec::new();
        match lpc.mode {
            NuvotonAccessMode::BankedIndexed {
                fan_count,
                is_modern_7ch,
            } => {
                let count = fan_count
                    .min(NCT679X_FAN_COUNT_REGS.len())
                    .min(lpc.fan_labels.len());
                let pwm_regs = if is_modern_7ch {
                    NCT679X_PWM_OUT_REGS
                } else {
                    NCT679X_LEGACY_PWM_OUT_REGS
                };
                for idx in 0..count {
                    let reg = NCT679X_FAN_COUNT_REGS[idx];
                    let Some(high) = read_nuvoton_banked(&self.api, lpc.handle, lpc.base_addr, reg)
                    else {
                        continue;
                    };
                    let Some(low) =
                        read_nuvoton_banked(&self.api, lpc.handle, lpc.base_addr, reg + 1)
                    else {
                        continue;
                    };
                    let Some(rpm) = decode_nuvoton_13bit_fan_rpm(high, low) else {
                        continue;
                    };
                    let bit = 1u16 << idx;
                    if rpm > 0 || (lpc.seen_active_mask & bit) != 0 {
                        if rpm > 0 {
                            lpc.seen_active_mask |= bit;
                        }
                        let duty_pct = pwm_regs
                            .get(idx)
                            .and_then(|&pwm_reg| {
                                read_nuvoton_banked(&self.api, lpc.handle, lpc.base_addr, pwm_reg)
                            })
                            .map(decode_nuvoton_pwm_duty_pct);
                        fans.push(MotherboardFanTelemetry {
                            name: lpc.fan_labels[idx].to_string(),
                            rpm,
                            duty_pct,
                        });
                    } else if (lpc.bios_configured_mask & bit) != 0 {
                        idle_headers.push(lpc.fan_labels[idx].to_string());
                    }
                }
            }
            NuvotonAccessMode::Esio { fan_count } => {
                let count = fan_count
                    .min(NCT668X_FAN_RPM_REGS.len())
                    .min(lpc.fan_labels.len());
                for idx in 0..count {
                    let reg = NCT668X_FAN_RPM_REGS[idx];
                    let Some(high) = read_nuvoton_esio(&self.api, lpc.handle, lpc.base_addr, reg)
                    else {
                        continue;
                    };
                    let Some(low) =
                        read_nuvoton_esio(&self.api, lpc.handle, lpc.base_addr, reg + 1)
                    else {
                        continue;
                    };
                    let Some(rpm) = decode_nuvoton_esio_fan_rpm(high, low) else {
                        continue;
                    };
                    if rpm > 0 {
                        lpc.seen_active_mask |= 1u16 << idx;
                        fans.push(MotherboardFanTelemetry {
                            name: lpc.fan_labels[idx].to_string(),
                            rpm,
                            duty_pct: None,
                        });
                    } else if (lpc.seen_active_mask & (1u16 << idx)) != 0 {
                        fans.push(MotherboardFanTelemetry {
                            name: lpc.fan_labels[idx].to_string(),
                            rpm: 0,
                            duty_pct: None,
                        });
                    }
                }
            }
        }

        // Keep actively spinning fans ahead of 0 RPM headers, with AIO_PUMP / CPU_FAN first.
        fans.sort_by_key(|f| (f.rpm == 0, fan_header_sort_key(&f.name)));
        idle_headers.sort_by_key(|name| fan_header_sort_key(name));
        (fans, idle_headers)
    }

    /// Strictly read-only SmartFan IV hardware BIOS curve reader for Nuvoton `BankedIndexed`
    /// chips. Only selects register banks (`0x4E`) and reads registers — never writes any fan
    /// control register.
    fn read_superio_fan_profiles(&self) -> Vec<BiosFanProfile> {
        let Some(lpc) = self.lpc_mod.as_ref() else {
            return Vec::new();
        };
        let NuvotonAccessMode::BankedIndexed {
            fan_count,
            is_modern_7ch,
        } = lpc.mode
        else {
            return Vec::new();
        };
        let Some(_guard) = self.isa_mutex.lock(100) else {
            return Vec::new();
        };

        let count = fan_count
            .min(NCT679X_SMARTFAN_BANKS.len())
            .min(NCT679X_FAN_COUNT_REGS.len())
            .min(lpc.fan_labels.len());
        let mut profiles = Vec::new();

        for idx in 0..count {
            let bk = (NCT679X_SMARTFAN_BANKS[idx] as u16) << 8;
            let Some(temp_src) =
                read_nuvoton_banked(&self.api, lpc.handle, lpc.base_addr, bk | 0x00)
            else {
                continue;
            };
            let Some(mode_reg) =
                read_nuvoton_banked(&self.api, lpc.handle, lpc.base_addr, bk | 0x02)
            else {
                continue;
            };
            let Some(cur_pwm) =
                read_nuvoton_banked(&self.api, lpc.handle, lpc.base_addr, bk | 0x09)
            else {
                continue;
            };

            let mut temps = [0u8; NUVOTON_SF4_BASE_POINTS];
            let mut pwms = [0u8; NUVOTON_SF4_BASE_POINTS];
            let mut ok = true;
            for pt in 0..NUVOTON_SF4_BASE_POINTS {
                let Some(t) = read_nuvoton_banked(
                    &self.api,
                    lpc.handle,
                    lpc.base_addr,
                    bk | (0x21 + pt as u16),
                ) else {
                    ok = false;
                    break;
                };
                let Some(p) = read_nuvoton_banked(
                    &self.api,
                    lpc.handle,
                    lpc.base_addr,
                    bk | (0x27 + pt as u16),
                ) else {
                    ok = false;
                    break;
                };
                temps[pt] = t;
                pwms[pt] = p;
            }
            if !ok {
                continue;
            }

            let t_crit =
                read_nuvoton_banked(&self.api, lpc.handle, lpc.base_addr, bk | 0x35).unwrap_or(0);
            let crit_en =
                read_nuvoton_banked(&self.api, lpc.handle, lpc.base_addr, bk | 0x36).unwrap_or(0);
            let p_crit =
                read_nuvoton_banked(&self.api, lpc.handle, lpc.base_addr, bk | 0x37).unwrap_or(0);

            let mut ext_ctrl = 0u8;
            let mut ext_temps = [0u8; NUVOTON_SF4_EXT_POINTS];
            let mut ext_pwms = [0u8; NUVOTON_SF4_EXT_POINTS];
            if is_modern_7ch && (mode_reg & 0x70) == 0x40 {
                ext_ctrl = read_nuvoton_banked(&self.api, lpc.handle, lpc.base_addr, bk | 0x38)
                    .unwrap_or(0);
                if ext_ctrl != 0xFF && (ext_ctrl & NUVOTON_SF4_EXT_ENABLE_BIT) != 0 {
                    for pt in 0..NUVOTON_SF4_EXT_POINTS {
                        let Some(t) = read_nuvoton_banked(
                            &self.api,
                            lpc.handle,
                            lpc.base_addr,
                            bk | (0x70 + pt as u16),
                        ) else {
                            break;
                        };
                        let Some(p) = read_nuvoton_banked(
                            &self.api,
                            lpc.handle,
                            lpc.base_addr,
                            bk | (0x76 + pt as u16),
                        ) else {
                            break;
                        };
                        ext_temps[pt] = t;
                        ext_pwms[pt] = p;
                    }
                }
            }

            let rpm = if (lpc.seen_active_mask & (1u16 << idx)) != 0 {
                Some(1)
            } else {
                let reg = NCT679X_FAN_COUNT_REGS[idx];
                match (
                    read_nuvoton_banked(&self.api, lpc.handle, lpc.base_addr, reg),
                    read_nuvoton_banked(&self.api, lpc.handle, lpc.base_addr, reg + 1),
                ) {
                    (Some(hi), Some(lo)) => decode_nuvoton_13bit_fan_rpm(hi, lo),
                    _ => None,
                }
            };

            let raw = RawSmartFanBank {
                channel_idx: idx,
                temp_src,
                mode_reg,
                cur_pwm,
                temps,
                pwms,
                ext_ctrl,
                ext_temps,
                ext_pwms,
                t_crit,
                crit_en,
                p_crit,
                rpm,
            };
            if let Some(profile) = decode_nuvoton_smartfan_profile(lpc.fan_labels[idx], raw) {
                profiles.push(profile);
            }
        }

        profiles
    }

    fn poll(&mut self) -> Option<MotherboardSensorsSnapshot> {
        let cpu_temp_c = self.read_cpu_temp();
        let (fans, idle_headers) = self.read_fans();
        if fans.is_empty() && idle_headers.is_empty() && cpu_temp_c.is_none() {
            return None;
        }
        Some(MotherboardSensorsSnapshot {
            fans,
            idle_headers,
            cpu_temp_c,
            source: Some("PawnIO".to_string()),
        })
    }
}

// ---------------------------------------------------------------------------
// Public Stateful Reader (Owned Exclusively by the Telemetry Worker Thread)
// ---------------------------------------------------------------------------

/// Lazy, opt-in PawnIO hardware telemetry reader.
///
/// Strictly inert when disabled: never loads `PawnIOLib.dll` and never touches the
/// PawnIO driver device. Immediately releases all driver handles and unloads the DLL
/// when `set_enabled(false)` is called.
pub struct PawnIoReader {
    enabled: bool,
    state: PawnIoState,
    runtime: Option<PawnIoRuntime>,
    last_probe: Option<Instant>,
}

impl Default for PawnIoReader {
    fn default() -> Self {
        Self::disabled()
    }
}

impl PawnIoReader {
    /// Construct a disabled reader (zero DLL loading, zero driver contact).
    pub fn disabled() -> Self {
        Self {
            enabled: false,
            state: PawnIoState::Disabled,
            runtime: None,
            last_probe: None,
        }
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub fn state(&self) -> &PawnIoState {
        &self.state
    }

    /// Enable or disable PawnIO telemetry.
    ///
    /// Turning OFF immediately closes all PawnIO handles and calls `FreeLibrary`.
    /// Turning ON resets the probe throttle so the next `poll()` probes immediately.
    pub fn set_enabled(&mut self, enabled: bool) {
        if self.enabled == enabled {
            return;
        }
        self.enabled = enabled;
        if !enabled {
            self.runtime = None;
            self.last_probe = None;
            self.state = PawnIoState::Disabled;
        } else {
            self.last_probe = None;
        }
    }

    /// Clear the missing-driver/module reprobe cooldown (and re-open the runtime on the
    /// next poll if already enabled) so newly installed driver or `.bin` modules connect
    /// immediately without waiting for `PAWNIO_REPROBE_INTERVAL`.
    pub fn force_reprobe(&mut self) {
        self.last_probe = None;
        if self.enabled {
            self.runtime = None;
        }
    }

    /// Poll CPU temperature and Nuvoton SuperIO fan RPMs via PawnIO when enabled.
    ///
    /// Returns `None` immediately without loading any DLL when disabled.
    pub fn poll(&mut self, force_probe: bool) -> Option<MotherboardSensorsSnapshot> {
        if !self.enabled {
            return None;
        }

        if self.runtime.is_none() {
            let due = force_probe
                || self
                    .last_probe
                    .map(|t| t.elapsed() >= PAWNIO_REPROBE_INTERVAL)
                    .unwrap_or(true);
            if !due {
                return None;
            }
            self.last_probe = Some(Instant::now());
            match PawnIoRuntime::open() {
                Ok(rt) => {
                    let version = rt.api.version.clone();
                    self.state = PawnIoState::Connected { version };
                    self.runtime = Some(rt);
                }
                Err(err_state) => {
                    self.state = err_state;
                    return None;
                }
            }
        }

        self.runtime.as_mut().and_then(PawnIoRuntime::poll)
    }

    /// Read hardware SmartFan IV BIOS fan curves from the open Nuvoton SuperIO session.
    ///
    /// Strictly read-only. Returns an empty `Vec` immediately when disabled or when no
    /// Nuvoton SuperIO session is active.
    pub fn read_bios_curves(&self) -> Vec<BiosFanProfile> {
        if !self.enabled {
            return Vec::new();
        }
        self.runtime
            .as_ref()
            .map(PawnIoRuntime::read_superio_fan_profiles)
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_reader_never_loads_dll_or_contacts_driver() {
        let mut reader = PawnIoReader::disabled();
        assert!(!reader.is_enabled());
        assert_eq!(reader.state(), &PawnIoState::Disabled);
        assert!(reader.runtime.is_none());

        // Forced and non-forced polls must return None and remain completely inert.
        assert!(reader.poll(true).is_none());
        assert!(reader.poll(false).is_none());
        assert!(reader.read_bios_curves().is_empty());
        assert_eq!(reader.state(), &PawnIoState::Disabled);
        assert!(reader.runtime.is_none());

        // Disabling an already-disabled reader is a clean no-op.
        reader.set_enabled(false);
        assert_eq!(reader.state(), &PawnIoState::Disabled);

        // force_reprobe clears any cooldown timestamp while keeping a disabled reader inert.
        reader.last_probe = Some(Instant::now());
        reader.force_reprobe();
        assert!(reader.last_probe.is_none());
        assert_eq!(reader.state(), &PawnIoState::Disabled);
        assert!(reader.runtime.is_none());
    }

    #[test]
    fn amd_smn_temp_decodes_with_and_without_49c_offset_bit() {
        // Without offset bit: 520 ticks * 0.125 = 65.0°C
        let raw_no_offset = 520u32 << 21;
        let temp_no_offset = decode_amd_smn_temp_c(raw_no_offset).expect("valid Zen temp");
        assert!((temp_no_offset - 65.0).abs() < 0.001);

        // With bit 19 (RANGE_SEL = 0x0008_0000): 820 ticks * 0.125 - 49.0 = 102.5 - 49.0 = 53.5°C
        let raw_range_sel = (820u32 << 21) | AMD_TEMP_RANGE_SEL_MASK;
        let temp_range_sel = decode_amd_smn_temp_c(raw_range_sel).expect("valid offset temp");
        assert!((temp_range_sel - 53.5).abs() < 0.001);

        // With TJ_SEL[17:16] = 0b11 (0x0003_0000): 900 ticks * 0.125 - 49.0 = 112.5 - 49.0 = 63.5°C
        let raw_tj_sel = (900u32 << 21) | AMD_TEMP_TJ_SEL_MASK;
        let temp_tj_sel = decode_amd_smn_temp_c(raw_tj_sel).expect("valid TJ_SEL temp");
        assert!((temp_tj_sel - 63.5).abs() < 0.001);

        // Invalid / zero / sentinel / out-of-range values return None.
        assert_eq!(decode_amd_smn_temp_c(0), None);
        assert_eq!(decode_amd_smn_temp_c(u32::MAX), None);
        assert_eq!(decode_amd_smn_temp_c((100u32 << 21) | AMD_TEMP_RANGE_SEL_MASK), None);
    }

    #[test]
    fn intel_msr_temp_decodes_valid_and_invalid_readings() {
        // TjMax = 100°C in MSR 0x1A2 bits [23:16], DeltaT = 38°C in bits [22:16], valid bit 31 set
        let msr_target = 100u64 << 16;
        let msr_therm = 0x8000_0000u64 | (38u64 << 16);
        assert_eq!(
            decode_intel_msr_temp_c(msr_therm, Some(msr_target)),
            Some(62.0)
        );

        // TjMax = 95°C, DeltaT = 20°C -> 75.0°C
        let msr_target_95 = 95u64 << 16;
        let msr_therm_20 = 0x8000_0000u64 | (20u64 << 16);
        assert_eq!(
            decode_intel_msr_temp_c(msr_therm_20, Some(msr_target_95)),
            Some(75.0)
        );

        // Missing MSR_TEMPERATURE_TARGET falls back cleanly to TjMax = 100°C
        assert_eq!(decode_intel_msr_temp_c(msr_therm, None), Some(62.0));

        // Reading-valid bit 31 cleared -> None
        assert_eq!(decode_intel_msr_temp_c(38u64 << 16, Some(msr_target)), None);

        // Out-of-bounds delta (>= TjMax) -> None
        let invalid_delta = 0x8000_0000u64 | (105u64 << 16);
        assert_eq!(decode_intel_msr_temp_c(invalid_delta, Some(msr_target)), None);
    }

    #[test]
    fn nuvoton_13bit_and_esio_fan_rpm_decoders_are_accurate() {
        // 13-bit counter = 1000 -> 1_350_000 / 1000 = 1350 RPM
        // 1000 = (31 << 5) | 8 => high = 31, low = 8
        assert_eq!(decode_nuvoton_13bit_fan_rpm(31, 8), Some(1350));

        // 13-bit counter = 0x1FFF (stopped / idle) -> 0 RPM
        assert_eq!(decode_nuvoton_13bit_fan_rpm(0xFF, 0x1F), Some(0));

        // 13-bit counter < 0x15 (glitched / below min transfer count) -> None
        assert_eq!(decode_nuvoton_13bit_fan_rpm(0x00, 0x10), None);

        // eSIO 16-bit big-endian RPM: 0x04B0 = 1200 RPM
        assert_eq!(decode_nuvoton_esio_fan_rpm(0x04, 0xB0), Some(1200));
        assert_eq!(decode_nuvoton_esio_fan_rpm(0x00, 0x00), Some(0));
        // Sentinel 0xFFFF or insane >15000 RPM -> None
        assert_eq!(decode_nuvoton_esio_fan_rpm(0xFF, 0xFF), None);
        assert_eq!(decode_nuvoton_esio_fan_rpm(0x50, 0x00), None);
    }

    #[test]
    fn nuvoton_chip_identification_and_version_format() {
        assert_eq!(format_pawnio_version((2 << 16) | (1 << 8) | 3), "2.1.3");
        assert!(identify_nuvoton_chip(0xC8, 0x03).is_some()); // NCT6791D
        assert!(identify_nuvoton_chip(0xD4, 0x2B).is_some()); // NCT6798D
        assert!(identify_nuvoton_chip(0xD8, 0x02).is_some()); // NCT6799D
        assert!(identify_nuvoton_chip(0xD8, 0x06).is_some()); // NCT6701D
        assert!(identify_nuvoton_chip(0xD5, 0x92).is_some()); // NCT6687D
        assert_eq!(
            identify_nuvoton_chip(0xD8, 0x06).map(|s| s.mode),
            Some(NuvotonAccessMode::BankedIndexed {
                fan_count: 7,
                is_modern_7ch: true,
            })
        );
        assert_eq!(
            identify_nuvoton_chip(0xC8, 0x03).map(|s| s.mode),
            Some(NuvotonAccessMode::BankedIndexed {
                fan_count: 6,
                is_modern_7ch: false,
            })
        );
        assert!(identify_nuvoton_chip(0xFF, 0xFF).is_none());
        assert!(!dll_search_paths().is_empty());
        assert!(!module_search_dirs().is_empty());
    }

    #[test]
    fn nuvoton_fan_labels_selects_asus_variants_and_generic_fallback() {
        // ASUS TUF GAMING B850M-PLUS WIFI7 (7-channel NCT6701D)
        assert_eq!(
            nuvoton_fan_labels("ASUSTeK COMPUTER INC.", "TUF GAMING B850M-PLUS WIFI7", 7),
            &[
                "CHA_FAN1", "CPU_FAN", "CHA_FAN2", "CHA_FAN3", "CPU_OPT", "W_PUMP+", "AIO_PUMP",
            ]
        );

        // ASUS TUF GAMING B850M-PLUS II (swapped AIO_PUMP / W_PUMP+ per LHM PR #2115)
        assert_eq!(
            nuvoton_fan_labels("ASUSTeK COMPUTER INC.", "TUF GAMING B850M-PLUS II", 7),
            &[
                "CHA_FAN1", "CPU_FAN", "CHA_FAN2", "CHA_FAN3", "CPU_OPT", "AIO_PUMP", "W_PUMP+",
            ]
        );

        // 5- and 6-channel ASUS boards
        assert_eq!(
            nuvoton_fan_labels("asus", "PRIME B550M-A", 6),
            &["CHA_FAN1", "CPU_FAN", "CHA_FAN2", "CHA_FAN3", "CPU_OPT", "AIO_PUMP"]
        );
        assert_eq!(
            nuvoton_fan_labels("ASUS", "Z97-A", 5),
            &["CHA_FAN1", "CPU_FAN", "CHA_FAN2", "CHA_FAN3", "CPU_OPT"]
        );

        // Non-ASUS boards get clean generic labels
        assert_eq!(
            nuvoton_fan_labels("Micro-Star International Co., Ltd.", "MAG B850 TOMAHAWK", 7),
            &["FAN_1", "FAN_2", "FAN_3", "FAN_4", "FAN_5", "FAN_6", "FAN_7"]
        );
        assert_eq!(
            nuvoton_fan_labels("", "", 5),
            &["FAN_1", "FAN_2", "FAN_3", "FAN_4", "FAN_5"]
        );
    }

    #[test]
    fn nuvoton_pwm_duty_and_temp_source_and_configured_header_decoders() {
        assert_eq!(decode_nuvoton_pwm_duty_pct(0), 0);
        assert_eq!(decode_nuvoton_pwm_duty_pct(51), 20);
        assert_eq!(decode_nuvoton_pwm_duty_pct(66), 26);
        assert_eq!(decode_nuvoton_pwm_duty_pct(87), 34);
        assert_eq!(decode_nuvoton_pwm_duty_pct(102), 40);
        assert_eq!(decode_nuvoton_pwm_duty_pct(115), 45);
        assert_eq!(decode_nuvoton_pwm_duty_pct(128), 50);
        assert_eq!(decode_nuvoton_pwm_duty_pct(153), 60);
        assert_eq!(decode_nuvoton_pwm_duty_pct(204), 80);
        assert_eq!(decode_nuvoton_pwm_duty_pct(230), 90);
        assert_eq!(decode_nuvoton_pwm_duty_pct(255), 100);

        assert_eq!(decode_nuvoton_temp_source(0x1C), "CPU");
        assert_eq!(decode_nuvoton_temp_source(0x10), "CPU");
        assert_eq!(decode_nuvoton_temp_source(0x1F), "CPU");
        assert_eq!(decode_nuvoton_temp_source(0x02), "CPU");
        assert_eq!(decode_nuvoton_temp_source(0x01), "MB");
        assert_eq!(decode_nuvoton_temp_source(0x00), "Sensor");

        // BIOS-configured header filtering:
        // SmartFan IV / Thermal Cruise / Speed Cruise are always configured.
        assert!(is_nuvoton_header_configured(Some(0x40), "CHA_FAN3", true));
        assert!(is_nuvoton_header_configured(Some(0x10), "FAN_4", false));
        assert!(is_nuvoton_header_configured(Some(0x20), "W_PUMP+", true));
        // Primary ASUS headers stay configured even in Manual mode at 0 RPM.
        assert!(is_nuvoton_header_configured(Some(0x00), "CPU_FAN", true));
        assert!(is_nuvoton_header_configured(Some(0x00), "CPU_OPT", true));
        assert!(is_nuvoton_header_configured(Some(0x00), "AIO_PUMP", true));
        // Phantom mATX W_PUMP+ in Manual 100% mode is skipped unless spinning or SmartFan IV.
        assert!(!is_nuvoton_header_configured(Some(0x00), "W_PUMP+", true));
        // Floating 0xFF read on a generic header is not misclassified as configured.
        assert!(!is_nuvoton_header_configured(Some(0xFF), "FAN_6", false));
    }

    #[test]
    fn smartfan_iv_profile_decoder_handles_4pt_sentinel_tcrit_and_manual_gating() {
        // Legacy 4-point SmartFan IV bank (ext_ctrl=0, t_crit=125 sentinel ignored)
        let aio_raw = RawSmartFanBank {
            channel_idx: 6,
            temp_src: 0x1C,
            mode_reg: 0x40,
            cur_pwm: 115,
            temps: [40, 50, 55, 65],
            pwms: [102, 153, 204, 229],
            ext_ctrl: 0x00,
            ext_temps: [100; 6], // ignored when ext_ctrl bit 1 is clear
            ext_pwms: [255; 6],
            t_crit: 125, // must NOT be appended (> 120°C sentinel)
            crit_en: 0x01,
            p_crit: 255,
            rpm: Some(1420),
        };
        let aio = decode_nuvoton_smartfan_profile("AIO_PUMP", aio_raw)
            .expect("SmartFan IV AIO_PUMP profile");
        assert_eq!(aio.header_id, 106);
        assert_eq!(aio.name, "AIO_PUMP");
        assert_eq!(aio.mode, "PWM");
        assert_eq!(aio.profile, "SMARTFAN");
        assert_eq!(aio.temp_source, "CPU");
        assert_eq!(
            aio.curve_points,
            vec![
                FanCurvePoint { temp_c: 40, duty_pct: 40 },
                FanCurvePoint { temp_c: 50, duty_pct: 60 },
                FanCurvePoint { temp_c: 55, duty_pct: 80 },
                FanCurvePoint { temp_c: 65, duty_pct: 90 },
            ]
        );

        // Floating 0xFF ext_ctrl read on older chips must never enable extended slots
        let floating_ext = RawSmartFanBank {
            ext_ctrl: 0xFF,
            ext_temps: [70, 80, 90, 100, 100, 100],
            ext_pwms: [255; 6],
            ..aio_raw
        };
        let floating_prof = decode_nuvoton_smartfan_profile("AIO_PUMP", floating_ext)
            .expect("Floating 0xFF ext_ctrl falls back to 4 base points");
        assert_eq!(floating_prof.curve_points.len(), 4);

        // Unpopulated Manual W_PUMP+ or CPU_OPT at 0 RPM must be omitted
        let phantom_wpump = RawSmartFanBank {
            channel_idx: 5,
            temp_src: 0x03,
            mode_reg: 0x00,
            cur_pwm: 255,
            temps: [25, 35, 45, 55],
            pwms: [140, 170, 200, 230],
            ext_ctrl: 0x00,
            ext_temps: [100; 6],
            ext_pwms: [255; 6],
            t_crit: 127,
            crit_en: 1,
            p_crit: 255,
            rpm: Some(0),
        };
        assert!(decode_nuvoton_smartfan_profile("W_PUMP+", phantom_wpump).is_none());
        let idle_cpu_opt = RawSmartFanBank {
            channel_idx: 4,
            cur_pwm: 0x99,
            ..phantom_wpump
        };
        assert!(decode_nuvoton_smartfan_profile("CPU_OPT", idle_cpu_opt).is_none());

        // Actively spinning Manual pump (rpm > 0) emits MANUAL <duty>% with flat curve
        let active_manual = RawSmartFanBank {
            rpm: Some(2600),
            ..phantom_wpump
        };
        let manual_prof = decode_nuvoton_smartfan_profile("W_PUMP+", active_manual)
            .expect("Active manual profile");
        assert_eq!(manual_prof.profile, "MANUAL 100%");
        assert_eq!(manual_prof.mode, "PWM");
        assert_eq!(
            manual_prof.curve_points,
            vec![
                FanCurvePoint { temp_c: 20, duty_pct: 100 },
                FanCurvePoint { temp_c: 100, duty_pct: 100 },
            ]
        );

        // Enabled critical temperature within 1..=120°C (e.g. 75°C -> 100%) is preserved
        let with_valid_crit = RawSmartFanBank {
            t_crit: 75,
            crit_en: 0x10,
            p_crit: 255,
            ..aio_raw
        };
        let aio_with_crit = decode_nuvoton_smartfan_profile("AIO_PUMP", with_valid_crit)
            .expect("SmartFan IV with valid critical point");
        assert_eq!(aio_with_crit.curve_points.len(), 5);
        assert_eq!(
            aio_with_crit.curve_points[4],
            FanCurvePoint { temp_c: 75, duty_pct: 100 }
        );
    }

    #[test]
    fn smartfan_iv_profile_decoder_decodes_full_10pt_nct6701d_extended_curves() {
        // Verified live NCT6701D Bank 0x01/0x02/0x03 (CHA_FAN1 / CPU_FAN / CHA_FAN2)
        let cha1_raw = RawSmartFanBank {
            channel_idx: 0,
            temp_src: 0x1C,
            mode_reg: 0x40,
            cur_pwm: 0x6C,
            temps: [20, 30, 40, 50],
            pwms: [51, 66, 86, 114],
            ext_ctrl: 0x02,
            ext_temps: [60, 67, 70, 100, 100, 100],
            ext_pwms: [153, 204, 255, 255, 255, 255],
            t_crit: 125,
            crit_en: 1,
            p_crit: 255,
            rpm: Some(853),
        };
        let cha1 = decode_nuvoton_smartfan_profile("CHA_FAN1", cha1_raw)
            .expect("Full 8-point CHA_FAN1 curve");
        assert_eq!(
            cha1.curve_points,
            vec![
                FanCurvePoint { temp_c: 20, duty_pct: 20 },
                FanCurvePoint { temp_c: 30, duty_pct: 26 },
                FanCurvePoint { temp_c: 40, duty_pct: 34 },
                FanCurvePoint { temp_c: 50, duty_pct: 45 },
                FanCurvePoint { temp_c: 60, duty_pct: 60 },
                FanCurvePoint { temp_c: 67, duty_pct: 80 },
                FanCurvePoint { temp_c: 70, duty_pct: 100 },
                FanCurvePoint { temp_c: 100, duty_pct: 100 },
            ]
        );

        // Verified live NCT6701D Bank 0x08 (CHA_FAN3 DC curve)
        let cha3_raw = RawSmartFanBank {
            channel_idx: 3,
            temp_src: 0x1C,
            mode_reg: 0x40,
            cur_pwm: 0xB6,
            temps: [20, 30, 40, 50],
            pwms: [153, 160, 170, 186],
            ext_ctrl: 0x02,
            ext_temps: [58, 65, 70, 100, 100, 100],
            ext_pwms: [206, 229, 255, 255, 255, 255],
            t_crit: 125,
            crit_en: 1,
            p_crit: 255,
            rpm: Some(0),
        };
        let cha3 = decode_nuvoton_smartfan_profile("CHA_FAN3", cha3_raw)
            .expect("Full 8-point CHA_FAN3 curve");
        assert_eq!(
            cha3.curve_points,
            vec![
                FanCurvePoint { temp_c: 20, duty_pct: 60 },
                FanCurvePoint { temp_c: 30, duty_pct: 63 },
                FanCurvePoint { temp_c: 40, duty_pct: 67 },
                FanCurvePoint { temp_c: 50, duty_pct: 73 },
                FanCurvePoint { temp_c: 58, duty_pct: 81 },
                FanCurvePoint { temp_c: 65, duty_pct: 90 },
                FanCurvePoint { temp_c: 70, duty_pct: 100 },
                FanCurvePoint { temp_c: 100, duty_pct: 100 },
            ]
        );

        // Verified live NCT6701D Bank 0x0B (AIO_PUMP custom curve + 70..100°C 100% ramp)
        let aio_raw = RawSmartFanBank {
            channel_idx: 6,
            temp_src: 0x1C,
            mode_reg: 0x40,
            cur_pwm: 0x8E,
            temps: [40, 50, 55, 65],
            pwms: [102, 153, 204, 229],
            ext_ctrl: 0x02,
            ext_temps: [70, 80, 90, 100, 100, 100],
            ext_pwms: [255, 255, 255, 255, 255, 255],
            t_crit: 125,
            crit_en: 1,
            p_crit: 255,
            rpm: Some(1669),
        };
        let aio = decode_nuvoton_smartfan_profile("AIO_PUMP", aio_raw)
            .expect("Full 6-point AIO_PUMP curve");
        assert_eq!(
            aio.curve_points,
            vec![
                FanCurvePoint { temp_c: 40, duty_pct: 40 },
                FanCurvePoint { temp_c: 50, duty_pct: 60 },
                FanCurvePoint { temp_c: 55, duty_pct: 80 },
                FanCurvePoint { temp_c: 65, duty_pct: 90 },
                FanCurvePoint { temp_c: 70, duty_pct: 100 },
                FanCurvePoint { temp_c: 100, duty_pct: 100 },
            ]
        );

        // Unused 0xFF or non-monotonic extended tail slots terminate cleanly
        let partial_ext = RawSmartFanBank {
            ext_temps: [70, 0xFF, 80, 90, 100, 100],
            ext_pwms: [255, 255, 255, 255, 255, 255],
            ..aio_raw
        };
        let partial = decode_nuvoton_smartfan_profile("AIO_PUMP", partial_ext)
            .expect("Partial extended table");
        assert_eq!(partial.curve_points.len(), 5);
        assert_eq!(
            partial.curve_points[4],
            FanCurvePoint { temp_c: 70, duty_pct: 100 }
        );
    }

    #[test]
    fn smbios_registry_motherboard_identity_reads_safely_readonly() {
        // Pure read-only Windows registry probe must never panic.
        let id = read_motherboard_identity();
        // Calling nuvoton_fan_labels with live SMBIOS identity must always return valid 7 labels.
        let labels = nuvoton_fan_labels(&id.manufacturer, &id.product, 7);
        assert_eq!(labels.len(), 7);
        assert!(labels.iter().all(|l| !l.is_empty()));
    }

    #[test]
    #[ignore = "Read-only live PawnIO + ASUS WMI verification on local hardware"]
    fn live_pawnio_superio_and_bios_curves_readonly_probe() {
        let board = read_motherboard_identity();
        println!("SMBIOS board: manufacturer={:?} product={:?}", board.manufacturer, board.product);

        let mut reader = PawnIoReader::disabled();
        reader.set_enabled(true);
        let snap = reader.poll(true);
        println!("PawnIO state: {:?}", reader.state());
        if let Some(s) = &snap {
            println!("CPU temp: {:?}°C", s.cpu_temp_c);
            for f in &s.fans {
                println!("  Active fan: {} = {} RPM (duty={:?}%)", f.name, f.rpm, f.duty_pct);
            }
            println!("  Idle headers: {:?}", s.idle_headers);
        }
        let sio_curves = reader.read_bios_curves();
        println!("SuperIO SmartFan IV profiles ({}):", sio_curves.len());
        for p in &sio_curves {
            println!(
                "  [{}] {} mode={} profile={} src={} pts={:?}",
                p.header_id, p.name, p.mode, p.profile, p.temp_source, p.curve_points
            );
        }
        let wmi_curves = crate::telemetry::bios_fan_curves::read_bios_fan_profiles();
        let merged =
            crate::telemetry::bios_fan_curves::merge_bios_and_superio_profiles(wmi_curves, sio_curves);
        println!("Merged BIOS + SuperIO profiles ({}):", merged.len());
        for p in &merged {
            println!(
                "  [{}] {} mode={} profile={} src={} low={} pts={:?}",
                p.header_id, p.name, p.mode, p.profile, p.temp_source, p.low_limit_rpm, p.curve_points
            );
        }
        reader.set_enabled(false);
        assert_eq!(reader.state(), &PawnIoState::Disabled);
    }
}
