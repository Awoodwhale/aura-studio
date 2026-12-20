//! Virtual Studio PC controller for Demo Mode and hardware-free previewing.

use crate::hal::{
    DeviceDiagnostics, DeviceTopology, RgbController, ZoneCapability, ZoneDescriptor, ZoneKind,
};

/// Software-emulated 3-zone RGB rig (`Virtual Studio PC`) so any user can explore
/// effects, 3-stop palettes, and presets smoothly without attached ASUS hardware.
pub struct VirtualDemoController {
    topology: DeviceTopology,
    zone_buffers: Vec<Vec<[u8; 3]>>,
}

impl VirtualDemoController {
    pub fn new() -> Self {
        let zones = vec![
            ZoneDescriptor {
                id: "demo-fans".to_string(),
                hw_channel: 0,
                default_name: "Case Fans (Front/Top)".to_string(),
                kind: ZoneKind::CaseFan,
                capability: ZoneCapability::Addressable {
                    max_leds: 120,
                    default_leds: 20,
                },
            },
            ZoneDescriptor {
                id: "demo-aio".to_string(),
                hw_channel: 1,
                default_name: "Rear Fan & AIO".to_string(),
                kind: ZoneKind::AioPump,
                capability: ZoneCapability::Addressable {
                    max_leds: 120,
                    default_leds: 20,
                },
            },
            ZoneDescriptor {
                id: "demo-strip".to_string(),
                hw_channel: 2,
                default_name: "Chassis LED Strip".to_string(),
                kind: ZoneKind::LedStrip,
                capability: ZoneCapability::Addressable {
                    max_leds: 120,
                    default_leds: 24,
                },
            },
        ];

        let zone_buffers = vec![vec![[0u8; 3]; 20], vec![[0u8; 3]; 20], vec![[0u8; 3]; 24]];

        let topology = DeviceTopology {
            controller_id: "virtual-demo-studio".to_string(),
            display_name: "Virtual Studio PC".to_string(),
            vendor: "Aura Studio".to_string(),
            is_virtual: true,
            diagnostics: DeviceDiagnostics {
                vid: 0,
                pid: 0,
                firmware: "VIRTUAL-2.0".to_string(),
                protocol: "Virtual Studio Preview".to_string(),
                device_path: "virtual://studio-pc".to_string(),
                channel_summary:
                    "Virtual 3-Zone Rig: demo-fans (CaseFan, 3x20), demo-aio (AioPump, 1x20), demo-strip (LedStrip, 24)"
                        .to_string(),
            },
            zones,
        };

        Self {
            topology,
            zone_buffers,
        }
    }

    pub fn last_zone_frame(&self, zone_idx: usize) -> Option<&[[u8; 3]]> {
        self.zone_buffers.get(zone_idx).map(|v| v.as_slice())
    }
}

impl Default for VirtualDemoController {
    fn default() -> Self {
        Self::new()
    }
}

impl RgbController for VirtualDemoController {
    fn topology(&self) -> &DeviceTopology {
        &self.topology
    }

    fn is_connected(&self) -> bool {
        true
    }

    fn set_zone_frame(&mut self, zone_idx: usize, leds: &[[u8; 3]]) -> Result<(), String> {
        if let Some(buf) = self.zone_buffers.get_mut(zone_idx) {
            buf.clear();
            buf.extend_from_slice(leds);
        }
        Ok(())
    }

    fn set_all_off(&mut self) -> Result<(), String> {
        for buf in &mut self.zone_buffers {
            for px in buf.iter_mut() {
                *px = [0, 0, 0];
            }
        }
        Ok(())
    }
}

/// Software-emulated NVIDIA GPU RGB controller (`Virtual RTX 5070 Ti`) paired with
/// `VirtualDemoController` in Demo Mode so multi-controller UI and GPU previews can be
/// explored without attached physical hardware.
pub struct VirtualDemoGpuController {
    topology: DeviceTopology,
    zone_buffer: Vec<[u8; 3]>,
}

impl VirtualDemoGpuController {
    pub fn new() -> Self {
        let zones = vec![ZoneDescriptor {
            id: "demo-gpu-rgb".to_string(),
            hw_channel: 0,
            default_name: "RTX 5070 Ti".to_string(),
            kind: ZoneKind::Gpu,
            capability: ZoneCapability::FixedMultiLed {
                led_count: 1,
                rgb_12v_headers: 0,
            },
        }];

        let topology = DeviceTopology {
            controller_id: "virtual-demo-gpu".to_string(),
            display_name: "Virtual RTX 5070 Ti".to_string(),
            vendor: "Aura Studio".to_string(),
            is_virtual: true,
            diagnostics: DeviceDiagnostics {
                vid: 0,
                pid: 0,
                firmware: "VIRTUAL-GPU-2.0".to_string(),
                protocol: "Virtual NVAPI I2C Preview".to_string(),
                device_path: "virtual://gpu-0/i2c-p1-0x51".to_string(),
                channel_summary: "1 RGB Zone (Virtual GPU Preview)".to_string(),
            },
            zones,
        };

        Self {
            topology,
            zone_buffer: vec![[0u8; 3]; 1],
        }
    }

    pub fn last_zone_frame(&self, zone_idx: usize) -> Option<&[[u8; 3]]> {
        (zone_idx == 0).then_some(self.zone_buffer.as_slice())
    }
}

impl Default for VirtualDemoGpuController {
    fn default() -> Self {
        Self::new()
    }
}

impl RgbController for VirtualDemoGpuController {
    fn topology(&self) -> &DeviceTopology {
        &self.topology
    }

    fn is_connected(&self) -> bool {
        true
    }

    fn set_zone_frame(&mut self, zone_idx: usize, leds: &[[u8; 3]]) -> Result<(), String> {
        if zone_idx == 0 {
            self.zone_buffer.clear();
            if let Some(&first) = leds.first() {
                self.zone_buffer.push(first);
            } else {
                self.zone_buffer.push([0, 0, 0]);
            }
        }
        Ok(())
    }

    fn set_all_off(&mut self) -> Result<(), String> {
        for px in &mut self.zone_buffer {
            *px = [0, 0, 0];
        }
        Ok(())
    }
}
