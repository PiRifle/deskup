//! `ergomate preset <N>` — recall a saved desk preset.
//!
//! Presets are stored on the desk hardware. The companion app provides a
//! setup form to help users configure them manually via physical buttons.
//! See `docs/protocol.md §4.3` for details.

use anyhow::{bail, Result};
use btleplug::api::{Peripheral as _, WriteType};
use log::info;

use crate::bluetooth;
use crate::protocol::frames;

pub async fn run(device: &str, n: u8) -> Result<()> {
    if !(1..=4).contains(&n) {
        bail!("Preset number must be between 1 and 4, got {}", n);
    }

    let peripheral = bluetooth::connect(device).await?;
    let write_char = bluetooth::write_characteristic(&peripheral)?;

    let cmd = frames::recall_preset_cmd(n);
    info!("Sending preset {} command: {:02x?}", n, cmd);
    peripheral
        .write(&write_char, &cmd, WriteType::WithoutResponse)
        .await?;

    println!("Recalling preset {}…", n);

    bluetooth::disconnect(&peripheral).await?;
    Ok(())
}

