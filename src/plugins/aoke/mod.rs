//! AOKE plugin implementation (scanner + protocol).

pub mod frames;
pub mod handler;
pub mod protocol;
pub mod scanner;

use anyhow::Result;

use crate::device::{DeskHandler, DeskProtocol, ScannerPlugin};
use crate::plugins::registry::PluginRegistry;

fn scanner_factory() -> Result<Box<dyn ScannerPlugin>> {
    Ok(Box::new(scanner::AokeBluetoothScanner::new()?))
}

fn protocol_factory() -> Box<dyn DeskProtocol> {
    Box::new(protocol::AokeProtocol)
}

fn handler_factory() -> Box<dyn DeskHandler> {
    Box::new(handler::AokeHandler::new())
}

pub fn register(registry: &mut PluginRegistry) {
    registry.register_scanner_factory(scanner_factory);
    registry.register_protocol_factory(protocol::AOKE_PROTOCOL_ID, protocol_factory);
    registry.register_handler_factory(protocol::AOKE_PROTOCOL_ID, handler_factory);
}
