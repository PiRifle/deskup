//! BLE scanner service for desk discovery and validation.

use anyhow::{anyhow, Context, Result};
use btleplug::api::{Central, Manager as _, Peripheral as _, ScanFilter};
use btleplug::platform::{Adapter, Manager, Peripheral};
use log::{debug, info};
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

const VALIDATION_TIMEOUT_SECS: u64 = 5;

pub fn debug_mode_enabled() -> bool {
    registered_scanner_plugins()
        .map(|scanners| {
            scanners
                .into_iter()
                .any(|scanner| scanner.transport() == TransportKind::Debug)
        })
        .unwrap_or(false)
}

fn virtual_debug_binding() -> Result<Option<DeviceBinding>> {
    let scanner = registered_scanner_plugins()?
        .into_iter()
        .find(|scanner| scanner.transport() == TransportKind::Debug);
    let Some(scanner) = scanner else {
        return Ok(None);
    };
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

    Ok(Some(DeviceBinding {
        device_name,
        transport: TransportKind::Debug,
        endpoint: TransportEndpoint::DebugVirtual(endpoint),
        scanner_id: claim.scanner_id.to_string(),
        scanner_display_name: claim.scanner_display_name.to_string(),
        protocol_id: protocol_id.to_string(),
        protocol_display_name: protocol.display_name().to_string(),
    }))
}

pub fn virtual_debug_scan_device() -> Result<Option<ScanDevice>> {
    let Some(binding) = virtual_debug_binding()? else {
        return Ok(None);
    };
    let address = match &binding.endpoint {
        TransportEndpoint::DebugVirtual(endpoint) => endpoint.clone(),
        TransportEndpoint::BluetoothAddress(address) => address.clone(),
    };
    Ok(Some(ScanDevice {
        name: binding.device_name.clone(),
        address,
        status: ScanDeviceStatus::Desk,
        scanner_display_name: Some(binding.scanner_display_name.clone()),
        protocol_display_name: Some(binding.protocol_display_name.clone()),
        binding: Some(binding),
    }))
}

/// Scan for BLE peripherals and filter to only those validated by a registered scanner plugin.
pub async fn scan_for_devices(name_filter: &str) -> Result<Vec<Peripheral>> {
    if debug_mode_enabled() {
        info!("Debug mode enabled: skipping BLE scan for virtual transport");
        return Ok(Vec::new());
    }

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

    adapter
        .start_scan(ScanFilter::default())
        .await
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

            let claim = time::timeout(
                Duration::from_secs(VALIDATION_TIMEOUT_SECS),
                claim_device(&p, &name),
            )
            .await
            .ok()
            .and_then(Result::ok)
            .flatten();

            match claim {
                Some(c) => match binding_from_claim(c, name, address) {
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
                None => None,
            }
        });
    }

    let results = futures::future::join_all(validation_futures).await;
    Ok(results.into_iter().flatten().collect())
}

enum ScannerBackend {
    Ble(Adapter),
    Virtual { emitted: bool },
}

/// Stateful scanner that supports live, continuously updating desk discovery.
pub struct RealtimeDeskScanner {
    backend: ScannerBackend,
    name_filter_lower: String,
    devices: BTreeMap<String, ScanDevice>,
    desks: HashSet<String>,
    validating: HashSet<String>,
    validation_tasks: JoinSet<ValidationResult>,
}

impl RealtimeDeskScanner {
    /// Create and start a realtime BLE scan.
    pub async fn new(name_filter: &str) -> Result<Self> {
        if debug_mode_enabled() {
            return Ok(Self {
                backend: ScannerBackend::Virtual { emitted: false },
                name_filter_lower: name_filter.to_lowercase(),
                devices: BTreeMap::new(),
                desks: HashSet::new(),
                validating: HashSet::new(),
                validation_tasks: JoinSet::new(),
            });
        }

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
            backend: ScannerBackend::Ble(adapter),
            name_filter_lower: name_filter.to_lowercase(),
            devices: BTreeMap::new(),
            desks: HashSet::new(),
            validating: HashSet::new(),
            validation_tasks: JoinSet::new(),
        })
    }

    /// Poll peripherals and process completed validations.
    pub async fn tick(&mut self) -> Result<()> {
        if let ScannerBackend::Virtual { emitted } = &mut self.backend {
            if !*emitted {
                let Some(device) = virtual_debug_scan_device()? else {
                    return Err(anyhow!("Debug virtual scanner is not registered"));
                };
                self.desks.insert(device.address.clone());
                self.devices.insert(device.address.clone(), device);
                *emitted = true;
            }
            return Ok(());
        }

        let adapter = match &self.backend {
            ScannerBackend::Ble(adapter) => adapter,
            ScannerBackend::Virtual { .. } => unreachable!(),
        };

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
                .spawn(validate_candidate(peripheral, address, name));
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
        if matches!(&self.backend, ScannerBackend::Virtual { .. }) {
            return Ok(());
        }

        let pending: Vec<String> = self.validating.iter().cloned().collect();
        self.validation_tasks.abort_all();
        self.validating.clear();
        for address in pending {
            if let Some(device) = self.devices.get_mut(&address) {
                device.status = ScanDeviceStatus::ValidationFailed;
            }
        }
        let adapter = match &self.backend {
            ScannerBackend::Ble(adapter) => adapter,
            ScannerBackend::Virtual { .. } => unreachable!(),
        };
        adapter
            .stop_scan()
            .await
            .context("Failed to stop BLE scan")?;
        Ok(())
    }
}

async fn validate_candidate(
    peripheral: Peripheral,
    address: String,
    name: String,
) -> ValidationResult {
    let outcome = match time::timeout(
        Duration::from_secs(VALIDATION_TIMEOUT_SECS),
        claim_device(&peripheral, &name),
    )
    .await
    {
        Ok(Ok(Some(claim))) => match binding_from_claim(claim, name, address.clone()) {
            Ok(binding) => ValidationOutcome::Desk(binding),
            Err(_) => ValidationOutcome::ValidationFailed,
        },
        Ok(Ok(None)) => ValidationOutcome::Rejected,
        Ok(Err(_)) | Err(_) => ValidationOutcome::ValidationFailed,
    };
    ValidationResult { address, outcome }
}

async fn claim_device(p: &Peripheral, name: &str) -> Result<Option<ScannerClaim>> {
    debug!("Attempting to connect to candidate '{}'", name);
    p.connect().await.context("Failed to connect")?;
    p.discover_services()
        .await
        .context("Failed to discover services")?;
    let claim = claim_with_registered_scanners(name, p)?;
    let _ = p.disconnect().await;
    Ok(claim)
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
