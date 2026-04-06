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

/// Scan for BLE peripherals and filter to only those with desk GATT characteristics.
/// Uses name pattern matching (BLT_*) to quickly identify desks, then validates with GATT check.
pub async fn scan_for_devices(name_filter: &str) -> Result<Vec<Peripheral>> {
    let manager = Manager::new().await.context("Failed to create BLE manager")?;
    let adapters = manager
        .adapters()
        .await
        .context("Failed to list BLE adapters")?;

    if adapters.is_empty() {
        return Err(anyhow::anyhow!("No Bluetooth adapters found"));
    }

    let adapter = adapters.into_iter().next().unwrap();

    info!("Scanning for BLE devices (filter: {:?})…", name_filter);
    
    // Start scan
    adapter
        .start_scan(ScanFilter::default())
        .await
        .context("Failed to start BLE scan")?;

    info!("Scan started, discovering devices...");
    
    // Scan for 6 seconds to give devices time to advertise
    // We check devices as they appear
    let scan_duration = Duration::from_secs(6);
    let check_interval = Duration::from_millis(500);
    let mut last_count = 0;
    let start = time::Instant::now();
    
    while start.elapsed() < scan_duration {
        let peripherals = adapter
            .peripherals()
            .await
            .context("Failed to list peripherals")?;
        
        let new_count = peripherals.len();
        if new_count > last_count {
            debug!("Discovered {} device(s) so far", new_count);
            last_count = new_count;
        }
        
        time::sleep(check_interval).await;
    }

    info!("Scan window closed, collecting final peripheral list...");
    let peripherals = adapter
        .peripherals()
        .await
        .context("Failed to list peripherals")?;

    info!("Found {} total peripherals during scan", peripherals.len());

    // Stop scan to free adapter
    let _ = adapter.stop_scan().await;

    let mut matches = Vec::new();
    
    if peripherals.is_empty() {
        info!("No peripherals found during scan");
        return Ok(matches);
    }

    // Validate all devices concurrently with timeout
    let mut validation_futures = Vec::new();
    for p in peripherals {
        validation_futures.push(async move {
            if let Some(props) = p.properties().await.ok().flatten() {
                let name = props.local_name.unwrap_or_default();
                debug!("Found device: {} ({})", name, props.address);
                
                // Apply user name filter if provided
                if !name_filter.is_empty()
                    && !name.to_lowercase().contains(&name_filter.to_lowercase())
                {
                    debug!("Device '{}' filtered out by name filter", name);
                    return None;
                }

                // Pre-filter by Telink desk name pattern (BLT_* devices)
                // This quickly excludes non-desk devices without a connection attempt
                let looks_like_desk = name.starts_with("BLT_");
                
                if !looks_like_desk {
                    debug!("Device '{}' doesn't match desk name pattern (BLT_*)", name);
                    return None;
                }

                info!("Device '{}' matches desk pattern, validating...", name);

                // For desk-pattern devices, validate with connection + GATT check
                // 5-second timeout allows time for connection and service discovery
                match time::timeout(Duration::from_secs(5), is_desk_device(&p)).await {
                    Ok(Ok(true)) => {
                        info!("✓ Device '{}' validated as desk", name);
                        Some((p, name))
                    }
                    Ok(Ok(false)) => {
                        debug!("Device '{}' looks like desk but has wrong GATT structure", name);
                        None
                    }
                    Ok(Err(e)) => {
                        debug!("Failed to validate device '{}': {}", name, e);
                        None
                    }
                    Err(_) => {
                        debug!("Timeout validating device '{}' (device may be unresponsive)", name);
                        None
                    }
                }
            } else {
                None
            }
        });
    }

    // Run all validations concurrently
    let results = futures::future::join_all(validation_futures).await;
    for result in results {
        if let Some((p, _name)) = result {
            matches.push(p);
        }
    }

    Ok(matches)
}

/// Check if a peripheral is an AOKE desk by validating it has the required characteristics.
async fn is_desk_device(p: &Peripheral) -> Result<bool> {
    debug!("Attempting to connect to device...");
    p.connect().await.context("Failed to connect")?;
    debug!("Connected, discovering services...");
    
    p.discover_services().await.context("Failed to discover services")?;
    debug!("Services discovered");
    
    let has_desk_chars = has_desk_characteristics(p);
    debug!("Desk characteristics check: {}", has_desk_chars);
    
    // Disconnect 
    let _ = p.disconnect().await;
    
    Ok(has_desk_chars)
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

