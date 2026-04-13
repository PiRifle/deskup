use anyhow::{anyhow, Context, Result};
use btleplug::api::{Characteristic, Peripheral as _, WriteType};
use futures::future::LocalBoxFuture;
use uuid::Uuid;

use crate::core::contracts::{DeskProtocol, DeskTransport, NotificationStream};
use crate::core::discovery::PeripheralService;

pub(crate) struct BleDeskTransport {
    peripheral_service: PeripheralService,
    write_char: Characteristic,
    notify_char: Characteristic,
}

impl BleDeskTransport {
    pub(crate) fn from_connected_service(
        peripheral_service: PeripheralService,
        protocol: &dyn DeskProtocol,
    ) -> Result<Self> {
        let write_uuid = protocol.write_characteristic_uuid().ok_or_else(|| {
            anyhow!(
                "Protocol '{}' does not define write characteristic UUID",
                protocol.display_name()
            )
        })?;
        let notify_uuid = protocol.notify_characteristic_uuid().ok_or_else(|| {
            anyhow!(
                "Protocol '{}' does not define notify characteristic UUID",
                protocol.display_name()
            )
        })?;

        let write_char = Self::characteristic_by_uuid(&peripheral_service, write_uuid)
            .with_context(|| format!("Failed to resolve write characteristic {write_uuid}"))?;
        let notify_char = Self::characteristic_by_uuid(&peripheral_service, notify_uuid)
            .with_context(|| format!("Failed to resolve notify characteristic {notify_uuid}"))?;
        Ok(Self {
            peripheral_service,
            write_char,
            notify_char,
        })
    }

    fn characteristic_by_uuid(
        peripheral_service: &PeripheralService,
        uuid_str: &str,
    ) -> Result<Characteristic> {
        let uuid = Uuid::parse_str(uuid_str)
            .with_context(|| format!("Invalid characteristic UUID: {uuid_str}"))?;
        peripheral_service
            .peripheral()
            .characteristics()
            .into_iter()
            .find(|c| c.uuid == uuid)
            .with_context(|| format!("Characteristic {uuid} not found on device"))
    }
}

impl DeskTransport for BleDeskTransport {
    fn enable_notifications(&self) -> LocalBoxFuture<'_, Result<()>> {
        Box::pin(async move {
            self.peripheral_service
                .enable_notifications(&self.notify_char)
                .await?;
            self.peripheral_service
                .peripheral()
                .subscribe(&self.notify_char)
                .await
                .context("Failed to subscribe to desk notifications")
        })
    }

    fn notifications(&self) -> LocalBoxFuture<'_, Result<NotificationStream>> {
        Box::pin(async move {
            self.peripheral_service
                .peripheral()
                .notifications()
                .await
                .context("Failed to open desk notification stream")
        })
    }

    fn send_packet(&self, payload: Vec<u8>) -> LocalBoxFuture<'_, Result<()>> {
        Box::pin(async move {
            self.peripheral_service
                .peripheral()
                .write(&self.write_char, &payload, WriteType::WithoutResponse)
                .await
                .context("Failed to send protocol packet")
        })
    }

    fn disconnect(&self) -> LocalBoxFuture<'_, Result<()>> {
        Box::pin(async move { self.peripheral_service.disconnect().await })
    }
}
