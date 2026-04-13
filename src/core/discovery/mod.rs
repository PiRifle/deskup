mod peripheral_service;
mod scanner_service;
mod validation_result;

pub use peripheral_service::PeripheralService;
pub use scanner_service::{
    debug_mode_enabled, scan_for_devices, virtual_debug_scan_device, RealtimeDeskScanner,
};
