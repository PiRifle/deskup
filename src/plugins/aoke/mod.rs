//! AOKE plugin implementation.

pub mod handlers;
pub mod protocols;
pub mod scanners;
pub mod support;

use anyhow::Result;

use crate::core::contracts::{DeskHandler, DeskProtocol, ScannerPlugin};
use crate::core::registry::PluginRegistry;

fn scanner_factory() -> Result<Box<dyn ScannerPlugin>> {
    Ok(Box::new(
        scanners::aoke_bluetooth_scanner::AokeBluetoothScanner::new()?,
    ))
}

fn protocol_factory() -> Box<dyn DeskProtocol> {
    Box::new(protocols::aoke_protocol::AokeProtocol)
}

fn handler_factory() -> Box<dyn DeskHandler> {
    Box::new(handlers::aoke_handler::AokeHandler::new())
}

pub fn register(registry: &mut PluginRegistry) {
    registry.register_scanner_factory(scanner_factory);
    registry
        .register_protocol_factory(protocols::aoke_protocol::AOKE_PROTOCOL_ID, protocol_factory);
    registry.register_handler_factory(protocols::aoke_protocol::AOKE_PROTOCOL_ID, handler_factory);
}
