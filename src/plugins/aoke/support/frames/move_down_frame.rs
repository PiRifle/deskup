/// Move desk downward continuously. Use [`crate::plugins::aoke::support::frames::StopFrame`] to halt.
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
