//! Pure user-mode read-only ASUS BIOS Q-Fan policy and curve reader.
//!
//! Queries the standard Windows `root\wmi` class `ASUSManagement`
//! (`ACPI\PNP0C14\AsusMbSwInterface_0`, backed by Microsoft's inbox signed
//! `wmiacpi.sys` driver — zero custom Ring-0 drivers, zero subprocesses,
//! and strictly read-only `Get*` WMI methods only).
//!
//! Supported read-only WMI methods:
//! - `GetFanPolicy(FanType: UInt8)` -> `ErrorCode`, `Mode`, `Profile`, `Source`, `LowLimit`
//! - `GetManualFanCurvePro(FanType: UInt8, Mode: String)` -> 8 temperature/duty points
//! - `GetManualFanCurve(FanType: UInt8, Mode: String)` -> 3-point fallback for older boards
//!
//! Gracefully returns an empty `Vec` on non-ASUS boards, missing `ASUSManagement`,
//! or `WBEM_E_ACCESS_DENIED` without panicking or emitting error spam.

use std::collections::HashSet;

use windows::Win32::Foundation::{RPC_E_CHANGED_MODE, S_FALSE, S_OK};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx,
    CoSetProxyBlanket, CoUninitialize, EOAC_NONE, RPC_C_AUTHN_LEVEL_PKT_PRIVACY,
    RPC_C_IMP_LEVEL_IMPERSONATE,
};
use windows::Win32::System::Wmi::{
    CIM_SINT8, CIM_SINT16, CIM_SINT32, CIM_UINT8, CIM_UINT16, CIM_UINT32, IEnumWbemClassObject,
    IWbemClassObject, IWbemLocator, IWbemObjectAccess, IWbemServices, WBEM_FLAG_FORWARD_ONLY,
    WBEM_FLAG_RETURN_IMMEDIATELY, WBEM_GENERIC_FLAG_TYPE, WbemLocator,
};
use windows::core::{BSTR, Interface, PCWSTR, w};

const RPC_C_AUTHN_WINNT: u32 = 10;
const RPC_C_AUTHZ_NONE: u32 = 0;
const WMI_NEXT_TIMEOUT_MS: i32 = 2000;
const MAX_FAN_TYPE_ID: u8 = 7;

/// Single temperature (°C) to PWM/DC duty (%) control point on a BIOS fan curve.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FanCurvePoint {
    pub temp_c: u8,
    pub duty_pct: u8,
}

/// Read-only BIOS Q-Fan policy and optional curve points for one motherboard fan header.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BiosFanProfile {
    pub header_id: u8,
    pub name: String,
    pub mode: String,
    pub profile: String,
    pub temp_source: String,
    pub low_limit_rpm: u32,
    pub curve_points: Vec<FanCurvePoint>,
}

// ---------------------------------------------------------------------------
// Pure-Rust Mapping & Curve Normalization Helpers
// ---------------------------------------------------------------------------

/// Map an ASUS `ASUSManagement` `FanType` numeric index to its motherboard header label.
pub fn fan_type_header_name(header_id: u8) -> String {
    match header_id {
        0 => "CPU_FAN".to_string(),
        1 => "CHA_FAN1".to_string(),
        2 => "CHA_FAN2".to_string(),
        3 => "CHA_FAN3".to_string(),
        4 => "CHA_FAN4".to_string(),
        5 => "AIO_PUMP".to_string(),
        6 => "W_PUMP+".to_string(),
        7 => "CPU_OPT".to_string(),
        other => format!("FAN_{other}"),
    }
}

/// Resolve the BIOS temperature source string, defaulting `FanType=0` (`CPU_FAN`) to `"CPU"`
/// when the motherboard firmware returns an empty string.
pub fn resolve_temp_source(header_id: u8, raw_source: &str) -> String {
    let trimmed = raw_source.trim();
    if trimmed.is_empty() {
        if header_id == 0 {
            "CPU".to_string()
        } else {
            String::new()
        }
    } else {
        trimmed.to_string()
    }
}

/// Select the `Mode` argument passed to read-only `GetManualFanCurvePro` / `GetManualFanCurve`.
/// Falls back to `"PWM"` when the BIOS policy reports an empty mode or `"AUTO"`.
pub fn curve_query_mode(policy_mode: &str) -> &str {
    let trimmed = policy_mode.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("AUTO") {
        "PWM"
    } else {
        trimmed
    }
}

