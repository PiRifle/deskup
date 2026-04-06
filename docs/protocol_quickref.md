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

[HH HH] = height in mm, big-endian (650-1300)
[CS]    = checksum = sum(bytes 0-6) & 0xff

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
Min height: 65.0cm (650mm)
Max height: 130.0cm (1300mm)
Invalid heights are clamped by desk hardware
```

## Implementation
```rust
fn create_height_cmd(height_cm: f32) -> [u8; 9] {
    let height_mm = (height_cm * 10.0) as u16;
    let height_mm = height_mm.clamp(650, 1300);
    
    let mut cmd = [0xa6, 0xa8, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff];
    cmd[3] = (height_mm >> 8) as u8;
    cmd[4] = (height_mm & 0xff) as u8;
    
    let sum: u16 = cmd[0..7].iter().map(|&b| b as u16).sum();
    cmd[7] = (sum & 0xff) as u8;
    
    cmd
}

fn parse_height(notification: &[u8; 4]) -> f32 {
    let s = std::str::from_utf8(notification).unwrap();
    let mm = s.parse::<u16>().unwrap();
    mm as f32 / 10.0
}
```
