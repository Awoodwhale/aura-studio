//! Pure user-mode motherboard & case fan RPM + CPU temperature telemetry.
//!
//! By default, Aura Studio uses zero kernel drivers and zero Administrator privileges:
//! 1. **HWiNFO64 Shared Memory (`Global\HWiNFO_SENS_SM2`)** — `< 0.05 ms` read via
//!    `OpenFileMappingW` + `MapViewOfFile` with strict bounds checks and RAII cleanup.
//! 2. **LibreHardwareMonitor / OpenHardwareMonitor WMI fallback** — pure user-mode COM/WMI
//!    query against `root\LibreHardwareMonitor` (fallback `root\OpenHardwareMonitor`),
//!    rate-limited to once every 15 seconds when absent so idle CPU stays near 0%.
//!
//! When the user explicitly enables the optional signed PawnIO backend in Settings,
//! [`merge_pawnio_and_usermode`] prioritizes PawnIO readings and falls back seamlessly
//! to the user-mode providers above for any unavailable sensor.

use std::collections::HashMap;
use std::ffi::c_void;
use std::mem::size_of;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{CloseHandle, HANDLE, RPC_E_CHANGED_MODE, S_FALSE, S_OK};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx,
    CoSetProxyBlanket, CoUninitialize, EOAC_NONE, RPC_C_AUTHN_LEVEL_CALL,
    RPC_C_IMP_LEVEL_IMPERSONATE,
};
use windows::Win32::System::Memory::{
    FILE_MAP_READ, MEMORY_BASIC_INFORMATION, MEMORY_MAPPED_VIEW_ADDRESS, MapViewOfFile,
    OpenFileMappingW, UnmapViewOfFile, VirtualQuery,
};
use windows::Win32::System::Wmi::{
    CIM_REAL32, CIM_REAL64, CIM_SINT32, CIM_SINT64, CIM_UINT32, CIM_UINT64, IEnumWbemClassObject,
    IWbemClassObject, IWbemLocator, IWbemObjectAccess, IWbemServices, WBEM_FLAG_FORWARD_ONLY,
    WBEM_FLAG_RETURN_IMMEDIATELY, WbemLocator,
};
use windows::core::{BSTR, Interface, PCWSTR, w};

const HWINFO_HEADER_SIZE: usize = 44;
const HWINFO_MAGIC_LE: u32 = 0x5369_5748; // "HWiS" little-endian
const HWINFO_MAGIC_BE: u32 = 0x4857_6953; // fallback byte-order
const HWINFO_MIN_READING_ELEM_SIZE: usize = 312;
const HWINFO_MAX_READING_ELEM_SIZE: usize = 4096;
const HWINFO_MAX_READING_ELEMENTS: usize = 4096;
const HWINFO_MIN_SENSOR_ELEM_SIZE: usize = 264;
const HWINFO_MAX_SENSOR_ELEMENTS: usize = 1024;
const HWINFO_MAX_MAP_BYTES: usize = 16 * 1024 * 1024;

// Official HWiNFO64 SENSOR_READING_TYPE enum:
// 0=None, 1=Temp, 2=Volt, 3=Fan, 4=Current, 5=Power, 6=Clock, 7=Usage, 8=Other.
const HWINFO_SENSOR_TYPE_TEMP: u32 = 1;
const HWINFO_SENSOR_TYPE_FAN: u32 = 3;

const MAX_FANS: usize = 12;
const MAX_FAN_RPM: f64 = 15_000.0;
const MIN_CPU_TEMP_C: f64 = 10.0;
const MAX_CPU_TEMP_C: f64 = 125.0;

const WMI_REPROBE_INTERVAL: Duration = Duration::from_secs(15);
const WMI_NEXT_TIMEOUT_MS: i32 = 2000;
const RPC_C_AUTHN_WINNT: u32 = 10;
const RPC_C_AUTHZ_NONE: u32 = 0;

/// Live RPM reading (and optional PWM duty %) for a single motherboard / case / AIO cooling fan header.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MotherboardFanTelemetry {
    pub name: String,
    pub rpm: u32,
    pub duty_pct: Option<u8>,
}

/// Snapshot of motherboard/case cooling fans and CPU temperature from an active provider.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MotherboardSensorsSnapshot {
    pub fans: Vec<MotherboardFanTelemetry>,
    /// Detected BIOS-configured motherboard headers currently reporting 0 RPM (not yet spun up).
    pub idle_headers: Vec<String>,
    pub cpu_temp_c: Option<f32>,
    pub source: Option<String>,
}

// ---------------------------------------------------------------------------
// Shared Pure-Rust Sensor Filtering & Normalization
// ---------------------------------------------------------------------------

