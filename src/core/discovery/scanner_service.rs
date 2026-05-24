//! Transport-backed scanner service for desk discovery and validation.
//!
//! Hot-path optimisation: scanners and a scanner-id → protocol-metadata lookup
//! are instantiated **once** in `RealtimeDeskScanner::new` and reused on every
//! `tick`. The previous implementation called `registered_scanner_plugins()`
//! per discovered peripheral, which rebuilt the entire plugin registry and
//! re-boxed every scanner plugin on every poll.

use anyhow::{anyhow, Context, Result};
use btleplug::api::{Central, Manager as _, Peripheral as _, ScanFilter};
use btleplug::platform::{Adapter, Manager, Peripheral};
use log::{debug, info, warn};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;
use std::time::Duration;
use tokio::task::JoinSet;
use tokio::time;

use super::validation_result::{ValidationOutcome, ValidationResult};
use super::PeripheralService;
use crate::core::contracts::ScannerPlugin;
use crate::core::model::{DeviceBinding, ScanDevice, ScanDeviceStatus, ScannerClaim};
use crate::core::registry::{registered_scanner_plugins, resolve_protocol_by_scanner_id};
use crate::core::support::{display_name_or_unnamed, name_matches_filter};

const VALIDATION_TIMEOUT_SECS: u64 = 7;
const VALIDATION_MAX_ATTEMPTS: u8 = 3;
const VALIDATION_RETRY_DELAY_MS: u64 = 350;
const NON_INTERACTIVE_SCAN_SECS: u64 = 6;
const NON_INTERACTIVE_SCAN_POLL_MS: u64 = 500;

/// Pre-resolved protocol metadata for a scanner so validation tasks don't
/// re-hit the registry once a candidate has been claimed.
#[derive(Clone, Debug)]
struct ProtocolMeta {
    protocol_id: &'static str,
    protocol_display_name: &'static str,
}

/// Cached scanner index, cheap to clone into spawned validation tasks.
#[derive(Clone)]
struct ScannerIndex {
    scanners: Arc<Vec<Box<dyn ScannerPlugin>>>,
    protocol_by_scanner: Arc<HashMap<&'static str, ProtocolMeta>>,
}

impl ScannerIndex {
    fn build() -> Result<Self> {
        let scanners = registered_scanner_plugins()?;
        let mut protocol_by_scanner = HashMap::new();
        for scanner in &scanners {
            if let Some((protocol_id, protocol)) = resolve_protocol_by_scanner_id(scanner.id()) {
                protocol_by_scanner.insert(
                    scanner.id(),
                    ProtocolMeta {
                        protocol_id,
                        protocol_display_name: protocol.display_name(),
                    },
                );
            }
        }
        Ok(Self {
            scanners: Arc::new(scanners),
            protocol_by_scanner: Arc::new(protocol_by_scanner),
        })
    }

    fn protocol_for(&self, scanner_id: &str) -> Option<&ProtocolMeta> {
        self.protocol_by_scanner.get(scanner_id)
    }

    fn matches_any_advertisement(&self, name: &str) -> bool {
        self.scanners
            .iter()
            .any(|scanner| scanner.advertisement_match(name))
    }

