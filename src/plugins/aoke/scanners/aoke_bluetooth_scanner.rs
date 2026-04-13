//! Scanner plugin for AOKE Bluetooth desks.

use anyhow::Result;
use btleplug::api::Peripheral as _;
use btleplug::platform::Peripheral;
use uuid::Uuid;

use crate::core::contracts::{ScannerPlugin, TransportKind};

pub const AOKE_SCANNER_ID: &str = "aoke-blt-scanner-v1";
pub const AOKE_SCANNER_DISPLAY_NAME: &str = "AOKE BLT Scanner";
/// GATT service UUID advertised by AOKE desks.
#[allow(dead_code)]
pub const DESK_SERVICE_UUID: &str = "0000ff01-0000-1000-8000-00805f9b34fb";
/// Write-without-response characteristic UUID (host → desk).
pub const WRITE_CHAR_UUID: &str = "0000ff02-0000-1000-8000-00805f9b34fb";
/// Notify characteristic UUID (desk → host) for height notifications.
pub const NOTIFY_CHAR_UUID: &str = "0000ff01-0000-1000-8000-00805f9b34fb";

pub struct AokeBluetoothScanner {
    write_uuid: Uuid,
    notify_uuid: Uuid,
}

impl AokeBluetoothScanner {
    pub fn new() -> Result<Self> {
        Ok(Self {
            write_uuid: Uuid::parse_str(WRITE_CHAR_UUID)?,
            notify_uuid: Uuid::parse_str(NOTIFY_CHAR_UUID)?,
        })
    }
}

impl ScannerPlugin for AokeBluetoothScanner {
    fn id(&self) -> &'static str {
        AOKE_SCANNER_ID
    }

    fn display_name(&self) -> &'static str {
        AOKE_SCANNER_DISPLAY_NAME
    }

    fn transport(&self) -> TransportKind {
        TransportKind::Bluetooth
    }

    fn advertisement_match(&self, device_name: &str) -> bool {
        device_name.starts_with("BLT_")
    }

    fn handshake_match(&self, peripheral: &Peripheral) -> bool {
        let has_write = peripheral
            .characteristics()
            .iter()
            .any(|c| c.uuid == self.write_uuid);
        let has_notify = peripheral
            .characteristics()
            .iter()
            .any(|c| c.uuid == self.notify_uuid);
        has_write && has_notify
    }
}
