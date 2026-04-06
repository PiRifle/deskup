//! `ergomate preset <N>` — recall a saved desk preset.

use anyhow::{bail, Result};
use btleplug::api::Peripheral as _;
use log::info;

use crate::bluetooth;
use crate::protocol::frames;

pub async fn run(device: &str, n: u8) -> Result<()> {
    if !(1..=4).contains(&n) {
        bail!("Preset number must be between 1 and 4, got {}", n);
    }

    let peripheral = bluetooth::connect(device).await?;
    let write_char = bluetooth::write_characteristic(&peripheral)?;

    let frame = frames::recall_preset_frame(n);
    let bytes = frame.encode();

    info!("Sending recall-preset frame: {:02X?}", bytes);
    peripheral
        .write(
            &write_char,
            &bytes,
            btleplug::api::WriteType::WithoutResponse,
        )
        .await?;

    println!("Recalling preset {}…", n);

    bluetooth::disconnect(&peripheral).await?;
    Ok(())
}
