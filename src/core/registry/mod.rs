//! Central plugin registry with registration pattern.

use std::collections::HashMap;

use anyhow::Result;
// TODO: the bluetooth is a transport, it shouldnt be mentioned here. this a registry, multiple plugins with different transports can be defined
use btleplug::platform::Peripheral;

use crate::core::contracts::{DeskHandler, DeskProtocol, ScannerPlugin, TransportKind};
use crate::core::model::ScannerClaim;

type ScannerFactory = fn() -> Result<Box<dyn ScannerPlugin>>;
type ProtocolFactory = fn() -> Box<dyn DeskProtocol>;
type HandlerFactory = fn() -> Box<dyn DeskHandler>;

pub struct PluginRegistry {
    scanner_factories: Vec<ScannerFactory>,
    protocol_factories: HashMap<&'static str, ProtocolFactory>,
    handler_factories: HashMap<&'static str, HandlerFactory>,
}

impl PluginRegistry {
    pub fn new() -> Self {
        Self {
            scanner_factories: Vec::new(),
            protocol_factories: HashMap::new(),
            handler_factories: HashMap::new(),
        }
    }

    pub fn register_scanner_factory(&mut self, factory: ScannerFactory) {
        self.scanner_factories.push(factory);
    }

    pub fn register_protocol_factory(&mut self, id: &'static str, factory: ProtocolFactory) {
        self.protocol_factories.insert(id, factory);
    }

    pub fn register_handler_factory(&mut self, protocol_id: &'static str, factory: HandlerFactory) {
        self.handler_factories.insert(protocol_id, factory);
    }

    pub fn instantiate_scanners(&self) -> Result<Vec<Box<dyn ScannerPlugin>>> {
        self.scanner_factories
            .iter()
            .map(|factory| factory())
            .collect()
    }

    pub fn instantiate_protocol(&self, id: &str) -> Option<Box<dyn DeskProtocol>> {
        self.protocol_factories.get(id).map(|factory| factory())
    }

    pub fn instantiate_protocol_for_scanner(
        &self,
        scanner_id: &str,
    ) -> Option<(&'static str, Box<dyn DeskProtocol>)> {
        for (protocol_id, factory) in &self.protocol_factories {
            let protocol = factory();
            if protocol.scanner_id() == scanner_id {
                return Some((*protocol_id, protocol));
            }
        }
        None
    }

    pub fn instantiate_handler(&self, protocol_id: &str) -> Option<Box<dyn DeskHandler>> {
        self.handler_factories
            .get(protocol_id)
            .map(|factory| factory())
    }
}

include!(concat!(env!("OUT_DIR"), "/plugin_registry_gen.rs"));

fn build_registry() -> PluginRegistry {
    let mut registry = PluginRegistry::new();
    register_generated_plugins(&mut registry);
    registry
}

pub fn registered_scanner_plugins() -> Result<Vec<Box<dyn ScannerPlugin>>> {
    build_registry().instantiate_scanners()
}

pub fn claim_with_registered_scanners(
    name: &str,
    peripheral: &Peripheral,
) -> Result<Option<ScannerClaim>> {
    for scanner in registered_scanner_plugins()? {
        if !name.is_empty() && !scanner.advertisement_match(name) {
            continue;
        }
        if scanner.handshake_match(peripheral) {
            return Ok(Some(scanner.claim()));
        }
    }
    Ok(None)
}

pub fn resolve_protocol_by_id(id: &str) -> Option<Box<dyn DeskProtocol>> {
    build_registry().instantiate_protocol(id)
}

pub fn resolve_handler_by_protocol_id(protocol_id: &str) -> Option<Box<dyn DeskHandler>> {
    build_registry().instantiate_handler(protocol_id)
}

pub fn resolve_protocol_by_scanner_id(
    scanner_id: &str,
) -> Option<(&'static str, Box<dyn DeskProtocol>)> {
    build_registry().instantiate_protocol_for_scanner(scanner_id)
}


// TODO: virtual device is a real device using a debug transport! why is it separate here? i thought devices were unified!
pub fn claim_virtual_by_name(name: &str) -> Result<Option<ScannerClaim>> {
    for scanner in registered_scanner_plugins()? {
        if scanner.transport() != TransportKind::Debug {
            continue;
        }
        if scanner.advertisement_match(name) {
            return Ok(Some(scanner.claim()));
        }
    }
    Ok(None)
}
