//! AOKE protocol implementation.

use crate::core::contracts::DeskProtocol;
use crate::plugins::aoke::scanners::aoke_bluetooth_scanner::{
    AOKE_SCANNER_ID, NOTIFY_CHAR_UUID, WRITE_CHAR_UUID,
};
use crate::plugins::aoke::support::frames::{parse_height_notification, SetHeightFrame, StopFrame};

pub const AOKE_PROTOCOL_ID: &str = "aoke-protocol-v1";
pub const AOKE_PROTOCOL_DISPLAY_NAME: &str = "AOKE Protocol V1";

pub struct AokeProtocol;

impl DeskProtocol for AokeProtocol {
    fn display_name(&self) -> &'static str {
        AOKE_PROTOCOL_DISPLAY_NAME
    }

    fn scanner_id(&self) -> &'static str {
        AOKE_SCANNER_ID
    }

    fn encode_set_height(&self, cm: f32) -> Vec<u8> {
        SetHeightFrame::new(cm).build().to_vec()
    }

    fn encode_stop(&self) -> Vec<u8> {
        StopFrame.build().to_vec()
    }

    fn parse_height_notification(&self, data: &[u8]) -> Option<f32> {
        parse_height_notification(data)
    }

    fn write_characteristic_uuid(&self) -> Option<&'static str> {
        Some(WRITE_CHAR_UUID)
    }

    fn notify_characteristic_uuid(&self) -> Option<&'static str> {
        Some(NOTIFY_CHAR_UUID)
    }
}
