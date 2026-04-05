//! `ergomate status` — print the current desk height.
//!
//! # TODO
//!
//! 1. Send a query-height frame (if supported by the desk firmware).
//! 2. Subscribe to the notify characteristic.
//! 3. Decode the height from the notification payload.
//! 4. Print the height and disconnect.

use anyhow::Result;
use btleplug::api::Peripheral as _;
use log::info;

use crate::bluetooth;
use crate::protocol::frames;

pub async fn run(device: &str) -> Result<()> {
    let peripheral = bluetooth::connect(device).await?;
    let write_char = bluetooth::write_characteristic(&peripheral)?;

    let frame = frames::query_height_frame();
    let bytes = frame.encode();

    info!("Sending query-height frame: {:02X?}", bytes);
    peripheral
        .write(
            &write_char,
            &bytes,
            btleplug::api::WriteType::WithoutResponse,
        )
        .await?;

    // TODO: subscribe to notifications and decode the height response.
    println!("Height query sent — notification decoding not yet implemented.");
    println!("See docs/protocol.md for the expected response format.");

    bluetooth::disconnect(&peripheral).await?;
    Ok(())
}
