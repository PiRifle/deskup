//! `ergomate status` — print the current desk height.

use anyhow::Result;

use crate::desk::DeskService;

pub async fn run(device: &str) -> Result<()> {
    let service = DeskService::connect(device).await?;

    match service.get_height().await? {
        Some(h) => println!("{:.1} cm", h),
        None => println!("No height notification received."),
    }

    service.disconnect().await
}

