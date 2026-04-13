//! Debug scanner plugin for fully virtual transport mode.

use anyhow::Result;
use btleplug::platform::Peripheral;

use crate::core::contracts::{ScannerPlugin, TransportKind};

pub const DEBUG_SCANNER_ID: &str = "debug-blt-scanner-v1";
pub const DEBUG_SCANNER_DISPLAY_NAME: &str = "Debug BLT Scanner";
pub const DEBUG_VIRTUAL_DEVICE_NAME: &str = "debug-virtual-device";
pub const DEBUG_VIRTUAL_ENDPOINT: &str = "virtual://debug-1";

pub struct DebugBluetoothScanner;

impl DebugBluetoothScanner {
    pub fn new() -> Result<Self> {
        Ok(Self)
    }
}

impl ScannerPlugin for DebugBluetoothScanner {
    fn id(&self) -> &'static str {
        DEBUG_SCANNER_ID
    }

    fn display_name(&self) -> &'static str {
        DEBUG_SCANNER_DISPLAY_NAME
    }

    fn transport(&self) -> TransportKind {
        TransportKind::Debug
    }

    fn advertisement_match(&self, device_name: &str) -> bool {
        device_name.starts_with(DEBUG_VIRTUAL_DEVICE_NAME)
    }

    fn handshake_match(&self, _peripheral: &Peripheral) -> bool {
        true
    }

    fn virtual_endpoint(&self) -> Option<&'static str> {
        Some(DEBUG_VIRTUAL_ENDPOINT)
    }

    fn virtual_device_name(&self) -> Option<&'static str> {
        Some(DEBUG_VIRTUAL_DEVICE_NAME)
    }
}
