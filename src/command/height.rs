//! `ergomate height <CM>` — move the desk to the specified height.

use anyhow::Result;

use crate::desk::DeskService;

pub async fn run(device: &str, cm: f32) -> Result<()> {
    let service = DeskService::connect(device).await?;

    println!("Moving desk to {:.1} cm…", cm);
    let final_height = service.set_height(cm).await?;
    println!("Desk reached {:.1} cm.", final_height);

    service.disconnect().await
}
