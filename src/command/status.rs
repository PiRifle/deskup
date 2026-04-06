//! `ergomate status` — print the current desk height.
//!
//! Connects to the desk, subscribes to the height notification characteristic,
//! waits for the first valid notification, prints the height, and disconnects.

use anyhow::Result;
use btleplug::api::Peripheral as _;
use futures::StreamExt;
use log::info;
use tokio::time::{timeout, Duration};

use crate::bluetooth;
use crate::protocol::frames;

/// Maximum time to wait for the first height notification.
const STATUS_TIMEOUT_SECS: u64 = 10;

pub async fn run(device: &str) -> Result<()> {
    let peripheral = bluetooth::connect(device).await?;
    let notify_char = bluetooth::notify_characteristic(&peripheral)?;

    peripheral.subscribe(&notify_char).await?;
    let mut notifications = peripheral.notifications().await?;

    info!("Waiting for height notification…");

    let result = timeout(Duration::from_secs(STATUS_TIMEOUT_SECS), async {
        while let Some(notification) = notifications.next().await {
            if notification.uuid != notify_char.uuid {
                continue;
            }
            if let Some(h) = frames::parse_height_notification(&notification.value) {
                return Some(h);
            }
        }
        None
    })
    .await;

    match result {
        Ok(Some(h)) => println!("{:.1} cm", h),
        Ok(None) => println!("No height notification received."),
        Err(_) => println!("Timed out waiting for height notification."),
    }

    bluetooth::disconnect(&peripheral).await?;
    Ok(())
}

