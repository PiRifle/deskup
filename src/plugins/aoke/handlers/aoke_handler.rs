//! AOKE desk handler: combines user commands, protocol encoding, and transport IO.

use anyhow::Result;
use futures::{future::LocalBoxFuture, StreamExt};
use log::info;
use tokio::time::{sleep, timeout, Duration};

use crate::core::contracts::{DeskHandler, DeskProtocol, DeskTransport};
use crate::plugins::aoke::protocols::aoke_protocol::AokeProtocol;

/// Maximum time to wait for the desk to reach the target height.
const MOVE_TIMEOUT_SECS: u64 = 35;
/// Maximum time to wait for an initial height notification.
const STATUS_TIMEOUT_SECS: u64 = 10;
/// Tolerance in cm within which the desk is considered to have reached target.
const TOLERANCE_CM: f32 = 0.5;
/// Delay before issuing stop to emulate real desk controller debounce.
const STOP_DELAY_MS: u64 = 350;

pub struct AokeHandler {
    protocol: AokeProtocol,
}

impl AokeHandler {
    pub fn new() -> Self {
        Self {
            protocol: AokeProtocol,
        }
    }
}

impl DeskHandler for AokeHandler {
    fn get_height<'a>(
        &'a self,
        transport: &'a dyn DeskTransport,
    ) -> LocalBoxFuture<'a, Result<Option<f32>>> {
        Box::pin(async move {
            transport.enable_notifications().await?;
            let mut notifications = transport.notifications().await?;

            let result = timeout(Duration::from_secs(STATUS_TIMEOUT_SECS), async {
                while let Some(n) = notifications.next().await {
                    if let Some(h) = self.protocol.parse_height_notification(&n.value) {
                        return Some(h);
                    }
                }
                None
            })
            .await;

            Ok(result.unwrap_or(None))
        })
    }

    fn set_height<'a>(
        &'a self,
        transport: &'a dyn DeskTransport,
        cm: f32,
        on_progress: &'a (dyn Fn(f32) + Send),
    ) -> LocalBoxFuture<'a, Result<f32>> {
        Box::pin(async move {
            transport.enable_notifications().await?;
            let mut notifications = transport.notifications().await?;

            let cmd = self.protocol.encode_set_height(cm);
            info!("Sending set-height command ({:.1} cm): {:02x?}", cm, cmd);
            transport.send_packet(cmd).await?;

            let result = timeout(Duration::from_secs(MOVE_TIMEOUT_SECS), async {
                while let Some(n) = notifications.next().await {
                    if let Some(height) = self.protocol.parse_height_notification(&n.value) {
                        info!("Height: {:.1} cm", height);
                        on_progress(height);
                        if (height - cm).abs() <= TOLERANCE_CM {
                            return height;
                        }
                    }
                }
                cm
            })
            .await;

            Ok(result.unwrap_or(cm))
        })
    }

    fn stop<'a>(&'a self, transport: &'a dyn DeskTransport) -> LocalBoxFuture<'a, Result<()>> {
        Box::pin(async move {
            sleep(Duration::from_millis(STOP_DELAY_MS)).await;
            let cmd = self.protocol.encode_stop();
            info!("Sending stop command: {:02x?}", cmd);
            transport.send_packet(cmd).await
        })
    }
}

impl Default for AokeHandler {
    fn default() -> Self {
        Self::new()
    }
}
