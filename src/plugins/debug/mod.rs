//! Debug plugin implementation for end-to-end plugin-path verification.

pub mod handlers;
pub mod protocols;
pub mod scanners;
pub mod support;

use anyhow::Result;

use crate::core::contracts::{DeskHandler, DeskProtocol, ScannerPlugin};
use crate::core::registry::PluginRegistry;

fn scanner_factory() -> Result<Box<dyn ScannerPlugin>> {
    Ok(Box::new(
        scanners::debug_scanner::DebugBluetoothScanner::new()?,
    ))
}

fn protocol_factory() -> Box<dyn DeskProtocol> {
    Box::new(protocols::debug_protocol::DebugProtocol)
}

fn handler_factory() -> Box<dyn DeskHandler> {
    Box::new(handlers::debug_handler::DebugHandler::new())
}

pub fn register(registry: &mut PluginRegistry) {
    registry.register_scanner_factory(scanner_factory);
    registry.register_protocol_factory(
        protocols::debug_protocol::DEBUG_PROTOCOL_ID,
        protocol_factory,
    );
    registry.register_handler_factory(
        protocols::debug_protocol::DEBUG_PROTOCOL_ID,
        handler_factory,
    );
}
