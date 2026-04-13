//! Shared utilities for height movement with progress indication.

use anyhow::{bail, Context, Result};
use indicatif::{ProgressBar, ProgressStyle};
use std::time::Duration;

use crate::core::session::DeskService;

/// Validate a user-provided height value.
///
/// We intentionally keep bounds broad to support different desk models while
/// still rejecting invalid numeric input.
pub fn validate_height_cm(cm: f32) -> Result<()> {
    if !cm.is_finite() {
        bail!("Height must be a finite number");
    }
    if cm <= 0.0 {
        bail!("Height must be greater than 0 cm");
    }

    let height_mm = cm * 10.0;
    if height_mm > u16::MAX as f32 {
        bail!("Height is too large (max {:.1} cm)", u16::MAX as f32 / 10.0);
    }

    Ok(())
}

/// Move desk to a specific height with progress indication.
/// Displays a spinner with current/target heights and handles Ctrl+C gracefully.
pub async fn move_to_height(service: &DeskService, target_cm: f32, label: &str) -> Result<f32> {
    validate_height_cm(target_cm)?;

    let pb = ProgressBar::new_spinner();
    pb.enable_steady_tick(Duration::from_millis(100));
    pb.set_style(
        ProgressStyle::with_template("{spinner:.cyan} {msg}")
            .context("Failed to configure progress style")?,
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

#[cfg(test)]
mod tests {
    use super::validate_height_cm;

    #[test]
    fn validates_reasonable_height() {
        assert!(validate_height_cm(120.0).is_ok());
    }

    #[test]
    fn rejects_non_finite_height() {
        assert!(validate_height_cm(f32::NAN).is_err());
        assert!(validate_height_cm(f32::INFINITY).is_err());
    }

    #[test]
    fn rejects_non_positive_height() {
        assert!(validate_height_cm(0.0).is_err());
        assert!(validate_height_cm(-10.0).is_err());
    }

    #[test]
    fn enforces_wire_representable_height_bounds() {
        assert!(validate_height_cm(u16::MAX as f32 / 10.0).is_ok());
        assert!(validate_height_cm((u16::MAX as f32 / 10.0) + 0.1).is_err());
    }
}
