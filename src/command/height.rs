//! `ergomate height <CM>` — move the desk to the specified height.
//!
//! # TODO
//!
//! Verify the BLE write flow against real captures:
//! 1. Connect and discover services.
//! 2. Write the encoded frame to the write characteristic.
//! 3. Optionally subscribe to the notify characteristic and wait for
//!    confirmation that the target height was reached.

use anyhow::Result;
use btleplug::api::Peripheral as _;
use log::info;

use crate::bluetooth;
use crate::protocol::frames;

pub async fn run(device: &str, cm: f32) -> Result<()> {
    let peripheral = bluetooth::connect(device).await?;
    let write_char = bluetooth::write_characteristic(&peripheral)?;

    let frame = frames::set_height_frame(cm);
    let bytes = frame.encode();

    info!("Sending set-height frame: {:02X?}", bytes);
    peripheral
        .write(
            &write_char,
            &bytes,
            btleplug::api::WriteType::WithoutResponse,
        )
        .await?;

    println!("Moving desk to {:.1} cm…", cm);

    // TODO: subscribe to notifications and wait for height confirmation.

    bluetooth::disconnect(&peripheral).await?;
    Ok(())
}