/// Normalize and validate raw `(temp_c, duty_pct)` points returned by BIOS WMI.
///
/// - Rejects empty slices or all-zero dummy duty tables (common on preset-managed chassis headers).
/// - Keeps only valid temperatures in `1..=120` °C and clamps duties into `0..=100` %.
/// - Sorts ascending by temperature and deduplicates identical temperatures (keeping max duty).
/// - Collapses redundant intermediate trailing `100%` points while preserving both the first
///   `100%` inflection point and the final endpoint so the curve plateau remains accurate.
pub fn normalize_curve_points(raw: &[(u8, u8)]) -> Vec<FanCurvePoint> {
    if raw.is_empty() {
        return Vec::new();
    }

    let mut filtered: Vec<FanCurvePoint> = raw
        .iter()
        .filter(|&&(temp, _)| (1..=120).contains(&temp))
        .map(|&(temp, duty)| FanCurvePoint {
            temp_c: temp,
            duty_pct: duty.min(100),
        })
        .collect();

    if filtered.is_empty() || filtered.iter().all(|pt| pt.duty_pct == 0) {
        return Vec::new();
    }

    filtered.sort_by_key(|pt| pt.temp_c);

    let mut deduped: Vec<FanCurvePoint> = Vec::with_capacity(filtered.len());
    for pt in filtered {
        if let Some(last) = deduped.last_mut() {
            if last.temp_c == pt.temp_c {
                last.duty_pct = last.duty_pct.max(pt.duty_pct);
                continue;
            }
        }
        deduped.push(pt);
    }

    // Preserve the first 100% point and the final endpoint when consecutive trailing
    // points all sit at 100% duty, dropping redundant intermediate plateau points.
    let mut first_trailing_full = deduped.len();
    while first_trailing_full > 0 && deduped[first_trailing_full - 1].duty_pct == 100 {
        first_trailing_full -= 1;
    }
    if deduped.len().saturating_sub(first_trailing_full) > 2 {
        let last = deduped[deduped.len() - 1].clone();
        deduped.truncate(first_trailing_full + 1);
        deduped.push(last);
    }

    deduped
}

/// Linearly interpolate expected fan duty (%) at a given temperature (°C) along normalized curve points.
pub fn sample_curve_duty(points: &[FanCurvePoint], temp_c: f32) -> Option<f32> {
    let first = points.first()?;
    let last = points.last()?;
    if temp_c <= first.temp_c as f32 {
        return Some(first.duty_pct as f32);
    }
    if temp_c >= last.temp_c as f32 {
        return Some(last.duty_pct as f32);
    }
    for pair in points.windows(2) {
        let a = &pair[0];
        let b = &pair[1];
        let t0 = a.temp_c as f32;
        let t1 = b.temp_c as f32;
        if temp_c >= t0 && temp_c <= t1 {
            let span = (t1 - t0).max(0.001);
            let frac = ((temp_c - t0) / span).clamp(0.0, 1.0);
            let d0 = a.duty_pct as f32;
            let d1 = b.duty_pct as f32;
            return Some(d0 + (d1 - d0) * frac);
        }
    }
    Some(last.duty_pct as f32)
}

/// Natural ordering key for motherboard cooling headers:
/// `AIO_PUMP` -> `W_PUMP+` -> `CPU_FAN` -> `CPU_OPT` -> `CHA_FAN1..` -> `FAN_1..` -> others.
pub(crate) fn fan_header_sort_key(name: &str) -> (u8, u32, String) {
    let upper = name.trim().to_ascii_uppercase();
    let numeric_suffix = upper
        .rsplit(|c: char| !c.is_ascii_digit())
        .next()
        .and_then(|digits| (!digits.is_empty()).then(|| digits.parse::<u32>().ok()).flatten())
        .unwrap_or(u32::MAX);

    let rank = if upper == "AIO_PUMP" || (upper.contains("AIO") && upper.contains("PUMP")) {
        0
    } else if upper.starts_with("W_PUMP") || upper.contains("WATER_PUMP") {
        1
    } else if upper == "CPU_FAN" || upper == "CPU" {
        2
    } else if upper == "CPU_OPT" {
        3
    } else if upper.starts_with("CHA_FAN") || upper.starts_with("SYS_FAN") {
        4
    } else if upper.starts_with("FAN_") {
        5
    } else {
        6
    };

    (rank, numeric_suffix, upper)
}

