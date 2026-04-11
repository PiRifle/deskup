//! BLE adapter management and device discovery.

use anyhow::{anyhow, Context, Result};
use btleplug::api::{Central, Manager as _, Peripheral as _, ScanFilter};
use btleplug::platform::{Adapter, Manager, Peripheral};
use log::{debug, info};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::time::Duration;
use tokio::task::JoinSet;
use tokio::time;

// ---------------------------------------------------------------------------
// GATT UUIDs validated from device scan captures.
// ---------------------------------------------------------------------------

/// GATT service UUID advertised by the desk.
#[allow(dead_code)]
pub const DESK_SERVICE_UUID: &str = "0000ff01-0000-1000-8000-00805f9b34fb";

/// Write-without-response characteristic UUID (host → desk).
pub const WRITE_CHAR_UUID: &str = "0000ff02-0000-1000-8000-00805f9b34fb";

/// Notify characteristic UUID (desk → host) for height notifications.
/// `0xff01` has NOTIFY property and is the height notification source.
pub const NOTIFY_CHAR_UUID: &str = "0000ff01-0000-1000-8000-00805f9b34fb";
const VALIDATION_TIMEOUT_SECS: u64 = 5;

// ---------------------------------------------------------------------------
// Discovery helpers
// ---------------------------------------------------------------------------

/// Scan for BLE peripherals and filter to only those with desk GATT characteristics.
/// Uses name pattern matching (BLT_*) to quickly identify desks, then validates with GATT check.
pub async fn scan_for_devices(name_filter: &str) -> Result<Vec<Peripheral>> {
    let manager = Manager::new()
        .await
        .context("Failed to create BLE manager")?;
    let adapters = manager
        .adapters()
        .await
        .context("Failed to list BLE adapters")?;

    let adapter = adapters
        .into_iter()
        .next()
        .ok_or_else(|| anyhow!("No Bluetooth adapters found"))?;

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
                        debug!(
                            "Device '{}' looks like desk but has wrong GATT structure",
                            name
                        );
                        None
                    }
                    Ok(Err(e)) => {
                        debug!("Failed to validate device '{}': {}", name, e);
                        None
                    }
                    Err(_) => {
                        debug!(
                            "Timeout validating device '{}' (device may be unresponsive)",
                            name
                        );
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
    for (p, _name) in results.into_iter().flatten() {
        matches.push(p);
    }

    Ok(matches)
}

/// Current validation status for a desk-like scanned device.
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
}

enum ValidationOutcome {
    Desk(Peripheral),
    Rejected,
    ValidationFailed,
}

struct ValidationResult {
    address: String,
    outcome: ValidationOutcome,
}

/// Stateful scanner that supports live, continuously updating desk discovery.
pub struct RealtimeDeskScanner {
    adapter: Adapter,
    name_filter_lower: String,
    devices: BTreeMap<String, ScanDevice>,
    desks: HashMap<String, Peripheral>,
    validating: HashSet<String>,
    validation_tasks: JoinSet<ValidationResult>,
}

impl RealtimeDeskScanner {
    /// Create and start a realtime BLE scan.
    pub async fn new(name_filter: &str) -> Result<Self> {
        let manager = Manager::new()
            .await
            .context("Failed to create BLE manager")?;
        let adapters = manager
            .adapters()
            .await
            .context("Failed to list BLE adapters")?;
        let adapter = adapters
            .into_iter()
            .next()
            .ok_or_else(|| anyhow!("No Bluetooth adapters found"))?;

        adapter
            .start_scan(ScanFilter::default())
            .await
            .context("Failed to start BLE scan")?;

        Ok(Self {
            adapter,
            name_filter_lower: name_filter.to_lowercase(),
            devices: BTreeMap::new(),
            desks: HashMap::new(),
            validating: HashSet::new(),
            validation_tasks: JoinSet::new(),
        })
    }

