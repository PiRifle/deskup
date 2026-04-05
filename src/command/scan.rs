//! `ergomate scan` — list nearby BLE devices.

use anyhow::Result;
use btleplug::api::Peripheral as _;
use crate::bluetooth;

pub async fn run() -> Result<()> {
    let devices = bluetooth::scan_for_devices("").await?;

    if devices.is_empty() {
        println!("No Bluetooth devices found.");
    } else {
        println!("Found {} device(s):", devices.len());
        for d in &devices {
            if let Some(props) = d.properties().await? {
                let name = props.local_name.unwrap_or_else(|| "(unnamed)".into());
                let addr = props.address;
                println!("  {} — {}", name, addr);
            }
        }
    }

    Ok(())
}