/// Merge pure user-mode ASUS WMI BIOS Q-Fan profiles with optional read-only SuperIO
/// SmartFan IV hardware profiles.
///
/// - Matches headers case-insensitively by `name` (e.g. `CPU_FAN`, `CHA_FAN1`, `AIO_PUMP`).
/// - When both sources provide the same header:
///   - Keeps WMI `mode`, `profile`, `temp_source` (falling back to SuperIO when empty), and
///     `low_limit_rpm`.
///   - Keeps WMI `curve_points` when non-empty and at least as detailed as SuperIO
///     (e.g. 8-point `CPU_FAN` curve); otherwise fills in SuperIO's real hardware SmartFan IV
///     curve points (fixing chassis headers whose WMI curves are empty in `STANDARD` mode).
/// - Appends headers exposed only by SuperIO (such as `AIO_PUMP`) with guaranteed-unique
///   `header_id` values so UI keyed lists never collide.
/// - Sorts the merged list in natural cooling priority order (`AIO_PUMP` / `W_PUMP+` /
///   `CPU_FAN` / `CPU_OPT` first, then `CHA_FAN1..`, then any others).
pub fn merge_bios_and_superio_profiles(
    wmi: Vec<BiosFanProfile>,
    superio: Vec<BiosFanProfile>,
) -> Vec<BiosFanProfile> {
    let mut merged = wmi;
    let mut used_ids: HashSet<u8> = merged.iter().map(|p| p.header_id).collect();
    let mut next_synthetic_id: u8 = 100;

    for mut sio in superio {
        if let Some(existing) = merged
            .iter_mut()
            .find(|p| p.name.eq_ignore_ascii_case(&sio.name))
        {
            if existing.mode.trim().is_empty() && !sio.mode.trim().is_empty() {
                existing.mode = sio.mode;
            }
            if existing.profile.trim().is_empty() && !sio.profile.trim().is_empty() {
                existing.profile = sio.profile;
            }
            if existing.temp_source.trim().is_empty() && !sio.temp_source.trim().is_empty() {
                existing.temp_source = sio.temp_source;
            }
            let wmi_max_t = existing.curve_points.last().map(|p| p.temp_c).unwrap_or(0);
            let sio_max_t = sio.curve_points.last().map(|p| p.temp_c).unwrap_or(0);
            let keep_wmi_curve = !existing.curve_points.is_empty()
                && (existing.curve_points.len() > sio.curve_points.len()
                    || (existing.curve_points.len() == sio.curve_points.len()
                        && wmi_max_t >= sio_max_t));
            if !keep_wmi_curve && !sio.curve_points.is_empty() {
                existing.curve_points = sio.curve_points;
            }
        } else {
            if used_ids.contains(&sio.header_id) {
                for _ in 0..=u8::MAX {
                    if !used_ids.contains(&next_synthetic_id) {
                        break;
                    }
                    next_synthetic_id = next_synthetic_id.wrapping_add(1);
                }
                sio.header_id = next_synthetic_id;
                next_synthetic_id = next_synthetic_id.wrapping_add(1);
            }
            used_ids.insert(sio.header_id);
            merged.push(sio);
        }
    }

    merged.sort_by_key(|p| fan_header_sort_key(&p.name));
    merged
}

// ---------------------------------------------------------------------------
// Pure User-Mode Win32 COM/WMI Read-Only Reader (`root\wmi\ASUSManagement`)
// ---------------------------------------------------------------------------

struct ComGuard {
    owned: bool,
}

impl ComGuard {
    fn init() -> Option<Self> {
        unsafe {
            let hr = CoInitializeEx(None, COINIT_MULTITHREADED);
            if hr == S_OK || hr == S_FALSE {
                Some(Self { owned: true })
            } else if hr == RPC_E_CHANGED_MODE {
                Some(Self { owned: false })
            } else {
                None
            }
        }
    }
}

impl Drop for ComGuard {
    fn drop(&mut self) {
        if self.owned {
            unsafe {
                CoUninitialize();
            }
        }
    }
}

fn connect_root_wmi() -> Option<IWbemServices> {
    unsafe {
        let locator: IWbemLocator =
            CoCreateInstance(&WbemLocator, None, CLSCTX_INPROC_SERVER).ok()?;
        let ns = BSTR::from("root\\wmi");
        let empty = BSTR::new();
        let services = locator
            .ConnectServer(&ns, &empty, &empty, &empty, 0, &empty, None)
            .ok()?;

        let _ = CoSetProxyBlanket(
            &services,
            RPC_C_AUTHN_WINNT,
            RPC_C_AUTHZ_NONE,
            PCWSTR::null(),
            RPC_C_AUTHN_LEVEL_PKT_PRIVACY,
            RPC_C_IMP_LEVEL_IMPERSONATE,
            None,
            EOAC_NONE,
        );

        Some(services)
    }
}

pub(crate) fn read_wmi_string(access: &IWbemObjectAccess, prop_name: PCWSTR) -> Option<String> {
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

fn read_wmi_u32(access: &IWbemObjectAccess, prop_name: PCWSTR) -> Option<u32> {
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
        match num_bytes {
            1 => Some(buf[0] as u32),
            2 => Some(u16::from_le_bytes([buf[0], buf[1]]) as u32),
            4 => Some(u32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]])),
            8 => Some(u64::from_le_bytes(buf) as u32),
            _ => None,
        }
    }
}

fn read_wmi_u8(access: &IWbemObjectAccess, prop_name: PCWSTR) -> Option<u8> {
    let val = read_wmi_u32(access, prop_name)?;
    u8::try_from(val).ok()
}

fn write_wmi_u8(access: &IWbemObjectAccess, prop_name: PCWSTR, value: u8) -> Option<()> {
    unsafe {
        let mut cim_type = 0i32;
        let mut handle = 0i32;
        access
            .GetPropertyHandle(prop_name, &mut cim_type, &mut handle)
            .ok()?;

        if cim_type == CIM_UINT8.0 || cim_type == CIM_SINT8.0 {
            access.WritePropertyValue(handle, &[value]).ok()?;
        } else if cim_type == CIM_UINT16.0 || cim_type == CIM_SINT16.0 {
            access
                .WritePropertyValue(handle, &(value as u16).to_le_bytes())
                .ok()?;
        } else if cim_type == CIM_UINT32.0 || cim_type == CIM_SINT32.0 {
            access.WriteDWORD(handle, value as u32).ok()?;
        } else {
            access.WritePropertyValue(handle, &[value]).ok()?;
        }
        Some(())
    }
}

