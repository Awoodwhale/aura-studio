//! Pure Windows Win32 HID driver for ASUS Aura USB LED controllers.
//!
//! Supports all OpenRGB-verified ASUS Aura USB PIDs (`VID = 0x0B05`):
//! - Mainboard `0xEC` Direct protocol (Gen1–Gen5 + Strix LC III):
//!   `0x18F3`, `0x1939`, `0x19AF` (requires `0xFF72:0x00A1`), `0x1AA6`, `0x1BED`, `0x1B29`.
//! - Legacy Addressable `0xEC` protocol (X470 / Z390 onboard & ROG Aura Terminal):
//!   `0x1867`, `0x1872`, `0x18A3`, `0x18A5`, `0x1889`.
//! - Future-proof heuristic probe: `VID=0x0B05`, `UsagePage=0xFF72`, `Usage=0x00A1`,
//!   65-byte output report, product string containing `"AURA"`, validated via `EC 82` & `EC B0`.
//!
//! Explicitly excludes non-LED USB devices (`0x1A52` ALC4080 USB Audio, `0x1B11`).
//! Uses only inbox Windows DLLs (`setupapi.dll`, `hid.dll`, `kernel32.dll`) via `windows 0.62`.

use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::ptr;
use std::thread;
use std::time::Duration;

use windows::Win32::Devices::DeviceAndDriverInstallation::{
    DIGCF_DEVICEINTERFACE, DIGCF_PRESENT, SP_DEVICE_INTERFACE_DATA,
    SP_DEVICE_INTERFACE_DETAIL_DATA_W, SetupDiDestroyDeviceInfoList,
    SetupDiEnumDeviceInterfaces, SetupDiGetClassDevsW, SetupDiGetDeviceInterfaceDetailW,
};
use windows::Win32::Devices::HumanInterfaceDevice::{
    HIDD_ATTRIBUTES, HIDP_CAPS, HidD_FlushQueue, HidD_FreePreparsedData, HidD_GetAttributes,
    HidD_GetHidGuid, HidD_GetPreparsedData, HidD_GetProductString, HidP_GetCaps,
};
use windows::Win32::Foundation::{
    CloseHandle, ERROR_IO_PENDING, GENERIC_READ, GENERIC_WRITE, GetLastError, HANDLE,
    INVALID_HANDLE_VALUE, WAIT_OBJECT_0,
};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FILE_FLAG_OVERLAPPED, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING, ReadFile,
    WriteFile,
};
use windows::Win32::System::IO::{CancelIo, GetOverlappedResult, OVERLAPPED};
use windows::Win32::System::Threading::{CreateEventW, WaitForSingleObject};
use windows::core::PCWSTR;

use crate::hal::{
    DeviceDiagnostics, DeviceTopology, RgbController, ZoneCapability, ZoneDescriptor, ZoneKind,
    read_motherboard_name,
};

pub const ASUS_VID: u16 = 0x0B05;

/// Verified ASUS Aura Mainboard `0xEC` protocol PIDs (newest generation prioritized).
pub const AURA_MAINBOARD_PIDS: &[u16] = &[
    0x1BED, // Gen5 (B850 / X870 / Z890)
    0x1AA6, // Gen4 (Z790 / B760 / X670 refresh)
    0x19AF, // Gen3 (Z690 / B650 / X670 / Z790) — MUST match 0xFF72:0x00A1
    0x1939, // Gen2 (B550 / Z590)
    0x18F3, // Gen1 (X570 / Z490)
    0x1B29, // ASUS ROG Strix LC III AIO Pump (identical 0xEC protocol)
];

/// Verified ASUS Aura Legacy Addressable `0xEC` protocol PIDs (`0x3B` effect opcode, no `SetGen1`).
pub const AURA_LEGACY_ADDR_PIDS: &[u16] = &[
    0x1867, // X470 / Z390 onboard USB addressable
    0x1872, // X470 / Z390 onboard USB addressable
    0x18A3, // X470 / Z390 onboard USB addressable
    0x18A5, // X470 / Z390 onboard USB addressable
    0x1889, // ASUS ROG AURA Terminal
];

/// Known non-LED ASUS PIDs that must never be probed by the heuristic fallback.
const EXCLUDED_PIDS: &[u16] = &[
    0x1A52, // ALC4080 USB Audio codec
    0x1B11, // Not an OpenRGB-verified Aura controller
];

