//! Debug protocol plugin for end-to-end validation of plugin flow.

use crate::core::contracts::DeskProtocol;
use crate::plugins::debug::scanners::debug_scanner::DEBUG_SCANNER_ID;
use std::sync::atomic::{AtomicU8, Ordering};

pub const DEBUG_PROTOCOL_ID: &str = "debug-protocol-v1";
pub const DEBUG_PROTOCOL_DISPLAY_NAME: &str = "Debug Protocol V1";

pub struct DebugProtocol;

fn next_byte() -> u8 {
    static COUNTER: AtomicU8 = AtomicU8::new(17);
    COUNTER.fetch_add(37, Ordering::Relaxed)
}

fn random_bytes(len: usize) -> Vec<u8> {
    (0..len).map(|_| next_byte()).collect()
}

fn random_height_cm(data: &[u8]) -> f32 {
    let seed = data
        .iter()
        .fold(next_byte(), |acc, byte| acc.wrapping_add(*byte));
    60.0 + (seed % 71) as f32
}

impl DeskProtocol for DebugProtocol {
    fn display_name(&self) -> &'static str {
        DEBUG_PROTOCOL_DISPLAY_NAME
    }

    fn scanner_id(&self) -> &'static str {
        DEBUG_SCANNER_ID
    }

    fn encode_set_height(&self, _cm: f32) -> Vec<u8> {
        random_bytes(9)
    }

    fn encode_stop(&self) -> Vec<u8> {
        random_bytes(7)
    }

    fn parse_height_notification(&self, data: &[u8]) -> Option<f32> {
        Some(random_height_cm(data))
    }
}