fn write_wmi_string(access: &IWbemObjectAccess, prop_name: PCWSTR, value: &str) -> Option<()> {
    unsafe {
        let mut cim_type = 0i32;
        let mut handle = 0i32;
        access
            .GetPropertyHandle(prop_name, &mut cim_type, &mut handle)
            .ok()?;

        let mut bytes: Vec<u8> = Vec::with_capacity((value.len() + 1) * 2);
        for unit in value.encode_utf16().chain(std::iter::once(0u16)) {
            bytes.extend_from_slice(&unit.to_le_bytes());
        }
        access.WritePropertyValue(handle, &bytes).ok()?;
        Some(())
    }
}

fn find_asus_management_object_path(services: &IWbemServices) -> Option<String> {
    unsafe {
        let wql = BSTR::from("WQL");
        let query = BSTR::from("SELECT InstanceName FROM ASUSManagement");
        let flags = WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY;
        let enumerator: IEnumWbemClassObject = services.ExecQuery(&wql, &query, flags, None).ok()?;
        let _ = CoSetProxyBlanket(
            &enumerator,
            RPC_C_AUTHN_WINNT,
            RPC_C_AUTHZ_NONE,
            PCWSTR::null(),
            RPC_C_AUTHN_LEVEL_PKT_PRIVACY,
            RPC_C_IMP_LEVEL_IMPERSONATE,
            None,
            EOAC_NONE,
        );

        let mut objects: [Option<IWbemClassObject>; 4] = Default::default();
        let mut returned = 0u32;
        let hr = enumerator.Next(WMI_NEXT_TIMEOUT_MS, &mut objects, &mut returned);
        if hr.is_err() || returned == 0 {
            return None;
        }

        let count = (returned as usize).min(objects.len());
        for obj in objects[..count].iter().flatten() {
            let Ok(access) = obj.cast::<IWbemObjectAccess>() else {
                continue;
            };
            if let Some(instance_name) = read_wmi_string(&access, w!("InstanceName")) {
                let escaped = instance_name.replace('\\', "\\\\").replace('"', "\\\"");
                return Some(format!("ASUSManagement.InstanceName=\"{escaped}\""));
            }
        }
        None
    }
}

fn spawn_method_in_params(
    class_obj: &IWbemClassObject,
    method_name: PCWSTR,
) -> Option<IWbemClassObject> {
    unsafe {
        let mut in_sig: Option<IWbemClassObject> = None;
        class_obj
            .GetMethod(method_name, 0, &mut in_sig, std::ptr::null_mut())
            .ok()?;
        in_sig?.SpawnInstance(0).ok()
    }
}

fn exec_readonly_method(
    services: &IWbemServices,
    obj_path: &BSTR,
    method_name: &str,
    in_params: &IWbemClassObject,
) -> Option<IWbemObjectAccess> {
    // Safety guardrail: strictly allow only read-only Get* queries.
    debug_assert!(method_name.starts_with("Get"));
    if !method_name.starts_with("Get") {
        return None;
    }

    unsafe {
        let method_bstr = BSTR::from(method_name);
        let mut out_params: Option<IWbemClassObject> = None;
        services
            .ExecMethod(
                obj_path,
                &method_bstr,
                WBEM_GENERIC_FLAG_TYPE(0),
                None,
                in_params,
                Some(&mut out_params),
                None,
            )
            .ok()?;
        out_params?.cast::<IWbemObjectAccess>().ok()
    }
}

struct RawFanPolicy {
    mode: String,
    profile: String,
    source: String,
    low_limit_rpm: u32,
}

fn query_fan_policy(
    services: &IWbemServices,
    class_obj: &IWbemClassObject,
    obj_path: &BSTR,
    fan_type: u8,
) -> Option<RawFanPolicy> {
    let in_params = spawn_method_in_params(class_obj, w!("GetFanPolicy"))?;
    let in_access = in_params.cast::<IWbemObjectAccess>().ok()?;
    write_wmi_u8(&in_access, w!("FanType"), fan_type)?;

    let out = exec_readonly_method(services, obj_path, "GetFanPolicy", &in_params)?;
    let error_code = read_wmi_u32(&out, w!("ErrorCode"))?;
    if error_code != 0 {
        return None;
    }

    let mode = read_wmi_string(&out, w!("Mode")).unwrap_or_default();
    let profile = read_wmi_string(&out, w!("Profile")).unwrap_or_default();
    let source = read_wmi_string(&out, w!("Source")).unwrap_or_default();
    let low_limit_rpm = read_wmi_u32(&out, w!("LowLimit")).unwrap_or(0);

    Some(RawFanPolicy {
        mode,
        profile,
        source,
        low_limit_rpm,
    })
}

