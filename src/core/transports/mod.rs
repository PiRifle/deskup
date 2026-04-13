mod ble_desk_transport;
mod virtual_desk_transport;

use anyhow::{anyhow, Result};

use crate::core::contracts::{DeskProtocol, DeskTransport, TransportEndpoint, TransportKind};
use crate::core::discovery::PeripheralService;
use crate::core::model::DeviceBinding;

use ble_desk_transport::BleDeskTransport;
use virtual_desk_transport::VirtualDeskTransport;

pub(crate) fn transport_from_connected_endpoint(
    peripheral_service: PeripheralService,
    protocol: &dyn DeskProtocol,
) -> Result<Box<dyn DeskTransport>> {
    Ok(Box::new(BleDeskTransport::from_connected_service(
        peripheral_service,
        protocol,
    )?))
}

pub(crate) async fn connect_transport_from_binding(
    binding: &DeviceBinding,
    protocol: &dyn DeskProtocol,
) -> Result<Box<dyn DeskTransport>> {
    match binding.transport {
        TransportKind::Bluetooth => {
            let peripheral_service = PeripheralService::connect_from_binding(binding).await?;
            Ok(Box::new(BleDeskTransport::from_connected_service(
                peripheral_service,
                protocol,
            )?))
        }
        TransportKind::Debug => {
            let endpoint = match &binding.endpoint {
                TransportEndpoint::DebugVirtual(endpoint) => endpoint.clone(),
                TransportEndpoint::BluetoothAddress(address) => {
                    return Err(anyhow!(
                        "Debug transport binding cannot use bluetooth address endpoint '{}'",
                        address
                    ));
                }
            };
            Ok(Box::new(VirtualDeskTransport::new(endpoint)))
        }
    }
}
