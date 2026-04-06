# Next Capture Session Plan

Based on analysis of capture session 2026-04-06, here are recommended tests to answer remaining questions.

---

##  High Priority Captures

### 1. Test Byte[7] Pattern - Decode Checksum/Sequence

**Goal:** Determine if byte[7] is a checksum, sequence number, or other parameter

**Test procedure:**
1. Start HCI logging
2. Send the SAME height command multiple times in a row (e.g., 90cm, 5 times)
3. Stop logging

**Expected outcome:**
- If byte[7] is a **sequence number**: Values will increment (or vary predictably)
- If byte[7] is a **checksum**: Values will be identical for same height
- If byte[7] is **random/timestamp**: Values will vary unpredictably

**Commands to use:**
```
Set 90cm:  a6 a8 01 03 84 00 00 [??] ff
Set 90cm:  a6 a8 01 03 84 00 00 [??] ff
Set 90cm:  a6 a8 01 03 84 00 00 [??] ff
Set 90cm:  a6 a8 01 03 84 00 00 [??] ff
Set 90cm:  a6 a8 01 03 84 00 00 [??] ff
```

Watch if byte[7] changes between identical commands.

---

### 2. Test Height Range Limits

**Goal:** Find minimum and maximum height the desk supports

**Test procedure:**
1. Start HCI logging
2. Using app nibble controls:
   - Hold DOWN until desk won't go lower (find minimum)
   - Hold UP until desk won't go higher (find maximum)
3. Stop logging

**Expected outcome:**
- Minimum height value in notifications (e.g., "0650" = 65.0cm)
- Maximum height value in notifications (e.g., "1300" = 130.0cm)
- Possibly error/boundary behavior if you try to command outside range

**Safety note:** Most standing desks have:
- Minimum: 60-70cm
- Maximum: 120-130cm

---

### 3. Preset Programming Test (Optional)

**Goal:** See if preset programming generates BLE commands

**Test procedure:**
1. Start HCI logging
2. Using physical desk controls:
   - Move to a height (e.g., 95cm)
   - Hold the memory button until it beeps/confirms
3. Stop logging
4. Analyze for any write commands

**Expected outcome:**
- Likely NO write commands (programming happens on desk side)
- But worth confirming - might reveal hidden commands

**Important:** Check your desk manual for how to program presets. Some desks require holding M+1 or M+2 for several seconds.

---

##  Medium Priority Captures

### 4. Multiple Height Commands in Sequence

**Goal:** See if byte[7] correlates with command order

**Test procedure:**
1. Start HCI logging
2. Set 5 different heights rapidly:
   - 80cm  85cm  90cm  95cm  100cm
3. Stop logging

**Expected outcome:**
- If byte[7] increments: It's a sequence counter
- Pattern analysis of byte[7] values

---

### 5. Extended Session

**Goal:** Observe long-term patterns

**Test procedure:**
1. Start HCI logging
2. Use desk normally for 10-15 minutes
   - Mix of height commands
   - Mix of nibble movements
   - Let desk sit idle for periods
3. Stop logging

**Expected outcome:**
- See if byte[7] wraps around (e.g., 0x00-0xff cycle)
- Observe any periodic commands or keep-alive messages
- Check for idle/timeout behavior

---

##  Analysis After New Captures

Once you have new captures, I can help analyze:

1. **Byte[7] correlation analysis**
   - Check against: height value, timestamp, sequence, checksum algorithms
   
2. **Height range validation**
   - Confirm min/max values
   - Check for soft vs hard limits
   
3. **Command timing patterns**
   - Min time between commands
   - Rate limiting behavior
   
4. **Error handling**
   - What happens with invalid heights
   - Timeout behavior

---

##  Quick Test Script

For quick testing without full capture, you can use this Python script:

```python
import asyncio
from bleak import BleakClient

MAC = "a4:c1:38:f0:b2:2d"
WRITE_CHAR = "0000ff13-0000-1000-8000-00805f9b34fb"
NOTIFY_CHAR = "0000ff02-0000-1000-8000-00805f9b34fb"

def notification_handler(sender, data):
    height = int(data.decode('ascii')) / 10
    print(f"Height: {height:.1f} cm")

async def test_byte7():
    async with BleakClient(MAC) as client:
        await client.start_notify(NOTIFY_CHAR, notification_handler)
        
        # Test same height 5 times
        for i in range(5):
            cmd = bytes([0xa6, 0xa8, 0x01, 0x03, 0x84, 0x00, 0x00, 0xff, 0xff])
            print(f"\nSending command {i+1}: {cmd.hex(' ')}")
            await client.write_gatt_char(WRITE_CHAR, cmd, response=False)
            await asyncio.sleep(15)
        
        await asyncio.sleep(2)

asyncio.run(test_byte7())
```

---

##  Recommendations

**YES - Worth capturing:**
1.  Byte[7] pattern test (5 identical commands)
2.  Height range limits (nibble to min/max)

**MAYBE - If time permits:**
3.  Preset programming (unlikely to reveal new commands)
4.  Extended session (good for patterns but time-consuming)

**NO - Not necessary:**
5.  Configuration commands (confirmed not in app)
6.  Calibration (not exposed in app)

---

**Next steps:**
1. Do byte[7] test first (quick, high value)
2. Do height range test (important for validation)
3. Send me the new capture and I'll analyze it!
