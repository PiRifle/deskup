//! BLE frame structures for the desk protocol.
//!
//! # TODO — fill in after reverse engineering
//!
//! All constants marked `0x??` are placeholders. Replace them with the
//! real values you discover from Wireshark / HCI captures.

use std::fmt;

// ---------------------------------------------------------------------------
// Protocol constants (placeholders — update from captures)
// ---------------------------------------------------------------------------

/// First byte of every command frame sent to the desk.
pub const FRAME_START: u8 = 0xF1; // TODO: confirm from captures

/// Maximum frame length observed in captures.
#[allow(dead_code)]
pub const MAX_FRAME_LEN: usize = 20; // BLE ATT MTU default

// ---------------------------------------------------------------------------
// Command identifiers
// ---------------------------------------------------------------------------

/// Command byte values sent to the desk.
///
/// Add variants as you discover new commands during reverse engineering.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum CommandId {
    /// Move desk to an absolute height.
    SetHeight = 0x01, // TODO: verify

    /// Recall a saved preset.
    RecallPreset = 0x02, // TODO: verify

    /// Stop desk movement.
    Stop = 0x03, // TODO: verify

    /// Query current height (if supported by the firmware).
    QueryHeight = 0x04, // TODO: verify
}

impl CommandId {
    /// Parse a raw byte into a `CommandId`, if known.
    #[allow(dead_code)]
    pub fn from_byte(b: u8) -> Option<Self> {
        match b {
            0x01 => Some(Self::SetHeight),
            0x02 => Some(Self::RecallPreset),
            0x03 => Some(Self::Stop),
            0x04 => Some(Self::QueryHeight),
            _ => None,
        }
    }
}

// ---------------------------------------------------------------------------
// Frame
// ---------------------------------------------------------------------------

/// A single BLE frame exchanged with the desk.
///
/// The encoding is:
/// ```text
/// [FRAME_START] [command] [payload…] [checksum]
/// ```
///
/// where `checksum` is the XOR of all preceding bytes.  
/// **Adjust the checksum algorithm to match real captures.**
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    pub command: CommandId,
    pub payload: Vec<u8>,
}

impl Frame {
    /// Create a new frame.
    pub fn new(command: CommandId, payload: Vec<u8>) -> Self {
        Self { command, payload }
    }

    /// Encode the frame into bytes ready for BLE write.
    pub fn encode(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(3 + self.payload.len());
        bytes.push(FRAME_START);
        bytes.push(self.command as u8);
        bytes.extend_from_slice(&self.payload);
        let checksum = bytes.iter().fold(0u8, |acc, &b| acc ^ b);
        bytes.push(checksum);
        bytes
    }

    /// Decode a frame from raw bytes received from the desk.
    #[allow(dead_code)]
    pub fn decode(raw: &[u8]) -> Result<Self, ParseError> {
        if raw.len() < 3 {
            return Err(ParseError::TooShort);
        }
        if raw[0] != FRAME_START {
            return Err(ParseError::BadStart(raw[0]));
        }

        // Validate checksum (XOR of all bytes except the last).
        let expected_checksum = raw[..raw.len() - 1].iter().fold(0u8, |acc, &b| acc ^ b);
        let actual_checksum = *raw.last().unwrap();
        if expected_checksum != actual_checksum {
            return Err(ParseError::BadChecksum {
                expected: expected_checksum,
                actual: actual_checksum,
            });
        }

        let command =
            CommandId::from_byte(raw[1]).ok_or(ParseError::UnknownCommand(raw[1]))?;
        let payload = raw[2..raw.len() - 1].to_vec();

        Ok(Frame { command, payload })
    }
}

// ---------------------------------------------------------------------------
// Convenience frame constructors
// ---------------------------------------------------------------------------

/// Build a "set height" frame.
///
/// Height is encoded as a big-endian `u16` in units of 0.1 cm
/// (e.g. 72 cm → 720 → `[0x02, 0xD0]`).
/// **Verify the encoding with captures and adjust as needed.**
pub fn set_height_frame(cm: f32) -> Frame {
    let raw = (cm * 10.0) as u16;
    Frame::new(CommandId::SetHeight, raw.to_be_bytes().to_vec())
}

/// Build a "recall preset" frame for slot `n` (1-indexed, valid range 1–4).
///
/// # Panics (debug)
///
/// Panics in debug builds if `n` is 0 or greater than 4.
/// The CLI command handler (`command/preset.rs`) enforces the valid range before
/// calling this function.
pub fn recall_preset_frame(n: u8) -> Frame {
    debug_assert!((1..=4).contains(&n), "preset n must be 1–4, got {}", n);
    Frame::new(CommandId::RecallPreset, vec![n - 1]) // convert to 0-indexed
}

/// Build a "stop" frame.
pub fn stop_frame() -> Frame {
    Frame::new(CommandId::Stop, vec![])
}

/// Build a "query height" frame.
pub fn query_height_frame() -> Frame {
    Frame::new(CommandId::QueryHeight, vec![])
}

// ---------------------------------------------------------------------------
// Error type
// ---------------------------------------------------------------------------

/// Errors that can occur when parsing a raw BLE frame.
#[allow(dead_code)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    TooShort,
    BadStart(u8),
    BadChecksum { expected: u8, actual: u8 },
    UnknownCommand(u8),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::TooShort => write!(f, "Frame too short"),
            ParseError::BadStart(b) => write!(f, "Bad start byte: 0x{:02X}", b),
            ParseError::BadChecksum { expected, actual } => {
                write!(f, "Checksum mismatch: expected 0x{:02X}, got 0x{:02X}", expected, actual)
            }
            ParseError::UnknownCommand(b) => write!(f, "Unknown command byte: 0x{:02X}", b),
        }
    }
}

impl std::error::Error for ParseError {}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encode_decode_roundtrip() {
        let frame = Frame::new(CommandId::Stop, vec![]);
        let encoded = frame.encode();
        let decoded = Frame::decode(&encoded).expect("decode failed");
        assert_eq!(frame, decoded);
    }

    #[test]
    fn set_height_frame_encodes_correctly() {
        // 72.0 cm → 720 → big-endian [0x02, 0xD0]
        let frame = set_height_frame(72.0);
        assert_eq!(frame.command, CommandId::SetHeight);
        assert_eq!(frame.payload, vec![0x02, 0xD0]);
    }

    #[test]
    fn decode_bad_checksum_returns_error() {
        let mut raw = Frame::new(CommandId::Stop, vec![]).encode();
        *raw.last_mut().unwrap() ^= 0xFF; // corrupt checksum
        assert!(matches!(Frame::decode(&raw), Err(ParseError::BadChecksum { .. })));
    }

    #[test]
    fn decode_too_short_returns_error() {
        assert_eq!(Frame::decode(&[0xF1, 0x03]), Err(ParseError::TooShort));
    }

    #[test]
    fn decode_unknown_command_returns_error() {
        // Build a valid-looking frame with an unknown command byte.
        // Checksum = XOR of all bytes except the last = FRAME_START ^ 0xFF.
        let checksum = FRAME_START ^ 0xFF;
        let raw = vec![FRAME_START, 0xFF, checksum];
        assert!(matches!(Frame::decode(&raw), Err(ParseError::UnknownCommand(0xFF))));
    }
}
