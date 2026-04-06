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

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Top-level persistent configuration.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Config {
    /// The Bluetooth device name (or name fragment) to connect to.
    /// Set interactively via `ergomate scan` or overridden with `--device`.
    pub device: Option<String>,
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
        serde_json::from_str(&content)
            .with_context(|| format!("Failed to parse {}", path.display()))
    }

    /// Persist the config to disk, creating parent directories as needed.
    pub fn save(&self) -> Result<()> {
        let path = Self::path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let content = serde_json::to_string_pretty(self)?;
        std::fs::write(&path, content)
            .with_context(|| format!("Failed to write {}", path.display()))
    }
}
