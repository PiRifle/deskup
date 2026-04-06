//! `ergomate stop` — stop desk movement immediately.

use anyhow::Result;
use btleplug::api::Peripheral as _;
use log::info;

use crate::bluetooth;
use crate::protocol::frames;

pub async fn run(device: &str) -> Result<()> {
    let peripheral = bluetooth::connect(device).await?;
    let write_char = bluetooth::write_characteristic(&peripheral)?;

    let frame = frames::stop_frame();
    let bytes = frame.encode();

    info!("Sending stop frame: {:02X?}", bytes);
    peripheral
        .write(
            &write_char,
            &bytes,
            btleplug::api::WriteType::WithoutResponse,
        )
        .await?;

    println!("Stop command sent.");

    bluetooth::disconnect(&peripheral).await?;
    Ok(())
}