pub const AURA_USAGE_PAGE: u16 = 0xFF72;
pub const AURA_USAGE: u16 = 0x00A1;

const REPORT_LEN: usize = 65;
const REPORT_ID: u8 = 0xEC;
const CMD_FIRMWARE: u8 = 0x82;
const REPLY_FIRMWARE: u8 = 0x02;
const CMD_CONFIG: u8 = 0xB0;
const REPLY_CONFIG: u8 = 0x30;
const CMD_SELECT_CH_INFO: u8 = 0x31;
const CMD_REQUEST_CH_INFO: u8 = 0xB1;
const CMD_EFFECT_MB: u8 = 0x35;
const CMD_EFFECT_LEGACY: u8 = 0x3B;
const CMD_DIRECT: u8 = 0x40;
const MODE_OFF: u8 = 0x00;
const MODE_DIRECT: u8 = 0xFF;

const LEDS_PER_PACKET: usize = 20;
const MAX_PROTOCOL_LEDS: usize = 500;
const DIRECT_APPLY_FLAG: u8 = 0x80;
const DIRECT_OFFSET_HIGH_FLAG: u8 = 0x10;
const DIRECT_CHANNEL_FIXED: u8 = 0x04;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuraProtocol {
    MainboardEc,
    LegacyAddressableEc,
}

impl AuraProtocol {
    pub fn label(self) -> &'static str {
        match self {
            AuraProtocol::MainboardEc => "ASUS Aura USB 0xEC (Mainboard)",
            AuraProtocol::LegacyAddressableEc => "ASUS Aura USB 0xEC (Legacy Addressable)",
        }
    }
}

#[derive(Debug, Clone)]
struct ProbedChannel {
    is_fixed: bool,
    direct_channel: u8,
    max_leds: u16,
    rgb_12v_headers: u8,
}

/// Physical ASUS Aura USB HID lighting controller implementing [`RgbController`].
pub struct AuraUsbController {
    handle: HANDLE,
    protocol: AuraProtocol,
    /// All hardware effect channels that must be armed to `MODE_DIRECT` / disarmed to `MODE_OFF`.
    /// Preserves every reported `0x10` effect channel on `AULA3-AR32` firmwares while keeping
    /// logical zones deduplicated.
    arm_effect_channels: Vec<u8>,
    topology: DeviceTopology,
    connected: bool,
}

// Win32 file HANDLE is safe to send across threads when guarded by Rust ownership / Mutex.
unsafe impl Send for AuraUsbController {}

impl Drop for AuraUsbController {
    fn drop(&mut self) {
        if !self.handle.is_invalid() {
            unsafe {
                let _ = CloseHandle(self.handle);
            }
            self.handle = INVALID_HANDLE_VALUE;
        }
    }
}

impl AuraUsbController {
    /// Discover, open, validate firmware & dynamic topology, and arm Direct Mode on the
    /// highest-priority ASUS Aura USB HID controller attached to this machine.
    pub fn open_first() -> Result<Self, String> {
        let candidates = enumerate_aura_candidates()?;
        if candidates.is_empty() {
            return Err("No ASUS Aura USB LED controller detected (VID 0x0B05)".to_string());
        }

        let mut last_err = String::new();
        for cand in candidates {
            match Self::open_candidate(&cand) {
                Ok(ctrl) => return Ok(ctrl),
                Err(err) => {
                    log::debug!(
                        "Skipping ASUS HID {:04X}:{:04X} (heuristic={}): {}",
                        cand.vid,
                        cand.pid,
                        cand.is_heuristic,
                        err
                    );
                    last_err = err;
                }
            }
        }

        if last_err.is_empty() {
            Err("No compatible ASUS Aura USB controller responded".to_string())
        } else {
            Err(last_err)
        }
    }

