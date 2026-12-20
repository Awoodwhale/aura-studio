//! Native Win32 CPU identity, CPU usage (`GetSystemTimes`), and RAM (`GlobalMemoryStatusEx`)
//! telemetry. Zero COM, zero WMI, zero kernel drivers.

use std::ffi::{OsStr, OsString};
use std::os::windows::ffi::{OsStrExt, OsStringExt};

use windows::Win32::Foundation::FILETIME;
use windows::Win32::System::Registry::{
    HKEY, HKEY_LOCAL_MACHINE, KEY_READ, REG_SZ, REG_VALUE_TYPE, RegCloseKey, RegOpenKeyExW,
    RegQueryValueExW,
};
use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows::Win32::System::Threading::GetSystemTimes;
use windows::core::PCWSTR;

fn to_wide(s: &str) -> Vec<u16> {
    OsStr::new(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

/// Read the processor brand string from
/// `HKLM\HARDWARE\DESCRIPTION\System\CentralProcessor\0\ProcessorNameString`
/// (e.g. `"AMD Ryzen 7 9700X 8-Core Processor"` or `"Intel(R) Core(TM) i7-14700K"`).
pub fn read_cpu_name() -> String {
    const SUBKEY: &str = "HARDWARE\\DESCRIPTION\\System\\CentralProcessor\\0";
    const VALUE: &str = "ProcessorNameString";

    unsafe {
        let wide_subkey = to_wide(SUBKEY);
        let wide_val = to_wide(VALUE);
        let mut hkey = HKEY::default();
        if RegOpenKeyExW(
            HKEY_LOCAL_MACHINE,
            PCWSTR(wide_subkey.as_ptr()),
            Some(0),
            KEY_READ,
            &mut hkey,
        )
        .is_err()
        {
            return "Unknown Processor".to_string();
        }

        let mut val_type = REG_VALUE_TYPE::default();
        let mut byte_len: u32 = 0;
        let query_ok = RegQueryValueExW(
            hkey,
            PCWSTR(wide_val.as_ptr()),
            None,
            Some(&mut val_type),
            None,
            Some(&mut byte_len),
        )
        .is_ok();

        let result = if query_ok && val_type == REG_SZ && byte_len >= 2 {
            let mut raw = vec![0u8; byte_len as usize];
            let mut actual_len = byte_len;
            if RegQueryValueExW(
                hkey,
                PCWSTR(wide_val.as_ptr()),
                None,
                Some(&mut val_type),
                Some(raw.as_mut_ptr()),
                Some(&mut actual_len),
            )
            .is_ok()
            {
                let u16_count = (actual_len as usize) / 2;
                let mut wide = Vec::with_capacity(u16_count);
                for chunk in raw[..u16_count * 2].chunks_exact(2) {
                    wide.push(u16::from_le_bytes([chunk[0], chunk[1]]));
                }
                let trim_len = wide.iter().position(|&c| c == 0).unwrap_or(wide.len());
                let name = OsString::from_wide(&wide[..trim_len])
                    .to_string_lossy()
                    .trim()
                    .to_string();
                if name.is_empty() {
                    "Unknown Processor".to_string()
                } else {
                    name
                }
            } else {
                "Unknown Processor".to_string()
            }
        } else {
            "Unknown Processor".to_string()
        };

        let _ = RegCloseKey(hkey);
        result
    }
}

/// Logical CPU thread count reported by the OS.
pub fn cpu_logical_cores() -> u32 {
    std::thread::available_parallelism()
        .map(|n| n.get() as u32)
        .unwrap_or(1)
}

#[inline]
fn filetime_to_u64(ft: FILETIME) -> u64 {
    ((ft.dwHighDateTime as u64) << 32) | (ft.dwLowDateTime as u64)
}

fn read_system_times() -> Option<(u64, u64, u64)> {
    unsafe {
        let mut idle = FILETIME::default();
        let mut kernel = FILETIME::default();
        let mut user = FILETIME::default();
        GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)).ok()?;
        Some((
            filetime_to_u64(idle),
            filetime_to_u64(kernel),
            filetime_to_u64(user),
        ))
    }
}

/// Stateful delta sampler for aggregate system CPU utilization (`0.0..=100.0`).
#[derive(Debug, Default)]
pub struct CpuUsageSampler {
    prev_idle: u64,
    prev_kernel: u64,
    prev_user: u64,
    initialized: bool,
}

impl CpuUsageSampler {
    pub fn new() -> Self {
        let mut sampler = Self::default();
        if let Some((idle, kernel, user)) = read_system_times() {
            sampler.prev_idle = idle;
            sampler.prev_kernel = kernel;
            sampler.prev_user = user;
            sampler.initialized = true;
        }
        sampler
    }

    /// Sample aggregate CPU usage percentage since the previous call (`0.0..=100.0`).
    pub fn sample(&mut self) -> f32 {
        let Some((idle, kernel, user)) = read_system_times() else {
            return 0.0;
        };

        if !self.initialized {
            self.prev_idle = idle;
            self.prev_kernel = kernel;
            self.prev_user = user;
            self.initialized = true;
            return 0.0;
        }

        let d_idle = idle.wrapping_sub(self.prev_idle);
        let d_kernel = kernel.wrapping_sub(self.prev_kernel);
        let d_user = user.wrapping_sub(self.prev_user);

        self.prev_idle = idle;
        self.prev_kernel = kernel;
        self.prev_user = user;

        // Win32 GetSystemTimes kernel time includes idle time.
        let total = d_kernel.saturating_add(d_user);
        if total == 0 {
            return 0.0;
        }
        let busy = total.saturating_sub(d_idle);
        ((busy as f64 / total as f64) * 100.0).clamp(0.0, 100.0) as f32
    }
}

/// Read physical system memory usage as `(used_mb, total_mb, load_pct)`.
pub fn read_memory_status() -> (u64, u64, u32) {
    unsafe {
        let mut mem = MEMORYSTATUSEX {
            dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
            ..Default::default()
        };
        if GlobalMemoryStatusEx(&mut mem).is_err() {
            return (0, 0, 0);
        }
        let total_mb = mem.ullTotalPhys / (1024 * 1024);
        let avail_mb = mem.ullAvailPhys / (1024 * 1024);
        let used_mb = total_mb.saturating_sub(avail_mb);
        let load_pct = mem.dwMemoryLoad.min(100);
        (used_mb, total_mb, load_pct)
    }
}
