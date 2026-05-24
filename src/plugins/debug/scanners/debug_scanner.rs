//! Debug scanner plugin for fully virtual transport mode.

use anyhow::Result;

use crate::core::contracts::{HandshakeMetadata, ScannerPlugin, TransportKind};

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

    fn handshake_match(&self, _metadata: &HandshakeMetadata) -> bool {
        true
    }

    fn discovered_out_of_band(&self) -> bool {
        true
    }

    fn requires_explicit_opt_in(&self) -> bool {
        true
    }

    fn endpoint_hint(&self) -> Option<&'static str> {
        Some(DEBUG_VIRTUAL_ENDPOINT)
    }

    fn device_name_hint(&self) -> Option<&'static str> {
        Some(DEBUG_VIRTUAL_DEVICE_NAME)
    }
}