    fn open_candidate(cand: &HidCandidate) -> Result<Self, String> {
        let wide_path: Vec<u16> = cand
            .path
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();

        let handle = unsafe {
            CreateFileW(
                PCWSTR(wide_path.as_ptr()),
                GENERIC_READ.0 | GENERIC_WRITE.0,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                None,
                OPEN_EXISTING,
                FILE_FLAG_OVERLAPPED,
                None,
            )
        }
        .map_err(|e| {
            format!(
                "Failed to open ASUS HID {:04X}:{:04X} (check that ASUS LightingService is stopped): {e}",
                cand.vid, cand.pid
            )
        })?;

        if handle == INVALID_HANDLE_VALUE {
            return Err("CreateFileW returned INVALID_HANDLE_VALUE".to_string());
        }

        let mut ctrl = Self {
            handle,
            protocol: cand.protocol,
            arm_effect_channels: Vec::new(),
            topology: DeviceTopology {
                controller_id: format!("asus-aura-{:04x}-{:04x}", cand.vid, cand.pid),
                display_name: cand.product.clone(),
                vendor: "ASUS".to_string(),
                is_virtual: false,
                diagnostics: DeviceDiagnostics {
                    vid: cand.vid,
                    pid: cand.pid,
                    firmware: String::new(),
                    protocol: cand.protocol.label().to_string(),
                    device_path: cand.path.clone(),
                    channel_summary: String::new(),
                },
                zones: Vec::new(),
            },
            connected: true,
        };

        ctrl.probe_topology(cand.is_heuristic)?;
        ctrl.init_direct_mode()?;
        Ok(ctrl)
    }

    fn flush_queue(&self) {
        unsafe {
            let _ = HidD_FlushQueue(self.handle);
        }
    }

    fn write_report(&self, packet: &[u8; REPORT_LEN], timeout_ms: u32) -> Result<(), String> {
        unsafe {
            let ev = CreateEventW(None, true, false, PCWSTR::null())
                .map_err(|e| format!("CreateEventW failed: {e}"))?;
            let mut ov = OVERLAPPED {
                hEvent: ev,
                ..Default::default()
            };
            let mut written: u32 = 0;
            let res = WriteFile(self.handle, Some(packet), Some(&mut written), Some(&mut ov));
            let final_res = if res.is_ok() {
                Ok(())
            } else {
                let err = GetLastError();
                if err == ERROR_IO_PENDING {
                    if WaitForSingleObject(ev, timeout_ms) == WAIT_OBJECT_0 {
                        GetOverlappedResult(self.handle, &ov, &mut written, false)
                            .map_err(|e| format!("HID overlapped write failed: {e}"))
                    } else {
                        let _ = CancelIo(self.handle);
                        Err("HID write timed out".to_string())
                    }
                } else {
                    Err(format!("HID WriteFile error: {:?}", err))
                }
            };
            let _ = CloseHandle(ev);
            final_res
        }
    }

    fn read_report(&self, timeout_ms: u32) -> Result<[u8; REPORT_LEN], String> {
        unsafe {
            let mut buf = [0u8; REPORT_LEN];
            let ev = CreateEventW(None, true, false, PCWSTR::null())
                .map_err(|e| format!("CreateEventW failed: {e}"))?;
            let mut ov = OVERLAPPED {
                hEvent: ev,
                ..Default::default()
            };
            let mut read_bytes: u32 = 0;
            let res = ReadFile(
                self.handle,
                Some(&mut buf),
                Some(&mut read_bytes),
                Some(&mut ov),
            );
            let final_res = if res.is_ok() {
                Ok(buf)
            } else {
                let err = GetLastError();
                if err == ERROR_IO_PENDING {
                    if WaitForSingleObject(ev, timeout_ms) == WAIT_OBJECT_0 {
                        GetOverlappedResult(self.handle, &ov, &mut read_bytes, false)
                            .map(|_| buf)
                            .map_err(|e| format!("HID overlapped read failed: {e}"))
                    } else {
                        let _ = CancelIo(self.handle);
                        Err("HID read timed out".to_string())
                    }
                } else {
                    Err(format!("HID ReadFile error: {:?}", err))
                }
            };
            let _ = CloseHandle(ev);
            final_res
        }
    }

