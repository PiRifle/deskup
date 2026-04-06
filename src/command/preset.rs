//! `ergomate preset` — manage saved height presets.
//!
//! Presets are stored in `<data_dir>/ergomate/presets.json` and are
//! completely independent of the desk hardware. The `go` subcommand reads
//! the saved height and delegates movement to
//! [`DeskService`](crate::desk::DeskService).

use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

use crate::desk::DeskService;

const MAX_PRESET: u8 = 4;

#[derive(Debug, Default, Serialize, Deserialize)]
struct PresetConfig {
    presets: HashMap<u8, f32>,
}

impl PresetConfig {
    fn path() -> PathBuf {
        dirs::data_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("ergomate")
            .join("presets.json")
    }

    fn load() -> Result<Self> {
        let path = Self::path();
        if !path.exists() {
            return Ok(Self::default());
        }
        let content = std::fs::read_to_string(&path)
            .with_context(|| format!("Failed to read {}", path.display()))?;
        serde_json::from_str(&content)
            .with_context(|| format!("Failed to parse {}", path.display()))
    }

    fn save(&self) -> Result<()> {
        let path = Self::path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let content = serde_json::to_string_pretty(self)?;
        std::fs::write(&path, &content)
            .with_context(|| format!("Failed to write {}", path.display()))
    }
}

fn validate_slot(n: u8) -> Result<()> {
    if !(1..=MAX_PRESET).contains(&n) {
        bail!("Preset slot must be between 1 and {}, got {}", MAX_PRESET, n);
    }
    Ok(())
}

/// Save a height to a preset slot (no desk connection required).
pub async fn save(n: u8, cm: f32) -> Result<()> {
    validate_slot(n)?;
    let mut config = PresetConfig::load()?;
    config.presets.insert(n, cm);
    config.save()?;
    println!("Saved preset {} → {:.1} cm", n, cm);
    Ok(())
}

/// Move the desk to the height stored in preset slot `n`.
pub async fn go(device: &str, n: u8) -> Result<()> {
    validate_slot(n)?;
    let config = PresetConfig::load()?;
    let cm = config.presets.get(&n).copied().with_context(|| {
        format!(
            "Preset {} is not set. Use `ergomate preset save {} <CM>` to configure it.",
            n, n
        )
    })?;

    println!("Recalling preset {} ({:.1} cm)…", n, cm);
    let service = DeskService::connect(device).await?;
    let final_height = service.set_height(cm, |_| {}).await?;
    println!("Desk reached {:.1} cm.", final_height);
    service.disconnect().await
}


