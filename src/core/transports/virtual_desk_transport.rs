use anyhow::Result;
use btleplug::api::ValueNotification;
use futures::{future::LocalBoxFuture, stream};
use log::info;

use crate::core::contracts::{DeskTransport, NotificationStream};

pub(crate) struct VirtualDeskTransport {
    endpoint: String,
}

impl VirtualDeskTransport {
    pub(crate) fn new(endpoint: String) -> Self {
        Self { endpoint }
    }
}

impl DeskTransport for VirtualDeskTransport {
    fn enable_notifications(&self) -> LocalBoxFuture<'_, Result<()>> {
        Box::pin(async { Ok(()) })
    }

    fn notifications(&self) -> LocalBoxFuture<'_, Result<NotificationStream>> {
        Box::pin(async {
            Ok::<NotificationStream, anyhow::Error>(Box::pin(stream::empty::<ValueNotification>()))
        })
    }

    fn send_packet(&self, payload: Vec<u8>) -> LocalBoxFuture<'_, Result<()>> {
        Box::pin(async move {
            info!(
                "Virtual transport '{}' accepted packet: {:02x?}",
                self.endpoint, payload
            );
            Ok(())
        })
    }

    fn disconnect(&self) -> LocalBoxFuture<'_, Result<()>> {
        Box::pin(async { Ok(()) })
    }
}
