//! Generic device plugin architecture (contracts + shared helpers).

pub mod contracts;
mod device_binding;
mod scanner_claim;
pub mod utils;

pub use contracts::{
    DeskHandler, DeskProtocol, DeskTransport, NotificationStream, ScannerPlugin, TransportEndpoint,
    TransportKind,
};
pub use device_binding::DeviceBinding;
pub use scanner_claim::ScannerClaim;
