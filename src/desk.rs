//! High-level desk service — the single point of interaction with the desk.
//!
//! [`DeskService`] abstracts BLE connection management and exposes only the
//! operations the CLI needs. All callers work with centimetres; the service
//! handles frame encoding, characteristic look-up, and notification parsing
//! internally.

use anyhow::{Context, Result};
use btleplug::api::{Characteristic, Peripheral as _, WriteType};
use btleplug::platform::Peripheral;
use futures::StreamExt;
use log::info;
use tokio::time::{timeout, Duration};

use crate::bluetooth;
use crate::protocol::frames::{self, SetHeightFrame, StopFrame};

/// Maximum time to wait for the desk to reach the target height.
const MOVE_TIMEOUT_SECS: u64 = 35;

/// Maximum time to wait for an initial height notification.
const STATUS_TIMEOUT_SECS: u64 = 10;

/// Tolerance in cm within which the desk is considered to have reached target.
const TOLERANCE_CM: f32 = 0.5;

/// A connected session with the desk.
///
/// Obtain one via [`DeskService::connect`]. When finished, call
/// [`disconnect`](Self::disconnect) to send a stop command and close the
/// BLE connection gracefully.
pub struct DeskService {
    peripheral: Peripheral,
    write_char: Characteristic,
    notify_char: Characteristic,
}

impl DeskService {
    /// Connect to the desk and return a ready-to-use service handle.
    pub async fn connect(device: &str) -> Result<Self> {
        let peripheral = bluetooth::connect(device).await?;
        let write_char = bluetooth::write_characteristic(&peripheral)?;
        let notify_char = bluetooth::notify_characteristic(&peripheral)?;

        // Enable notifications on the notify characteristic
        bluetooth::enable_notifications(&peripheral, &notify_char).await?;

        Ok(Self {
            peripheral,
            write_char,
            notify_char,
        })
    }

    /// Read the current desk height in centimetres.
    ///
    /// Subscribes to height notifications and returns the first valid reading,
    /// or `None` if no notification arrives within the timeout.
    pub async fn get_height(&self) -> Result<Option<f32>> {
        info!(
            "Subscribing to notify characteristic (uuid: {}, properties: {:?})",
            self.notify_char.uuid, self.notify_char.properties
        );
        self.peripheral.subscribe(&self.notify_char).await?;
        let mut notifications = self.peripheral.notifications().await?;
        let uuid = self.notify_char.uuid;

        let result = timeout(Duration::from_secs(STATUS_TIMEOUT_SECS), async {
            while let Some(n) = notifications.next().await {
                if n.uuid != uuid {
                    continue;
                }
                if let Some(h) = frames::parse_height_notification(&n.value) {
                    return Some(h);
                }
            }
            None
        })
        .await;

        Ok(result.unwrap_or(None))
    }

    /// Move the desk to the specified height in centimetres.
    ///
    /// Subscribes to notifications before sending the command (so no events
    /// are missed), then waits until the desk reports a height within
    /// [`TOLERANCE_CM`] of the target or until [`MOVE_TIMEOUT_SECS`] elapses.
    ///
    /// `on_progress` is called with the current height (in cm) on every
    /// notification received during the move. Pass `|_| {}` for no-op.
    ///
    /// Returns the last reported height.
    pub async fn set_height(&self, cm: f32, on_progress: impl Fn(f32) + Send) -> Result<f32> {
        info!(
            "Subscribing to notify characteristic (uuid: {}, properties: {:?})",
            self.notify_char.uuid, self.notify_char.properties
        );
        self.peripheral.subscribe(&self.notify_char).await?;
        let mut notifications = self.peripheral.notifications().await?;

        let cmd = SetHeightFrame::new(cm).build();
        info!("Sending set-height command ({:.1} cm): {:02x?}", cm, cmd);
        self.peripheral
            .write(&self.write_char, &cmd, WriteType::WithoutResponse)
            .await
            .context("Failed to send height command")?;

        let uuid = self.notify_char.uuid;
        let result = timeout(Duration::from_secs(MOVE_TIMEOUT_SECS), async {
            while let Some(n) = notifications.next().await {
                if n.uuid != uuid {
                    continue;
                }
                if let Some(height) = frames::parse_height_notification(&n.value) {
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
    }

    /// Send an immediate stop command to halt any desk movement.
    pub async fn stop(&self) -> Result<()> {
        let cmd = StopFrame.build();
        info!("Sending stop command: {:02x?}", cmd);
        self.peripheral
            .write(&self.write_char, &cmd, WriteType::WithoutResponse)
            .await
            .context("Failed to send stop command")
    }

    /// Send a stop command and disconnect from the desk.
    ///
    /// Always call this when done to ensure the desk is not left in motion.
    pub async fn disconnect(self) -> Result<()> {
        self.stop().await?;
        bluetooth::disconnect(&self.peripheral).await
    }
}
