//! `ergomate status` — print the current desk height.

use anyhow::Result;
use serde::Serialize;

use crate::core::session::{DeskConnectionTarget, DeskService};

#[derive(Serialize)]
struct StatusOutput {
    height_cm: Option<f32>,
}

pub async fn run(target: &DeskConnectionTarget, json: bool) -> Result<()> {
    let service = DeskService::connect(target).await?;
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
