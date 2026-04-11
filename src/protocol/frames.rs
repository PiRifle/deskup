//! BLE frame encoding and decoding for the AOKE desk protocol.
//!
//! See `docs/protocol.md` for the complete protocol specification.
//!
//! ## Frame types
//!
//! | Command        | Length | Start byte |
//! |---------------|--------|-----------|
//! | Movement       | 7      | `0xa5`    |
//! | Absolute height| 9      | `0xa6`    |
//!
//! ## Checksum (height command only)
//!
//! `checksum = byte[2] ^ byte[3] ^ byte[4] ^ byte[5] ^ byte[6]`

/// Trait for BLE frames that carry an XOR checksum.
///
/// Implementors call [`Self::checksum`] inside their `build` method to fill
/// in the checksum byte before returning the wire-format byte slice.
pub trait XorChecksum {
    /// XOR all bytes in `payload` together to produce the frame checksum.
    fn checksum(payload: &[u8]) -> u8 {
        payload.iter().fold(0u8, |acc, &b| acc ^ b)
    }
}

/// Stop desk movement immediately.
///
/// Bytes: `a5 00 00 ff ff 00 ff`
pub struct StopFrame;

impl StopFrame {
    pub fn build(self) -> [u8; 7] {
        [0xa5, 0x00, 0x00, 0xff, 0xff, 0x00, 0xff]
    }
}

/// Move desk upward continuously. Use [`StopFrame`] to halt.
///
/// Bytes: `a5 00 40 bf ff 00 ff`
#[allow(dead_code)]
pub struct MoveUpFrame;

impl MoveUpFrame {
    #[allow(dead_code)]
    pub fn build(self) -> [u8; 7] {
        [0xa5, 0x00, 0x40, 0xbf, 0xff, 0x00, 0xff]
    }
}

/// Move desk downward continuously. Use [`StopFrame`] to halt.
///
/// Bytes: `a5 00 20 df ff 00 ff`
#[allow(dead_code)]
pub struct MoveDownFrame;

impl MoveDownFrame {
    #[allow(dead_code)]
    pub fn build(self) -> [u8; 7] {
        [0xa5, 0x00, 0x20, 0xdf, 0xff, 0x00, 0xff]
    }
}

/// Builder for a set-absolute-height BLE frame.
///
/// Format: `a6 a8 01 [HH HH] 00 00 [CS] ff`
/// where `[HH HH]` is the height in mm as big-endian `u16`, and
/// `[CS]` is computed via [`XorChecksum::checksum`] over `bytes[2..=6]`.
///
/// The desk enforces its own physical limits and auto-clamps values outside
/// that range. The exact limits may vary by desk model.
pub struct SetHeightFrame {
    height_cm: f32,
}

impl SetHeightFrame {
    /// Create a new frame builder for the given height in centimetres.
    pub fn new(height_cm: f32) -> Self {
        Self { height_cm }
    }

    /// Build the 9-byte command frame.
    pub fn build(self) -> [u8; 9] {
        let height_mm = (self.height_cm * 10.0).round() as u16;
        let mut cmd = [0xa6, 0xa8, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff];
        cmd[3] = (height_mm >> 8) as u8;
        cmd[4] = (height_mm & 0xff) as u8;
        cmd[7] = Self::checksum(&cmd[2..=6]);
        cmd
    }
}

impl XorChecksum for SetHeightFrame {}

/// Parse a height notification sent by the desk.
///
/// The desk sends 4 ASCII-encoded bytes representing the height in millimetres
/// (e.g. `b"0900"` → 90.0 cm). Returns `None` if the data cannot be parsed.
pub fn parse_height_notification(data: &[u8]) -> Option<f32> {
    if data.len() != 4 {
        return None;
    }
    let s = std::str::from_utf8(data).ok()?;
    let height_mm: u16 = s.parse().ok()?;
    Some(height_mm as f32 / 10.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stop_frame_bytes() {
        assert_eq!(
            StopFrame.build(),
            [0xa5, 0x00, 0x00, 0xff, 0xff, 0x00, 0xff]
        );
    }

    #[test]
    fn move_up_frame_bytes() {
        assert_eq!(
            MoveUpFrame.build(),
            [0xa5, 0x00, 0x40, 0xbf, 0xff, 0x00, 0xff]
        );
    }

    #[test]
    fn move_down_frame_bytes() {
        assert_eq!(
            MoveDownFrame.build(),
            [0xa5, 0x00, 0x20, 0xdf, 0xff, 0x00, 0xff]
        );
    }

    #[test]
    fn set_height_79cm() {
        // a6 a8 01 03 16 00 00 14 ff  (captured packet)
        assert_eq!(
            SetHeightFrame::new(79.0).build(),
            [0xa6, 0xa8, 0x01, 0x03, 0x16, 0x00, 0x00, 0x14, 0xff]
        );
    }

    #[test]
    fn set_height_85cm() {
        // a6 a8 01 03 52 00 00 50 ff  (captured packet)
        assert_eq!(
            SetHeightFrame::new(85.0).build(),
            [0xa6, 0xa8, 0x01, 0x03, 0x52, 0x00, 0x00, 0x50, 0xff]
        );
    }

    #[test]
    fn set_height_90cm() {
        // a6 a8 01 03 84 00 00 86 ff  (captured packet)
        assert_eq!(
            SetHeightFrame::new(90.0).build(),
            [0xa6, 0xa8, 0x01, 0x03, 0x84, 0x00, 0x00, 0x86, 0xff]
        );
    }

    #[test]
    fn set_height_121cm() {
        // a6 a8 01 04 ba 00 00 bf ff  (captured packet)
        assert_eq!(
            SetHeightFrame::new(121.0).build(),
            [0xa6, 0xa8, 0x01, 0x04, 0xba, 0x00, 0x00, 0xbf, 0xff]
        );
    }

    #[test]
    fn set_height_65cm() {
        // a6 a8 01 02 8a 00 00 89 ff  (captured packet)
        assert_eq!(
            SetHeightFrame::new(65.0).build(),
            [0xa6, 0xa8, 0x01, 0x02, 0x8a, 0x00, 0x00, 0x89, 0xff]
        );
    }

    #[test]
    fn set_height_130cm() {
        // a6 a8 01 05 14 00 00 10 ff  (captured packet)
        assert_eq!(
            SetHeightFrame::new(130.0).build(),
            [0xa6, 0xa8, 0x01, 0x05, 0x14, 0x00, 0x00, 0x10, 0xff]
        );
    }

    #[test]
    fn xor_checksum_trait() {
        // bytes[2..=6] for the 90cm packet: 01 03 84 00 00 -> XOR -> 86
        assert_eq!(
            SetHeightFrame::checksum(&[0x01, 0x03, 0x84, 0x00, 0x00]),
            0x86
        );
    }

    #[test]
    fn parse_height_notification_valid() {
        assert_eq!(parse_height_notification(b"0900"), Some(90.0));
        assert_eq!(parse_height_notification(b"1210"), Some(121.0));
        assert_eq!(parse_height_notification(b"0780"), Some(78.0));
        assert_eq!(parse_height_notification(b"1300"), Some(130.0));
        assert_eq!(parse_height_notification(b"0650"), Some(65.0));
    }

    #[test]
    fn parse_height_notification_invalid() {
        assert_eq!(parse_height_notification(b""), None);
        assert_eq!(parse_height_notification(b"abcd"), None);
        assert_eq!(parse_height_notification(b"12345"), None);
        assert_eq!(parse_height_notification(b"   4"), None);
    }
}
