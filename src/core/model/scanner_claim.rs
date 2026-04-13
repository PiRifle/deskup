use crate::core::contracts::{TransportEndpoint, TransportKind};

/// Scanner claim metadata produced after successful handshake validation.
#[derive(Clone, Debug)]
pub struct ScannerClaim {
    pub transport: TransportKind,
    pub scanner_id: &'static str,
    pub scanner_display_name: &'static str,
    pub endpoint_hint: Option<&'static str>,
}

impl ScannerClaim {
    pub fn endpoint_for(&self, discovered_address: &str) -> TransportEndpoint {
        match self.transport {
            TransportKind::Bluetooth => {
                TransportEndpoint::BluetoothAddress(discovered_address.to_string())
            }
            TransportKind::Debug => TransportEndpoint::DebugVirtual(
                self.endpoint_hint.unwrap_or("device://debug").to_string(),
            ),
        }
    }
}
