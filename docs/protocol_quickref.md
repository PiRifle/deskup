# AOKE Desk Protocol - Quick Reference

## Connection
```
Device: BLT_F0B22D (a4:c1:38:f0:b2:2d)
Service: 0000ff01-0000-1000-8000-00805f9b34fb
Write:   0000ff13-0000-1000-8000-00805f9b34fb (handle 0x0018, no response)
Notify:  0000ff02-0000-1000-8000-00805f9b34fb (handle 0x0015)
```

## Commands

### Movement (7 bytes)
```
Stop: a5 00 00 ff ff 00 ff
Up:   a5 00 40 bf ff 00 ff
Down: a5 00 20 df ff 00 ff
```

### Set Height (9 bytes)
```
Format: a6 a8 01 [HH HH] 00 00 [CS] ff

[HH HH] = height in mm, big-endian (desk auto-clamps to its physical limits)
[CS]    = checksum = byte[2] ^ byte[3] ^ byte[4] ^ byte[5] ^ byte[6]

Examples:
  65cm:  a6 a8 01 02 8a 00 00 89 ff
  79cm:  a6 a8 01 03 16 00 00 14 ff
  90cm:  a6 a8 01 03 84 00 00 86 ff
  121cm: a6 a8 01 04 ba 00 00 bf ff
  130cm: a6 a8 01 05 14 00 00 10 ff
```

## Notifications
```
Format: 4 ASCII bytes
Example: "0900" = 90.0cm
Rate: ~10 Hz during movement
```

## Constraints
```
Heights outside the desk's physical limits are clamped by the hardware.
Observed range on this desk: 65.0cm–130.0cm (may vary by model).
```

## Implementation
```rust
// XorChecksum trait — computes the frame checksum via XOR over a byte slice.
pub trait XorChecksum {
    fn checksum(payload: &[u8]) -> u8 {
        payload.iter().fold(0u8, |acc, &b| acc ^ b)
    }
}

// SetHeightFrame builder — constructs the 9-byte set-height command.
pub struct SetHeightFrame { height_cm: f32 }

impl SetHeightFrame {
    pub fn new(height_cm: f32) -> Self { Self { height_cm } }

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

fn parse_height(notification: &[u8; 4]) -> f32 {
    let s = std::str::from_utf8(notification).unwrap();
    let mm = s.parse::<u16>().unwrap();
    mm as f32 / 10.0
}
```
