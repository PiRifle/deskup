//! `ergomate scan` — list nearby BLE devices and optionally select one.
//!
//! Shows a spinning progress indicator during the scan window and displays
//! devices as they're discovered. If a TTY is attached, the user is prompted to pick
//! a device from the list; the selected device name is written to the persistent config
//! so subsequent commands can connect without requiring a `--device` flag.

use anyhow::{bail, Context, Result};
use btleplug::api::Peripheral as _;
use dialoguer::{theme::ColorfulTheme, Select};
use indicatif::ProgressBar;
use std::io::IsTerminal;
use std::time::Duration;

use crate::bluetooth;
use crate::config::Config;

pub async fn run(no_prompt: bool) -> Result<()> {
    println!("Scanning for Bluetooth devices...\n");

    // Show spinner during scan
    let spinner = ProgressBar::new_spinner();
    spinner.set_style(
        indicatif::ProgressStyle::default_spinner()
            .tick_strings(&["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"])
            .template("{spinner:.cyan} {msg}")
            .context("Failed to configure scan spinner style")?,
    );
    spinner.set_message("Scanning...");
    spinner.enable_steady_tick(Duration::from_millis(80));

    let devices = bluetooth::scan_for_devices("").await?;

    spinner.finish_and_clear();

    if devices.is_empty() {
        println!("No Bluetooth desk devices found.");
        return Ok(());
    }

    println!("✓ Found {} desk device(s):\n", devices.len());

    let mut names: Vec<String> = Vec::new();
    let mut addrs: Vec<String> = Vec::new();

    for d in &devices {
        if let Some(props) = d.properties().await? {
            let name = props.local_name.unwrap_or_else(|| "(unnamed)".into());
            let addr = props.address;
            println!("  {} — {}", name, addr);
            names.push(name);
            addrs.push(addr.to_string());
        }
    }

    if names.is_empty() {
        return Ok(());
    }

    if no_prompt {
        println!("Skipping default-device selection (--no-prompt).");
        return Ok(());
    }

    if !std::io::stdin().is_terminal() {
        bail!(
            "Device selection requires an interactive terminal. Use `ergomate scan --no-prompt` for non-interactive usage."
        );
    }

    // Create items showing name and address
    let items: Vec<String> = names
        .iter()
        .zip(addrs.iter())
        .map(|(name, addr)| format!("{} ({})", name, addr))
        .collect();

    println!();
    let selection = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("Select a device to use as default (Esc to skip)")
        .items(&items)
        .default(0)
        .interact_opt()
        .context("Failed to show device selection prompt")?;

    if let Some(index) = selection {
        let chosen = &names[index];
        let mut config = Config::load()?;
        config.device = Some(chosen.clone());
        config.save()?;
        println!("\n✓ Saved '{}' as the default device.", chosen);
    }

    Ok(())
}
