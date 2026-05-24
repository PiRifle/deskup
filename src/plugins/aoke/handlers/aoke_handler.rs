//! AOKE desk handler: combines user commands, protocol encoding, and transport IO.

use anyhow::Result;
use futures::{future::LocalBoxFuture, StreamExt};
use log::info;
use tokio::time::{sleep, timeout, Duration};

use crate::core::contracts::{DeskHandler, DeskProtocol, DeskTransport};
use crate::plugins::aoke::protocols::aoke_protocol::AokeProtocol;

/// Maximum time to wait for the desk to reach the target height.
#[cfg(not(test))]
const MOVE_TIMEOUT_SECS: u64 = 35;
#[cfg(test)]
const MOVE_TIMEOUT_SECS: u64 = 1;
/// Maximum time to wait for an initial height notification.
#[cfg(not(test))]
const STATUS_TIMEOUT_SECS: u64 = 10;
#[cfg(test)]
const STATUS_TIMEOUT_SECS: u64 = 1;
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

#[cfg(test)]
mod tests {
    use super::AokeHandler;
    use anyhow::Result;
    use btleplug::api::ValueNotification;
    use futures::{future::LocalBoxFuture, stream};
    use std::sync::{Arc, Mutex};

    use crate::core::contracts::{DeskHandler, DeskTransport, NotificationStream};

    struct MockTransport {
        notifications: Mutex<Option<NotificationStream>>,
        sent_packets: Mutex<Vec<Vec<u8>>>,
    }

    impl MockTransport {
        fn new(notifications: NotificationStream) -> Self {
            Self {
                notifications: Mutex::new(Some(notifications)),
                sent_packets: Mutex::new(Vec::new()),
            }
        }

        fn sent_packets(&self) -> Vec<Vec<u8>> {
            self.sent_packets
                .lock()
                .expect("sent_packets mutex poisoned")
                .clone()
        }
    }

    impl DeskTransport for MockTransport {
        fn enable_notifications(&self) -> LocalBoxFuture<'_, Result<()>> {
            Box::pin(async { Ok(()) })
        }

        fn notifications(&self) -> LocalBoxFuture<'_, Result<NotificationStream>> {
            Box::pin(async move {
                let stream = self
                    .notifications
                    .lock()
                    .expect("notifications mutex poisoned")
                    .take()
                    .expect("notifications stream already consumed");
                Ok(stream)
            })
        }

        fn send_packet(&self, payload: Vec<u8>) -> LocalBoxFuture<'_, Result<()>> {
            Box::pin(async move {
                self.sent_packets
                    .lock()
                    .expect("sent_packets mutex poisoned")
                    .push(payload);
                Ok(())
            })
        }

        fn disconnect(&self) -> LocalBoxFuture<'_, Result<()>> {
            Box::pin(async { Ok(()) })
        }
    }

    fn pending_notifications() -> NotificationStream {
        Box::pin(stream::pending::<ValueNotification>())
    }

    #[tokio::test]
    async fn get_height_returns_none_when_notifications_never_arrive() {
        let handler = AokeHandler::new();
        let transport = MockTransport::new(pending_notifications());

        let height = handler
            .get_height(&transport)
            .await
            .expect("get_height should not fail");

        assert_eq!(height, None);
    }

    #[tokio::test]
    async fn set_height_returns_target_when_notifications_never_arrive() {
        let handler = AokeHandler::new();
        let transport = Arc::new(MockTransport::new(pending_notifications()));
        let target_cm = 98.0;

        let final_height = handler
            .set_height(transport.as_ref(), target_cm, &|_| {})
            .await
            .expect("set_height should not fail");

        assert_eq!(final_height, target_cm);
        assert_eq!(transport.sent_packets().len(), 1);
    }
}
