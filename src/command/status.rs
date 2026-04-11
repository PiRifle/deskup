//! `ergomate status` — print the current desk height.

use anyhow::Result;
use serde::Serialize;

use crate::desk::DeskService;

#[derive(Serialize)]
struct StatusOutput {
    height_cm: Option<f32>,
}

pub async fn run(device: &str, json: bool) -> Result<()> {
    let service = DeskService::connect(device).await?;
    let height_cm = service.get_height().await?;

    if json {
        println!("{}", serde_json::to_string(&StatusOutput { height_cm })?);
    } else {
        match height_cm {
            Some(h) => println!("{:.1} cm", h),
            None => println!("No height notification received."),
        }
    }

    service.disconnect().await
}
