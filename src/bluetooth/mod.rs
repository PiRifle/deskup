//! BLE adapter management and device discovery.

use anyhow::{Context, Result};
use btleplug::api::{Central, Manager as _, Peripheral as _, ScanFilter};
use btleplug::platform::{Manager, Peripheral};
use log::{debug, info};
use std::time::Duration;
use tokio::time;

// ---------------------------------------------------------------------------
// GATT UUIDs — from actual device scan (docs/protocol.md may have errors)
// ---------------------------------------------------------------------------

/// GATT service UUID advertised by the desk.
#[allow(dead_code)]
pub const DESK_SERVICE_UUID: &str = "0000ff01-0000-1000-8000-00805f9b34fb";

/// Write-without-response characteristic UUID (host → desk).
/// Note: Protocol docs listed 0xff13 as write, but on this device 0xff02 is write
pub const WRITE_CHAR_UUID: &str = "0000ff02-0000-1000-8000-00805f9b34fb";

/// Notify characteristic UUID (desk → host) for height notifications.
/// The protocol docs incorrectly listed 0xff02 as notify, but on this device
/// 0xff01 has NOTIFY property and appears to be the height notification source.
pub const NOTIFY_CHAR_UUID: &str = "0000ff01-0000-1000-8000-00805f9b34fb";

// ---------------------------------------------------------------------------
// Discovery helpers
// ---------------------------------------------------------------------------

/// Scan for BLE peripherals and return only devices with proper desk GATT characteristics.
/// Optionally filters by name if `name_filter` is provided (case-insensitive).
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
            
            // Filter by name if provided
            if !name_filter.is_empty()
                && !name.to_lowercase().contains(&name_filter.to_lowercase())
            {
                continue;
            }

            // Try to connect with a timeout to discover and validate desk characteristics
            let is_valid_desk = match time::timeout(
                Duration::from_secs(5),
                validate_desk_device(&p),
            )
            .await
            {
                Ok(Ok(valid)) => valid,
                Ok(Err(e)) => {
                    debug!("Failed to validate device '{}': {}", name, e);
                    false
                }
                Err(_) => {
                    debug!("Timeout validating device '{}' (device may be unavailable)", name);
                    false
                }
            };

            if is_valid_desk {
                debug!("Device '{}' has valid desk characteristics", name);
                matches.push(p);
            } else {
                debug!("Device '{}' does not have desk characteristics", name);
            }
        }
    }

    Ok(matches)
}

/// Try to connect to a device and validate it has desk characteristics.
async fn validate_desk_device(p: &Peripheral) -> Result<bool> {
    p.connect().await?;
    
    // Use a timeout for service discovery too
    time::timeout(Duration::from_secs(3), p.discover_services())
        .await
        .context("Service discovery timed out")??;
    
    let is_valid = has_desk_characteristics(p);
    
    // Disconnect after validation
    let _ = p.disconnect().await;
    
    Ok(is_valid)
}

/// Check if a peripheral has the required desk GATT characteristics.
fn has_desk_characteristics(peripheral: &Peripheral) -> bool {
    use std::str::FromStr;
    use uuid::Uuid;

    let write_uuid = Uuid::from_str(WRITE_CHAR_UUID).unwrap();
    let notify_uuid = Uuid::from_str(NOTIFY_CHAR_UUID).unwrap();

    let has_write = peripheral
        .characteristics()
        .iter()
        .any(|c| c.uuid == write_uuid);
    
    let has_notify = peripheral
        .characteristics()
        .iter()
        .any(|c| c.uuid == notify_uuid);

    has_write && has_notify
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
    
    // Debug: log all characteristics and their properties
    debug!("Available characteristics on device:");
    for chars in peripheral.characteristics() {
        debug!(
            "  UUID: {}, Properties: {:?}",
            chars.uuid, chars.properties
        );
    }
    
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

/// CCCD (Client Characteristic Configuration Descriptor) UUID — enables notifications.
const CCCD_UUID: &str = "00002902-0000-1000-8000-00805f9b34fb";

/// Enable notifications on the notify characteristic.
/// 
/// Some BLE stacks (e.g., BlueZ with certain configurations) may not populate
/// descriptors in the characteristic object. In such cases, we skip manual CCCD
/// configuration and rely on the btleplug subscribe() implementation to handle it.
pub async fn enable_notifications(
    peripheral: &Peripheral,
    characteristic: &btleplug::api::Characteristic,
) -> Result<()> {
    debug!(
        "Characteristic {} has {} descriptors",
        characteristic.uuid,
        characteristic.descriptors.len()
    );

    // Try to find and write to CCCD descriptor if available
    if let Some(cccd) = characteristic
        .descriptors
        .iter()
        .find(|d| d.uuid.to_string() == CCCD_UUID)
    {
        debug!("Found CCCD descriptor, attempting to write 0x01 0x00 to enable notifications");
        // Try to write CCCD, but don't fail if it's not writable
        match peripheral.write_descriptor(cccd, &[0x01, 0x00]).await {
            Ok(_) => debug!("Successfully wrote to CCCD descriptor"),
            Err(e) => {
                debug!("CCCD write failed (may not be writable): {}. Continuing anyway.", e);
            }
        }
    } else {
        debug!(
            "CCCD descriptor not found in characteristic object (BlueZ limitation). \
             Relying on subscribe() to handle notification enablement."
        );
    }

    Ok(())
}

// ---------------------------------------------------------------------------
// Characteristic helpers
// ---------------------------------------------------------------------------

fn find_characteristic(
    peripheral: &Peripheral,
    uuid_str: &str,
) -> Result<btleplug::api::Characteristic> {
    use std::str::FromStr;
    use uuid::Uuid;
    let uuid = Uuid::from_str(uuid_str)
        .with_context(|| format!("Invalid UUID: {uuid_str}"))?;
    peripheral
        .characteristics()
        .into_iter()
        .find(|c| c.uuid == uuid)
        .with_context(|| format!("Characteristic {uuid} not found on device"))
}

/// Return the write-without-response characteristic (`0xff13`).
pub fn write_characteristic(peripheral: &Peripheral) -> Result<btleplug::api::Characteristic> {
    find_characteristic(peripheral, WRITE_CHAR_UUID)
}

/// Return the notify characteristic (`0xff02`).
pub fn notify_characteristic(peripheral: &Peripheral) -> Result<btleplug::api::Characteristic> {
    find_characteristic(peripheral, NOTIFY_CHAR_UUID)
}

