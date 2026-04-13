/// Stop desk movement immediately.
///
/// Bytes: `a5 00 00 ff ff 00 ff`
pub struct StopFrame;

impl StopFrame {
    pub fn build(self) -> [u8; 7] {
        [0xa5, 0x00, 0x00, 0xff, 0xff, 0x00, 0xff]
    }
}
