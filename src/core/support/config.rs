//! Persistent application configuration.
//!
//! Configuration is stored in `<data_dir>/ergomate/config.json` where
//! `data_dir` is the platform-appropriate user data directory:
//!
//! | Platform | Path                                          |
//! |----------|-----------------------------------------------|
//! | Linux    | `~/.local/share/ergomate/config.json`         |
//! | macOS    | `~/Library/Application Support/ergomate/config.json` |
//! | Windows  | `C:\Users\<user>\AppData\Roaming\ergomate\config.json` |

use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::core::model::DeviceBinding;
mod versioned_config;
use versioned_config::VersionedConfig;

const CONFIG_SCHEMA_VERSION: u32 = 2;

/// Top-level persistent configuration.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Config {
    /// The Bluetooth device name (or name fragment) to connect to.
    /// Set interactively via `ergomate scan` or overridden with `--device`.
    pub device: Option<String>,

    /// Persisted transport/scanner/protocol binding selected via scan.
    pub binding: Option<DeviceBinding>,
}

impl Config {
    /// Return the path to the config file on the current platform.
    pub fn path() -> PathBuf {
        dirs::data_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("ergomate")
            .join("config.json")
    }

    /// Load config from disk. Returns a default (empty) config if the file
    /// does not exist yet.
    pub fn load() -> Result<Self> {
        let path = Self::path();
        if !path.exists() {
            return Ok(Self::default());
        }
        let content = std::fs::read_to_string(&path)
            .with_context(|| format!("Failed to read {}", path.display()))?;
        Self::from_json_str(&content).with_context(|| format!("Failed to parse {}", path.display()))
    }

    /// Persist the config to disk, creating parent directories as needed.
    pub fn save(&self) -> Result<()> {
        let path = Self::path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let content = self.to_json_string()?;
        std::fs::write(&path, content)
            .with_context(|| format!("Failed to write {}", path.display()))
    }

    fn from_json_str(content: &str) -> Result<Self> {
        let value: serde_json::Value = serde_json::from_str(content)?;
        let Some(raw_version) = value.get("version") else {
            bail!(
                "Legacy config schema is no longer supported. Run `ergomate scan` to create a new config."
            );
        };
        let version = raw_version
            .as_u64()
            .with_context(|| "Config schema version must be an unsigned integer")?;
        if version != u64::from(CONFIG_SCHEMA_VERSION) {
            bail!(
                "Unsupported config schema version {} (supported: {}). Run `ergomate scan` to regenerate config.",
                version,
                CONFIG_SCHEMA_VERSION
            );
        }

        let versioned: VersionedConfig = serde_json::from_value(value)?;
        Ok(Self {
            device: versioned.device,
            binding: versioned.binding,
        })
    }

    fn to_json_string(&self) -> Result<String> {
        serde_json::to_string_pretty(&VersionedConfig {
            version: CONFIG_SCHEMA_VERSION,
            device: self.device.clone(),
            binding: self.binding.clone(),
        })
        .map_err(Into::into)
    }
}

#[cfg(test)]
mod tests {
    use super::{Config, CONFIG_SCHEMA_VERSION};
    use crate::core::contracts::{TransportEndpoint, TransportKind};
    use crate::core::model::DeviceBinding;
    use serde_json::json;

    #[test]
    fn rejects_legacy_config_without_schema_version() {
        let err = Config::from_json_str(r#"{"device":"BLT_F0B22D"}"#).unwrap_err();
        assert!(err.to_string().contains("Legacy config schema"));
    }

    #[test]
    fn loads_versioned_config() {
        let config = Config::from_json_str(r#"{"version":2,"device":"BLT_F0B22D"}"#).unwrap();
        assert_eq!(config.device.as_deref(), Some("BLT_F0B22D"));
        assert_eq!(config.binding, None);
    }

    #[test]
    fn loads_versioned_config_without_device() {
        let config = Config::from_json_str(r#"{"version":2}"#).unwrap();
        assert_eq!(config.device, None);
        assert_eq!(config.binding, None);
    }

    #[test]
    fn rejects_unsupported_config_schema_version() {
        let err = Config::from_json_str(r#"{"version":99,"device":"BLT_F0B22D"}"#).unwrap_err();
        assert!(err
            .to_string()
            .contains("Unsupported config schema version"));
    }

    #[test]
    fn rejects_non_integer_config_schema_version() {
        let err = Config::from_json_str(r#"{"version":"1","device":"BLT_F0B22D"}"#).unwrap_err();
        assert!(err
            .to_string()
            .contains("Config schema version must be an unsigned integer"));
    }

    #[test]
    fn saves_versioned_config_schema() {
        let config = Config {
            device: Some("BLT_F0B22D".into()),
            binding: None,
        };
        let serialized = config.to_json_string().unwrap();
        let value: serde_json::Value = serde_json::from_str(&serialized).unwrap();
        assert_eq!(
            value,
            json!({
                "version": CONFIG_SCHEMA_VERSION,
                "device": "BLT_F0B22D",
                "binding": null
            })
        );
    }

    #[test]
    fn versioned_config_round_trip() {
        let original = Config {
            device: Some("BLT_F0B22D".into()),
            binding: Some(DeviceBinding {
                device_name: "BLT_F0B22D".into(),
                transport: TransportKind::Bluetooth,
                endpoint: TransportEndpoint::BluetoothAddress("A4:C1:38:F0:B2:2D".into()),
                scanner_id: "aoke-blt-scanner-v1".into(),
                scanner_display_name: "AOKE BLT Scanner".into(),
                protocol_id: "aoke-protocol-v1".into(),
                protocol_display_name: "AOKE Protocol V1".into(),
            }),
        };
        let serialized = original.to_json_string().unwrap();
        let reloaded = Config::from_json_str(&serialized).unwrap();
        assert_eq!(reloaded.device, original.device);
        assert_eq!(reloaded.binding, original.binding);
    }
}
