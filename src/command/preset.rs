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

use super::height_util;
use crate::desk::DeskService;

const PRESET_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Default, Serialize, Deserialize)]
struct PresetConfig {
    #[serde(default)]
    presets: BTreeMap<String, f32>,
}

#[derive(Debug, Serialize, Deserialize)]
struct VersionedPresetConfig {
    version: u32,
    #[serde(default)]
    presets: BTreeMap<String, f32>,
}

#[derive(Debug, Deserialize)]
struct LegacyPresetConfig {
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
        Self::from_json_str(&content).with_context(|| format!("Failed to parse {}", path.display()))
    }

    fn save(&self) -> Result<()> {
        let path = Self::path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let content = self.to_json_string()?;
        std::fs::write(&path, &content)
            .with_context(|| format!("Failed to write {}", path.display()))
    }

    fn from_json_str(content: &str) -> Result<Self> {
        let value: serde_json::Value = serde_json::from_str(content)?;
        if let Some(raw_version) = value.get("version") {
            let version = raw_version
                .as_u64()
                .with_context(|| "Preset schema version must be an unsigned integer")?;
            if version != u64::from(PRESET_SCHEMA_VERSION) {
                bail!(
                    "Unsupported preset schema version {} (supported: {})",
                    version,
                    PRESET_SCHEMA_VERSION
                );
            }

            let versioned: VersionedPresetConfig = serde_json::from_value(value)?;
            Ok(Self {
                presets: versioned.presets,
            })
        } else {
            let legacy: LegacyPresetConfig = serde_json::from_value(value)?;
            Ok(Self {
                presets: legacy.presets,
            })
        }
    }

    fn to_json_string(&self) -> Result<String> {
        serde_json::to_string_pretty(&VersionedPresetConfig {
            version: PRESET_SCHEMA_VERSION,
            presets: self.presets.clone(),
        })
        .map_err(Into::into)
    }
}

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
pub async fn go(device: &str, name: String) -> Result<()> {
    validate_name(&name)?;
    let config = PresetConfig::load()?;
    let cm = config.presets.get(&name).copied().with_context(|| {
        format!(
            "Preset '{name}' is not set. Use `ergomate preset save {name} <CM>` to configure it.",
        )
    })?;

    let service = DeskService::connect(device).await?;
    height_util::move_to_height(&service, cm, &format!("Recalling preset '{name}'")).await?;
    service.disconnect().await
}

/// List all saved presets.
pub async fn list(json: bool) -> Result<()> {
    let config = PresetConfig::load()?;
    if json {
        #[derive(Serialize)]
        struct PresetEntry {
            name: String,
            cm: f32,
        }

        #[derive(Serialize)]
        struct PresetListOutput {
            presets: Vec<PresetEntry>,
        }

        let output = PresetListOutput {
            presets: config
                .presets
                .iter()
                .map(|(name, cm)| PresetEntry {
                    name: name.clone(),
                    cm: *cm,
                })
                .collect(),
        };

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
    use super::{validate_name, PresetConfig, PRESET_SCHEMA_VERSION};
    use serde_json::json;
    use std::collections::BTreeMap;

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

    #[test]
    fn loads_legacy_presets_without_schema_version() {
        let config = PresetConfig::from_json_str(r#"{"presets":{"sitting":75.0}}"#).unwrap();
        assert_eq!(config.presets.get("sitting"), Some(&75.0));
    }

    #[test]
    fn loads_versioned_presets() {
        let config =
            PresetConfig::from_json_str(r#"{"version":1,"presets":{"standing":120.0}}"#).unwrap();
        assert_eq!(config.presets.get("standing"), Some(&120.0));
    }

    #[test]
    fn loads_versioned_presets_without_entries() {
        let config = PresetConfig::from_json_str(r#"{"version":1}"#).unwrap();
        assert!(config.presets.is_empty());
    }

    #[test]
    fn rejects_unsupported_preset_schema_version() {
        let err = PresetConfig::from_json_str(r#"{"version":99,"presets":{"standing":120.0}}"#)
            .unwrap_err();
        assert!(err
            .to_string()
            .contains("Unsupported preset schema version"));
    }

    #[test]
    fn rejects_non_integer_preset_schema_version() {
        let err = PresetConfig::from_json_str(r#"{"version":"1","presets":{"standing":120.0}}"#)
            .unwrap_err();
        assert!(err
            .to_string()
            .contains("Preset schema version must be an unsigned integer"));
    }

    #[test]
    fn saves_versioned_preset_schema() {
        let mut presets = BTreeMap::new();
        presets.insert("sitting".to_string(), 75.0);
        let config = PresetConfig { presets };

        let serialized = config.to_json_string().unwrap();
        let value: serde_json::Value = serde_json::from_str(&serialized).unwrap();
        assert_eq!(
            value,
            json!({
                "version": PRESET_SCHEMA_VERSION,
                "presets": {
                    "sitting": 75.0
                }
            })
        );
    }

    #[test]
    fn versioned_preset_round_trip() {
        let mut presets = BTreeMap::new();
        presets.insert("standing".to_string(), 120.0);
        let original = PresetConfig { presets };

        let serialized = original.to_json_string().unwrap();
        let reloaded = PresetConfig::from_json_str(&serialized).unwrap();
        assert_eq!(reloaded.presets, original.presets);
    }
}
