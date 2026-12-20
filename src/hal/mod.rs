//! Universal Hardware Abstraction Layer (HAL) for Aura Studio v2.
//!
//! Abstracts physical RGB lighting controllers (ASUS Aura USB `0xEC` Gen1–Gen5 & Legacy
//! Addressable controllers, native NVIDIA NVAPI I2C GPUs) and the built-in virtual demo
//! controllers behind a unified multi-zone `RgbController` trait.

pub mod aura_usb;
pub mod nvapi_gpu;
pub mod virtual_demo;

use std::ffi::{OsStr, OsString};
use std::os::windows::ffi::{OsStrExt, OsStringExt};

use serde::{Deserialize, Serialize};
use windows::Win32::System::Registry::{
    HKEY, HKEY_LOCAL_MACHINE, KEY_READ, REG_SZ, REG_VALUE_TYPE, RegCloseKey, RegOpenKeyExW,
    RegQueryValueExW,
};
use windows::core::PCWSTR;

pub use aura_usb::AuraUsbController;
pub use nvapi_gpu::NvApiGpuController;
pub use virtual_demo::{VirtualDemoController, VirtualDemoGpuController};

/// Semantic lighting zone type rendered in the UI and live case visualizer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum ZoneKind {
    #[default]
    CaseFan,
    LedStrip,
    AioPump,
    Motherboard,
    Ram,
    Gpu,
    Custom,
}

impl ZoneKind {
    pub const ALL: &'static [ZoneKind] = &[
        ZoneKind::CaseFan,
        ZoneKind::LedStrip,
        ZoneKind::AioPump,
        ZoneKind::Motherboard,
        ZoneKind::Ram,
        ZoneKind::Gpu,
        ZoneKind::Custom,
    ];
}

/// Hardware addressing capability reported by a lighting zone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ZoneCapability {
    Addressable {
        max_leds: u16,
        default_leds: u16,
    },
    FixedMultiLed {
        led_count: u16,
        rgb_12v_headers: u8,
    },
}

/// Immutable hardware descriptor for one lighting zone on a discovered controller.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ZoneDescriptor {
    /// Stable identifier (e.g. `"argb-0"`, `"argb-1"`, `"mb-fixed"`, `"demo-fans"`).
    pub id: String,
    /// Hardware direct channel index (`0..N` for ARGB, `0x04` for Fixed motherboard LEDs).
    pub hw_channel: u8,
    /// Friendly default name shown before the user renames the zone.
    pub default_name: String,
    pub kind: ZoneKind,
    pub capability: ZoneCapability,
}

/// Low-level diagnostic details shown exclusively inside Settings -> Hardware Diagnostics.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceDiagnostics {
    pub vid: u16,
    pub pid: u16,
    pub firmware: String,
    pub protocol: String,
    pub device_path: String,
    pub channel_summary: String,
}

impl DeviceDiagnostics {
    pub fn vid_pid_hex(&self) -> String {
        format!("{:04X}:{:04X}", self.vid, self.pid)
    }
}

/// Dynamic hardware topology exposed by any `RgbController`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceTopology {
    pub controller_id: String,
    pub display_name: String,
    pub vendor: String,
    pub is_virtual: bool,
    pub diagnostics: DeviceDiagnostics,
    pub zones: Vec<ZoneDescriptor>,
}

/// Unified controller interface implemented by physical drivers and virtual preview rigs.
pub trait RgbController: Send {
    fn topology(&self) -> &DeviceTopology;
    fn is_connected(&self) -> bool;
    fn set_zone_frame(&mut self, zone_idx: usize, leds: &[[u8; 3]]) -> Result<(), String>;
    fn commit_frame(&mut self) -> Result<(), String> {
        Ok(())
    }
    /// Returns `Some(delay)` when a rate-limited driver (such as NVAPI I2C GPU RGB) deferred
    /// a write and asks the engine to retry flushing after `delay`.
    fn pending_retry_after(&self) -> Option<std::time::Duration> {
        None
    }
    fn set_all_off(&mut self) -> Result<(), String>;
}

/// Multi-controller hardware discovery result.
pub struct DiscoveredControllers {
    pub controllers: Vec<Box<dyn RgbController>>,
    pub notices: Vec<String>,
}

