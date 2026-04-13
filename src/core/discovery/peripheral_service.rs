//! Peripheral abstraction service over btleplug primitives.

use anyhow::{anyhow, Context, Result};
use btleplug::api::{Central, Characteristic, Manager as _, Peripheral as _, ScanFilter};
use btleplug::platform::{Manager, Peripheral};
use log::{debug, info};
use std::time::Duration;
use tokio::time;

use crate::core::contracts::TransportEndpoint;
use crate::core::model::DeviceBinding;

/// CCCD (Client Characteristic Configuration Descriptor) UUID — enables notifications.
const CCCD_UUID: &str = "00002902-0000-1000-8000-00805f9b34fb";

/// Wrapper service around a connected BLE peripheral.
pub struct PeripheralService {
    peripheral: Peripheral,
}

impl PeripheralService {
    /// Connect using a persisted binding, without starting a new scan.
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

        info!("Looking for device: {:?}", name_filter);

        let peripherals = adapter
            .peripherals()
            .await
            .context("Failed to list peripherals")?;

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
                    debug_characteristics(&p);
                    return Ok(Self::from_connected(p));
                }
            }
        }

        info!("Device not in cache, scanning for 3 seconds…");

        adapter
            .start_scan(ScanFilter::default())
            .await
            .context("Failed to start BLE scan")?;

        time::sleep(Duration::from_secs(3)).await;

        let peripherals = adapter
            .peripherals()
            .await
            .context("Failed to list peripherals")?;

        let _ = adapter.stop_scan().await;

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
        debug_characteristics(&peripheral);
        Ok(Self::from_connected(peripheral))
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

        let peripherals = adapter
            .peripherals()
            .await
            .context("Failed to list peripherals")?;

        for p in peripherals {
            let Some(props) = p.properties().await.ok().flatten() else {
                continue;
            };
            if props.address.to_string() != address {
                continue;
            }

            info!("Found saved device '{}' in cache, connecting…", address);
            p.connect().await.context("Failed to connect to desk")?;
            p.discover_services()
                .await
                .context("Failed to discover GATT services")?;
            info!("Connected and services discovered.");
            debug_characteristics(&p);
            return Ok(Self::from_connected(p));
        }

        Err(anyhow!(
            "Saved device {} is not currently discoverable in adapter cache. Run `ergomate scan` to refresh selection.",
            address
        ))
    }

    /// Build the service from an already connected+discovered peripheral.
    pub fn from_connected(peripheral: Peripheral) -> Self {
        Self { peripheral }
    }

    /// Access the wrapped peripheral.
    pub fn peripheral(&self) -> &Peripheral {
        &self.peripheral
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
