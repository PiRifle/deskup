//! Debug plugin implementation for end-to-end plugin-path verification.

pub mod handler;
pub mod protocol;
pub mod scanner;

use anyhow::Result;

use crate::device::{DeskHandler, DeskProtocol, ScannerPlugin};
use crate::plugins::registry::PluginRegistry;

fn scanner_factory() -> Result<Box<dyn ScannerPlugin>> {
    Ok(Box::new(scanner::DebugBluetoothScanner::new()?))
}

fn protocol_factory() -> Box<dyn DeskProtocol> {
    Box::new(protocol::DebugProtocol)
}

fn handler_factory() -> Box<dyn DeskHandler> {
    Box::new(handler::DebugHandler::new())
}

pub fn register(registry: &mut PluginRegistry) {
    registry.register_scanner_factory(scanner_factory);
    registry.register_protocol_factory(protocol::DEBUG_PROTOCOL_ID, protocol_factory);
    registry.register_handler_factory(protocol::DEBUG_PROTOCOL_ID, handler_factory);
}
