//! `ergomate stop` — stop desk movement immediately.

use anyhow::Result;
use btleplug::api::{Peripheral as _, WriteType};
use log::info;

use crate::bluetooth;
use crate::protocol::frames;

pub async fn run(device: &str) -> Result<()> {
    let peripheral = bluetooth::connect(device).await?;
    let write_char = bluetooth::write_characteristic(&peripheral)?;

    let cmd = frames::stop_cmd();
    info!("Sending stop command: {:02x?}", cmd);
    peripheral
        .write(&write_char, &cmd, WriteType::WithoutResponse)
        .await?;

    println!("Stop command sent.");

    bluetooth::disconnect(&peripheral).await?;
    Ok(())
}

