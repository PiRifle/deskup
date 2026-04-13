//! Persistent preset storage and schema handling.

use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

mod legacy_preset_config;
mod versioned_preset_config;

use legacy_preset_config::LegacyPresetConfig;
use versioned_preset_config::VersionedPresetConfig;

pub const PRESET_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct PresetConfig {
    #[serde(default)]
    pub presets: BTreeMap<String, f32>,
}

impl PresetConfig {
    fn path() -> PathBuf {
        dirs::data_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("ergomate")
            .join("presets.json")
    }

    pub fn load() -> Result<Self> {
        let path = Self::path();
        if !path.exists() {
            return Ok(Self::default());
        }
        let content = std::fs::read_to_string(&path)
            .with_context(|| format!("Failed to read {}", path.display()))?;
        Self::from_json_str(&content).with_context(|| format!("Failed to parse {}", path.display()))
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let content = self.to_json_string()?;
        std::fs::write(&path, &content)
            .with_context(|| format!("Failed to write {}", path.display()))
    }

    pub fn from_json_str(content: &str) -> Result<Self> {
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

    pub fn to_json_string(&self) -> Result<String> {
        serde_json::to_string_pretty(&VersionedPresetConfig {
            version: PRESET_SCHEMA_VERSION,
            presets: self.presets.clone(),
        })
        .map_err(Into::into)
    }
}

#[cfg(test)]
mod tests {
    use super::{PresetConfig, PRESET_SCHEMA_VERSION};
    use serde_json::json;
    use std::collections::BTreeMap;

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
