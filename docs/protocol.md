# AOKE Desk BLE Protocol

> **Status:** Work in progress — fields marked `TODO` need to be verified
> against HCI captures.

This document describes the Bluetooth Low Energy (BLE) communication protocol
used between the AOKE desk's companion app and the desk controller.

---

## 1. Device Information

| Field            | Value                            |
|-----------------|----------------------------------|
| Device name      | TODO (e.g. `AOKE_DESK`)          |
| BLE MAC address  | TODO                             |
| Firmware version | TODO                             |

---

## 2. GATT Profile

### Services

| UUID                                   | Description         |
|----------------------------------------|---------------------|
| `TODO: e.g. 0000ff00-0000-1000-8000-…` | Desk control service |

### Characteristics

| UUID                                    | Properties      | Handle | Description              |
|-----------------------------------------|-----------------|--------|--------------------------|
| `TODO: e.g. 0000ff01-0000-1000-8000-…`  | Write No Resp   | TODO   | Command write            |
| `TODO: e.g. 0000ff02-0000-1000-8000-…`  | Notify          | TODO   | Height / status updates  |

---

## 3. Frame Format

All command frames sent to the desk follow this structure:

```
┌──────────┬──────────┬──────────────────────┬──────────┐
│ Start    │ Command  │ Payload              │ Checksum │
│ 1 byte   │ 1 byte   │ variable             │ 1 byte   │
└──────────┴──────────┴──────────────────────┴──────────┘
```

| Field    | Size     | Value         | Notes                              |
|----------|----------|---------------|------------------------------------|
| Start    | 1 byte   | `0x??` TODO   | Magic byte that opens every frame  |
| Command  | 1 byte   | see §4        | Identifies the command             |
| Payload  | variable | command-specific | See §4 for per-command layout   |
| Checksum | 1 byte   | `TODO`        | Algorithm TBD (XOR? CRC8?)         |

---

## 4. Commands

### 4.1 Set Height

Moves the desk to the specified absolute height.

| Field    | Offset | Size   | Value                      |
|----------|--------|--------|----------------------------|
| Start    | 0      | 1      | `0x??` TODO                |
| Command  | 1      | 1      | `0x??` TODO                |
| Height   | 2      | 2      | Big-endian uint16, unit = 0.1 cm (TODO: verify) |
| Checksum | 4      | 1      | TODO                       |

**Example** (72.0 cm = 720 = `0x02D0`):
```
F1 01 02 D0 ??
```

---

### 4.2 Recall Preset

Moves the desk to a saved preset position.

| Field    | Offset | Size   | Value           |
|----------|--------|--------|-----------------|
| Start    | 0      | 1      | `0x??` TODO     |
| Command  | 1      | 1      | `0x??` TODO     |
| Preset   | 2      | 1      | 0–3 (0-indexed) |
| Checksum | 3      | 1      | TODO            |

---

### 4.3 Stop

Stops desk movement immediately.

| Field    | Offset | Size   | Value       |
|----------|--------|--------|-------------|
| Start    | 0      | 1      | `0x??` TODO |
| Command  | 1      | 1      | `0x??` TODO |
| Checksum | 2      | 1      | TODO        |

---

### 4.4 Query Height

Requests the current height from the desk (if supported).

| Field    | Offset | Size   | Value       |
|----------|--------|--------|-------------|
| Start    | 0      | 1      | `0x??` TODO |
| Command  | 1      | 1      | `0x??` TODO |
| Checksum | 2      | 1      | TODO        |

---

## 5. Notification Format

Height update notifications sent by the desk:

```
┌──────────┬──────────┬──────────────────────┬──────────┐
│ Start    │ Type     │ Height (2 bytes)      │ Checksum │
└──────────┴──────────┴──────────────────────┴──────────┘
```

| Field    | Offset | Size   | Notes                             |
|----------|--------|--------|-----------------------------------|
| Start    | 0      | 1      | `0x??` TODO                       |
| Type     | 1      | 1      | `0x??` TODO (height update type)  |
| Height   | 2      | 2      | Big-endian uint16, unit = 0.1 cm  |
| Checksum | 4      | 1      | TODO                              |

---

## 6. Checksum Algorithm

> **TODO:** Determine whether the checksum is:
> - XOR of all preceding bytes
> - CRC-8 (Dallas/Maxim polynomial)
> - Simple sum, truncated to 8 bits
> - Something else

To investigate: compare manually computed checksums against captured frames
using `notebooks/01_capture_analysis.ipynb`.

---

## 7. Open Questions

- [ ] What is the start byte?
- [ ] Does the desk send periodic height updates or only in response to queries?
- [ ] Are there additional commands (e.g. sit/stand reminder, lock mode)?
- [ ] What happens if an out-of-range height is requested?
- [ ] Is the MAC address static or randomly generated?

---

## 8. Capture Sessions

| Session file                    | Date       | Notes                    |
|---------------------------------|------------|--------------------------|
| `captures/session_01.log`       | TODO       | Initial exploration      |

---

*Last updated: TODO*
