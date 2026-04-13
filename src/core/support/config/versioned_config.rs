use serde::{Deserialize, Serialize};

use crate::core::model::DeviceBinding;

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct VersionedConfig {
    pub(crate) version: u32,
    #[serde(default)]
    pub(crate) device: Option<String>,
    #[serde(default)]
    pub(crate) binding: Option<DeviceBinding>,
}
