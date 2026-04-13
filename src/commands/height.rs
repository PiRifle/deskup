//! `ergomate height <CM>` — move the desk to the specified height.

use anyhow::Result;

use super::height_util;
use crate::core::session::{DeskConnectionTarget, DeskService};

pub async fn run(target: &DeskConnectionTarget, cm: f32) -> Result<()> {
    let service = DeskService::connect(target).await?;
    height_util::move_to_height(&service, cm, "Moving to").await?;
    service.disconnect().await
}
