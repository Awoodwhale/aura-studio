//! Pure Windows Win32 HID driver for ASUS Aura USB motherboard LED controllers
//! (e.g., ASUS TUF GAMING B850M-PLUS WIFI7: VID=0x0B05, PID=0x1BED, FW=AULA3-AR36-0104).
//!
//! Uses only inbox Windows DLLs (`setupapi.dll`, `hid.dll`, `kernel32.dll`) via `windows` crate:
//! zero ASUS software, zero third-party kernel drivers, zero C `hidapi` build dependencies.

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

pub const ASUS_VID: u16 = 0x0B05;
/// Supported ASUS Aura USB motherboard controller PIDs (prioritizing 0x1BED on B850).
pub const AURA_MB_PIDS: &[u16] = &[0x1BED, 0x19AF, 0x1AA6, 0x1939, 0x18F3];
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
const CMD_EFFECT: u8 = 0x35;
const CMD_DIRECT: u8 = 0x40;
const MODE_OFF: u8 = 0x00;
const MODE_DIRECT: u8 = 0xFF;

const LEDS_PER_PACKET: usize = 20;
const DIRECT_APPLY_FLAG: u8 = 0x80;
const DIRECT_OFFSET_HIGH_FLAG: u8 = 0x10;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuraChannelKind {
    Fixed,
    Addressable,
}

#[derive(Debug, Clone)]
pub struct AuraChannelInfo {
    pub kind: AuraChannelKind,
    pub effect_channel: u8,
    pub direct_channel: u8,
    pub max_leds: u16,
}

#[derive(Debug, Clone)]
pub struct AuraDeviceInfo {
    pub vid: u16,
    pub pid: u16,
    pub product_name: String,
    pub firmware: String,
    pub device_path: String,
    pub channels: Vec<AuraChannelInfo>,
}

pub struct AuraDevice {
    handle: HANDLE,
    pub info: AuraDeviceInfo,
}

// Win32 file HANDLE is thread-safe to move across threads when guarded by Rust ownership / Mutex.
unsafe impl Send for AuraDevice {}

impl Drop for AuraDevice {
    fn drop(&mut self) {
        if !self.handle.is_invalid() {
            unsafe {
                let _ = CloseHandle(self.handle);
            }
            self.handle = INVALID_HANDLE_VALUE;
        }
    }
}

