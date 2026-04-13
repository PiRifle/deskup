//! Debug protocol plugin for end-to-end validation of plugin flow.

use crate::core::contracts::DeskProtocol;
use crate::plugins::debug::scanners::debug_scanner::DEBUG_SCANNER_ID;

pub const DEBUG_PROTOCOL_ID: &str = "debug-protocol-v1";
pub const DEBUG_PROTOCOL_DISPLAY_NAME: &str = "Debug Protocol V1";

const CMD_SET_HEIGHT: u8 = 0xd0;
const CMD_STOP: u8 = 0xd1;
const EVT_HEIGHT: u8 = 0xe0;

pub struct DebugProtocol;

fn checksum(bytes: &[u8]) -> u8 {
    bytes.iter().fold(0u8, |acc, &b| acc ^ b)
}

fn height_to_mm(cm: f32) -> u16 {
    ((cm * 10.0).round()).clamp(0.0, u16::MAX as f32) as u16
}

pub(crate) fn encode_height_notification(cm: f32) -> [u8; 4] {
    let mm = height_to_mm(cm);
    let hi = (mm >> 8) as u8;
    let lo = (mm & 0xff) as u8;
    let cs = checksum(&[EVT_HEIGHT, hi, lo]);
    [EVT_HEIGHT, hi, lo, cs]
}

impl DeskProtocol for DebugProtocol {
    fn display_name(&self) -> &'static str {
        DEBUG_PROTOCOL_DISPLAY_NAME
    }

    fn scanner_id(&self) -> &'static str {
        DEBUG_SCANNER_ID
    }

    fn encode_set_height(&self, cm: f32) -> Vec<u8> {
        let mm = height_to_mm(cm);
        let hi = (mm >> 8) as u8;
        let lo = (mm & 0xff) as u8;
        vec![CMD_SET_HEIGHT, hi, lo, checksum(&[CMD_SET_HEIGHT, hi, lo])]
    }

    fn encode_stop(&self) -> Vec<u8> {
        vec![CMD_STOP, 0x00, 0x00, checksum(&[CMD_STOP, 0x00, 0x00])]
    }

    fn parse_height_notification(&self, data: &[u8]) -> Option<f32> {
        if data.len() != 4 || data[0] != EVT_HEIGHT {
            return None;
        }
        if data[3] != checksum(&data[..3]) {
            return None;
        }
        let mm = (u16::from(data[1]) << 8) | u16::from(data[2]);
        Some(mm as f32 / 10.0)
    }
}
