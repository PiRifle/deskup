/// Move desk upward continuously. Use [`crate::plugins::aoke::support::frames::StopFrame`] to halt.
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