    /// Poll peripherals and process completed validations.
    pub async fn tick(&mut self) -> Result<()> {
        let peripherals = self
            .adapter
            .peripherals()
            .await
            .context("Failed to list peripherals")?;

        for peripheral in peripherals {
            let Some(props) = peripheral.properties().await.ok().flatten() else {
                continue;
            };
            let name = props.local_name.unwrap_or_default();
            if !self.name_filter_lower.is_empty()
                && !name.to_lowercase().contains(&self.name_filter_lower)
            {
                continue;
            }
            if !name.starts_with("BLT_") {
                continue;
            }

            let address = props.address.to_string();
            let display_name = if name.is_empty() {
                "(unnamed)".to_string()
            } else {
                name.clone()
            };

            self.devices
                .entry(address.clone())
                .or_insert_with(|| ScanDevice {
                    name: display_name,
                    address: address.clone(),
                    status: ScanDeviceStatus::Discovered,
                });

            if self.validating.contains(&address) || self.desks.contains_key(&address) {
                continue;
            }
            if self.devices.get(&address).is_some_and(|d| {
                matches!(
                    d.status,
                    ScanDeviceStatus::Rejected | ScanDeviceStatus::ValidationFailed
                )
            }) {
                continue;
            }

            if let Some(device) = self.devices.get_mut(&address) {
                device.status = ScanDeviceStatus::Validating;
            }
            self.validating.insert(address.clone());

            self.validation_tasks
                .spawn(validate_candidate(peripheral, address));
        }

        while let Some(task_result) = self.validation_tasks.try_join_next() {
            let result = task_result.context("Device validation task failed")?;
            self.apply_validation_result(result);
        }

        Ok(())
    }

    fn apply_validation_result(&mut self, result: ValidationResult) {
        self.validating.remove(&result.address);
        if let Some(device) = self.devices.get_mut(&result.address) {
            match result.outcome {
                ValidationOutcome::Desk(peripheral) => {
                    device.status = ScanDeviceStatus::Desk;
                    self.desks.insert(result.address, peripheral);
                }
                ValidationOutcome::Rejected => {
                    device.status = ScanDeviceStatus::Rejected;
                }
                ValidationOutcome::ValidationFailed => {
                    device.status = ScanDeviceStatus::ValidationFailed;
                }
            }
        }
    }

    /// Return a stable snapshot of desk-like devices discovered so far.
    pub fn snapshot(&self) -> Vec<ScanDevice> {
        self.devices.values().cloned().collect()
    }

    /// Stop scanning immediately and cancel any in-flight validations.
    pub async fn stop(&mut self) -> Result<()> {
        let pending: Vec<String> = self.validating.iter().cloned().collect();
        self.validation_tasks.abort_all();
        self.validating.clear();
        for address in pending {
            if let Some(device) = self.devices.get_mut(&address) {
                device.status = ScanDeviceStatus::ValidationFailed;
            }
        }
        self.adapter
            .stop_scan()
            .await
            .context("Failed to stop BLE scan")?;
        Ok(())
    }
}

async fn validate_candidate(peripheral: Peripheral, address: String) -> ValidationResult {
    let outcome = match time::timeout(
        Duration::from_secs(VALIDATION_TIMEOUT_SECS),
        is_desk_device(&peripheral),
    )
    .await
    {
        Ok(Ok(true)) => ValidationOutcome::Desk(peripheral),
        Ok(Ok(false)) => ValidationOutcome::Rejected,
        Ok(Err(_)) | Err(_) => ValidationOutcome::ValidationFailed,
    };
    ValidationResult { address, outcome }
}

/// Check if a peripheral is an AOKE desk by validating it has the required characteristics.
async fn is_desk_device(p: &Peripheral) -> Result<bool> {
    debug!("Attempting to connect to device...");
    p.connect().await.context("Failed to connect")?;
    debug!("Connected, discovering services...");

    p.discover_services()
        .await
        .context("Failed to discover services")?;
    debug!("Services discovered");

    let has_desk_chars = has_desk_characteristics(p);
    debug!("Desk characteristics check: {}", has_desk_chars);

    // Disconnect
    let _ = p.disconnect().await;

    Ok(has_desk_chars)
}