fn query_manual_fan_curve_pro(
    services: &IWbemServices,
    class_obj: &IWbemClassObject,
    obj_path: &BSTR,
    fan_type: u8,
    mode: &str,
) -> Option<Vec<FanCurvePoint>> {
    let in_params = spawn_method_in_params(class_obj, w!("GetManualFanCurvePro"))?;
    let in_access = in_params.cast::<IWbemObjectAccess>().ok()?;
    write_wmi_u8(&in_access, w!("FanType"), fan_type)?;
    write_wmi_string(&in_access, w!("Mode"), mode)?;

    let out = exec_readonly_method(services, obj_path, "GetManualFanCurvePro", &in_params)?;
    let error_code = read_wmi_u32(&out, w!("ErrorCode"))?;
    if error_code != 0 {
        return None;
    }

    let point_props: [(PCWSTR, PCWSTR); 8] = [
        (w!("Point1Temp"), w!("Point1Duty")),
        (w!("Point2Temp"), w!("Point2Duty")),
        (w!("Point3Temp"), w!("Point3Duty")),
        (w!("Point4Temp"), w!("Point4Duty")),
        (w!("Point5Temp"), w!("Point5Duty")),
        (w!("Point6Temp"), w!("Point6Duty")),
        (w!("Point7Temp"), w!("Point7Duty")),
        (w!("Point8Temp"), w!("Point8Duty")),
    ];

    let mut raw = Vec::with_capacity(8);
    for (temp_prop, duty_prop) in point_props {
        if let (Some(t), Some(d)) = (read_wmi_u8(&out, temp_prop), read_wmi_u8(&out, duty_prop)) {
            raw.push((t, d));
        }
    }

    Some(normalize_curve_points(&raw))
}

fn query_manual_fan_curve_legacy(
    services: &IWbemServices,
    class_obj: &IWbemClassObject,
    obj_path: &BSTR,
    fan_type: u8,
    mode: &str,
) -> Option<Vec<FanCurvePoint>> {
    let in_params = spawn_method_in_params(class_obj, w!("GetManualFanCurve"))?;
    let in_access = in_params.cast::<IWbemObjectAccess>().ok()?;
    write_wmi_u8(&in_access, w!("FanType"), fan_type)?;
    write_wmi_string(&in_access, w!("Mode"), mode)?;

    let out = exec_readonly_method(services, obj_path, "GetManualFanCurve", &in_params)?;
    let error_code = read_wmi_u32(&out, w!("ErrorCode"))?;
    if error_code != 0 {
        return None;
    }

    let point_props: [(PCWSTR, PCWSTR); 3] = [
        (w!("LowTemp"), w!("LowDuty")),
        (w!("MidTemp"), w!("MidDuty")),
        (w!("HighTemp"), w!("HighDuty")),
    ];

    let mut raw = Vec::with_capacity(3);
    for (temp_prop, duty_prop) in point_props {
        if let (Some(t), Some(d)) = (read_wmi_u8(&out, temp_prop), read_wmi_u8(&out, duty_prop)) {
            raw.push((t, d));
        }
    }

    Some(normalize_curve_points(&raw))
}

fn read_bios_fan_profiles_inner() -> Vec<BiosFanProfile> {
    let Some(services) = connect_root_wmi() else {
        return Vec::new();
    };
    let Some(obj_path_str) = find_asus_management_object_path(&services) else {
        return Vec::new();
    };

    let class_obj = unsafe {
        let class_name = BSTR::from("ASUSManagement");
        let mut obj: Option<IWbemClassObject> = None;
        if services
            .GetObject(
                &class_name,
                WBEM_GENERIC_FLAG_TYPE(0),
                None,
                Some(&mut obj),
                None,
            )
            .is_err()
        {
            return Vec::new();
        }
        match obj {
            Some(c) => c,
            None => return Vec::new(),
        }
    };

    let obj_path = BSTR::from(obj_path_str.as_str());
    let mut profiles = Vec::new();

    for fan_type in 0..=MAX_FAN_TYPE_ID {
        let Some(policy) = query_fan_policy(&services, &class_obj, &obj_path, fan_type) else {
            continue;
        };

        let mode_arg = curve_query_mode(&policy.mode);
        let curve_points =
            query_manual_fan_curve_pro(&services, &class_obj, &obj_path, fan_type, mode_arg)
                .or_else(|| {
                    query_manual_fan_curve_legacy(
                        &services, &class_obj, &obj_path, fan_type, mode_arg,
                    )
                })
                .unwrap_or_default();

        profiles.push(BiosFanProfile {
            header_id: fan_type,
            name: fan_type_header_name(fan_type),
            mode: policy.mode,
            profile: policy.profile,
            temp_source: resolve_temp_source(fan_type, &policy.source),
            low_limit_rpm: policy.low_limit_rpm,
            curve_points,
        });
    }

    profiles
}