    fn probe_topology(&mut self, require_strict_handshake: bool) -> Result<(), String> {
        // 1. Firmware string (EC 82 -> EC 02)
        self.flush_queue();
        let mut req = [0u8; REPORT_LEN];
        req[0] = REPORT_ID;
        req[1] = CMD_FIRMWARE;
        self.write_report(&req, 500)?;
        let fw_resp = self.read_report(1000)?;
        let mut firmware_valid = false;
        if fw_resp[1] == REPLY_FIRMWARE {
            let raw = &fw_resp[2..18];
            let len = raw.iter().position(|&b| b == 0).unwrap_or(raw.len());
            let fw = String::from_utf8_lossy(&raw[..len]).trim().to_string();
            if !fw.is_empty() {
                firmware_valid = fw.to_ascii_uppercase().starts_with("AULA") || !require_strict_handshake;
                self.topology.diagnostics.firmware = fw;
            }
        }
        if require_strict_handshake && !firmware_valid {
            return Err("Heuristic candidate did not return valid AULA firmware reply".to_string());
        }
        if self.topology.diagnostics.firmware.is_empty() {
            self.topology.diagnostics.firmware = "AURA-USB".to_string();
        }

        // 2. Config table (EC B0 -> EC 30, cfg = &resp[4..64])
        self.flush_queue();
        let mut req = [0u8; REPORT_LEN];
        req[0] = REPORT_ID;
        req[1] = CMD_CONFIG;
        self.write_report(&req, 500)?;
        let cfg_resp = self.read_report(1000)?;
        let cfg_valid = cfg_resp[1] == REPLY_CONFIG;
        if require_strict_handshake && !cfg_valid {
            return Err("Heuristic candidate did not return valid EC B0 config table".to_string());
        }

        let mut num_argb: usize = 3;
        let mut num_total_mb_leds: usize = 0;
        let mut num_12v_rgb: usize = 0;
        if cfg_valid {
            let cfg = &cfg_resp[4..64];
            num_argb = (cfg[0x02] as usize).min(16);
            num_total_mb_leds = cfg[0x1B] as usize;
            num_12v_rgb = cfg[0x1D] as usize;
            if num_total_mb_leds < num_12v_rgb {
                num_12v_rgb = 0;
            }
        }

        // 3. Dynamic channel discovery
        let mut arm_channels: Vec<u8> = Vec::new();
        let mut probed: Vec<ProbedChannel> = Vec::new();
        let mut raw_dump: Vec<String> = Vec::new();

        match self.protocol {
            AuraProtocol::MainboardEc => {
                let mut saw_fixed = false;
                let mut fixed_max_leds: u16 = 0;
                let mut fixed_arm_ids: Vec<u8> = Vec::new();

                for ch in 0..16u8 {
                    self.flush_queue();
                    let mut sel = [0u8; REPORT_LEN];
                    sel[0] = REPORT_ID;
                    sel[1] = CMD_SELECT_CH_INFO;
                    sel[2] = ch;
                    if self.write_report(&sel, 300).is_err() {
                        break;
                    }

                    let mut qry = [0u8; REPORT_LEN];
                    qry[0] = REPORT_ID;
                    qry[1] = CMD_REQUEST_CH_INFO;
                    if self.write_report(&qry, 300).is_err() {
                        break;
                    }

                    match self.read_report(300) {
                        Ok(r) if r[1] == CMD_SELECT_CH_INFO && r[2] == ch && r[3] != 0x00 => {
                            let kind_hi = r[3] & 0xF0;
                            let idx = r[3] & 0x0F;
                            let reported_max = r[5] as u16;
                            if kind_hi == 0x20 {
                                let max_leds = if reported_max == 0 {
                                    120
                                } else {
                                    reported_max.min(MAX_PROTOCOL_LEDS as u16)
                                };
                                if !arm_channels.contains(&ch) {
                                    arm_channels.push(ch);
                                }
                                if !probed.iter().any(|p| !p.is_fixed && p.direct_channel == idx) {
                                    probed.push(ProbedChannel {
                                        is_fixed: false,
                                        direct_channel: idx,
                                        max_leds,
                                        rgb_12v_headers: 0,
                                    });
                                }
                                raw_dump.push(format!("ARGB#{idx}(eff={ch},max={max_leds})"));
                            } else if kind_hi == 0x10 {
                                // AULA3-AR32 bugfix: keep EVERY reported 0x10 effect channel in
                                // arm_effect_channels so Direct mode arms all of them, while
                                // collapsing into ONE logical Fixed zone (direct_channel = 0x04).
                                if !arm_channels.contains(&ch) {
                                    arm_channels.push(ch);
                                }
                                saw_fixed = true;
                                fixed_arm_ids.push(ch);
                                fixed_max_leds = fixed_max_leds.max(reported_max);
                            }
                        }
                        _ => break,
                    }
                }

                if saw_fixed {
                    let fixed_leds = if num_total_mb_leds > 0 {
                        num_total_mb_leds as u16
                    } else {
                        fixed_max_leds
                    };
                    if fixed_leds > 0 {
                        probed.push(ProbedChannel {
                            is_fixed: true,
                            direct_channel: DIRECT_CHANNEL_FIXED,
                            max_leds: fixed_leds,
                            rgb_12v_headers: num_12v_rgb as u8,
                        });
                    }
                    raw_dump.push(format!(
                        "Fixed(eff={:?},leds={},12v={})",
                        fixed_arm_ids, fixed_leds, num_12v_rgb
                    ));
                }

                // Fallback when EC 31/B1 is unsupported by firmware
                if probed.is_empty() {
                    let fw_is_ar32 = self
                        .topology
                        .diagnostics
                        .firmware
                        .starts_with("AULA3-AR32");
                    if fw_is_ar32 {
                        for i in 0..num_argb {
                            arm_channels.push(i as u8);
                            probed.push(ProbedChannel {
                                is_fixed: false,
                                direct_channel: i as u8,
                                max_leds: 120,
                                rgb_12v_headers: 0,
                            });
                        }
                        if num_total_mb_leds > 0 {
                            arm_channels.push(num_argb as u8);
                            probed.push(ProbedChannel {
                                is_fixed: true,
                                direct_channel: DIRECT_CHANNEL_FIXED,
                                max_leds: num_total_mb_leds as u16,
                                rgb_12v_headers: num_12v_rgb as u8,
                            });
                        }
                    } else {
                        let mut eff = 0u8;
                        if num_total_mb_leds > 0 {
                            arm_channels.push(eff);
                            probed.push(ProbedChannel {
                                is_fixed: true,
                                direct_channel: DIRECT_CHANNEL_FIXED,
                                max_leds: num_total_mb_leds as u16,
                                rgb_12v_headers: num_12v_rgb as u8,
                            });
                            eff += 1;
                        }
                        for i in 0..num_argb {
                            arm_channels.push(eff);
                            probed.push(ProbedChannel {
                                is_fixed: false,
                                direct_channel: i as u8,
                                max_leds: 120,
                                rgb_12v_headers: 0,
                            });
                            eff += 1;
                        }
                    }
                    raw_dump.push("fallback-from-EC-B0".to_string());
                }
            }
            AuraProtocol::LegacyAddressableEc => {
                let count = num_argb.max(1);
                for i in 0..count {
                    arm_channels.push(i as u8);
                    probed.push(ProbedChannel {
                        is_fixed: false,
                        direct_channel: i as u8,
                        max_leds: 120,
                        rgb_12v_headers: 0,
                    });
                    raw_dump.push(format!("LegacyARGB#{i}(max=120)"));
                }
            }
        }

        // Sort zones deterministically: Addressable headers (0, 1, 2, ...) first, Fixed MB last.
        probed.sort_by_key(|c| (c.is_fixed as u8, c.direct_channel));

        let mut zones = Vec::with_capacity(probed.len());
        for ch in &probed {
            if ch.is_fixed {
                zones.push(ZoneDescriptor {
                    id: "mb-fixed".to_string(),
                    hw_channel: DIRECT_CHANNEL_FIXED,
                    default_name: "Motherboard & 12V RGB".to_string(),
                    kind: ZoneKind::Motherboard,
                    capability: ZoneCapability::FixedMultiLed {
                        led_count: ch.max_leds.max(1),
                        rgb_12v_headers: ch.rgb_12v_headers,
                    },
                });
            } else {
                let idx = ch.direct_channel;
                let max_leds = ch.max_leds.max(1);
                zones.push(ZoneDescriptor {
                    id: format!("argb-{idx}"),
                    hw_channel: idx,
                    default_name: format!("ARGB Header {}", idx + 1),
                    kind: ZoneKind::CaseFan,
                    capability: ZoneCapability::Addressable {
                        max_leds,
                        default_leds: 20u16.min(max_leds),
                    },
                });
            }
        }

        // Friendly motherboard display name from SMBIOS Registry (only for onboard motherboard PIDs)
        let is_external_or_aio = matches!(self.topology.diagnostics.pid, 0x1889 | 0x1B29);
        if !is_external_or_aio {
            if let Some(mb_name) = read_motherboard_name() {
                self.topology.display_name = mb_name;
            }
        }
        if self.topology.display_name.trim().is_empty() {
            self.topology.display_name = "ASUS Aura USB Controller".to_string();
        }

        self.topology.diagnostics.channel_summary = format!(
            "EC B0: ARGB={}, FixedLEDs={}, 12V={} | Zones: [{}] | Arm={:?}",
            num_argb,
            num_total_mb_leds,
            num_12v_rgb,
            raw_dump.join(", "),
            arm_channels
        );
        self.arm_effect_channels = arm_channels;
        self.topology.zones = zones;
        Ok(())
    }

