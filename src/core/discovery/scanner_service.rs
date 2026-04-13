//! BLE scanner service for desk discovery and validation.

use anyhow::{anyhow, Context, Result};
use btleplug::api::{Central, Manager as _, Peripheral as _, ScanFilter};
use btleplug::platform::{Adapter, Manager, Peripheral};
use log::{debug, info, warn};
use std::collections::{BTreeMap, HashSet};
use std::time::Duration;
use tokio::task::JoinSet;
use tokio::time;

use super::validation_result::{ValidationOutcome, ValidationResult};
use crate::core::contracts::{TransportEndpoint, TransportKind};
use crate::core::model::{DeviceBinding, ScanDevice, ScanDeviceStatus, ScannerClaim};
use crate::core::registry::{
    claim_with_registered_scanners, registered_scanner_plugins, resolve_protocol_by_scanner_id,
};
use crate::core::support::{display_name_or_unnamed, name_matches_filter};

const VALIDATION_TIMEOUT_SECS: u64 = 7;
const VALIDATION_MAX_ATTEMPTS: u8 = 3;
const VALIDATION_RETRY_DELAY_MS: u64 = 350;

// TODO: this shouldnt exist, virtual devices should use the same functions but different transport.
pub fn virtual_scan_devices() -> Result<Vec<ScanDevice>> {
    let mut devices: BTreeMap<String, ScanDevice> = BTreeMap::new();

    for scanner in registered_scanner_plugins()? {
        if scanner.transport() != TransportKind::Debug {
            continue;
        }

        let claim = scanner.claim();
        let endpoint = scanner
            .virtual_endpoint()
            .unwrap_or("virtual://debug-device")
            .to_string();
        let device_name = scanner
            .virtual_device_name()
            .unwrap_or("virtual-device")
            .to_string();
        let (protocol_id, protocol) =
            resolve_protocol_by_scanner_id(claim.scanner_id).ok_or_else(|| {
                anyhow!(
                    "No registered protocol declares scanner '{}'",
                    claim.scanner_id
                )
            })?;

        let binding = DeviceBinding {
            device_name,
            transport: TransportKind::Debug,
            endpoint: TransportEndpoint::DebugVirtual(endpoint.clone()),
            scanner_id: claim.scanner_id.to_string(),
            scanner_display_name: claim.scanner_display_name.to_string(),
            protocol_id: protocol_id.to_string(),
            protocol_display_name: protocol.display_name().to_string(),
        };

        devices.insert(
            endpoint.clone(),
            ScanDevice {
                name: binding.device_name.clone(),
                address: endpoint,
                status: ScanDeviceStatus::Desk,
                scanner_display_name: Some(binding.scanner_display_name.clone()),
                protocol_display_name: Some(binding.protocol_display_name.clone()),
                binding: Some(binding),
            },
        );
    }

    Ok(devices.into_values().collect())
}

/// Scan for BLE peripherals and filter to only those validated by a registered scanner plugin.
pub async fn scan_for_devices(name_filter: &str) -> Result<Vec<Peripheral>> {
    let manager = Manager::new()
        .await
        // TODO: the bluetooth is a transport, it shouldnt be mentioned here. what about wifi?
        .context("Failed to create BLE manager")?;
    let adapters = manager
        .adapters()
        .await
        // TODO: the bluetooth is a transport, it shouldnt be mentioned here. what about wifi?
        .context("Failed to list BLE adapters")?;

    let adapter = adapters.into_iter().next();
    let Some(adapter) = adapter else {
        // TODO: the bluetooth is a transport, it shouldnt be mentioned here. what about wifi?
        info!("No Bluetooth adapters found; continuing without BLE scan");
        return Ok(Vec::new());
    };

    info!("Scanning for BLE devices (filter: {:?})…", name_filter);

    adapter
        .start_scan(ScanFilter::default())
        .await
        // TODO: the bluetooth is a transport, it shouldnt be mentioned here. what about wifi?
        .context("Failed to start BLE scan")?;

    info!("Scan started, discovering devices...");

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
    let _ = adapter.stop_scan().await;

    if peripherals.is_empty() {
        info!("No peripherals found during scan");
        return Ok(Vec::new());
    }

    let mut validation_futures = Vec::new();
    for p in peripherals {
        validation_futures.push(async move {
            let props = p.properties().await.ok().flatten()?;
            let name = props.local_name.unwrap_or_default();
            let address = props.address.to_string();
            debug!("Found device: {} ({})", name, address);

            if !name_matches_filter(&name, name_filter) {
                return None;
            }
            if !matches_any_scanner_advertisement(&name).unwrap_or(false) {
                return None;
            }

            match claim_device_with_retries(&p, &name).await {
                ClaimDeviceOutcome::Matched(c) => match binding_from_claim(c, name, address) {
                    Ok(binding) => {
                        info!(
                            "✓ Device '{}' validated by scanner '{}' ({})",
                            binding.device_name,
                            binding.scanner_display_name,
                            binding.protocol_display_name
                        );
                        Some(p)
                    }
                    Err(_) => None,
                },
                ClaimDeviceOutcome::Rejected | ClaimDeviceOutcome::ValidationFailed => None,
            }
        });
    }

    let results = futures::future::join_all(validation_futures).await;
    Ok(results.into_iter().flatten().collect())
}