struct RawSensorReading {
    label: String,
    parent: String,
    is_fan: bool,
    is_temp: bool,
    temp_is_fahrenheit: bool,
    value: f64,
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

fn is_gpu_sensor(label: &str, parent: &str) -> bool {
    if contains_ascii_ci(label, "gpu") {
        return true;
    }
    contains_ascii_ci(parent, "gpu")
        || contains_ascii_ci(parent, "geforce")
        || contains_ascii_ci(parent, "radeon")
        || contains_ascii_ci(parent, "nvidia")
        || contains_ascii_ci(parent, "rtx")
        || contains_ascii_ci(parent, "gtx")
}

/// Rank CPU temperature sensor labels so package / Tctl / Tdie readings beat secondary probes.
fn cpu_temp_priority(label: &str, parent: &str) -> u8 {
    if is_gpu_sensor(label, parent) {
        return 0;
    }
    if contains_ascii_ci(label, "drive")
        || contains_ascii_ci(label, "nvme")
        || contains_ascii_ci(label, "ssd")
        || contains_ascii_ci(label, "hdd")
        || contains_ascii_ci(label, "vrm")
        || contains_ascii_ci(label, "mos")
        || contains_ascii_ci(label, "pch")
        || contains_ascii_ci(label, "chipset")
        || contains_ascii_ci(label, "ambient")
        || contains_ascii_ci(label, "coolant")
        || contains_ascii_ci(label, "water")
        || contains_ascii_ci(label, "dimm")
        || contains_ascii_ci(label, "dram")
    {
        return 0;
    }

    let has_tctl = contains_ascii_ci(label, "tctl") || contains_ascii_ci(label, "tdie");
    let has_cpu = contains_ascii_ci(label, "cpu")
        || contains_ascii_ci(parent, "cpu")
        || contains_ascii_ci(parent, "ryzen")
        || contains_ascii_ci(parent, "core");
    let has_pkg = contains_ascii_ci(label, "package");

    if has_tctl {
        4
    } else if has_cpu && has_pkg {
        4
    } else if has_cpu
        && (contains_ascii_ci(label, "ccd")
            || contains_ascii_ci(label, "core average")
            || contains_ascii_ci(label, "core max"))
    {
        3
    } else if contains_ascii_ci(label, "cpu") && !contains_ascii_ci(label, "socket") {
        2
    } else if has_pkg {
        2
    } else if has_cpu && contains_ascii_ci(label, "core") {
        1
    } else {
        0
    }
}

fn build_snapshot(
    readings: impl IntoIterator<Item = RawSensorReading>,
    source_name: &str,
) -> Option<MotherboardSensorsSnapshot> {
    let mut fans: Vec<MotherboardFanTelemetry> = Vec::new();
    let mut fan_index_by_key: HashMap<String, usize> = HashMap::new();
    let mut best_cpu_temp: Option<(u8, f32)> = None;

    for r in readings {
        if !r.value.is_finite() {
            continue;
        }
        let label = r.label.trim();
        if label.is_empty() {
            continue;
        }

        if r.is_fan {
            if is_gpu_sensor(label, &r.parent) {
                continue;
            }
            if !(0.0..=MAX_FAN_RPM).contains(&r.value) {
                continue;
            }
            let rpm = r.value.round().clamp(0.0, MAX_FAN_RPM) as u32;
            let key = label.to_ascii_lowercase();
            if let Some(&idx) = fan_index_by_key.get(&key) {
                if rpm > fans[idx].rpm {
                    fans[idx].rpm = rpm;
                }
            } else {
                fan_index_by_key.insert(key, fans.len());
                fans.push(MotherboardFanTelemetry {
                    name: label.to_string(),
                    rpm,
                    duty_pct: None,
                });
            }
        } else if r.is_temp {
            let temp_c = if r.temp_is_fahrenheit {
                (r.value - 32.0) * (5.0 / 9.0)
            } else {
                r.value
            };
            if !(MIN_CPU_TEMP_C..=MAX_CPU_TEMP_C).contains(&temp_c) {
                continue;
            }
            let prio = cpu_temp_priority(label, &r.parent);
            if prio > 0 {
                let replace = match best_cpu_temp {
                    None => true,
                    Some((cur_prio, _)) => prio > cur_prio,
                };
                if replace {
                    best_cpu_temp = Some((prio, temp_c as f32));
                }
            }
        }
    }

    // Keep actively spinning fans (RPM > 0) ahead of 0 RPM headers, preserving natural order.
    fans.sort_by_key(|f| f.rpm == 0);
    fans.truncate(MAX_FANS);

    let cpu_temp_c = best_cpu_temp.map(|(_, t)| t);
    if fans.is_empty() && cpu_temp_c.is_none() {
        return None;
    }

    Some(MotherboardSensorsSnapshot {
        fans,
        idle_headers: Vec::new(),
        cpu_temp_c,
        source: Some(source_name.to_string()),
    })
}

// ---------------------------------------------------------------------------
// Source 1: HWiNFO64 Shared Memory (`Global\HWiNFO_SENS_SM2`)
// ---------------------------------------------------------------------------

#[inline]
fn read_u32_le(buf: &[u8], offset: usize) -> Option<u32> {
    let slice = buf.get(offset..offset + 4)?;
    Some(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

#[inline]
fn read_f64_le(buf: &[u8], offset: usize) -> Option<f64> {
    let slice = buf.get(offset..offset + 8)?;
    Some(f64::from_le_bytes([
        slice[0], slice[1], slice[2], slice[3], slice[4], slice[5], slice[6], slice[7],
    ]))
}

fn c_bytes_to_trimmed_string(raw: &[u8]) -> String {
    let len = raw.iter().position(|&b| b == 0).unwrap_or(raw.len());
    String::from_utf8_lossy(&raw[..len]).trim().to_string()
}

/// Parse a raw `HWiNFO_SENSORS_SHARED_MEM2` byte buffer without `unsafe`.
///
/// Validates magic signature, header bounds, reading element size (`>= 312`),
/// and element count (`<= 4096`), then extracts non-GPU fan RPMs and the primary
/// CPU package / Tctl / Tdie temperature.
pub fn parse_hwinfo_sm2_bytes(bytes: &[u8]) -> Option<MotherboardSensorsSnapshot> {
    if bytes.len() < HWINFO_HEADER_SIZE {
        return None;
    }

    let sig = read_u32_le(bytes, 0)?;
    if sig != HWINFO_MAGIC_LE && sig != HWINFO_MAGIC_BE {
        return None;
    }

    let sensor_offset = read_u32_le(bytes, 20)? as usize;
    let sensor_elem_size = read_u32_le(bytes, 24)? as usize;
    let sensor_count = read_u32_le(bytes, 28)? as usize;

    let reading_offset = read_u32_le(bytes, 32)? as usize;
    let reading_elem_size = read_u32_le(bytes, 36)? as usize;
    let reading_count = read_u32_le(bytes, 40)? as usize;

    if !(HWINFO_MIN_READING_ELEM_SIZE..=HWINFO_MAX_READING_ELEM_SIZE).contains(&reading_elem_size)
        || reading_count > HWINFO_MAX_READING_ELEMENTS
    {
        return None;
    }

    let reading_bytes = reading_elem_size.checked_mul(reading_count)?;
    let reading_end = reading_offset.checked_add(reading_bytes)?;
    if reading_end > bytes.len() {
        return None;
    }

    // Parse optional parent sensor labels so GPU-owned fans like "Fan 1" under
    // "GPU [#0]: NVIDIA GeForce ..." can also be filtered accurately.
    let mut sensor_names: Vec<String> = Vec::new();
    if sensor_count > 0
        && sensor_count <= HWINFO_MAX_SENSOR_ELEMENTS
        && sensor_elem_size >= HWINFO_MIN_SENSOR_ELEM_SIZE
        && sensor_elem_size <= HWINFO_MAX_READING_ELEM_SIZE
    {
        if let Some(sensor_end) = sensor_elem_size
            .checked_mul(sensor_count)
            .and_then(|n| sensor_offset.checked_add(n))
        {
            if sensor_end <= bytes.len() {
                sensor_names.reserve(sensor_count);
                for idx in 0..sensor_count {
                    let base = sensor_offset + idx * sensor_elem_size;
                    let elem = &bytes[base..base + sensor_elem_size];
                    let user_name = c_bytes_to_trimmed_string(&elem[136..264]);
                    let orig_name = c_bytes_to_trimmed_string(&elem[8..136]);
                    sensor_names.push(if !user_name.is_empty() {
                        user_name
                    } else {
                        orig_name
                    });
                }
            }
        }
    }

    let mut raw_readings = Vec::with_capacity(reading_count.min(64));
    for idx in 0..reading_count {
        let base = reading_offset + idx * reading_elem_size;
        let elem = &bytes[base..base + reading_elem_size];

        let t_reading = read_u32_le(elem, 0)?;
        let sensor_idx = read_u32_le(elem, 4)? as usize;
        let label_orig = c_bytes_to_trimmed_string(&elem[12..140]);
        let label_user = c_bytes_to_trimmed_string(&elem[140..268]);
        let unit = c_bytes_to_trimmed_string(&elem[268..284]);
        let value = read_f64_le(elem, 284)?;

        let label = if !label_user.is_empty() {
            label_user
        } else {
            label_orig
        };
        let parent = sensor_names.get(sensor_idx).cloned().unwrap_or_default();

        // Official HWiNFO64 uses SENSOR_TYPE_FAN = 3 with unit "RPM". Also match
        // explicit "RPM" unit readings (e.g. AIO pumps exposed as SENSOR_TYPE_OTHER = 8)
        // while never confusing SENSOR_TYPE_CURRENT = 4 ("A") with fans.
        let is_fan = (t_reading == HWINFO_SENSOR_TYPE_FAN
            && (unit.is_empty() || unit.eq_ignore_ascii_case("rpm")))
            || unit.eq_ignore_ascii_case("rpm");
        let is_temp = t_reading == HWINFO_SENSOR_TYPE_TEMP;
        if !is_fan && !is_temp {
            continue;
        }
        let temp_is_fahrenheit =
            is_temp && (contains_ascii_ci(&unit, "°f") || unit.eq_ignore_ascii_case("f"));

        raw_readings.push(RawSensorReading {
            label,
            parent,
            is_fan,
            is_temp,
            temp_is_fahrenheit,
            value,
        });
    }

    build_snapshot(raw_readings, "HWiNFO64 Shared Memory")
}

struct OwnedHandle(HANDLE);

impl Drop for OwnedHandle {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            unsafe {
                let _ = CloseHandle(self.0);
            }
            self.0 = HANDLE::default();
        }
    }
}

struct MappedView(MEMORY_MAPPED_VIEW_ADDRESS);

impl Drop for MappedView {
    fn drop(&mut self) {
        if !self.0.Value.is_null() {
            unsafe {
                let _ = UnmapViewOfFile(self.0);
            }
            self.0 = MEMORY_MAPPED_VIEW_ADDRESS::default();
        }
    }
}

fn read_hwinfo_shared_memory() -> Option<MotherboardSensorsSnapshot> {
    unsafe {
        let handle = OpenFileMappingW(FILE_MAP_READ.0, false, w!("Global\\HWiNFO_SENS_SM2"))
            .or_else(|_| OpenFileMappingW(FILE_MAP_READ.0, false, w!("HWiNFO_SENS_SM2")))
            .ok()?;
        let _handle_guard = OwnedHandle(handle);

        let view = MapViewOfFile(handle, FILE_MAP_READ, 0, 0, 0);
        if view.Value.is_null() {
            return None;
        }
        let _view_guard = MappedView(view);

        let mut mbi = MEMORY_BASIC_INFORMATION::default();
        let queried = VirtualQuery(
            Some(view.Value as *const c_void),
            &mut mbi,
            size_of::<MEMORY_BASIC_INFORMATION>(),
        );
        if queried == 0 || mbi.RegionSize < HWINFO_HEADER_SIZE {
            return None;
        }

        let max_safe_len = mbi.RegionSize.min(HWINFO_MAX_MAP_BYTES);
        let base_ptr = view.Value as *const u8;

        // Copy the 44-byte header first to compute the exact bounded snapshot size.
        let mut header = [0u8; HWINFO_HEADER_SIZE];
        std::ptr::copy_nonoverlapping(base_ptr, header.as_mut_ptr(), HWINFO_HEADER_SIZE);

        let sig = read_u32_le(&header, 0)?;
        if sig != HWINFO_MAGIC_LE && sig != HWINFO_MAGIC_BE {
            return None;
        }

        let sensor_offset = read_u32_le(&header, 20)? as usize;
        let sensor_elem_size = read_u32_le(&header, 24)? as usize;
        let sensor_count = read_u32_le(&header, 28)? as usize;

        let reading_offset = read_u32_le(&header, 32)? as usize;
        let reading_elem_size = read_u32_le(&header, 36)? as usize;
        let reading_count = read_u32_le(&header, 40)? as usize;

        if !(HWINFO_MIN_READING_ELEM_SIZE..=HWINFO_MAX_READING_ELEM_SIZE)
            .contains(&reading_elem_size)
            || reading_count > HWINFO_MAX_READING_ELEMENTS
        {
            return None;
        }

        let reading_end = reading_offset.checked_add(reading_elem_size.checked_mul(reading_count)?)?;
        let sensor_end = if sensor_count <= HWINFO_MAX_SENSOR_ELEMENTS
            && sensor_elem_size <= HWINFO_MAX_READING_ELEM_SIZE
        {
            sensor_offset
                .checked_add(sensor_elem_size.saturating_mul(sensor_count))
                .filter(|&end| end <= max_safe_len)
                .unwrap_or(HWINFO_HEADER_SIZE)
        } else {
            HWINFO_HEADER_SIZE
        };

        let required_len = reading_end.max(sensor_end).max(HWINFO_HEADER_SIZE);
        if required_len > max_safe_len {
            return None;
        }

        // Snapshot into an owned buffer before unmapping so concurrent HWiNFO updates
        // never race with Rust slice references.
        let mut copy = vec![0u8; required_len];
        std::ptr::copy_nonoverlapping(base_ptr, copy.as_mut_ptr(), required_len);
        drop(_view_guard);
        drop(_handle_guard);

        parse_hwinfo_sm2_bytes(&copy)
    }
}

// ---------------------------------------------------------------------------
// Source 2: LibreHardwareMonitor / OpenHardwareMonitor WMI Fallback
// ---------------------------------------------------------------------------

struct WmiSession {
    services: IWbemServices,
    source_name: &'static str,
}

fn connect_wmi_namespace(namespace: &str, source_name: &'static str) -> Option<WmiSession> {
    unsafe {
        let locator: IWbemLocator =
            CoCreateInstance(&WbemLocator, None, CLSCTX_INPROC_SERVER).ok()?;
        let empty = BSTR::new();
        let ns = BSTR::from(namespace);
        let services = locator
            .ConnectServer(&ns, &empty, &empty, &empty, 0, &empty, None)
            .ok()?;

        // Set impersonation level on the WMI proxy so ExecQuery succeeds under standard user tokens.
        let _ = CoSetProxyBlanket(
            &services,
            RPC_C_AUTHN_WINNT,
            RPC_C_AUTHZ_NONE,
            PCWSTR::null(),
            RPC_C_AUTHN_LEVEL_CALL,
            RPC_C_IMP_LEVEL_IMPERSONATE,
            None,
            EOAC_NONE,
        );

        Some(WmiSession {
            services,
            source_name,
        })
    }
}

fn read_wmi_string(access: &IWbemObjectAccess, prop_name: PCWSTR) -> Option<String> {
    unsafe {
        let mut cim_type = 0i32;
        let mut handle = 0i32;
        access
            .GetPropertyHandle(prop_name, &mut cim_type, &mut handle)
            .ok()?;

        let mut stack_buf = [0u8; 512];
        let mut num_bytes = 0i32;
        let first = access.ReadPropertyValue(handle, &mut num_bytes, &mut stack_buf);

        let raw_bytes: &[u8];
        let mut heap_buf: Vec<u8>;
        if first.is_ok() {
            if num_bytes < 2 || (num_bytes as usize) > stack_buf.len() {
                return None;
            }
            raw_bytes = &stack_buf[..num_bytes as usize];
        } else if num_bytes >= 2 && num_bytes <= 8192 {
            heap_buf = vec![0u8; num_bytes as usize];
            let mut actual = 0i32;
            access
                .ReadPropertyValue(handle, &mut actual, &mut heap_buf)
                .ok()?;
            if actual < 2 || (actual as usize) > heap_buf.len() {
                return None;
            }
            raw_bytes = &heap_buf[..actual as usize];
        } else {
            return None;
        }

        let u16_count = raw_bytes.len() / 2;
        let mut wide = Vec::with_capacity(u16_count);
        for chunk in raw_bytes[..u16_count * 2].chunks_exact(2) {
            let unit = u16::from_le_bytes([chunk[0], chunk[1]]);
            if unit == 0 {
                break;
            }
            wide.push(unit);
        }
        let s = String::from_utf16_lossy(&wide).trim().to_string();
        (!s.is_empty()).then_some(s)
    }
}

fn read_wmi_number(access: &IWbemObjectAccess, prop_name: PCWSTR) -> Option<f64> {
    unsafe {
        let mut cim_type = 0i32;
        let mut handle = 0i32;
        access
            .GetPropertyHandle(prop_name, &mut cim_type, &mut handle)
            .ok()?;

        let mut buf = [0u8; 8];
        let mut num_bytes = 0i32;
        access
            .ReadPropertyValue(handle, &mut num_bytes, &mut buf)
            .ok()?;
        if num_bytes <= 0 {
            return None;
        }

        if cim_type == CIM_REAL32.0 && num_bytes == 4 {
            Some(f32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]]) as f64)
        } else if cim_type == CIM_REAL64.0 && num_bytes == 8 {
            Some(f64::from_le_bytes(buf))
        } else if cim_type == CIM_SINT32.0 && num_bytes == 4 {
            Some(i32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]]) as f64)
        } else if cim_type == CIM_UINT32.0 && num_bytes == 4 {
            Some(u32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]]) as f64)
        } else if cim_type == CIM_SINT64.0 && num_bytes == 8 {
            Some(i64::from_le_bytes(buf) as f64)
        } else if cim_type == CIM_UINT64.0 && num_bytes == 8 {
            Some(u64::from_le_bytes(buf) as f64)
        } else {
            None
        }
    }
}