    /// Initialize Direct RGB streaming mode across every discovered hardware effect channel.
    pub fn init_direct_mode(&self) -> Result<(), String> {
        self.flush_queue();

        match self.protocol {
            AuraProtocol::MainboardEc => {
                // Switch controller into Gen1 Direct-compatible mode
                let mut gen1 = [0u8; REPORT_LEN];
                gen1[0] = REPORT_ID;
                gen1[1] = 0x52;
                gen1[2] = 0x53;
                gen1[3] = 0x00;
                gen1[4] = 0x01;
                self.write_report(&gen1, 500)?;
                let _ = self.read_report(80);
                thread::sleep(Duration::from_millis(40));

                for &eff_ch in &self.arm_effect_channels {
                    let mut eff = [0u8; REPORT_LEN];
                    eff[0] = REPORT_ID;
                    eff[1] = CMD_EFFECT_MB;
                    eff[2] = eff_ch;
                    eff[3] = 0x00;
                    eff[4] = 0x00;
                    eff[5] = MODE_DIRECT;
                    self.write_report(&eff, 300)?;
                }
                thread::sleep(Duration::from_millis(15));
            }
            AuraProtocol::LegacyAddressableEc => {
                for &eff_ch in &self.arm_effect_channels {
                    let mut eff = [0u8; REPORT_LEN];
                    eff[0] = REPORT_ID;
                    eff[1] = CMD_EFFECT_LEGACY;
                    eff[2] = eff_ch;
                    eff[3] = 0x00;
                    eff[4] = MODE_DIRECT;
                    self.write_report(&eff, 300)?;
                }
                thread::sleep(Duration::from_millis(15));
            }
        }

        Ok(())
    }

