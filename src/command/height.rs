//! `ergomate height <CM>` — move the desk to the specified height.

use anyhow::Result;

use super::height_util;
use crate::desk::DeskService;

pub async fn run(device: &str, cm: f32) -> Result<()> {
    let service = DeskService::connect(device).await?;
    height_util::move_to_height(&service, cm, "Moving to").await?;
    service.disconnect().await
}
