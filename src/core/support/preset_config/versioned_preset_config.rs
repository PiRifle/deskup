use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct VersionedPresetConfig {
    pub(crate) version: u32,
    #[serde(default)]
    pub(crate) presets: BTreeMap<String, f32>,
}
