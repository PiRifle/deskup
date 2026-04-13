use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Debug, Deserialize)]
pub(crate) struct LegacyPresetConfig {
    #[serde(default)]
    pub(crate) presets: BTreeMap<String, f32>,
}
