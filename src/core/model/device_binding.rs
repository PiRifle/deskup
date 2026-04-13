use serde::{Deserialize, Serialize};

use crate::core::contracts::{TransportEndpoint, TransportKind};

/// Persisted scanner/protocol binding used to reconnect without re-selecting.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct DeviceBinding {
    pub device_name: String,
    pub transport: TransportKind,
    pub endpoint: TransportEndpoint,
    pub scanner_id: String,
    pub scanner_display_name: String,
    pub protocol_id: String,
    pub protocol_display_name: String,
}
