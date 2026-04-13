//! Peripheral abstraction service over btleplug primitives.

use anyhow::{anyhow, Context, Result};
use btleplug::api::{Central, Characteristic, Manager as _, Peripheral as _, ScanFilter};
use btleplug::platform::{Adapter, Manager, Peripheral};
use log::{debug, info, warn};
use std::time::Duration;
use tokio::time;

use crate::core::contracts::{HandshakeMetadata, TransportEndpoint};
use crate::core::model::DeviceBinding;

/// CCCD (Client Characteristic Configuration Descriptor) UUID — enables notifications.
const CCCD_UUID: &str = "00002902-0000-1000-8000-00805f9b34fb";
const CONNECT_MAX_ATTEMPTS: u8 = 3;
const CONNECT_RETRY_DELAY_MS: u64 = 450;
const ACTIVE_SCAN_TIMEOUT_SECS: u64 = 10;
const ACTIVE_SCAN_POLL_MS: u64 = 350;
const ACTIVE_CONNECT_COOLDOWN_MS: u64 = 1200;

/// Wrapper service around a connected BLE peripheral.
pub struct PeripheralService {
    peripheral: Peripheral,
}

impl PeripheralService {
    fn is_transient_connect_error(err: &anyhow::Error) -> bool {
        let err_text = format!("{err:#}").to_lowercase();
        err_text.contains("le-connection-abort-by-local")
            || err_text.contains("service discovery timed out")
            || err_text.contains("discover") && err_text.contains("timed out")
    }

    async fn connect_and_discover(peripheral: &Peripheral, device_label: &str) -> Result<()> {
        for attempt in 1..=CONNECT_MAX_ATTEMPTS {
            let connect_result = async {
                peripheral
                    .connect()
                    .await
                    .context("Failed to connect to desk")?;
                peripheral
                    .discover_services()
                    .await
                    .context("Failed to discover GATT services")?;
                Ok::<(), anyhow::Error>(())
            }
            .await;

            match connect_result {
                Ok(()) => return Ok(()),
                Err(err) => {
                    let can_retry =
                        attempt < CONNECT_MAX_ATTEMPTS && Self::is_transient_connect_error(&err);
                    if !can_retry {
                        return Err(err);
                    }

                    warn!(
                        "Transient BLE connect/discovery failure while connecting to '{}' (attempt {}/{}). Retrying…",
                        device_label, attempt, CONNECT_MAX_ATTEMPTS
                    );
                    let _ = peripheral.disconnect().await;
                    time::sleep(Duration::from_millis(CONNECT_RETRY_DELAY_MS)).await;
                }
            }
        }

        Err(anyhow!(
            "Failed to connect to '{}' after {} attempts",
            device_label,
            CONNECT_MAX_ATTEMPTS
        ))
    }

    /// Connect using a persisted binding.
    pub async fn connect_from_binding(binding: &DeviceBinding) -> Result<Self> {
        match &binding.endpoint {
            TransportEndpoint::BluetoothAddress(address) => {
                Self::connect_cached_by_address(address).await
            }
            TransportEndpoint::DebugVirtual(id) => Err(anyhow!(
                "Debug virtual endpoint '{}' does not use BLE transport",
                id
            )),
        }
    }

    /// Connect to a BLE device by name (with optional filter) and discover services.
    pub async fn connect(name_filter: &str) -> Result<Self> {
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

        info!("Actively scanning for device: {:?}", name_filter);
        adapter
            .start_scan(ScanFilter::default())
            .await
            .context("Failed to start BLE scan")?;
        let scan_deadline = time::Instant::now() + Duration::from_secs(ACTIVE_SCAN_TIMEOUT_SECS);
        let poll_interval = Duration::from_millis(ACTIVE_SCAN_POLL_MS);
        let connect_cooldown = Duration::from_millis(ACTIVE_CONNECT_COOLDOWN_MS);
        let mut next_attempt_at = time::Instant::now();
        let mut last_err: Option<anyhow::Error> = None;

        while time::Instant::now() < scan_deadline {
            if let Some((peripheral, name)) =
                Self::find_peripheral_by_name(&adapter, &name_filter_lower).await?
            {
                let now = time::Instant::now();
                if now >= next_attempt_at {
                    info!("Discovered device '{}', connecting…", name);
                    match Self::connect_and_discover(&peripheral, &name).await {
                        Ok(()) => {
                            let _ = adapter.stop_scan().await;
                            info!("Connected and services discovered.");
                            debug_characteristics(&peripheral);
                            return Ok(Self::from_connected(peripheral));
                        }
                        Err(err) => {
                            warn!(
                                "Connect attempt for '{}' failed during active scan: {:#}",
                                name, err
                            );
                            let _ = peripheral.disconnect().await;
                            last_err = Some(err);
                            next_attempt_at = now + connect_cooldown;
                        }
                    }
                }
            }
            time::sleep(poll_interval).await;
        }
        let _ = adapter.stop_scan().await;

        if let Some(err) = last_err {
            return Err(err.context(format!(
                "Failed to connect to a discovered device matching {:?}",
                name_filter
            )));
        }

        Err(anyhow!(
            "No device matching {:?} was discovered during active scan",
            name_filter
        ))
    }

