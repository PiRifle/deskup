# Wireshark Capture Guide

This directory contains notes for analysing Bluetooth HCI captures in Wireshark.

## Opening an HCI snoop log

```bash
wireshark captures/<session>.log
```

## Essential display filters

| Purpose                          | Filter expression                         |
|----------------------------------|-------------------------------------------|
| All BLE ATT traffic              | `att`                                     |
| Write commands only              | `att.opcode == 0x52 or att.opcode == 0x12` |
| Handle Value Notifications       | `att.opcode == 0x1b`                      |
| Traffic to/from the desk         | `bluetooth.dst == AA:BB:CC:DD:EE:FF`      |
| Exclude scan/advertisement noise | `btle.advertising_header == 0`            |

Replace `AA:BB:CC:DD:EE:FF` with the desk's actual MAC address.

## Recommended Wireshark workflow

1. Open the `.log` file.
2. Apply the `att` filter to hide non-ATT packets.
3. In **Bluetooth > Devices**, locate the desk by name (e.g. "AOKE").
4. Right-click the desk → **Prepare a Filter** → use as display filter.
5. Sort by **Time** to see the chronological command sequence.
6. For each distinct action you performed with the companion app, identify
   the corresponding Write packet(s).
7. Note the handle and value for each packet in `docs/protocol/aoke/README.md`.

## Exporting ATT packets as CSV

1. Apply your filter (e.g. `att && bluetooth.dst == AA:BB:CC:DD:EE:FF`).
2. **File → Export Packet Dissections → As CSV…**
3. Select **Packet details**: *All expanded*, then save to
   `captures/<session>_att.csv`.
4. Use the CSV to map command payloads and record findings in `docs/protocol/aoke/README.md`.

## Key GATT attributes to look for

| Handle | Expected characteristic     | Notes                  |
|--------|-----------------------------|------------------------|
| Varies by device/firmware | Write (commands → desk) | ATT Write Command (`0x52`) to the protocol write characteristic UUID |
| Varies by device/firmware | Notify (desk → host)    | ATT Handle Value Notification (`0x1b`) from the protocol notify characteristic UUID |

Handle numbers are runtime-assigned and may differ by firmware/session. Keep UUIDs
in the protocol plugin (`src/plugins/aoke/protocol.rs`) and scanner handshake
matching in `src/plugins/aoke/scanner.rs`.
