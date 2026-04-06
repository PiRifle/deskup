//! `ergomate preset` — manage saved height presets.
//!
//! Presets are stored in `<data_dir>/ergomate/presets.json` and are
//! completely independent of the desk hardware. The `go` subcommand reads
//! the saved height and delegates movement to
//! [`DeskService`](crate::desk::DeskService).

use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

use crate::desk::DeskService;

#[derive(Debug, Default, Serialize, Deserialize)]
struct PresetConfig {
    #[serde(default)]
    presets: BTreeMap<String, f32>,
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

fn validate_name(name: &str) -> Result<()> {
    if name.is_empty() {
        bail!("Preset name cannot be empty");
    }
    if name.len() > 32 {
        bail!("Preset name too long (max 32 characters)");
    }
    if !name.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '-') {
        bail!("Preset name must contain only alphanumeric characters, dashes, or underscores");
    }
    Ok(())
}

/// Save a height to a preset (no desk connection required).
pub async fn save(name: String, cm: f32) -> Result<()> {
    validate_name(&name)?;
    let mut config = PresetConfig::load()?;
    config.presets.insert(name.clone(), cm);
    config.save()?;
    println!("Saved preset '{name}' → {:.1} cm", cm);
    Ok(())
}

/// Move the desk to the height stored in preset.
pub async fn go(device: &str, name: String) -> Result<()> {
    validate_name(&name)?;
    let config = PresetConfig::load()?;
    let cm = config.presets.get(&name).copied().with_context(|| {
        format!(
            "Preset '{name}' is not set. Use `ergomate preset save {name} <CM>` to configure it.",
        )
    })?;

    println!("Recalling preset '{name}' ({:.1} cm)…", cm);
    let service = DeskService::connect(device).await?;
    let final_height = service.set_height(cm, |_| {}).await?;
    println!("Desk reached {:.1} cm.", final_height);
    service.disconnect().await
}

/// List all saved presets.
pub async fn list() -> Result<()> {
    let config = PresetConfig::load()?;
    if config.presets.is_empty() {
        println!("No presets saved.");
    } else {
        println!("Saved presets:");
        for (name, cm) in &config.presets {
            println!("  {}: {:.1} cm", name, cm);
        }
    }
    Ok(())
}

/// Delete a preset by name.
pub async fn delete(name: String) -> Result<()> {
    validate_name(&name)?;
    let mut config = PresetConfig::load()?;
    if config.presets.remove(&name).is_none() {
        bail!("Preset '{name}' does not exist");
    }
    config.save()?;
    println!("Deleted preset '{name}'.");
    Ok(())
}