/// Stateful scanner that supports live, continuously updating desk discovery.
pub struct RealtimeDeskScanner {
    adapter: Option<Adapter>,
    virtual_seeded: bool,
    name_filter_lower: String,
    devices: BTreeMap<String, ScanDevice>,
    desks: HashSet<String>,
    validating: HashSet<String>,
    validation_tasks: JoinSet<ValidationResult>,
}

impl RealtimeDeskScanner {
    /// Create and start a realtime BLE scan.
    pub async fn new(name_filter: &str) -> Result<Self> {
        let manager = Manager::new()
            .await
        // TODO: the bluetooth is a transport, it shouldnt be mentioned here. what about wifi?

            .context("Failed to create BLE manager")?;
        let adapters = manager
            .adapters()
            .await
        // TODO: the bluetooth is a transport, it shouldnt be mentioned here. what about wifi?

            .context("Failed to list BLE adapters")?;
        let adapter = adapters.into_iter().next();

        if let Some(adapter_ref) = adapter.as_ref() {
            adapter_ref
                .start_scan(ScanFilter::default())
                .await
        // TODO: the bluetooth is a transport, it shouldnt be mentioned here. what about wifi?
                
                .context("Failed to start BLE scan")?;
        } else {
            info!("No Bluetooth adapters found; realtime scanner will run virtual scanners only");
        }

        Ok(Self {
            adapter,
            virtual_seeded: false,
            name_filter_lower: name_filter.to_lowercase(),
            devices: BTreeMap::new(),
            desks: HashSet::new(),
            validating: HashSet::new(),
            validation_tasks: JoinSet::new(),
        })
    }

