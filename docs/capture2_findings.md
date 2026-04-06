# Capture Session 2 - Test Results

## Test 1: Byte[7] Pattern Analysis 

**Question: Is byte[7] a checksum, sequence number, or static value?**

### Commands Sent (90cm = 0x0384, sent 5 times):
```
Frame 13540 @ 3491.4s: a6a8010384000086ff  90.0cm, byte[7]=0x86
Frame 13620 @ 3499.7s: a6a8010384000086ff  90.0cm, byte[7]=0x86
Frame 13683 @ 3506.4s: a6a8010384000086ff  90.0cm, byte[7]=0x86
Frame 13732 @ 3511.4s: a6a8010384000086ff  90.0cm, byte[7]=0x86
Frame 13813 @ 3519.9s: a6a8010384000086ff  90.0cm, byte[7]=0x86
```

### **FINDING: byte[7] = 0x86 (constant for all 5 commands)**

**Conclusion:** byte[7] is **NOT a sequence number**. It's deterministic based on the height value.

### Cross-reference with other heights:
```
121cm (0x04ba): byte[7] = 0xbf
 79cm (0x0316): byte[7] = 0x14
 85cm (0x0352): byte[7] = 0x50
 90cm (0x0384): byte[7] = 0x86
130cm (0x0514): byte[7] = 0x10
 65cm (0x028a): byte[7] = 0x89
```

### Checksum Analysis:
Let me test XOR checksum hypothesis:
- 90cm: a6 ^ a8 ^ 01 ^ 03 ^ 84 ^ 00 ^ 00 = 0x88 (not 0x86) — XOR of all 7 bytes doesn't match
- 79cm: a6 ^ a8 ^ 01 ^ 03 ^ 16 ^ 00 ^ 00 = 0x1a (not 0x14) — XOR of all 7 bytes doesn't match

Testing XOR of bytes[2..=6] only (subcommand + height + padding):
- 90cm: 01 ^ 03 ^ 84 ^ 00 ^ 00 = 0x86 
- 79cm: 01 ^ 03 ^ 16 ^ 00 ^ 00 = 0x14 
- 85cm: 01 ^ 03 ^ 52 ^ 00 ^ 00 = 0x50 
- 121cm: 01 ^ 04 ^ ba ^ 00 ^ 00 = 0xbf 

**CONFIRMED: byte[7] = XOR of bytes[2..=6]**

Note: An earlier version of this document incorrectly concluded `sum(bytes[0:7]) & 0xff` based on a calculation error for the 90cm case (where both formulas happen to produce a near-matching value due to coincidence). Cross-checking with 79cm disproves the sum hypothesis: `(a6+a8+01+03+16+00+00) & 0xff = 0x68 ≠ 0x14`.

---

## Test 2: Height Range Limits 

**Question: What are the physical min/max heights?**

### Test Commands:
```
130cm command: a6a8010514000010ff (above observed range)
 65cm command: a6a801028a000089ff (below observed range)
```

### Actual Heights Reached:
- **Maximum: 130.0cm** (desk accepted and reached this height)
- **Minimum: 65.0cm** (desk accepted and reached this height)

### Invalid Height Tests:
- **140cm command**: Desk capped at 130.0cm (hard limit)
- **5cm command**: Desk capped at 65.0cm (hard limit)

**CONFIRMED: Valid height range is 65.0cm - 130.0cm (650mm - 1300mm)**

The desk implements **hardware safety limits** and clamps commanded heights to this range.

---

## Summary of Findings

| Question | Answer | Confidence |
|----------|--------|------------|
| What is byte[7]? | XOR checksum: `byte[2] ^ byte[3] ^ byte[4] ^ byte[5] ^ byte[6]` | **100%** |
| Is it a sequence number? | No, deterministic checksum | **100%** |
| Valid height range? | 65.0cm - 130.0cm (650-1300mm) | **100%** |
| How does desk handle invalid heights? | Clamps to min/max limits | **100%** |

### Updated Protocol Knowledge:

**Absolute Height Command (9 bytes):**
```
Format: a6 a8 01 [HH HH] 00 00 [CS] ff

Where:
  [HH HH] = Height in millimeters, big-endian (0x028a to 0x0514)
  [CS]    = Checksum = byte[2] ^ byte[3] ^ byte[4] ^ byte[5] ^ byte[6]
  
Observed range on this desk: 650-1300mm (65.0-130.0cm)
Heights outside this range are clamped by the desk hardware.
Note: the physical limits may differ on other desk models.
```

**Example:**
```rust
fn create_height_command(height_mm: u16) -> [u8; 9] {
    let height_clamped = height_mm.clamp(650, 1300);
    let mut cmd = [0xa6, 0xa8, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff];
    cmd[3] = (height_clamped >> 8) as u8;
    cmd[4] = (height_clamped & 0xff) as u8;
    
    // Calculate checksum: XOR of bytes[2..=6]
    cmd[7] = cmd[2] ^ cmd[3] ^ cmd[4] ^ cmd[5] ^ cmd[6];
    
    cmd
}
```