    async fn connect_cached_by_address(address: &str) -> Result<Self> {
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

        info!("Actively scanning to discover saved device '{}'…", address);
        adapter
            .start_scan(ScanFilter::default())
            .await
            .context("Failed to start BLE scan")?;

        let scan_deadline = time::Instant::now() + Duration::from_secs(ACTIVE_SCAN_TIMEOUT_SECS);
        let poll_interval = Duration::from_millis(ACTIVE_SCAN_POLL_MS);
        let connect_cooldown = Duration::from_millis(ACTIVE_CONNECT_COOLDOWN_MS);
        let mut next_attempt_at = time::Instant::now();
        let mut last_err: Option<anyhow::Error> = None;

        while time::Instant::now() < scan_deadline {
            if let Some(p) = Self::find_peripheral_by_address(&adapter, address).await? {
                let now = time::Instant::now();
                if now >= next_attempt_at {
                    info!("Discovered saved device '{}', connecting…", address);
                    match Self::connect_and_discover(&p, address).await {
                        Ok(()) => {
                            let _ = adapter.stop_scan().await;
                            info!("Connected and services discovered.");
                            debug_characteristics(&p);
                            return Ok(Self::from_connected(p));
                        }
                        Err(err) => {
                            warn!(
                                "Connect attempt for saved device '{}' failed during active scan: {:#}",
                                address, err
                            );
                            let _ = p.disconnect().await;
                            last_err = Some(err);
                            next_attempt_at = now + connect_cooldown;
                        }
                    }
                }
            }
            time::sleep(poll_interval).await;
        }
        let _ = adapter.stop_scan().await;

        if let Some(err) = last_err {
            return Err(err.context(format!(
                "Failed to connect to saved device '{}' after active rediscovery",
                address
            )));
        }

        Err(anyhow!(
            "Saved device '{}' was not discovered during active scan. Run `deskup scan` to refresh selection.",
            address
        ))
    }

    async fn find_peripheral_by_name(
        adapter: &Adapter,
        name_filter_lower: &str,
    ) -> Result<Option<(Peripheral, String)>> {
        let peripherals = adapter
            .peripherals()
            .await
            .context("Failed to list peripherals")?;

        for p in peripherals {
            let Some(props) = p.properties().await.ok().flatten() else {
                continue;
            };
            let name = props.local_name.unwrap_or_default();
            if name_filter_lower.is_empty() || name.to_lowercase().contains(name_filter_lower) {
                return Ok(Some((p, name)));
            }
        }
        Ok(None)
    }

    async fn find_peripheral_by_address(
        adapter: &Adapter,
        address: &str,
    ) -> Result<Option<Peripheral>> {
        let peripherals = adapter
            .peripherals()
            .await
            .context("Failed to list peripherals")?;

        for p in peripherals {
            let Some(props) = p.properties().await.ok().flatten() else {
                continue;
            };
            if props.address.to_string() == address {
                return Ok(Some(p));
            }
        }
        Ok(None)
    }

    /// Build the service from an already connected+discovered peripheral.
    pub fn from_connected(peripheral: Peripheral) -> Self {
        Self { peripheral }
    }

    /// Access the wrapped peripheral.
    pub fn peripheral(&self) -> &Peripheral {
        &self.peripheral
    }

    /// Capture transport-agnostic handshake metadata from a connected peripheral.
    pub fn handshake_metadata(peripheral: &Peripheral) -> HandshakeMetadata {
        HandshakeMetadata {
            characteristic_uuids: peripheral
                .characteristics()
                .iter()
                .map(|c| c.uuid.to_string())
                .collect(),
        }
    }

    /// Enable notifications on a characteristic for the wrapped peripheral.
    pub async fn enable_notifications(&self, characteristic: &Characteristic) -> Result<()> {
        Self::enable_notifications_on(&self.peripheral, characteristic).await
    }

    /// Disconnect the wrapped peripheral gracefully.
    pub async fn disconnect(&self) -> Result<()> {
        Self::disconnect_peripheral(&self.peripheral).await
    }

    /// Enable notifications on any peripheral/characteristic pair.
    pub async fn enable_notifications_on(
        peripheral: &Peripheral,
        characteristic: &Characteristic,
    ) -> Result<()> {
        debug!(
            "Characteristic {} has {} descriptors",
            characteristic.uuid,
            characteristic.descriptors.len()
        );

        if let Some(cccd) = characteristic
            .descriptors
            .iter()
            .find(|d| d.uuid.to_string() == CCCD_UUID)
        {
            debug!("Found CCCD descriptor, attempting to write 0x01 0x00 to enable notifications");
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

    /// Disconnect from a peripheral gracefully.
    pub async fn disconnect_peripheral(peripheral: &Peripheral) -> Result<()> {
        if peripheral.is_connected().await? {
            peripheral.disconnect().await?;
            info!("Disconnected from desk.");
        }
        Ok(())
    }
}

fn debug_characteristics(peripheral: &Peripheral) {
    debug!("Available characteristics on device:");
    for chars in peripheral.characteristics() {
        debug!("  UUID: {}, Properties: {:?}", chars.uuid, chars.properties);
    }
}
