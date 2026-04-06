//! Shared utilities for height movement with progress indication.

use anyhow::Result;
use indicatif::{ProgressBar, ProgressStyle};
use std::time::Duration;

use crate::desk::DeskService;

/// Move desk to a specific height with progress indication.
/// Displays a spinner with current/target heights and handles Ctrl+C gracefully.
pub async fn move_to_height(service: &DeskService, target_cm: f32, label: &str) -> Result<f32> {
    let pb = ProgressBar::new_spinner();
    pb.enable_steady_tick(Duration::from_millis(100));
    pb.set_style(
        ProgressStyle::with_template("{spinner:.cyan} {msg}")
            .expect("valid progress style"),
    );
    pb.set_message(format!("{label} {:.1} cm…", target_cm));

    let pb_clone = pb.clone();
    let on_progress = move |current: f32| {
        pb_clone.set_message(format!("{:.1} cm → {:.1} cm", current, target_cm));
    };

    let height_result = tokio::select! {
        r = service.set_height(target_cm, on_progress) => Some(r?),
        _ = tokio::signal::ctrl_c() => {
            pb.abandon_with_message("Interrupted");
            eprintln!("Interrupted. Stopping desk…");
            None
        }
    };

    if let Some(h) = height_result {
        pb.finish_with_message(format!("Reached {:.1} cm.", h));
        Ok(h)
    } else {
        Err(anyhow::anyhow!("Height movement interrupted"))
    }
}
