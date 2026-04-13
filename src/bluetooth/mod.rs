//! BLE adapter management, scanning, and peripheral services.

mod peripheral_service;
mod scan_device;
mod scanner_service;
mod validation_result;

pub use peripheral_service::PeripheralService;
pub use scan_device::{ScanDevice, ScanDeviceStatus};
pub use scanner_service::{
    debug_mode_enabled, scan_for_devices, virtual_debug_scan_device, RealtimeDeskScanner,
};