fn query_wmi_session(session: &WmiSession) -> Result<Option<MotherboardSensorsSnapshot>, ()> {
    unsafe {
        let wql = BSTR::from("WQL");
        let query_with_parent = BSTR::from(
            "SELECT Name, SensorType, Value, Parent FROM Sensor WHERE SensorType='Fan' OR SensorType='Temperature'",
        );
        let query_basic = BSTR::from(
            "SELECT Name, SensorType, Value FROM Sensor WHERE SensorType='Fan' OR SensorType='Temperature'",
        );

        let flags = WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY;
        let enumerator: IEnumWbemClassObject = session
            .services
            .ExecQuery(&wql, &query_with_parent, flags, None)
            .or_else(|_| session.services.ExecQuery(&wql, &query_basic, flags, None))
            .map_err(|_| ())?;

        let mut readings = Vec::new();
        let mut objects: [Option<IWbemClassObject>; 16] = Default::default();
        let mut total_rows = 0usize;

        while total_rows < 2048 {
            for slot in &mut objects {
                *slot = None;
            }
            let mut returned = 0u32;
            let hr = enumerator.Next(WMI_NEXT_TIMEOUT_MS, &mut objects, &mut returned);
            if hr.is_err() || returned == 0 {
                break;
            }

            let count = (returned as usize).min(objects.len());
            total_rows += count;

            for obj in objects[..count].iter().flatten() {
                let Ok(access) = obj.cast::<IWbemObjectAccess>() else {
                    continue;
                };
                let Some(name) = read_wmi_string(&access, w!("Name")) else {
                    continue;
                };
                let Some(sensor_type) = read_wmi_string(&access, w!("SensorType")) else {
                    continue;
                };
                let Some(value) = read_wmi_number(&access, w!("Value")) else {
                    continue;
                };
                let parent = read_wmi_string(&access, w!("Parent")).unwrap_or_default();

                let is_fan = sensor_type.eq_ignore_ascii_case("Fan");
                let is_temp = sensor_type.eq_ignore_ascii_case("Temperature");
                if !is_fan && !is_temp {
                    continue;
                }

                readings.push(RawSensorReading {
                    label: name,
                    parent,
                    is_fan,
                    is_temp,
                    temp_is_fahrenheit: false,
                    value,
                });
            }

            // WBEM_S_FALSE (0x40001) indicates end of enumeration.
            if hr != S_OK {
                break;
            }
        }

        Ok(build_snapshot(readings, session.source_name))
    }
}