/// Discover all active lighting controllers simultaneously (ASUS Aura USB + native NVAPI GPU RGB).
///
/// - When `prefer_demo` is `true`, returns `[VirtualDemoController, VirtualDemoGpuController]`.
/// - Otherwise probes ASUS Aura USB HID controllers and NVAPI I2C GPU controllers, falling back
///   to `[VirtualDemoController]` only when zero physical controllers are available.
pub fn discover_all_controllers(prefer_demo: bool) -> DiscoveredControllers {
    if prefer_demo {
        return DiscoveredControllers {
            controllers: vec![
                Box::new(VirtualDemoController::new()),
                Box::new(VirtualDemoGpuController::new()),
            ],
            notices: Vec::new(),
        };
    }

    let mut controllers: Vec<Box<dyn RgbController>> = Vec::new();
    let mut notices: Vec<String> = Vec::new();

    match AuraUsbController::open_first() {
        Ok(ctrl) => controllers.push(Box::new(ctrl)),
        Err(err) => {
            log::info!("Aura USB controller not available ({err})");
            notices.push(err);
        }
    }

    let (gpu_ctrls, gpu_notices) = nvapi_gpu::open_all();
    controllers.extend(gpu_ctrls);
    notices.extend(gpu_notices);

    if controllers.is_empty() {
        log::info!("No physical RGB controllers detected; falling back to Virtual Studio PC");
        controllers.push(Box::new(VirtualDemoController::new()));
    }

    DiscoveredControllers {
        controllers,
        notices,
    }
}

/// Discover the primary active lighting controller (backward-compatible wrapper).
pub fn discover_controller(prefer_demo: bool) -> Box<dyn RgbController> {
    discover_controller_with_notice(prefer_demo).0
}

/// Discover the primary active lighting controller along with any fallback probe notice
/// (backward-compatible wrapper around [`discover_all_controllers`]).
pub fn discover_controller_with_notice(prefer_demo: bool) -> (Box<dyn RgbController>, Option<String>) {
    let mut discovered = discover_all_controllers(prefer_demo);
    let primary = if discovered.controllers.is_empty() {
        Box::new(VirtualDemoController::new()) as Box<dyn RgbController>
    } else {
        discovered.controllers.remove(0)
    };
    let notice = if primary.topology().is_virtual && !prefer_demo {
        discovered.notices.into_iter().next()
    } else {
        None
    };
    (primary, notice)
}

fn to_wide(s: &str) -> Vec<u16> {
    OsStr::new(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

fn read_hklm_reg_sz(subkey: &str, value_name: &str) -> Option<String> {
    unsafe {
        let wide_subkey = to_wide(subkey);
        let wide_val = to_wide(value_name);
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
            return None;
        }

        let mut val_type = REG_VALUE_TYPE::default();
        let mut byte_len: u32 = 0;
        let query_len_ok = RegQueryValueExW(
            hkey,
            PCWSTR(wide_val.as_ptr()),
            None,
            Some(&mut val_type),
            None,
            Some(&mut byte_len),
        )
        .is_ok();

        let result = if query_len_ok && val_type == REG_SZ && byte_len >= 2 {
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
                let text = OsString::from_wide(&wide[..trim_len])
                    .to_string_lossy()
                    .trim()
                    .to_string();
                if text.is_empty() { None } else { Some(text) }
            } else {
                None
            }
        } else {
            None
        };

        let _ = RegCloseKey(hkey);
        result
    }
}

/// Read the human-friendly motherboard product name from Windows SMBIOS Registry
/// (`HKLM\HARDWARE\DESCRIPTION\System\BIOS\BaseBoardProduct`), prefixing `"ASUS "` when
/// `BaseBoardManufacturer` identifies ASUSTeK and the product string does not already
/// start with `"ASUS"`.
pub fn read_motherboard_name() -> Option<String> {
    const BIOS_SUBKEY: &str = "HARDWARE\\DESCRIPTION\\System\\BIOS";
    let product = read_hklm_reg_sz(BIOS_SUBKEY, "BaseBoardProduct")?;

    // Filter out generic OEM placeholder strings.
    let lower = product.to_ascii_lowercase();
    if lower == "to be filled by o.e.m."
        || lower == "default string"
        || lower == "system product name"
    {
        return None;
    }

    if let Some(mfr) = read_hklm_reg_sz(BIOS_SUBKEY, "BaseBoardManufacturer") {
        if mfr.to_ascii_uppercase().contains("ASUS")
            && !product.to_ascii_uppercase().starts_with("ASUS")
        {
            return Some(format!("ASUS {product}"));
        }
    }

    Some(product)
}
