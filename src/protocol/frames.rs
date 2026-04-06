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
//!
//! Note: `docs/protocol.md` incorrectly states "sum & 0xff"; the actual
//! algorithm is XOR, verified against all six captured packet examples.

/// Minimum valid height in millimetres (hardware-enforced lower limit).
pub const MIN_HEIGHT_MM: u16 = 650;

/// Maximum valid height in millimetres (hardware-enforced upper limit).
pub const MAX_HEIGHT_MM: u16 = 1300;

// ---------------------------------------------------------------------------
// Movement commands — 7 bytes each
// ---------------------------------------------------------------------------

/// Stop desk movement immediately.
///
/// Bytes: `a5 00 00 ff ff 00 ff`
pub fn stop_cmd() -> [u8; 7] {
    [0xa5, 0x00, 0x00, 0xff, 0xff, 0x00, 0xff]
}

/// Move desk upward continuously. Send [`stop_cmd`] to halt.
///
/// Bytes: `a5 00 40 bf ff 00 ff`
#[allow(dead_code)]
pub fn move_up_cmd() -> [u8; 7] {
    [0xa5, 0x00, 0x40, 0xbf, 0xff, 0x00, 0xff]
}

/// Move desk downward continuously. Send [`stop_cmd`] to halt.
///
/// Bytes: `a5 00 20 df ff 00 ff`
#[allow(dead_code)]
pub fn move_down_cmd() -> [u8; 7] {
    [0xa5, 0x00, 0x20, 0xdf, 0xff, 0x00, 0xff]
}

// ---------------------------------------------------------------------------
// Absolute height command — 9 bytes
// ---------------------------------------------------------------------------

/// Build a set-height command for the given height in centimetres.
///
/// The height is clamped to `[65.0, 130.0]` cm before encoding.
///
/// Format: `a6 a8 01 [HH HH] 00 00 [CS] ff`  
/// where `[HH HH]` is the height in mm as big-endian `u16`, and  
/// `[CS] = byte[2] ^ byte[3] ^ byte[4] ^ byte[5] ^ byte[6]`.
pub fn set_height_cmd(height_cm: f32) -> [u8; 9] {
    let height_mm = (height_cm * 10.0).round() as u16;
    let height_mm = height_mm.clamp(MIN_HEIGHT_MM, MAX_HEIGHT_MM);

    let mut cmd = [0xa6, 0xa8, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff];
    cmd[3] = (height_mm >> 8) as u8;
    cmd[4] = (height_mm & 0xff) as u8;
    cmd[7] = cmd[2] ^ cmd[3] ^ cmd[4] ^ cmd[5] ^ cmd[6];
    cmd
}

// ---------------------------------------------------------------------------
// Preset recall command — 7 bytes
// ---------------------------------------------------------------------------

/// Recall a saved preset (1–4).
///
/// Presets are stored entirely on the desk hardware; see `docs/protocol.md §4.3`.
///
/// # Panics (debug)
///
/// Panics in debug builds if `n` is not in `1..=4`.
///
/// # Note
///
/// The exact byte encoding for each preset number was not captured and
/// needs to be verified against the physical desk.
pub fn recall_preset_cmd(n: u8) -> [u8; 7] {
    debug_assert!((1..=4).contains(&n), "preset n must be 1–4, got {n}");
    [0xa5, 0x00, n, 0xff, 0xff, 0x00, 0xff]
}

// ---------------------------------------------------------------------------
// Height notification parsing
// ---------------------------------------------------------------------------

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

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stop_cmd_bytes() {
        assert_eq!(stop_cmd(), [0xa5, 0x00, 0x00, 0xff, 0xff, 0x00, 0xff]);
    }

    #[test]
    fn move_up_cmd_bytes() {
        assert_eq!(move_up_cmd(), [0xa5, 0x00, 0x40, 0xbf, 0xff, 0x00, 0xff]);
    }

    #[test]
    fn move_down_cmd_bytes() {
        assert_eq!(move_down_cmd(), [0xa5, 0x00, 0x20, 0xdf, 0xff, 0x00, 0xff]);
    }

    #[test]
    fn set_height_79cm() {
        // a6 a8 01 03 16 00 00 14 ff  (captured packet)
        assert_eq!(
            set_height_cmd(79.0),
            [0xa6, 0xa8, 0x01, 0x03, 0x16, 0x00, 0x00, 0x14, 0xff]
        );
    }

    #[test]
    fn set_height_85cm() {
        // a6 a8 01 03 52 00 00 50 ff
        assert_eq!(
            set_height_cmd(85.0),
            [0xa6, 0xa8, 0x01, 0x03, 0x52, 0x00, 0x00, 0x50, 0xff]
        );
    }

    #[test]
    fn set_height_90cm() {
        // a6 a8 01 03 84 00 00 86 ff
        assert_eq!(
            set_height_cmd(90.0),
            [0xa6, 0xa8, 0x01, 0x03, 0x84, 0x00, 0x00, 0x86, 0xff]
        );
    }

    #[test]
    fn set_height_121cm() {
        // a6 a8 01 04 ba 00 00 bf ff
        assert_eq!(
            set_height_cmd(121.0),
            [0xa6, 0xa8, 0x01, 0x04, 0xba, 0x00, 0x00, 0xbf, 0xff]
        );
    }

    #[test]
    fn set_height_65cm() {
        // a6 a8 01 02 8a 00 00 89 ff
        assert_eq!(
            set_height_cmd(65.0),
            [0xa6, 0xa8, 0x01, 0x02, 0x8a, 0x00, 0x00, 0x89, 0xff]
        );
    }

    #[test]
    fn set_height_130cm() {
        // a6 a8 01 05 14 00 00 10 ff
        assert_eq!(
            set_height_cmd(130.0),
            [0xa6, 0xa8, 0x01, 0x05, 0x14, 0x00, 0x00, 0x10, 0xff]
        );
    }

    #[test]
    fn set_height_clamps_below_min() {
        let cmd = set_height_cmd(10.0);
        let mm = ((cmd[3] as u16) << 8) | cmd[4] as u16;
        assert_eq!(mm, MIN_HEIGHT_MM);
    }

    #[test]
    fn set_height_clamps_above_max() {
        let cmd = set_height_cmd(200.0);
        let mm = ((cmd[3] as u16) << 8) | cmd[4] as u16;
        assert_eq!(mm, MAX_HEIGHT_MM);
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