/// Check if a peripheral has the required desk GATT characteristics.
fn has_desk_characteristics(peripheral: &Peripheral) -> bool {
    use uuid::Uuid;

    let write_uuid = match Uuid::parse_str(WRITE_CHAR_UUID) {
        Ok(uuid) => uuid,
        Err(e) => {
            debug!(
                "Invalid write characteristic UUID '{}': {}",
                WRITE_CHAR_UUID, e
            );
            return false;
        }
    };
    let notify_uuid = match Uuid::parse_str(NOTIFY_CHAR_UUID) {
        Ok(uuid) => uuid,
        Err(e) => {
            debug!(
                "Invalid notify characteristic UUID '{}': {}",
                NOTIFY_CHAR_UUID, e
            );
            return false;
        }
    };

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
/// Connect to a BLE device by name (with optional filter) without rescanning.
/// This directly looks for a device in the already-discovered peripherals,
/// or performs a quick scan if nothing is available.
pub async fn connect(name_filter: &str) -> Result<Peripheral> {
    let manager = Manager::new()
        .await
        .context("Failed to create BLE manager")?;
    let adapters = manager
        .adapters()
        .await
        .context("Failed to list BLE adapters")?;

    let adapter = adapters
        .into_iter()
        .next()
        .ok_or_else(|| anyhow!("No Bluetooth adapters found"))?;
    let name_filter_lower = name_filter.to_lowercase();

    info!("Looking for device: {:?}", name_filter);

    // First, check already-discovered peripherals (instant, no scan)
    let peripherals = adapter
        .peripherals()
        .await
        .context("Failed to list peripherals")?;

    // Look for matching device in current peripherals
    for p in peripherals {
        if let Some(props) = p.properties().await.ok().flatten() {
            let name = props.local_name.unwrap_or_default();
            if name_filter.is_empty() || name.to_lowercase().contains(&name_filter_lower) {
                info!("Found device '{}' in cache, connecting…", name);
                p.connect().await.context("Failed to connect to desk")?;

                p.discover_services()
                    .await
                    .context("Failed to discover GATT services")?;

                info!("Connected and services discovered.");

                debug!("Available characteristics on device:");
                for chars in p.characteristics() {
                    debug!("  UUID: {}, Properties: {:?}", chars.uuid, chars.properties);
                }

                return Ok(p);
            }
        }
    }

    // Device not found in cache, do a quick scan
    info!("Device not in cache, scanning for 3 seconds…");

    adapter
        .start_scan(ScanFilter::default())
        .await
        .context("Failed to start BLE scan")?;

    // Shorter scan - just 3 seconds for direct connection
    tokio::time::sleep(Duration::from_secs(3)).await;

    let peripherals = adapter
        .peripherals()
        .await
        .context("Failed to list peripherals")?;

    let _ = adapter.stop_scan().await;

    // Find matching device
    let mut matched = None;
    for p in peripherals {
        if let Some(props) = p.properties().await.ok().flatten() {
            let name = props.local_name.unwrap_or_default();
            if name_filter.is_empty() || name.to_lowercase().contains(&name_filter_lower) {
                matched = Some(p);
                break;
            }
        }
    }
    let peripheral =
        matched.with_context(|| format!("No device matching {:?} found", name_filter))?;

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

    debug!("Available characteristics on device:");
    for chars in peripheral.characteristics() {
        debug!("  UUID: {}, Properties: {:?}", chars.uuid, chars.properties);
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
                debug!(
                    "CCCD write failed (may not be writable): {}. Continuing anyway.",
                    e
                );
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
    let uuid = Uuid::from_str(uuid_str).with_context(|| format!("Invalid UUID: {uuid_str}"))?;
    peripheral
        .characteristics()
        .into_iter()
        .find(|c| c.uuid == uuid)
        .with_context(|| format!("Characteristic {uuid} not found on device"))
}

/// Return the write-without-response characteristic (`0xff02`).
pub fn write_characteristic(peripheral: &Peripheral) -> Result<btleplug::api::Characteristic> {
    find_characteristic(peripheral, WRITE_CHAR_UUID)
}

/// Return the notify characteristic (`0xff01`).
pub fn notify_characteristic(peripheral: &Peripheral) -> Result<btleplug::api::Characteristic> {
    find_characteristic(peripheral, NOTIFY_CHAR_UUID)
}