    fn out_of_band_devices(&self, name_filter_lower: &str) -> Result<Vec<ScanDevice>> {
        let mut devices: BTreeMap<String, ScanDevice> = BTreeMap::new();
        for scanner in self.scanners.iter() {
            if !scanner.discovered_out_of_band() {
                continue;
            }
            let claim = scanner.claim();
            let endpoint = scanner
                .endpoint_hint()
                .unwrap_or("device://default")
                .to_string();
            let device_name = scanner
                .device_name_hint()
                .unwrap_or("unnamed-device")
                .to_string();

            if !name_filter_lower.is_empty()
                && !name_matches_filter(&device_name, name_filter_lower)
            {
                continue;
            }

            let meta = self.protocol_for(claim.scanner_id).ok_or_else(|| {
                anyhow!(
                    "No registered protocol declares scanner '{}'",
                    claim.scanner_id
                )
            })?;

            let binding = DeviceBinding {
                device_name,
                transport: claim.transport.clone(),
                endpoint: claim.endpoint_for(&endpoint),
                scanner_id: claim.scanner_id.to_string(),
                scanner_display_name: claim.scanner_display_name.to_string(),
                protocol_id: meta.protocol_id.to_string(),
                protocol_display_name: meta.protocol_display_name.to_string(),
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

    fn claim_from_handshake(
        &self,
        name: &str,
        metadata: &crate::core::contracts::HandshakeMetadata,
    ) -> Option<ScannerClaim> {
        for scanner in self.scanners.iter() {
            if !name.is_empty() && !scanner.advertisement_match(name) {
                continue;
            }
            if scanner.handshake_match(metadata) {
                return Some(scanner.claim());
            }
        }
        None
    }
}

/// Scan supported transports and return discovered devices with validation status.
pub async fn scan_for_devices(name_filter: &str) -> Result<Vec<ScanDevice>> {
    let mut scanner = RealtimeDeskScanner::new(name_filter).await?;
    let start = time::Instant::now();
    while start.elapsed() < Duration::from_secs(NON_INTERACTIVE_SCAN_SECS) {
        scanner.tick().await?;
        time::sleep(Duration::from_millis(NON_INTERACTIVE_SCAN_POLL_MS)).await;
    }
    scanner.stop().await?;
    Ok(scanner.snapshot())
}

/// Stateful scanner that supports live, continuously updating desk discovery.
pub struct RealtimeDeskScanner {
    adapter: Option<Adapter>,
    out_of_band_seeded: bool,
    name_filter_lower: String,
    devices: BTreeMap<String, ScanDevice>,
    desks: HashSet<String>,
    validating: HashSet<String>,
    validation_tasks: JoinSet<ValidationResult>,
    index: ScannerIndex,
}

impl RealtimeDeskScanner {
    /// Create and start a realtime active scan.
    pub async fn new(name_filter: &str) -> Result<Self> {
        let index = ScannerIndex::build()?;

        let manager = Manager::new()
            .await
            .context("Failed to create scan manager")?;
        let adapters = manager
            .adapters()
            .await
            .context("Failed to list scan adapters")?;
        let adapter = adapters.into_iter().next();

        if let Some(adapter_ref) = adapter.as_ref() {
            adapter_ref
                .start_scan(ScanFilter::default())
                .await
                .context("Failed to start adapter scan")?;
        } else {
            info!(
                "No adapter available for active scan; realtime scanner will run out-of-band scanners only"
            );
        }

        Ok(Self {
            adapter,
            out_of_band_seeded: false,
            name_filter_lower: name_filter.to_lowercase(),
            devices: BTreeMap::new(),
            desks: HashSet::new(),
            validating: HashSet::new(),
            validation_tasks: JoinSet::new(),
            index,
        })
    }

    /// Poll peripherals and process completed validations.
    pub async fn tick(&mut self) -> Result<()> {
        if !self.out_of_band_seeded {
            for device in self.index.out_of_band_devices(&self.name_filter_lower)? {
                self.desks.insert(device.address.clone());
                self.devices.insert(device.address.clone(), device);
            }
            self.out_of_band_seeded = true;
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
                if !self.index.matches_any_advertisement(&name) {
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
                self.validation_tasks.spawn(validate_candidate(
                    peripheral,
                    address,
                    name,
                    self.index.clone(),
                ));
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
                .context("Failed to stop adapter scan")?;
        }
        Ok(())
    }
}

async fn validate_candidate(
    peripheral: Peripheral,
    address: String,
    name: String,
    index: ScannerIndex,
) -> ValidationResult {
    let outcome = match claim_device_with_retries(&peripheral, &name, &index).await {
        ClaimDeviceOutcome::Matched(claim) => {
            match binding_from_claim(&index, claim, name, address.clone()) {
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

async fn claim_device_with_retries(
    p: &Peripheral,
    name: &str,
    index: &ScannerIndex,
) -> ClaimDeviceOutcome {
    for attempt in 1..=VALIDATION_MAX_ATTEMPTS {
        match time::timeout(
            Duration::from_secs(VALIDATION_TIMEOUT_SECS),
            claim_device(p, name, index),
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

async fn claim_device(
    p: &Peripheral,
    name: &str,
    index: &ScannerIndex,
) -> Result<Option<ScannerClaim>> {
    debug!("Attempting to connect to candidate '{}'", name);
    p.connect().await.context("Failed to connect")?;

    let claim_result = async {
        p.discover_services()
            .await
            .context("Failed to discover services")?;
        let metadata = PeripheralService::handshake_metadata(p);
        Ok::<Option<ScannerClaim>, anyhow::Error>(index.claim_from_handshake(name, &metadata))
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

fn binding_from_claim(
    index: &ScannerIndex,
    claim: ScannerClaim,
    name: String,
    address: String,
) -> Result<DeviceBinding> {
    let meta = index.protocol_for(claim.scanner_id).ok_or_else(|| {
        anyhow!(
            "No registered protocol declares scanner '{}'",
            claim.scanner_id
        )
    })?;
    let endpoint = claim.endpoint_for(&address);
    Ok(DeviceBinding {
        device_name: display_name_or_unnamed(&name),
        transport: claim.transport,
        endpoint,
        scanner_id: claim.scanner_id.to_string(),
        scanner_display_name: claim.scanner_display_name.to_string(),
        protocol_id: meta.protocol_id.to_string(),
        protocol_display_name: meta.protocol_display_name.to_string(),
    })
}