impl AuraDevice {
    /// Discover, open, probe firmware & channel topology, and initialize Direct Mode.
    pub fn open_first() -> Result<Self, String> {
        let candidate = find_aura_hid_device()?
            .ok_or_else(|| "未检测到 ASUS Aura USB 灯光控制器 (VID 0x0B05)".to_string())?;

        let wide_path: Vec<u16> = candidate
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
        .map_err(|e| format!("打开 HID 设备失败（请确认已停用华硕 LightingService）: {e}"))?;

        if handle == INVALID_HANDLE_VALUE {
            return Err("CreateFileW 返回无效句柄".to_string());
        }

        let mut dev = Self {
            handle,
            info: AuraDeviceInfo {
                vid: candidate.vid,
                pid: candidate.pid,
                product_name: candidate.product,
                firmware: String::new(),
                device_path: candidate.path,
                channels: Vec::new(),
            },
        };

        dev.probe_device_info()?;
        dev.init_direct_mode()?;
        Ok(dev)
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
                            .map_err(|e| format!("HID 写入完成失败: {e}"))
                    } else {
                        let _ = CancelIo(self.handle);
                        Err("HID 写入超时".to_string())
                    }
                } else {
                    Err(format!("HID WriteFile 错误: {:?}", err))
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
                            .map_err(|e| format!("HID 读取完成失败: {e}"))
                    } else {
                        let _ = CancelIo(self.handle);
                        Err("HID 读取超时".to_string())
                    }
                } else {
                    Err(format!("HID ReadFile 错误: {:?}", err))
                }
            };
            let _ = CloseHandle(ev);
            final_res
        }
    }

    fn probe_device_info(&mut self) -> Result<(), String> {
        self.flush_queue();

        // 1. Firmware string (EC 82 -> EC 02)
        let mut req = [0u8; REPORT_LEN];
        req[0] = REPORT_ID;
        req[1] = CMD_FIRMWARE;
        self.write_report(&req, 500)?;
        let resp = self.read_report(1000)?;
        if resp[1] == REPLY_FIRMWARE {
            let raw = &resp[2..18];
            let len = raw.iter().position(|&b| b == 0).unwrap_or(raw.len());
            self.info.firmware = String::from_utf8_lossy(&raw[..len]).trim().to_string();
        }

        // 2. Config table (EC B0 -> EC 30)
        self.flush_queue();
        let mut req = [0u8; REPORT_LEN];
        req[0] = REPORT_ID;
        req[1] = CMD_CONFIG;
        self.write_report(&req, 500)?;
        let cfg_resp = self.read_report(1000)?;
        let mut num_argb: usize = 3;
        let mut num_fixed: usize = 0;
        if cfg_resp[1] == REPLY_CONFIG {
            let cfg = &cfg_resp[4..64];
            num_argb = cfg[0x02] as usize;
            num_fixed = cfg[0x1B] as usize;
        }

        // 3. Dynamic channel info (EC 31 <ch> + EC B1 -> EC 31 <ch> <type> 00 <max_leds>)
        let mut channels = Vec::new();
        for ch in 0..16u8 {
            self.flush_queue();
            let mut sel = [0u8; REPORT_LEN];
            sel[0] = REPORT_ID;
            sel[1] = CMD_SELECT_CH_INFO;
            sel[2] = ch;
            self.write_report(&sel, 300)?;

            let mut qry = [0u8; REPORT_LEN];
            qry[0] = REPORT_ID;
            qry[1] = CMD_REQUEST_CH_INFO;
            self.write_report(&qry, 300)?;

            match self.read_report(300) {
                Ok(r) if r[1] == CMD_SELECT_CH_INFO && r[2] == ch && r[3] != 0x00 => {
                    let kind_hi = r[3] & 0xF0;
                    let idx = r[3] & 0x0F;
                    let max_leds = if r[5] == 0 { 120 } else { r[5] as u16 };
                    if kind_hi == 0x20 {
                        channels.push(AuraChannelInfo {
                            kind: AuraChannelKind::Addressable,
                            effect_channel: ch,
                            direct_channel: idx,
                            max_leds,
                        });
                    } else if kind_hi == 0x10 {
                        channels.push(AuraChannelInfo {
                            kind: AuraChannelKind::Fixed,
                            effect_channel: ch,
                            direct_channel: 0x04,
                            max_leds,
                        });
                    }
                }
                _ => break,
            }
        }

        // Fallback if firmware didn't answer EC 31/B1
        if channels.is_empty() {
            let mut eff = 0u8;
            if num_fixed > 0 {
                channels.push(AuraChannelInfo {
                    kind: AuraChannelKind::Fixed,
                    effect_channel: eff,
                    direct_channel: 0x04,
                    max_leds: num_fixed as u16,
                });
                eff += 1;
            }
            for i in 0..num_argb {
                channels.push(AuraChannelInfo {
                    kind: AuraChannelKind::Addressable,
                    effect_channel: eff,
                    direct_channel: i as u8,
                    max_leds: 120,
                });
                eff += 1;
            }
        }

        self.info.channels = channels;
        Ok(())
    }

    /// Switch controller into Gen1 compatibility mode and arm all effect channels for Direct RGB frames.
    pub fn init_direct_mode(&self) -> Result<(), String> {
        self.flush_queue();
        let mut gen1 = [0u8; REPORT_LEN];
        gen1[0] = REPORT_ID;
        gen1[1] = 0x52;
        gen1[2] = 0x53;
        gen1[3] = 0x00;
        gen1[4] = 0x01;
        self.write_report(&gen1, 500)?;
        let _ = self.read_report(80);
        thread::sleep(Duration::from_millis(40));

        for ch in &self.info.channels {
            let mut eff = [0u8; REPORT_LEN];
            eff[0] = REPORT_ID;
            eff[1] = CMD_EFFECT;
            eff[2] = ch.effect_channel;
            eff[3] = 0x00;
            eff[4] = 0x00;
            eff[5] = MODE_DIRECT;
            self.write_report(&eff, 300)?;
        }
        thread::sleep(Duration::from_millis(15));
        Ok(())
    }

    /// Push a Direct Mode RGB frame to one addressable channel (`direct_channel` = 0, 1, 2).
    pub fn send_direct_frame(&self, direct_channel: u8, leds: &[[u8; 3]]) -> Result<(), String> {
        if leds.is_empty() {
            return Ok(());
        }
        let total = leds.len();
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

    /// Turn off all channels via Direct black frame + hardware off mode.
    pub fn set_all_off(&self) -> Result<(), String> {
        let black = [[0u8; 3]; 120];
        for ch in &self.info.channels {
            let _ = self.send_direct_frame(ch.direct_channel, &black);
            let mut eff = [0u8; REPORT_LEN];
            eff[0] = REPORT_ID;
            eff[1] = CMD_EFFECT;
            eff[2] = ch.effect_channel;
            eff[5] = MODE_OFF;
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
    priority: usize,
}

fn find_aura_hid_device() -> Result<Option<HidCandidate>, String> {
    unsafe {
        let hid_guid = HidD_GetHidGuid();
        let dev_info = SetupDiGetClassDevsW(
            Some(&hid_guid),
            PCWSTR::null(),
            None,
            DIGCF_PRESENT | DIGCF_DEVICEINTERFACE,
        )
        .map_err(|e| format!("SetupDiGetClassDevsW failed: {e}"))?;

        let mut best: Option<HidCandidate> = None;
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

            // Query metadata with zero access (works even if another handle is open)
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
            let matched = if HidD_GetAttributes(h, &mut attrs) && attrs.VendorID == ASUS_VID
            {
                if let Some(priority) = AURA_MB_PIDS.iter().position(|&p| p == attrs.ProductID) {
                    let mut ppd = Default::default();
                    let mut caps_ok = false;
                    if HidD_GetPreparsedData(h, &mut ppd) {
                        let mut caps = HIDP_CAPS::default();
                        if HidP_GetCaps(ppd, &mut caps).is_ok()
                            && caps.UsagePage == AURA_USAGE_PAGE
                            && caps.Usage == AURA_USAGE
                            && caps.OutputReportByteLength as usize == REPORT_LEN
                        {
                            caps_ok = true;
                        }
                        let _ = HidD_FreePreparsedData(ppd);
                    }
                    if caps_ok {
                        let mut pbuf = [0u16; 128];
                        let prod = if HidD_GetProductString(
                            h,
                            pbuf.as_mut_ptr() as *mut _,
                            (pbuf.len() * 2) as u32,
                        )
                        {
                            let plen = pbuf.iter().position(|&c| c == 0).unwrap_or(pbuf.len());
                            OsString::from_wide(&pbuf[..plen])
                                .to_string_lossy()
                                .into_owned()
                        } else {
                            "AURA LED Controller".to_string()
                        };
                        Some(HidCandidate {
                            path,
                            vid: attrs.VendorID,
                            pid: attrs.ProductID,
                            product: prod,
                            priority,
                        })
                    } else {
                        None
                    }
                } else {
                    None
                }
            } else {
                None
            };

            let _ = CloseHandle(h);

            if let Some(cand) = matched {
                if best.as_ref().is_none_or(|b| cand.priority < b.priority) {
                    best = Some(cand);
                }
            }
        }

        let _ = SetupDiDestroyDeviceInfoList(dev_info);
        Ok(best)
    }
}
