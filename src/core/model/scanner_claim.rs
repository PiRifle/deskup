use crate::core::contracts::TransportKind;

/// Scanner claim metadata produced after successful handshake validation.
#[derive(Clone, Debug)]
pub struct ScannerClaim {
    pub transport: TransportKind,
    pub scanner_id: &'static str,
    pub scanner_display_name: &'static str,
    pub virtual_endpoint: Option<&'static str>,
}
