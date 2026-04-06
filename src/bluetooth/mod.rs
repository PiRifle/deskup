//! BLE adapter management and device discovery.
//!
//! # TODO (fill in after reverse engineering)
//!
//! - Identify the correct GATT service UUID used by the desk.
//! - Identify the write characteristic UUID (commands → desk).
//! - Identify the notify characteristic UUID (desk → host, height updates).

use anyhow::{Context, Result};
use btleplug::api::{Central, Manager as _, Peripheral as _, ScanFilter};
use btleplug::platform::{Manager, Peripheral};
use log::{debug, info};
use std::time::Duration;
use tokio::time;

// ---------------------------------------------------------------------------
// UUIDs — fill these in once the protocol is known
// ---------------------------------------------------------------------------

/// GATT service UUID advertised by the desk.
/// Replace with the real value discovered during reverse engineering.
#[allow(dead_code)]
pub const DESK_SERVICE_UUID: &str = "TODO: e.g. 0000ff12-0000-1000-8000-00805f9b34fb";

/// Write-without-response characteristic UUID (host → desk).
pub const WRITE_CHAR_UUID: &str = "TODO: e.g. 0000ff01-0000-1000-8000-00805f9b34fb";

/// Notify characteristic UUID (desk → host).
#[allow(dead_code)]
pub const NOTIFY_CHAR_UUID: &str = "TODO: e.g. 0000ff02-0000-1000-8000-00805f9b34fb";

// ---------------------------------------------------------------------------
// Discovery helpers
// ---------------------------------------------------------------------------

/// Scan for BLE peripherals and return all devices whose name contains
/// `name_filter` (case-insensitive).
pub async fn scan_for_devices(name_filter: &str) -> Result<Vec<Peripheral>> {
    let manager = Manager::new().await.context("Failed to create BLE manager")?;
    let adapters = manager
        .adapters()
        .await
        .context("Failed to list BLE adapters")?;

    let adapter = adapters
        .into_iter()
        .next()
        .context("No Bluetooth adapter found")?;

    info!("Scanning for BLE devices (filter: {:?})…", name_filter);
    adapter
        .start_scan(ScanFilter::default())
        .await
        .context("Failed to start BLE scan")?;

    time::sleep(Duration::from_secs(3)).await;

    let peripherals = adapter
        .peripherals()
        .await
        .context("Failed to list peripherals")?;

    let mut matches = Vec::new();
    for p in peripherals {
        if let Some(props) = p.properties().await? {
            let name = props.local_name.unwrap_or_default();
            debug!("Found device: {}", name);
            if name.to_lowercase().contains(&name_filter.to_lowercase()) {
                matches.push(p);
            }
        }
    }

    Ok(matches)
}

/// Find the first BLE peripheral whose name contains `name_filter` and
/// connect to it.
pub async fn connect(name_filter: &str) -> Result<Peripheral> {
    let devices = scan_for_devices(name_filter).await?;

    let peripheral = devices
        .into_iter()
        .next()
        .with_context(|| format!("No device matching {:?} found", name_filter))?;

    info!("Connecting to desk…");
    peripheral
        .connect()
        .await
        .context("Failed to connect to desk")?;

    peripheral
        .discover_services()
        .await
        .context("Failed to discover GATT services")?;

    info!("Connected and services discovered.");
    Ok(peripheral)
}

/// Disconnect from the peripheral gracefully.
pub async fn disconnect(peripheral: &Peripheral) -> Result<()> {
    if peripheral.is_connected().await? {
        peripheral.disconnect().await?;
        info!("Disconnected from desk.");
    }
    Ok(())
}

/// Return the write characteristic, or an error if not found.
pub fn write_characteristic(
    peripheral: &Peripheral,
) -> Result<btleplug::api::Characteristic> {
    use std::str::FromStr;
    use uuid::Uuid;
    let uuid = Uuid::from_str(WRITE_CHAR_UUID)
        .context("WRITE_CHAR_UUID is not a valid UUID — update bluetooth/mod.rs")?;
    peripheral
        .characteristics()
        .into_iter()
        .find(|c| c.uuid == uuid)
        .with_context(|| format!("Write characteristic {} not found", uuid))
}