    /// Push a Direct Mode RGB frame to one hardware direct channel (`0..N` or `0x04` for Fixed).
    pub fn send_direct_frame(&self, direct_channel: u8, leds: &[[u8; 3]]) -> Result<(), String> {
        if leds.is_empty() {
            return Ok(());
        }
        let total = leds.len().min(MAX_PROTOCOL_LEDS);
        let mut offset = 0usize;
        while offset < total {
            let count = (total - offset).min(LEDS_PER_PACKET);
            let is_last = offset + count >= total;
            let mut pkt = [0u8; REPORT_LEN];
            pkt[0] = REPORT_ID;
            pkt[1] = CMD_DIRECT;
            let mut cmd = direct_channel;
            if is_last {
                cmd |= DIRECT_APPLY_FLAG;
            }
            if offset >= 256 {
                cmd |= DIRECT_OFFSET_HIGH_FLAG;
            }
            pkt[2] = cmd;
            pkt[3] = (offset & 0xFF) as u8;
            pkt[4] = count as u8;
            for i in 0..count {
                let rgb = leds[offset + i];
                pkt[5 + i * 3] = rgb[0];
                pkt[6 + i * 3] = rgb[1];
                pkt[7 + i * 3] = rgb[2];
            }
            self.write_report(&pkt, 200)?;
            offset += count;
        }
        Ok(())
    }
}

impl RgbController for AuraUsbController {
    fn topology(&self) -> &DeviceTopology {
        &self.topology
    }

    fn is_connected(&self) -> bool {
        self.connected
    }

    fn set_zone_frame(&mut self, zone_idx: usize, leds: &[[u8; 3]]) -> Result<(), String> {
        let Some(zone) = self.topology.zones.get(zone_idx) else {
            return Ok(());
        };
        let hw_ch = zone.hw_channel;
        let max_len = match zone.capability {
            ZoneCapability::Addressable { max_leds, .. } => max_leds as usize,
            ZoneCapability::FixedMultiLed { led_count, .. } => led_count as usize,
        }
        .min(MAX_PROTOCOL_LEDS);
        let slice = &leds[..leds.len().min(max_len)];
        let res = self.send_direct_frame(hw_ch, slice);
        if res.is_err() {
            self.connected = false;
        }
        res
    }

