mod peripheral_service;
mod scanner_service;
mod validation_result;

pub use peripheral_service::PeripheralService;
pub use scanner_service::{scan_for_devices, virtual_scan_devices, RealtimeDeskScanner};