    /// Poll peripherals and process completed validations.
    pub async fn tick(&mut self) -> Result<()> {
        if !self.virtual_seeded {
            for device in virtual_scan_devices()? {
                if !self.name_filter_lower.is_empty()
                    && !name_matches_filter(&device.name, &self.name_filter_lower)
                {
                    continue;
                }
                self.desks.insert(device.address.clone());
                self.devices.insert(device.address.clone(), device);
            }
            self.virtual_seeded = true;
        }

        if let Some(adapter) = &self.adapter {
            let peripherals = adapter
                .peripherals()
                .await
                .context("Failed to list peripherals")?;

            for peripheral in peripherals {
                let Some(props) = peripheral.properties().await.ok().flatten() else {
                    continue;
                };

                let name = props.local_name.unwrap_or_default();
                if !self.name_filter_lower.is_empty()
                    && !name_matches_filter(&name, &self.name_filter_lower)
                {
                    continue;
                }
                if !matches_any_scanner_advertisement(&name)? {
                    continue;
                }

                let address = props.address.to_string();
                let display_name = display_name_or_unnamed(&name);

                self.devices
                    .entry(address.clone())
                    .or_insert_with(|| ScanDevice {
                        name: display_name,
                        address: address.clone(),
                        status: ScanDeviceStatus::Discovered,
                        scanner_display_name: None,
                        protocol_display_name: None,
                        binding: None,
                    });

                if self.validating.contains(&address) || self.desks.contains(&address) {
                    continue;
                }
                if self
                    .devices
                    .get(&address)
                    .is_some_and(|d| matches!(d.status, ScanDeviceStatus::Rejected))
                {
                    continue;
                }

                if let Some(device) = self.devices.get_mut(&address) {
                    device.status = ScanDeviceStatus::Validating;
                }
                self.validating.insert(address.clone());
                self.validation_tasks
                    .spawn(validate_candidate(peripheral, address, name));
            }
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
                ValidationOutcome::Desk(binding) => {
                    self.desks.insert(result.address);
                    device.status = ScanDeviceStatus::Desk;
                    device.scanner_display_name = Some(binding.scanner_display_name.clone());
                    device.protocol_display_name = Some(binding.protocol_display_name.clone());
                    device.binding = Some(binding);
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

    /// Return a stable snapshot of devices discovered so far.
    pub fn snapshot(&self) -> Vec<ScanDevice> {
        self.devices.values().cloned().collect()
    }

    /// Stop scanning immediately and cancel any in-flight validations.
    pub async fn stop(&mut self) -> Result<()> {
        let pending: Vec<String> = self.validating.iter().cloned().collect();
        self.validation_tasks.abort_all();
        while self.validation_tasks.try_join_next().is_some() {}

        if let Some(adapter) = &self.adapter {
            if let Err(err) = disconnect_pending_candidates(adapter, &pending).await {
                warn!("Failed to fully clean up pending validation connections: {err:#}");
            }
        }

        self.validating.clear();
        for address in pending {
            if let Some(device) = self.devices.get_mut(&address) {
                device.status = ScanDeviceStatus::ValidationFailed;
            }
        }

        if let Some(adapter) = &self.adapter {
            adapter
                .stop_scan()
                .await
        // TODO: the bluetooth is a transport, it shouldnt be mentioned here. what about wifi?

                .context("Failed to stop BLE scan")?;
        }
        Ok(())
    }
}

async fn validate_candidate(
    peripheral: Peripheral,
    address: String,
    name: String,
) -> ValidationResult {
    let outcome = match claim_device_with_retries(&peripheral, &name).await {
        ClaimDeviceOutcome::Matched(claim) => {
            match binding_from_claim(claim, name, address.clone()) {
                Ok(binding) => ValidationOutcome::Desk(binding),
                Err(_) => ValidationOutcome::ValidationFailed,
            }
        }
        ClaimDeviceOutcome::Rejected => ValidationOutcome::Rejected,
        ClaimDeviceOutcome::ValidationFailed => ValidationOutcome::ValidationFailed,
    };
    ValidationResult { address, outcome }
}

enum ClaimDeviceOutcome {
    Matched(ScannerClaim),
    Rejected,
    ValidationFailed,
}

async fn claim_device_with_retries(p: &Peripheral, name: &str) -> ClaimDeviceOutcome {
    for attempt in 1..=VALIDATION_MAX_ATTEMPTS {
        match time::timeout(
            Duration::from_secs(VALIDATION_TIMEOUT_SECS),
            claim_device(p, name),
        )
        .await
        {
            Ok(Ok(Some(claim))) => return ClaimDeviceOutcome::Matched(claim),
            Ok(Ok(None)) => return ClaimDeviceOutcome::Rejected,
            Ok(Err(err)) => {
                debug!(
                    "Validation attempt {attempt}/{VALIDATION_MAX_ATTEMPTS} failed for '{}': {}",
                    name, err
                );
            }
            Err(_) => {
                debug!(
                    "Validation attempt {attempt}/{VALIDATION_MAX_ATTEMPTS} timed out for '{}'",
                    name
                );
            }
        }

        if attempt < VALIDATION_MAX_ATTEMPTS {
            time::sleep(Duration::from_millis(VALIDATION_RETRY_DELAY_MS)).await;
        }
    }

    ClaimDeviceOutcome::ValidationFailed
}

async fn claim_device(p: &Peripheral, name: &str) -> Result<Option<ScannerClaim>> {
    debug!("Attempting to connect to candidate '{}'", name);
    p.connect().await.context("Failed to connect")?;

    let claim_result = async {
        p.discover_services()
            .await
            .context("Failed to discover services")?;
        claim_with_registered_scanners(name, p)
    }
    .await;

    if let Err(err) = p.disconnect().await {
        debug!("Failed to disconnect candidate '{}': {}", name, err);
    }

    claim_result
}

async fn disconnect_pending_candidates(adapter: &Adapter, pending: &[String]) -> Result<()> {
    if pending.is_empty() {
        return Ok(());
    }
    let pending_set: HashSet<&str> = pending.iter().map(String::as_str).collect();
    let peripherals = adapter
        .peripherals()
        .await
        .context("Failed to list peripherals")?;

    for peripheral in peripherals {
        let Some(props) = peripheral.properties().await.ok().flatten() else {
            continue;
        };
        let address = props.address.to_string();
        if !pending_set.contains(address.as_str()) {
            continue;
        }

        let is_connected = peripheral
            .is_connected()
            .await
            .with_context(|| format!("Failed to read connection state for {}", address))?;
        if !is_connected {
            continue;
        }
        if let Err(err) = peripheral.disconnect().await {
            warn!(
                "Failed to disconnect pending validation candidate '{}': {}",
                address, err
            );
        } else {
            debug!("Disconnected pending validation candidate '{}'", address);
        }
    }

    Ok(())
}

fn matches_any_scanner_advertisement(name: &str) -> Result<bool> {
    Ok(registered_scanner_plugins()?
        .into_iter()
        .any(|scanner| scanner.advertisement_match(name)))
}

fn binding_from_claim(claim: ScannerClaim, name: String, address: String) -> Result<DeviceBinding> {
    let (protocol_id, protocol) =
        resolve_protocol_by_scanner_id(claim.scanner_id).ok_or_else(|| {
            anyhow!(
                "No registered protocol declares scanner '{}'",
                claim.scanner_id
            )
        })?;
    let endpoint = match claim.transport {
        TransportKind::Bluetooth => TransportEndpoint::BluetoothAddress(address),
        TransportKind::Debug => TransportEndpoint::DebugVirtual(
            claim
                .virtual_endpoint
                .unwrap_or("virtual://debug-device")
                .to_string(),
        ),
    };
    Ok(DeviceBinding {
        device_name: display_name_or_unnamed(&name),
        transport: claim.transport,
        endpoint,
        scanner_id: claim.scanner_id.to_string(),
        scanner_display_name: claim.scanner_display_name.to_string(),
        protocol_id: protocol_id.to_string(),
        protocol_display_name: protocol.display_name().to_string(),
    })
}