    fn set_all_off(&mut self) -> Result<(), String> {
        let black = [[0u8; 3]; 120];
        for zone in &self.topology.zones {
            let clear_n = match zone.capability {
                ZoneCapability::Addressable { max_leds, .. } => (max_leds as usize).min(120),
                ZoneCapability::FixedMultiLed { led_count, .. } => (led_count as usize).min(120),
            };
            let _ = self.send_direct_frame(zone.hw_channel, &black[..clear_n]);
        }

        for &eff_ch in &self.arm_effect_channels {
            let mut eff = [0u8; REPORT_LEN];
            eff[0] = REPORT_ID;
            match self.protocol {
                AuraProtocol::MainboardEc => {
                    eff[1] = CMD_EFFECT_MB;
                    eff[2] = eff_ch;
                    eff[5] = MODE_OFF;
                }
                AuraProtocol::LegacyAddressableEc => {
                    eff[1] = CMD_EFFECT_LEGACY;
                    eff[2] = eff_ch;
                    eff[4] = MODE_OFF;
                }
            }
            let _ = self.write_report(&eff, 200);
        }
        Ok(())
    }
}

struct HidCandidate {
    path: String,
    vid: u16,
    pid: u16,
    product: String,
    protocol: AuraProtocol,
    is_heuristic: bool,
    /// Lower number = higher priority.
    priority: usize,
}

fn classify_candidate(
    pid: u16,
    usage_page: u16,
    usage: u16,
    out_report_len: usize,
    product: &str,
) -> Option<(AuraProtocol, bool, usize)> {
    if out_report_len != REPORT_LEN || EXCLUDED_PIDS.contains(&pid) {
        return None;
    }

    let exact_aura_usage = usage_page == AURA_USAGE_PAGE && usage == AURA_USAGE;
    let vendor_usage = usage_page >= 0xFF00;

    if let Some(pos) = AURA_MAINBOARD_PIDS.iter().position(|&p| p == pid) {
        // 0x19AF is a multi-collection HID device and MUST strictly match 0xFF72:0x00A1.
        if pid == 0x19AF && !exact_aura_usage {
            return None;
        }
        if exact_aura_usage {
            return Some((AuraProtocol::MainboardEc, false, pos * 2));
        }
        if vendor_usage {
            return Some((AuraProtocol::MainboardEc, false, pos * 2 + 1));
        }
        return None;
    }

    if let Some(pos) = AURA_LEGACY_ADDR_PIDS.iter().position(|&p| p == pid) {
        let base = 100 + pos * 2;
        if exact_aura_usage {
            return Some((AuraProtocol::LegacyAddressableEc, false, base));
        }
        if vendor_usage {
            return Some((AuraProtocol::LegacyAddressableEc, false, base + 1));
        }
        return None;
    }

    // Future-proof heuristic fallback (e.g. future B950/Z990 boards):
    // Requires exact 0xFF72:0x00A1 + 65B report + "AURA" product string + strict EC 82/B0 handshake.
    if exact_aura_usage && product.to_ascii_uppercase().contains("AURA") {
        return Some((AuraProtocol::MainboardEc, true, 500));
    }

    None
}

