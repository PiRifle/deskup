//! `ergomate height <CM>` — move the desk to the specified height.

use anyhow::Result;
use indicatif::{ProgressBar, ProgressStyle};
use std::time::Duration;

use crate::desk::DeskService;

pub async fn run(device: &str, cm: f32) -> Result<()> {
    let service = DeskService::connect(device).await?;

    let pb = ProgressBar::new_spinner();
    pb.enable_steady_tick(Duration::from_millis(100));
    pb.set_style(
        ProgressStyle::with_template("{spinner:.cyan} {msg}")
            .expect("valid progress style"),
    );
    pb.set_message(format!("Moving to {:.1} cm…", cm));

    let pb_clone = pb.clone();
    let on_progress = move |current: f32| {
        pb_clone.set_message(format!("{:.1} cm → {:.1} cm", current, cm));
    };

    let height_result = tokio::select! {
        r = service.set_height(cm, on_progress) => Some(r?),
        _ = tokio::signal::ctrl_c() => {
            pb.abandon_with_message("Interrupted");
            eprintln!("Interrupted. Stopping desk…");
            None
        }
    };

    service.disconnect().await?;

    if let Some(h) = height_result {
        pb.finish_with_message(format!("Reached {:.1} cm.", h));
    }

    Ok(())
}
