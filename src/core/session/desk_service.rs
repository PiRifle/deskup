//! High-level desk service — the single point of interaction with a selected desk.

use anyhow::{anyhow, Context, Result};
use btleplug::api::Peripheral as _;
use log::info;

use crate::core::contracts::{
    DeskHandler, DeskProtocol, DeskTransport, TransportEndpoint, TransportKind,
};
use crate::core::discovery::PeripheralService;
use crate::core::model::{DeviceBinding, ScannerClaim};
use crate::core::registry::{
    claim_non_scanned_by_name, claim_with_registered_scanners, debug_devices_enabled,
    disabled_opt_in_scanner_matching, resolve_handler_by_protocol_id, resolve_protocol_by_id,
    resolve_protocol_by_scanner_id,
};
use crate::core::transports::{connect_transport_from_binding, transport_from_connected_endpoint};

/// A connected session target.
#[derive(Clone, Debug)]
pub enum DeskConnectionTarget {
    NameFilter(String),
    SavedBinding(DeviceBinding),
}

pub struct DeskService {
    transport: Box<dyn DeskTransport>,
    handler: Box<dyn DeskHandler>,
}

impl DeskService {
    async fn resolve_claim_for_connected_service(
        peripheral_service: &PeripheralService,
        fallback_name: &str,
    ) -> Result<ScannerClaim> {
        let advertised_name = peripheral_service
            .peripheral()
            .properties()
            .await?
            .and_then(|props| props.local_name)
            .unwrap_or_else(|| fallback_name.to_string());

        let metadata = PeripheralService::handshake_metadata(peripheral_service.peripheral());
        claim_with_registered_scanners(&advertised_name, &metadata)?.ok_or_else(|| {
                anyhow!(
                    "No registered scanner matched connected device '{}'. Run `deskup scan` to select a compatible plugin.",
                    advertised_name
                )
            })
    }

    fn resolve_protocol_and_handler(
        protocol_id: &str,
    ) -> Result<(Box<dyn DeskProtocol>, Box<dyn DeskHandler>)> {
        let protocol = resolve_protocol_by_id(protocol_id)
            .with_context(|| format!("Registered protocol '{}' not found", protocol_id))?;
        info!("Resolved protocol: {}", protocol.display_name());
        let handler = resolve_handler_by_protocol_id(protocol_id).with_context(|| {
            format!(
                "Registered handler for protocol '{}' not found. Run `deskup scan` to refresh selection.",
                protocol_id
            )
        })?;
        Ok((protocol, handler))
    }

    /// Connect to the desk and return a ready-to-use service handle.
    pub async fn connect(target: &DeskConnectionTarget) -> Result<Self> {
        match target {
            DeskConnectionTarget::NameFilter(device_name) => {
                if let Some(claim) = claim_non_scanned_by_name(device_name)? {
                    let (protocol_id, protocol) = resolve_protocol_by_scanner_id(claim.scanner_id)
                        .ok_or_else(|| {
                            anyhow!(
                                "No registered protocol declares scanner '{}'",
                                claim.scanner_id
                            )
                        })?;
                    let binding = DeviceBinding {
                        device_name: device_name.clone(),
                        transport: claim.transport,
                        endpoint: TransportEndpoint::DebugVirtual(
                            claim.endpoint_hint.unwrap_or("device://debug").to_string(),
                        ),
                        scanner_id: claim.scanner_id.to_string(),
                        scanner_display_name: claim.scanner_display_name.to_string(),
                        protocol_id: protocol_id.to_string(),
                        protocol_display_name: protocol.display_name().to_string(),
                    };
                    let (protocol, handler) =
                        Self::resolve_protocol_and_handler(&binding.protocol_id)?;
                    let transport =
                        connect_transport_from_binding(&binding, protocol.as_ref()).await?;
                    return Ok(Self { transport, handler });
                }

                if let Some(hidden) = disabled_opt_in_scanner_matching(device_name)? {
                    return Err(anyhow!(
                        "Device name '{}' matches the disabled '{}' plugin. \
                         Pass --enable-debug-devices (or set DESKUP_ENABLE_DEBUG_DEVICES=1) to use it.",
                        device_name,
                        hidden
                    ));
                }

                let peripheral_service = PeripheralService::connect(device_name).await?;
                let claim =
                    Self::resolve_claim_for_connected_service(&peripheral_service, device_name)
                        .await?;
                let (protocol_id, _) = resolve_protocol_by_scanner_id(claim.scanner_id)
                    .ok_or_else(|| {
                        anyhow!(
                            "No registered protocol declares scanner '{}'",
                            claim.scanner_id
                        )
                    })?;
                let (protocol, handler) = Self::resolve_protocol_and_handler(protocol_id)?;
                let transport =
                    transport_from_connected_endpoint(peripheral_service, protocol.as_ref())?;
                Ok(Self { transport, handler })
            }
            DeskConnectionTarget::SavedBinding(binding) => {
                if binding.transport == TransportKind::Debug && !debug_devices_enabled() {
                    return Err(anyhow!(
                        "Saved device '{}' uses the debug transport, which is disabled. \
                         Pass --enable-debug-devices (or set DESKUP_ENABLE_DEBUG_DEVICES=1) to use it, \
                         or run `deskup scan` to bind to a real device.",
                        binding.device_name
                    ));
                }
                let (protocol, handler) = Self::resolve_protocol_and_handler(&binding.protocol_id)?;
                let transport = connect_transport_from_binding(binding, protocol.as_ref()).await?;
                Ok(Self { transport, handler })
            }
        }
    }

    /// Read the current desk height in centimetres.
    pub async fn get_height(&self) -> Result<Option<f32>> {
        self.handler.get_height(self.transport.as_ref()).await
    }

    /// Move the desk to the specified height in centimetres.
    pub async fn set_height(&self, cm: f32, on_progress: impl Fn(f32) + Send) -> Result<f32> {
        self.handler
            .set_height(self.transport.as_ref(), cm, &on_progress)
            .await
    }

    /// Send an immediate stop command to halt any desk movement.
    pub async fn stop(&self) -> Result<()> {
        self.handler.stop(self.transport.as_ref()).await
    }

    /// Send a stop command and disconnect from the desk.
    pub async fn disconnect(self) -> Result<()> {
        self.stop().await?;
        self.transport.disconnect().await
    }
}
