//! Virtual debug handler: same command->protocol->transport pipeline without BLE.

use anyhow::Result;
use futures::future::LocalBoxFuture;
use log::info;
use tokio::time::{sleep, Duration};

use crate::core::contracts::{DeskHandler, DeskProtocol, DeskTransport};
use crate::plugins::debug::protocols::debug_protocol::DebugProtocol;

pub struct DebugHandler {
    protocol: DebugProtocol,
}

impl DebugHandler {
    pub fn new() -> Self {
        Self {
            protocol: DebugProtocol,
        }
    }
}

impl DeskHandler for DebugHandler {
    fn get_height<'a>(
        &'a self,
        transport: &'a dyn DeskTransport,
    ) -> LocalBoxFuture<'a, Result<Option<f32>>> {
        Box::pin(async move {
            transport.enable_notifications().await?;
            let height = self.protocol.parse_height_notification(b"virtual-status");
            if let Some(value) = height {
                info!("Virtual debug height: {:.1} cm", value);
            }
            Ok(height)
        })
    }

    fn set_height<'a>(
        &'a self,
        transport: &'a dyn DeskTransport,
        cm: f32,
        on_progress: &'a (dyn Fn(f32) + Send),
    ) -> LocalBoxFuture<'a, Result<f32>> {
        Box::pin(async move {
            let cmd = self.protocol.encode_set_height(cm);
            transport.send_packet(cmd).await?;

            let mut last = cm;
            for step in 0..6u8 {
                let seed = [step, ((cm * 10.0) as u16 & 0xff) as u8];
                if let Some(height) = self.protocol.parse_height_notification(&seed) {
                    last = height;
                    info!("Virtual debug height: {:.1} cm", height);
                    on_progress(height);
                }
                sleep(Duration::from_millis(120)).await;
            }
            Ok(last)
        })
    }

    fn stop<'a>(&'a self, transport: &'a dyn DeskTransport) -> LocalBoxFuture<'a, Result<()>> {
        Box::pin(async move {
            let cmd = self.protocol.encode_stop();
            transport.send_packet(cmd).await
        })
    }
}
