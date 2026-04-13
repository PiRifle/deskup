//! Generic contracts shared by scanner and protocol implementations.

use anyhow::Result;
use btleplug::api::ValueNotification;
use btleplug::platform::Peripheral;
use futures::{future::LocalBoxFuture, Stream};
use serde::{Deserialize, Serialize};
use std::pin::Pin;

use crate::core::model::ScannerClaim;

/// Transport kind used for desk communication.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TransportKind {
    Bluetooth,
    Debug,
}

/// Transport-specific endpoint identity.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum TransportEndpoint {
    BluetoothAddress(String),
    DebugVirtual(String),
}

/// Discovery plugin for a desk family.
pub trait ScannerPlugin: Send + Sync {
    fn id(&self) -> &'static str;
    fn display_name(&self) -> &'static str;
    fn transport(&self) -> TransportKind;

    /// Fast filter on advertisement metadata (before connecting).
    fn advertisement_match(&self, device_name: &str) -> bool;

    /// Slow validation after connect+discover.
    fn handshake_match(&self, peripheral: &Peripheral) -> bool;


    // TODO: the bluetooth is a transport, it shouldnt be specified in this scannerplugin
    /// Optional virtual endpoint for non-Bluetooth scanners.
    fn virtual_endpoint(&self) -> Option<&'static str> {
        None
    }
    // TODO: the bluetooth is a transport, it shouldnt be specified in this scannerplugin
    /// Optional virtual device display name for non-Bluetooth scanners.
    fn virtual_device_name(&self) -> Option<&'static str> {
        None
    }

    fn claim(&self) -> ScannerClaim {
        ScannerClaim {
            transport: self.transport(),
            scanner_id: self.id(),
            scanner_display_name: self.display_name(),
            virtual_endpoint: self.virtual_endpoint(),
        }
    }
}

/// Byte-level protocol implementation for a desk family.
pub trait DeskProtocol: Send + Sync {
    fn display_name(&self) -> &'static str;
    fn scanner_id(&self) -> &'static str;
    fn encode_set_height(&self, cm: f32) -> Vec<u8>;
    fn encode_stop(&self) -> Vec<u8>;
    fn parse_height_notification(&self, data: &[u8]) -> Option<f32>;

    fn write_characteristic_uuid(&self) -> Option<&'static str> {
        None
    }

    fn notify_characteristic_uuid(&self) -> Option<&'static str> {
        None
    }
}

pub type NotificationStream = Pin<Box<dyn Stream<Item = ValueNotification> + Send>>;

/// Transport interface used by protocol handlers to send/receive packets.
pub trait DeskTransport: Send + Sync {
    fn enable_notifications(&self) -> LocalBoxFuture<'_, Result<()>>;
    fn notifications(&self) -> LocalBoxFuture<'_, Result<NotificationStream>>;
    fn send_packet(&self, payload: Vec<u8>) -> LocalBoxFuture<'_, Result<()>>;
    fn disconnect(&self) -> LocalBoxFuture<'_, Result<()>>;
}

/// Handler that combines user intent with a protocol and a transport.
pub trait DeskHandler: Send + Sync {
    fn get_height<'a>(
        &'a self,
        transport: &'a dyn DeskTransport,
    ) -> LocalBoxFuture<'a, Result<Option<f32>>>;

    fn set_height<'a>(
        &'a self,
        transport: &'a dyn DeskTransport,
        cm: f32,
        on_progress: &'a (dyn Fn(f32) + Send),
    ) -> LocalBoxFuture<'a, Result<f32>>;

    fn stop<'a>(&'a self, transport: &'a dyn DeskTransport) -> LocalBoxFuture<'a, Result<()>>;
}