// ---------------------------------------------------------------------------
// Stateful Poller (Owned exclusively by the 1 Hz telemetry worker thread)
// ---------------------------------------------------------------------------

/// Safe pure user-mode motherboard fan & CPU thermal reader.
///
/// Always prefers HWiNFO64 Shared Memory (`< 0.05 ms` check per tick) and falls back
/// to LibreHardwareMonitor / OpenHardwareMonitor WMI with 15 s idle reprobe throttling.
pub struct MotherboardFanReader {
    com_ready: bool,
    com_owned: bool,
    wmi_session: Option<WmiSession>,
    last_wmi_probe: Option<Instant>,
}

impl Default for MotherboardFanReader {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for MotherboardFanReader {
    fn drop(&mut self) {
        // Release WMI COM interfaces before uninitializing COM on this thread.
        self.wmi_session = None;
        if self.com_owned {
            unsafe {
                CoUninitialize();
            }
            self.com_owned = false;
        }
    }
}

impl MotherboardFanReader {
    pub fn new() -> Self {
        let (com_ready, com_owned) = unsafe {
            let hr = CoInitializeEx(None, COINIT_MULTITHREADED);
            if hr == S_OK || hr == S_FALSE {
                (true, true)
            } else if hr == RPC_E_CHANGED_MODE {
                // COM is already initialized on this thread (e.g. STA); usable without uninit.
                (true, false)
            } else {
                (false, false)
            }
        };

        Self {
            com_ready,
            com_owned,
            wmi_session: None,
            last_wmi_probe: None,
        }
    }