/// Read all available ASUS BIOS Q-Fan header policies and curve points via pure user-mode WMI.
///
/// Safe to call from any thread. Returns an empty `Vec` gracefully on non-ASUS systems,
/// missing `ASUSManagement` WMI provider, or insufficient WMI permissions.
pub fn read_bios_fan_profiles() -> Vec<BiosFanProfile> {
    let Some(_com_guard) = ComGuard::init() else {
        return Vec::new();
    };
    // Ensure all COM/WMI interfaces created inside drop before `ComGuard` calls `CoUninitialize`.
    read_bios_fan_profiles_inner()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fan_type_header_name_maps_known_and_fallback_headers() {
        assert_eq!(fan_type_header_name(0), "CPU_FAN");
        assert_eq!(fan_type_header_name(1), "CHA_FAN1");
        assert_eq!(fan_type_header_name(2), "CHA_FAN2");
        assert_eq!(fan_type_header_name(3), "CHA_FAN3");
        assert_eq!(fan_type_header_name(4), "CHA_FAN4");
        assert_eq!(fan_type_header_name(5), "AIO_PUMP");
        assert_eq!(fan_type_header_name(6), "W_PUMP+");
        assert_eq!(fan_type_header_name(7), "CPU_OPT");
        assert_eq!(fan_type_header_name(9), "FAN_9");
    }

    #[test]
    fn resolve_temp_source_defaults_cpu_fan_empty_to_cpu() {
        assert_eq!(resolve_temp_source(0, ""), "CPU");
        assert_eq!(resolve_temp_source(0, "   "), "CPU");
        assert_eq!(resolve_temp_source(0, "CPU Package"), "CPU Package");
        assert_eq!(resolve_temp_source(1, ""), "");
        assert_eq!(resolve_temp_source(1, " CPU "), "CPU");
        assert_eq!(resolve_temp_source(2, "Motherboard"), "Motherboard");
    }

    #[test]
    fn curve_query_mode_falls_back_to_pwm_for_auto_or_empty() {
        assert_eq!(curve_query_mode(""), "PWM");
        assert_eq!(curve_query_mode("   "), "PWM");
        assert_eq!(curve_query_mode("AUTO"), "PWM");
        assert_eq!(curve_query_mode("auto"), "PWM");
        assert_eq!(curve_query_mode("PWM"), "PWM");
        assert_eq!(curve_query_mode("DC"), "DC");
    }

    #[test]
    fn normalize_curve_points_rejects_empty_and_all_zero_dummy_curves() {
        assert!(normalize_curve_points(&[]).is_empty());
        assert!(normalize_curve_points(&[(0, 0), (0, 0), (0, 0)]).is_empty());
        // Typical ASUS Standard preset dummy points on chassis headers
        let dummy = [
            (20, 0),
            (30, 0),
            (40, 0),
            (50, 0),
            (60, 0),
            (67, 0),
            (70, 0),
            (100, 0),
        ];
        assert!(normalize_curve_points(&dummy).is_empty());
        // Invalid temperatures outside 1..=120 are discarded
        assert!(normalize_curve_points(&[(0, 50), (150, 80)]).is_empty());
    }

    #[test]
    fn normalize_curve_points_preserves_live_asus_pro_curve_and_plateau() {
        let raw = [
            (20, 20),
            (30, 26),
            (40, 34),
            (50, 45),
            (60, 60),
            (67, 80),
            (70, 100),
            (100, 100),
        ];
        let norm = normalize_curve_points(&raw);
        assert_eq!(norm.len(), 8);
        assert_eq!(norm[0], FanCurvePoint { temp_c: 20, duty_pct: 20 });
        assert_eq!(norm[5], FanCurvePoint { temp_c: 67, duty_pct: 80 });
        assert_eq!(norm[6], FanCurvePoint { temp_c: 70, duty_pct: 100 });
        assert_eq!(norm[7], FanCurvePoint { temp_c: 100, duty_pct: 100 });
    }

    #[test]
    fn normalize_curve_points_sorts_dedups_clamps_and_collapses_extra_100_tail() {
        let raw = [
            (60, 55),
            (20, 20),
            (40, 35),
            (40, 42),  // duplicate temp -> keep higher duty (42)
            (70, 120), // clamped to 100
            (80, 100), // intermediate 100% plateau point -> collapsed
            (90, 100), // intermediate 100% plateau point -> collapsed
            (100, 100),
            (0, 99),   // invalid temp -> dropped
            (130, 99), // invalid temp -> dropped
        ];
        let norm = normalize_curve_points(&raw);
        assert_eq!(
            norm,
            vec![
                FanCurvePoint { temp_c: 20, duty_pct: 20 },
                FanCurvePoint { temp_c: 40, duty_pct: 42 },
                FanCurvePoint { temp_c: 60, duty_pct: 55 },
                FanCurvePoint { temp_c: 70, duty_pct: 100 },
                FanCurvePoint { temp_c: 100, duty_pct: 100 },
            ]
        );
    }

    #[test]
    fn sample_curve_duty_interpolates_and_clamps_endpoints() {
        let pts = vec![
            FanCurvePoint { temp_c: 20, duty_pct: 20 },
            FanCurvePoint { temp_c: 60, duty_pct: 60 },
            FanCurvePoint { temp_c: 70, duty_pct: 100 },
            FanCurvePoint { temp_c: 100, duty_pct: 100 },
        ];
        assert_eq!(sample_curve_duty(&[], 45.0), None);
        assert_eq!(sample_curve_duty(&pts, 10.0), Some(20.0));
        assert_eq!(sample_curve_duty(&pts, 40.0), Some(40.0));
        assert_eq!(sample_curve_duty(&pts, 65.0), Some(80.0));
        assert_eq!(sample_curve_duty(&pts, 110.0), Some(100.0));
    }

    #[test]
    fn merge_bios_and_superio_preserves_cpu_8pt_fills_chassis_and_appends_aio_pump() {
        let cpu_wmi_curve: Vec<FanCurvePoint> = [
            (20, 20),
            (30, 26),
            (40, 34),
            (50, 45),
            (60, 60),
            (67, 80),
            (70, 100),
            (100, 100),
        ]
        .into_iter()
        .map(|(temp_c, duty_pct)| FanCurvePoint { temp_c, duty_pct })
        .collect();

        let wmi = vec![
            BiosFanProfile {
                header_id: 0,
                name: "CPU_FAN".to_string(),
                mode: "PWM".to_string(),
                profile: "MANUAL".to_string(),
                temp_source: "CPU".to_string(),
                low_limit_rpm: 200,
                curve_points: cpu_wmi_curve.clone(),
            },
            BiosFanProfile {
                header_id: 1,
                name: "CHA_FAN1".to_string(),
                mode: "PWM".to_string(),
                profile: "STANDARD".to_string(),
                temp_source: String::new(),
                low_limit_rpm: 200,
                curve_points: Vec::new(),
            },
            BiosFanProfile {
                header_id: 2,
                name: "CHA_FAN2".to_string(),
                mode: "PWM".to_string(),
                profile: "STANDARD".to_string(),
                temp_source: "CPU".to_string(),
                low_limit_rpm: 200,
                curve_points: Vec::new(),
            },
            BiosFanProfile {
                header_id: 3,
                name: "CHA_FAN3".to_string(),
                mode: "PWM".to_string(),
                profile: "STANDARD".to_string(),
                temp_source: "CPU".to_string(),
                low_limit_rpm: 200,
                curve_points: Vec::new(),
            },
        ];

        let mk_pts = |raw: &[(u8, u8)]| -> Vec<FanCurvePoint> { normalize_curve_points(raw) };
        let full_pwm_pts = [
            (20, 20),
            (30, 26),
            (40, 34),
            (50, 45),
            (60, 60),
            (67, 80),
            (70, 100),
            (100, 100),
        ];
        let full_dc_pts = [
            (20, 60),
            (30, 63),
            (40, 67),
            (50, 73),
            (58, 81),
            (65, 90),
            (70, 100),
            (100, 100),
        ];
        let superio = vec![
            BiosFanProfile {
                header_id: 100,
                name: "CHA_FAN1".to_string(),
                mode: "PWM".to_string(),
                profile: "SMARTFAN".to_string(),
                temp_source: "CPU".to_string(),
                low_limit_rpm: 0,
                curve_points: mk_pts(&full_pwm_pts),
            },
            BiosFanProfile {
                header_id: 101,
                name: "CPU_FAN".to_string(),
                mode: "PWM".to_string(),
                profile: "SMARTFAN".to_string(),
                temp_source: "CPU".to_string(),
                low_limit_rpm: 0,
                curve_points: mk_pts(&full_pwm_pts),
            },
            BiosFanProfile {
                header_id: 102,
                name: "CHA_FAN2".to_string(),
                mode: "PWM".to_string(),
                profile: "SMARTFAN".to_string(),
                temp_source: "CPU".to_string(),
                low_limit_rpm: 0,
                curve_points: mk_pts(&full_pwm_pts),
            },
            BiosFanProfile {
                header_id: 103,
                name: "CHA_FAN3".to_string(),
                mode: "PWM".to_string(),
                profile: "SMARTFAN".to_string(),
                temp_source: "CPU".to_string(),
                low_limit_rpm: 0,
                curve_points: mk_pts(&full_dc_pts),
            },
            BiosFanProfile {
                header_id: 106,
                name: "AIO_PUMP".to_string(),
                mode: "PWM".to_string(),
                profile: "SMARTFAN".to_string(),
                temp_source: "CPU".to_string(),
                low_limit_rpm: 0,
                curve_points: mk_pts(&[(40, 40), (50, 60), (55, 80), (65, 90), (70, 100), (100, 100)]),
            },
        ];

        let merged = merge_bios_and_superio_profiles(wmi, superio);
        let names: Vec<&str> = merged.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(
            names,
            vec!["AIO_PUMP", "CPU_FAN", "CHA_FAN1", "CHA_FAN2", "CHA_FAN3"]
        );

        // AIO_PUMP appended from SuperIO with full 6-point curve reaching 100°C and unique header_id
        assert_eq!(merged[0].header_id, 106);
        assert_eq!(merged[0].curve_points.len(), 6);
        assert_eq!(merged[0].curve_points[0], FanCurvePoint { temp_c: 40, duty_pct: 40 });
        assert_eq!(merged[0].curve_points[4], FanCurvePoint { temp_c: 70, duty_pct: 100 });
        assert_eq!(merged[0].curve_points[5], FanCurvePoint { temp_c: 100, duty_pct: 100 });

        // CPU_FAN preserves WMI's 8-point curve, profile, and low_limit_rpm
        assert_eq!(merged[1].header_id, 0);
        assert_eq!(merged[1].profile, "MANUAL");
        assert_eq!(merged[1].low_limit_rpm, 200);
        assert_eq!(merged[1].curve_points, cpu_wmi_curve);

        // CHA_FAN1..3 keep WMI metadata ("STANDARD", 200 RPM) while filling full 8-point curves from SuperIO
        assert_eq!(merged[2].name, "CHA_FAN1");
        assert_eq!(merged[2].profile, "STANDARD");
        assert_eq!(merged[2].temp_source, "CPU");
        assert_eq!(merged[2].low_limit_rpm, 200);
        assert_eq!(merged[2].curve_points.len(), 8);
        assert_eq!(merged[2].curve_points[7], FanCurvePoint { temp_c: 100, duty_pct: 100 });

        assert_eq!(merged[4].name, "CHA_FAN3");
        assert_eq!(merged[4].curve_points.len(), 8);
        assert_eq!(merged[4].curve_points[0], FanCurvePoint { temp_c: 20, duty_pct: 60 });
        assert_eq!(merged[4].curve_points[6], FanCurvePoint { temp_c: 70, duty_pct: 100 });
        assert_eq!(merged[4].curve_points[7], FanCurvePoint { temp_c: 100, duty_pct: 100 });

        // All header_ids must be strictly unique for keyed UI rendering
        let ids: HashSet<u8> = merged.iter().map(|p| p.header_id).collect();
        assert_eq!(ids.len(), merged.len());
    }

    #[test]
    fn merge_bios_and_superio_prefers_wider_temp_span_when_point_counts_tie() {
        let wmi = vec![BiosFanProfile {
            header_id: 1,
            name: "CHA_FAN1".to_string(),
            mode: "PWM".to_string(),
            profile: "MANUAL".to_string(),
            temp_source: "CPU".to_string(),
            low_limit_rpm: 200,
            curve_points: normalize_curve_points(&[(20, 20), (30, 30), (40, 40), (50, 50)]),
        }];
        let superio = vec![BiosFanProfile {
            header_id: 100,
            name: "CHA_FAN1".to_string(),
            mode: "PWM".to_string(),
            profile: "SMARTFAN".to_string(),
            temp_source: "CPU".to_string(),
            low_limit_rpm: 0,
            curve_points: normalize_curve_points(&[(20, 20), (40, 45), (70, 100), (100, 100)]),
        }];
        let merged = merge_bios_and_superio_profiles(wmi, superio);
        assert_eq!(merged.len(), 1);
        assert_eq!(merged[0].profile, "MANUAL");
        assert_eq!(merged[0].curve_points.last(), Some(&FanCurvePoint { temp_c: 100, duty_pct: 100 }));
    }

    #[test]
    fn merge_bios_and_superio_dedups_colliding_header_ids_and_handles_empty_sides() {
        let wmi = vec![BiosFanProfile {
            header_id: 1,
            name: "CHA_FAN1".to_string(),
            mode: "PWM".to_string(),
            profile: "STANDARD".to_string(),
            temp_source: "CPU".to_string(),
            low_limit_rpm: 200,
            curve_points: Vec::new(),
        }];
        // Deliberate colliding header_id = 1 on an appended SuperIO profile
        let superio = vec![BiosFanProfile {
            header_id: 1,
            name: "AIO_PUMP".to_string(),
            mode: "PWM".to_string(),
            profile: "SMARTFAN".to_string(),
            temp_source: "CPU".to_string(),
            low_limit_rpm: 0,
            curve_points: normalize_curve_points(&[(40, 40), (65, 90)]),
        }];
        let merged = merge_bios_and_superio_profiles(wmi.clone(), superio.clone());
        assert_eq!(merged.len(), 2);
        assert_ne!(merged[0].header_id, merged[1].header_id);
        assert_eq!(merged[0].name, "AIO_PUMP");

        // Empty SuperIO preserves WMI cleanly
        let wmi_only = merge_bios_and_superio_profiles(wmi, Vec::new());
        assert_eq!(wmi_only.len(), 1);
        assert_eq!(wmi_only[0].name, "CHA_FAN1");

        // Empty WMI preserves SuperIO cleanly
        let sio_only = merge_bios_and_superio_profiles(Vec::new(), superio);
        assert_eq!(sio_only.len(), 1);
        assert_eq!(sio_only[0].name, "AIO_PUMP");
    }

    #[test]
    #[ignore = "Read-only live WMI probe for ASUSManagement on local ASUS hardware"]
    fn live_asus_bios_fan_curves_readonly_probe() {
        let profiles = read_bios_fan_profiles();
        assert!(
            !profiles.is_empty(),
            "Expected at least one ASUS BIOS fan header"
        );
        for p in &profiles {
            println!(
                "BIOS Fan [{}] {}: mode={} profile={} source={} low_limit={}RPM points={:?}",
                p.header_id,
                p.name,
                p.mode,
                p.profile,
                p.temp_source,
                p.low_limit_rpm,
                p.curve_points
            );
        }
        let cpu = profiles
            .iter()
            .find(|p| p.header_id == 0)
            .expect("Expected CPU_FAN (header_id=0)");
        assert_eq!(cpu.name, "CPU_FAN");
        assert_eq!(cpu.temp_source, "CPU");
        assert!(
            !cpu.curve_points.is_empty(),
            "Expected non-empty curve points on CPU_FAN"
        );
    }
}