fn enumerate_aura_candidates() -> Result<Vec<HidCandidate>, String> {
    unsafe {
        let hid_guid = HidD_GetHidGuid();
        let dev_info = SetupDiGetClassDevsW(
            Some(&hid_guid),
            PCWSTR::null(),
            None,
            DIGCF_PRESENT | DIGCF_DEVICEINTERFACE,
        )
        .map_err(|e| format!("SetupDiGetClassDevsW failed: {e}"))?;

        let mut candidates: Vec<HidCandidate> = Vec::new();
        let mut idx = 0u32;

        loop {
            let mut iface_data = SP_DEVICE_INTERFACE_DATA {
                cbSize: std::mem::size_of::<SP_DEVICE_INTERFACE_DATA>() as u32,
                ..Default::default()
            };
            if SetupDiEnumDeviceInterfaces(dev_info, None, &hid_guid, idx, &mut iface_data).is_err()
            {
                break;
            }
            idx += 1;

            let mut req_size = 0u32;
            let _ = SetupDiGetDeviceInterfaceDetailW(
                dev_info,
                &iface_data,
                None,
                0,
                Some(&mut req_size),
                None,
            );
            if req_size == 0 {
                continue;
            }

            let mut buf = vec![0u8; req_size as usize];
            let detail_ptr = buf.as_mut_ptr() as *mut SP_DEVICE_INTERFACE_DETAIL_DATA_W;
            (*detail_ptr).cbSize = std::mem::size_of::<SP_DEVICE_INTERFACE_DETAIL_DATA_W>() as u32;

            if SetupDiGetDeviceInterfaceDetailW(
                dev_info,
                &iface_data,
                Some(detail_ptr),
                req_size,
                None,
                None,
            )
            .is_err()
            {
                continue;
            }

            let path_ptr = ptr::addr_of!((*detail_ptr).DevicePath) as *const u16;
            let mut len = 0usize;
            while *path_ptr.add(len) != 0 {
                len += 1;
            }
            let path = OsString::from_wide(std::slice::from_raw_parts(path_ptr, len))
                .to_string_lossy()
                .into_owned();

            // Query HID metadata with desired_access = 0 (works even if another handle is open)
            let wide_path = std::slice::from_raw_parts(path_ptr, len + 1);
            let Ok(h) = CreateFileW(
                PCWSTR(wide_path.as_ptr()),
                0,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                None,
                OPEN_EXISTING,
                Default::default(),
                None,
            ) else {
                continue;
            };
            if h == INVALID_HANDLE_VALUE {
                continue;
            }

            let mut attrs = HIDD_ATTRIBUTES {
                Size: std::mem::size_of::<HIDD_ATTRIBUTES>() as u32,
                ..Default::default()
            };
            if HidD_GetAttributes(h, &mut attrs) && attrs.VendorID == ASUS_VID {
                let mut ppd = Default::default();
                let mut caps_valid = false;
                let mut caps = HIDP_CAPS::default();
                if HidD_GetPreparsedData(h, &mut ppd) {
                    if HidP_GetCaps(ppd, &mut caps).is_ok() {
                        caps_valid = true;
                    }
                    let _ = HidD_FreePreparsedData(ppd);
                }

                if caps_valid {
                    let mut pbuf = [0u16; 128];
                    let prod = if HidD_GetProductString(
                        h,
                        pbuf.as_mut_ptr() as *mut _,
                        (pbuf.len() * 2) as u32,
                    ) {
                        let plen = pbuf.iter().position(|&c| c == 0).unwrap_or(pbuf.len());
                        OsString::from_wide(&pbuf[..plen])
                            .to_string_lossy()
                            .trim()
                            .to_string()
                    } else {
                        "AURA LED Controller".to_string()
                    };

                    if let Some((protocol, is_heuristic, priority)) = classify_candidate(
                        attrs.ProductID,
                        caps.UsagePage,
                        caps.Usage,
                        caps.OutputReportByteLength as usize,
                        &prod,
                    ) {
                        candidates.push(HidCandidate {
                            path,
                            vid: attrs.VendorID,
                            pid: attrs.ProductID,
                            product: prod,
                            protocol,
                            is_heuristic,
                            priority,
                        });
                    }
                }
            }

            let _ = CloseHandle(h);
        }

        let _ = SetupDiDestroyDeviceInfoList(dev_info);
        candidates.sort_by_key(|c| c.priority);
        Ok(candidates)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allowlist_excludes_non_aura_pids() {
        assert!(classify_candidate(0x1A52, 0xFF72, 0x00A1, 65, "AURA Audio").is_none());
        assert!(classify_candidate(0x1B11, 0xFF72, 0x00A1, 65, "AURA Unknown").is_none());
    }

    #[test]
    fn pid_19af_strictly_requires_ff72_00a1() {
        assert!(classify_candidate(0x19AF, 0xFF72, 0x00A1, 65, "AURA LED Controller").is_some());
        assert!(classify_candidate(0x19AF, 0xFF00, 0x0001, 65, "AURA LED Controller").is_none());
    }

    #[test]
    fn heuristic_matches_future_aura_board() {
        let m = classify_candidate(0x1CFE, 0xFF72, 0x00A1, 65, "AURA LED Controller");
        assert!(matches!(m, Some((AuraProtocol::MainboardEc, true, _))));
        assert!(classify_candidate(0x1CFE, 0xFF72, 0x00A1, 65, "ROG Mouse").is_none());
    }

    #[test]
    fn legacy_addressable_pids_use_legacy_protocol() {
        for &pid in AURA_LEGACY_ADDR_PIDS {
            let m = classify_candidate(pid, 0xFF72, 0x00A1, 65, "AURA Addressable");
            assert!(matches!(
                m,
                Some((AuraProtocol::LegacyAddressableEc, false, _))
            ));
        }
    }
}
