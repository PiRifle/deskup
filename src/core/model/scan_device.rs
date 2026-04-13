use crate::core::model::DeviceBinding;

/// Current validation status for a scanned device.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ScanDeviceStatus {
    Discovered,
    Validating,
    Desk,
    Rejected,
    ValidationFailed,
}

/// Lightweight snapshot of a device shown in realtime scan output.
#[derive(Clone, Debug)]
pub struct ScanDevice {
    pub name: String,
    pub address: String,
    pub status: ScanDeviceStatus,
    pub scanner_display_name: Option<String>,
    pub protocol_display_name: Option<String>,
    pub binding: Option<DeviceBinding>,
}