    /// Poll live motherboard/case fan RPMs and CPU temperature.
    ///
    /// Pass `force_probe = true` on manual Refresh or page entry to bypass the 15 s
    /// WMI reprobe throttle immediately.
    pub fn poll(&mut self, force_probe: bool) -> MotherboardSensorsSnapshot {
        // Priority 1: HWiNFO64 Shared Memory (< 0.05 ms, zero COM overhead).
        let mut hwinfo_temp_fallback: Option<f32> = None;
        if let Some(hw) = read_hwinfo_shared_memory() {
            if !hw.fans.is_empty() {
                return hw;
            }
            hwinfo_temp_fallback = hw.cpu_temp_c;
        }

        // Priority 2: LibreHardwareMonitor / OpenHardwareMonitor WMI fallback.
        if self.com_ready {
            if let Some(ref session) = self.wmi_session {
                match query_wmi_session(session) {
                    Ok(Some(mut snap)) => {
                        if snap.cpu_temp_c.is_none() {
                            snap.cpu_temp_c = hwinfo_temp_fallback;
                        }
                        return snap;
                    }
                    Ok(None) | Err(()) => {
                        // Provider closed or returned empty sensors; back off until next probe.
                        self.wmi_session = None;
                        self.last_wmi_probe = Some(Instant::now());
                    }
                }
            } else {
                let due = force_probe
                    || self
                        .last_wmi_probe
                        .map(|t| t.elapsed() >= WMI_REPROBE_INTERVAL)
                        .unwrap_or(true);

                if due {
                    self.last_wmi_probe = Some(Instant::now());
                    if let Some(session) =
                        connect_wmi_namespace("root\\LibreHardwareMonitor", "LibreHardwareMonitor WMI")
                            .or_else(|| {
                                connect_wmi_namespace(
                                    "root\\OpenHardwareMonitor",
                                    "OpenHardwareMonitor WMI",
                                )
                            })
                    {
                        if let Ok(Some(mut snap)) = query_wmi_session(&session) {
                            if snap.cpu_temp_c.is_none() {
                                snap.cpu_temp_c = hwinfo_temp_fallback;
                            }
                            self.wmi_session = Some(session);
                            return snap;
                        }
                    }
                }
            }
        }

        if let Some(temp_c) = hwinfo_temp_fallback {
            return MotherboardSensorsSnapshot {
                fans: Vec::new(),
                idle_headers: Vec::new(),
                cpu_temp_c: Some(temp_c),
                source: Some("HWiNFO64 Shared Memory".to_string()),
            };
        }

        MotherboardSensorsSnapshot::default()
    }
}

/// Combine optional PawnIO readings with pure user-mode fallback readings.
///
/// Priority:
/// - When PawnIO produces readings, PawnIO values take precedence (`source: "PawnIO"`).
/// - If PawnIO only supplied CPU temperature (for example, on a board without a Nuvoton
///   SuperIO chip), user-mode fans from HWiNFO64 / LHM WMI are preserved alongside it.
/// - If PawnIO returned `None`, the user-mode snapshot is returned unchanged.
pub fn merge_pawnio_and_usermode(
    pawnio: Option<MotherboardSensorsSnapshot>,
    usermode: MotherboardSensorsSnapshot,
) -> MotherboardSensorsSnapshot {
    let Some(mut p) = pawnio else {
        return usermode;
    };
    if !p.fans.is_empty() {
        if p.cpu_temp_c.is_none() {
            p.cpu_temp_c = usermode.cpu_temp_c;
        }
        if p.idle_headers.is_empty() {
            p.idle_headers = usermode.idle_headers;
        }
        return p;
    }
    if !usermode.fans.is_empty() {
        return MotherboardSensorsSnapshot {
            fans: usermode.fans,
            idle_headers: if !usermode.idle_headers.is_empty() {
                usermode.idle_headers
            } else {
                p.idle_headers
            },
            cpu_temp_c: p.cpu_temp_c.or(usermode.cpu_temp_c),
            source: usermode.source.or(p.source),
        };
    }
    if p.cpu_temp_c.is_none() {
        p.cpu_temp_c = usermode.cpu_temp_c;
    }
    if p.idle_headers.is_empty() {
        p.idle_headers = usermode.idle_headers;
    }
    p
}

// ---------------------------------------------------------------------------
// Comprehensive Synthetic Unit Tests (Zero Hardware / Zero Drivers Required)
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    struct SyntheticReading<'a> {
        t_reading: u32,
        sensor_idx: u32,
        reading_id: u32,
        label_orig: &'a str,
        label_user: &'a str,
        unit: &'a str,
        value: f64,
    }

    fn write_c_field(dst: &mut [u8], text: &str) {
        let bytes = text.as_bytes();
        let n = bytes.len().min(dst.len().saturating_sub(1));
        dst[..n].copy_from_slice(&bytes[..n]);
        if !dst.is_empty() {
            dst[n] = 0;
        }
    }

    fn build_synthetic_hwinfo_sm2(
        magic: u32,
        sensors: &[(&str, &str)],
        readings: &[SyntheticReading<'_>],
        reading_elem_size: usize,
    ) -> Vec<u8> {
        let sensor_elem_size = 264usize;
        let sensor_offset = HWINFO_HEADER_SIZE;
        let reading_offset = sensor_offset + sensors.len() * sensor_elem_size;
        let total_len = reading_offset + readings.len() * reading_elem_size;
        let mut buf = vec![0u8; total_len];

        // Header (44 bytes)
        buf[0..4].copy_from_slice(&magic.to_le_bytes());
        buf[4..8].copy_from_slice(&1u32.to_le_bytes()); // dwVersion
        buf[8..12].copy_from_slice(&1u32.to_le_bytes()); // dwRevision
        buf[12..20].copy_from_slice(&1_735_000_000i64.to_le_bytes()); // poll_time
        buf[20..24].copy_from_slice(&(sensor_offset as u32).to_le_bytes());
        buf[24..28].copy_from_slice(&(sensor_elem_size as u32).to_le_bytes());
        buf[28..32].copy_from_slice(&(sensors.len() as u32).to_le_bytes());
        buf[32..36].copy_from_slice(&(reading_offset as u32).to_le_bytes());
        buf[36..40].copy_from_slice(&(reading_elem_size as u32).to_le_bytes());
        buf[40..44].copy_from_slice(&(readings.len() as u32).to_le_bytes());

        // Sensor elements
        for (i, &(orig, user)) in sensors.iter().enumerate() {
            let base = sensor_offset + i * sensor_elem_size;
            buf[base..base + 4].copy_from_slice(&(i as u32).to_le_bytes());
            buf[base + 4..base + 8].copy_from_slice(&0u32.to_le_bytes());
            write_c_field(&mut buf[base + 8..base + 136], orig);
            write_c_field(&mut buf[base + 136..base + 264], user);
        }

        // Reading elements
        for (i, r) in readings.iter().enumerate() {
            let base = reading_offset + i * reading_elem_size;
            buf[base..base + 4].copy_from_slice(&r.t_reading.to_le_bytes());
            buf[base + 4..base + 8].copy_from_slice(&r.sensor_idx.to_le_bytes());
            buf[base + 8..base + 12].copy_from_slice(&r.reading_id.to_le_bytes());
            write_c_field(&mut buf[base + 12..base + 140], r.label_orig);
            write_c_field(&mut buf[base + 140..base + 268], r.label_user);
            write_c_field(&mut buf[base + 268..base + 284], r.unit);
            buf[base + 284..base + 292].copy_from_slice(&r.value.to_le_bytes());
        }

        buf
    }

    #[test]
    fn parses_valid_hwinfo_sm2_fans_and_cpu_temp_filtering_gpu_and_currents() {
        let sensors = [
            ("AMD Ryzen 7 9700X", ""),
            ("ASUS TUF GAMING B850M-PLUS (Nuvoton NCT6701D)", ""),
            ("GPU [#0]: NVIDIA GeForce RTX 5070 Ti", ""),
        ];
        let readings = [
            // Stopped 0 RPM fan (should be sorted AFTER active fans)
            SyntheticReading {
                t_reading: HWINFO_SENSOR_TYPE_FAN,
                sensor_idx: 1,
                reading_id: 100,
                label_orig: "CHA_FAN3",
                label_user: "",
                unit: "RPM",
                value: 0.0,
            },
            // Active CPU fan with custom user label overriding orig
            SyntheticReading {
                t_reading: HWINFO_SENSOR_TYPE_FAN,
                sensor_idx: 1,
                reading_id: 101,
                label_orig: "CPU",
                label_user: "CPU Fan",
                unit: "RPM",
                value: 1185.6,
            },
            // Active Case fan + duplicate entry with lower RPM (should deduplicate & keep max)
            SyntheticReading {
                t_reading: HWINFO_SENSOR_TYPE_FAN,
                sensor_idx: 1,
                reading_id: 102,
                label_orig: "CHA_FAN1",
                label_user: "",
                unit: "RPM",
                value: 940.0,
            },
            SyntheticReading {
                t_reading: HWINFO_SENSOR_TYPE_FAN,
                sensor_idx: 1,
                reading_id: 103,
                label_orig: "cha_fan1",
                label_user: "",
                unit: "RPM",
                value: 810.0,
            },
            // AIO pump exposed as OTHER (8) with unit "RPM"
            SyntheticReading {
                t_reading: 8,
                sensor_idx: 1,
                reading_id: 104,
                label_orig: "AIO Pump",
                label_user: "",
                unit: "RPM",
                value: 2650.0,
            },
            // GPU fan by label (must be excluded)
            SyntheticReading {
                t_reading: HWINFO_SENSOR_TYPE_FAN,
                sensor_idx: 2,
                reading_id: 105,
                label_orig: "GPU Fan1",
                label_user: "",
                unit: "RPM",
                value: 1450.0,
            },
            // GPU fan with generic name under GPU parent sensor (must be excluded)
            SyntheticReading {
                t_reading: HWINFO_SENSOR_TYPE_FAN,
                sensor_idx: 2,
                reading_id: 106,
                label_orig: "Fan 2",
                label_user: "",
                unit: "RPM",
                value: 1480.0,
            },
            // Current reading (tReading = 4, unit = "A") must NOT be parsed as a fan!
            SyntheticReading {
                t_reading: 4,
                sensor_idx: 0,
                reading_id: 107,
                label_orig: "CPU Core Current",
                label_user: "",
                unit: "A",
                value: 48.5,
            },
            // GPU temperature (must NOT be chosen as CPU temp)
            SyntheticReading {
                t_reading: HWINFO_SENSOR_TYPE_TEMP,
                sensor_idx: 2,
                reading_id: 200,
                label_orig: "GPU Temperature",
                label_user: "",
                unit: "°C",
                value: 52.0,
            },
            // Secondary CPU core temp (priority 1)
            SyntheticReading {
                t_reading: HWINFO_SENSOR_TYPE_TEMP,
                sensor_idx: 0,
                reading_id: 201,
                label_orig: "Core #0",
                label_user: "",
                unit: "°C",
                value: 44.0,
            },
            // Primary Ryzen Tctl/Tdie temp (priority 4 -> must win!)
            SyntheticReading {
                t_reading: HWINFO_SENSOR_TYPE_TEMP,
                sensor_idx: 0,
                reading_id: 202,
                label_orig: "CPU (Tctl/Tdie)",
                label_user: "",
                unit: "°C",
                value: 57.5,
            },
        ];

        let buf = build_synthetic_hwinfo_sm2(HWINFO_MAGIC_LE, &sensors, &readings, 316);
        let snap = parse_hwinfo_sm2_bytes(&buf).expect("valid HWiNFO SM2 snapshot");

        assert_eq!(snap.source.as_deref(), Some("HWiNFO64 Shared Memory"));
        assert_eq!(snap.cpu_temp_c, Some(57.5));
        assert_eq!(
            snap.fans,
            vec![
                MotherboardFanTelemetry {
                    name: "CPU Fan".to_string(),
                    rpm: 1186,
                    duty_pct: None,
                },
                MotherboardFanTelemetry {
                    name: "CHA_FAN1".to_string(),
                    rpm: 940,
                    duty_pct: None,
                },
                MotherboardFanTelemetry {
                    name: "AIO Pump".to_string(),
                    rpm: 2650,
                    duty_pct: None,
                },
                MotherboardFanTelemetry {
                    name: "CHA_FAN3".to_string(),
                    rpm: 0,
                    duty_pct: None,
                },
            ]
        );
    }

    #[test]
    fn rejects_invalid_magic_and_truncated_or_malformed_buffers() {
        // Too short for header
        assert!(parse_hwinfo_sm2_bytes(&[0u8; 20]).is_none());

        // Bad magic signature
        let bad_magic = build_synthetic_hwinfo_sm2(
            0xDEAD_BEEF,
            &[],
            &[SyntheticReading {
                t_reading: HWINFO_SENSOR_TYPE_FAN,
                sensor_idx: 0,
                reading_id: 1,
                label_orig: "CPU Fan",
                label_user: "",
                unit: "RPM",
                value: 1000.0,
            }],
            316,
        );
        assert!(parse_hwinfo_sm2_bytes(&bad_magic).is_none());

        // Truncated reading payload
        let valid = build_synthetic_hwinfo_sm2(
            HWINFO_MAGIC_LE,
            &[],
            &[SyntheticReading {
                t_reading: HWINFO_SENSOR_TYPE_FAN,
                sensor_idx: 0,
                reading_id: 1,
                label_orig: "CPU Fan",
                label_user: "",
                unit: "RPM",
                value: 1000.0,
            }],
            316,
        );
        assert!(parse_hwinfo_sm2_bytes(&valid[..valid.len() - 10]).is_none());

        // Element size below minimum bound (< 312)
        let mut small_elem = valid.clone();
        small_elem[36..40].copy_from_slice(&280u32.to_le_bytes());
        assert!(parse_hwinfo_sm2_bytes(&small_elem).is_none());

        // Reading count above maximum safety bound (> 4096)
        let mut huge_count = valid;
        huge_count[40..44].copy_from_slice(&5000u32.to_le_bytes());
        assert!(parse_hwinfo_sm2_bytes(&huge_count).is_none());
    }

    #[test]
    fn supports_alternate_magic_fahrenheit_conversion_and_caps_at_12_fans() {
        let mut readings = Vec::new();
        for i in 0..16 {
            readings.push(SyntheticReading {
                t_reading: HWINFO_SENSOR_TYPE_FAN,
                sensor_idx: 0,
                reading_id: i as u32,
                label_orig: Box::leak(format!("CHA_FAN{}", i + 1).into_boxed_str()),
                label_user: "",
                unit: "RPM",
                value: 800.0 + (i as f64) * 50.0,
            });
        }
        readings.push(SyntheticReading {
            t_reading: HWINFO_SENSOR_TYPE_TEMP,
            sensor_idx: 0,
            reading_id: 99,
            label_orig: "CPU Package",
            label_user: "",
            unit: "°F",
            value: 140.0, // 60.0°C
        });

        let buf = build_synthetic_hwinfo_sm2(HWINFO_MAGIC_BE, &[], &readings, 312);
        let snap = parse_hwinfo_sm2_bytes(&buf).expect("valid alternate-magic buffer");
        assert_eq!(snap.fans.len(), 12);
        assert_eq!(snap.fans[0].name, "CHA_FAN1");
        assert_eq!(snap.fans[0].rpm, 800);
        let temp = snap.cpu_temp_c.expect("converted CPU temp");
        assert!((temp - 60.0).abs() < 0.01);
    }

    #[test]
    fn live_reader_polls_and_drops_safely_without_drivers() {
        let mut reader = MotherboardFanReader::new();
        let snap = reader.poll(true);
        assert!(snap.fans.len() <= MAX_FANS);
        for fan in &snap.fans {
            assert!(!fan.name.is_empty());
            assert!(fan.rpm <= MAX_FAN_RPM as u32);
        }
        if !snap.fans.is_empty() {
            assert!(snap.source.is_some());
        }
        // Second non-forced poll exercises the fast idle / cached path cleanly.
        let _ = reader.poll(false);
    }

    #[test]
    fn merge_pawnio_and_usermode_respects_priority_and_partial_fallbacks() {
        let usermode = MotherboardSensorsSnapshot {
            fans: vec![MotherboardFanTelemetry {
                name: "CHA_FAN1".to_string(),
                rpm: 950,
                duty_pct: None,
            }],
            idle_headers: vec!["CHA_FAN3".to_string()],
            cpu_temp_c: Some(52.0),
            source: Some("HWiNFO64 Shared Memory".to_string()),
        };

        // 1. PawnIO disabled / unavailable -> pure user-mode passes through
        assert_eq!(
            merge_pawnio_and_usermode(None, usermode.clone()),
            usermode
        );

        // 2. Full PawnIO readings override user-mode completely (preserving duty_pct & idle_headers)
        let full_pawnio = MotherboardSensorsSnapshot {
            fans: vec![MotherboardFanTelemetry {
                name: "AIO_PUMP".to_string(),
                rpm: 1420,
                duty_pct: Some(46),
            }],
            idle_headers: vec!["CPU_FAN".to_string(), "CPU_OPT".to_string()],
            cpu_temp_c: Some(58.5),
            source: Some("PawnIO".to_string()),
        };
        assert_eq!(
            merge_pawnio_and_usermode(Some(full_pawnio.clone()), usermode.clone()),
            full_pawnio
        );

        // 3. Partial PawnIO (CPU temp only) keeps user-mode fans + PawnIO CPU temp
        let cpu_only_pawnio = MotherboardSensorsSnapshot {
            fans: Vec::new(),
            idle_headers: Vec::new(),
            cpu_temp_c: Some(61.0),
            source: Some("PawnIO".to_string()),
        };
        let merged = merge_pawnio_and_usermode(Some(cpu_only_pawnio), usermode);
        assert_eq!(merged.fans.len(), 1);
        assert_eq!(merged.fans[0].name, "CHA_FAN1");
        assert_eq!(merged.idle_headers, vec!["CHA_FAN3".to_string()]);
        assert_eq!(merged.cpu_temp_c, Some(61.0));
        assert_eq!(merged.source.as_deref(), Some("HWiNFO64 Shared Memory"));

        // 4. PawnIO with idle headers only (no spinning fans) preserves idle_headers when usermode is empty
        let idle_only_pawnio = MotherboardSensorsSnapshot {
            fans: Vec::new(),
            idle_headers: vec!["CPU_FAN".to_string(), "CHA_FAN3".to_string()],
            cpu_temp_c: Some(44.0),
            source: Some("PawnIO".to_string()),
        };
        let merged_idle = merge_pawnio_and_usermode(
            Some(idle_only_pawnio.clone()),
            MotherboardSensorsSnapshot::default(),
        );
        assert_eq!(merged_idle, idle_only_pawnio);
    }
}
