//! `ergomate height <CM>` — move the desk to the specified height.
//!
//! The command sends an absolute height command and then monitors height
//! notifications until the desk reaches the target or a timeout expires.

use anyhow::Result;
use btleplug::api::{Peripheral as _, WriteType};
use futures::StreamExt;
use log::info;
use tokio::time::{timeout, Duration};

use crate::bluetooth;
use crate::protocol::frames;

/// Maximum time to wait for the desk to reach the target height.
const MOVE_TIMEOUT_SECS: u64 = 35;

/// Tolerance in cm within which we consider the desk to have reached the target.
const TOLERANCE_CM: f32 = 0.5;

pub async fn run(device: &str, cm: f32) -> Result<()> {
    let peripheral = bluetooth::connect(device).await?;
    let write_char = bluetooth::write_characteristic(&peripheral)?;
    let notify_char = bluetooth::notify_characteristic(&peripheral)?;

    // Subscribe to height notifications before sending the command so we
    // don't miss any events.
    peripheral.subscribe(&notify_char).await?;
    let mut notifications = peripheral.notifications().await?;

    let cmd = frames::set_height_cmd(cm);
    info!("Sending set-height command ({:.1} cm): {:02x?}", cm, cmd);
    peripheral
        .write(&write_char, &cmd, WriteType::WithoutResponse)
        .await?;

    println!("Moving desk to {:.1} cm…", cm);

    // Monitor notifications until the desk reaches the target or we time out.
    let result = timeout(Duration::from_secs(MOVE_TIMEOUT_SECS), async {
        while let Some(notification) = notifications.next().await {
            if notification.uuid != notify_char.uuid {
                continue;
            }
            if let Some(height) = frames::parse_height_notification(&notification.value) {
                info!("Height: {:.1} cm", height);
                if (height - cm).abs() <= TOLERANCE_CM {
                    return height;
                }
            }
        }
        cm // fallback if stream ends
    })
    .await;

    match result {
        Ok(final_height) => println!("Desk reached {:.1} cm.", final_height),
        Err(_) => println!("Timed out waiting for desk to reach {:.1} cm.", cm),
    }

    bluetooth::disconnect(&peripheral).await?;
    Ok(())
}

