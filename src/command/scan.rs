//! `ergomate scan` — list nearby BLE devices and optionally select one.
//!
//! If a TTY is attached the user is prompted to pick a device from the list;
//! the selected device name is written to the persistent config so subsequent
//! commands can connect without requiring a `--device` flag.

use anyhow::{Context, Result};
use btleplug::api::Peripheral as _;
use dialoguer::{theme::ColorfulTheme, Select};

use crate::bluetooth;
use crate::config::Config;

pub async fn run() -> Result<()> {
    let devices = bluetooth::scan_for_devices("").await?;

    if devices.is_empty() {
        println!("No Bluetooth devices found.");
        return Ok(());
    }

    println!("Found {} device(s):", devices.len());

    let mut names: Vec<String> = Vec::new();
    for d in &devices {
        if let Some(props) = d.properties().await? {
            let name = props.local_name.unwrap_or_else(|| "(unnamed)".into());
            let addr = props.address;
            println!("  {} — {}", name, addr);
            names.push(name);
        }
    }

    if names.is_empty() {
        return Ok(());
    }

    let selection = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("Select a device to use as default (Esc to skip)")
        .items(&names)
        .default(0)
        .interact_opt()
        .context("Failed to show device selection prompt")?;

    if let Some(index) = selection {
        let chosen = &names[index];
        let mut config = Config::load()?;
        config.device = Some(chosen.clone());
        config.save()?;
        println!("Saved '{}' as the default device.", chosen);
    }

    Ok(())
}
