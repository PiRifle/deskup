//! `deskup preset` — manage saved height presets.
//!
//! Presets are stored in `<data_dir>/deskup/presets.json` and are
//! completely independent of the desk hardware. The `go` subcommand reads
//! the saved height and delegates movement to
//! [`DeskService`](crate::core::session::DeskService).

use anyhow::{bail, Context, Result};

use super::height_util;
use crate::core::session::{DeskConnectionTarget, DeskService};
use crate::core::support::PresetConfig;

fn validate_name(name: &str) -> Result<()> {
    if name.is_empty() {
        bail!("Preset name cannot be empty");
    }
    if name.len() > 32 {
        bail!("Preset name too long (max 32 characters)");
    }
    if !name
        .chars()
        .all(|c| c.is_alphanumeric() || c == '_' || c == '-')
    {
        bail!("Preset name must contain only alphanumeric characters, dashes, or underscores");
    }
    Ok(())
}

pub fn parse_name_arg(name: &str) -> std::result::Result<String, String> {
    validate_name(name).map_err(|err| err.to_string())?;
    Ok(name.to_owned())
}

/// Save a height to a preset (no desk connection required).
pub async fn save(name: String, cm: f32) -> Result<()> {
    validate_name(&name)?;
    height_util::validate_height_cm(cm)?;
    let mut config = PresetConfig::load()?;
    config.presets.insert(name.clone(), cm);
    config.save()?;
    println!("Saved preset '{name}' → {:.1} cm", cm);
    Ok(())
}

/// Move the desk to the height stored in preset.
pub async fn go(target: &DeskConnectionTarget, name: String) -> Result<()> {
    validate_name(&name)?;
    let config = PresetConfig::load()?;
    let cm =
        config.presets.get(&name).copied().with_context(|| {
            format!(
                "Preset '{name}' is not set. Use `deskup preset save {name} <CM>` to configure it.",
            )
        })?;

    let service = DeskService::connect(target).await?;
    height_util::move_to_height(&service, cm, &format!("Recalling preset '{name}'")).await?;
    service.disconnect().await
}

/// List all saved presets.
pub async fn list(json: bool) -> Result<()> {
    let config = PresetConfig::load()?;
    if json {
        let output = serde_json::json!({
            "presets": config
                .presets
                .iter()
                .map(|(name, cm)| serde_json::json!({
                    "name": name,
                    "cm": cm
                }))
                .collect::<Vec<_>>()
        });

        println!("{}", serde_json::to_string(&output)?);
        return Ok(());
    }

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

#[cfg(test)]
mod tests {
    use super::validate_name;

    #[test]
    fn accepts_valid_preset_names() {
        assert!(validate_name("sitting").is_ok());
        assert!(validate_name("standing_1").is_ok());
        assert!(validate_name("focus-mode").is_ok());
    }

    #[test]
    fn rejects_empty_or_invalid_preset_names() {
        assert!(validate_name("").is_err());
        assert!(validate_name("bad name").is_err());
        assert!(validate_name("bad$name").is_err());
    }

    #[test]
    fn enforces_preset_name_length_bounds() {
        assert!(validate_name(&"a".repeat(32)).is_ok());
        assert!(validate_name(&"a".repeat(33)).is_err());
    }
}
