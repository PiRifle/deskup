# Reverse Engineering Workflow

This document describes the step-by-step process to reverse engineer the AOKE
desk's Bluetooth Low Energy protocol using the tools in this repository.

---

## Overview

```mermaid
graph TD
    A["Android phone<br/>companion app"] -->|Bluetooth HCI<br/>snoop log| B["ADB pull"]
    B -->|captures/*.log| C["Wireshark<br/>packet analyzer"]
    C -->|ATT packet CSV| D["notebooks/<br/>01_capture_analysis.ipynb"]
    D -->|Analysis| E["docs/protocol.md"]
    E -->|Implementation| F["src/protocol/frames.rs"]
```

---

## Step 1 — Environment setup

### Hardware
- Android phone with Developer Options enabled
- USB cable
- Desk with Bluetooth controller (AOKE)

### Software
- [Android SDK Platform Tools](https://developer.android.com/studio/releases/platform-tools) — provides `adb`
- [Wireshark](https://www.wireshark.org/) — packet analyser
- [RustRover](https://www.jetbrains.com/rust/) — Rust IDE
- Python ≥ 3.11 with Jupyter Lab

```bash
# Install Python dependencies
pip install -r notebooks/requirements.txt
```

---

## Step 2 — Enable HCI snoop logging

1. On the Android phone, go to **Settings → Developer Options**.
2. Enable **USB Debugging**.
3. Enable **Enable Bluetooth HCI Snoop Log**.
4. Disable and re-enable Bluetooth to ensure logging starts fresh.

---

## Step 3 — Identify the companion app

1. Install the desk manufacturer's companion app from the Play Store.
2. Pair the desk with the phone via the app.
3. Note the desk's Bluetooth name and MAC address shown in the app.

---

## Step 4 — Capture traffic

```bash
# Start a new capture session (pass a name to track multiple sessions)
./capture/adb/start_capture.sh session_01

# Open the companion app and perform these actions (each at least twice):
#   - Adjust height up and down
#   - Set an exact height target
#   - Recall each saved preset (1–4)
#   - Stop movement mid-way
#   - Read/query the current height (if available in app)

# Stop and pull the log
./capture/adb/stop_capture.sh session_01
```

The log is saved as `captures/session_01.log`.

---

## Step 5 — Analyse in Wireshark

See `capture/wireshark/README.md` for display filters and the export workflow.

Key things to identify:

1. **Service UUID** — shown in the GATT service discovery packets.
2. **Write characteristic UUID and handle** — used to send commands.
3. **Notify characteristic UUID and handle** — used to receive height updates.
4. **Frame start byte** — the first byte of every write payload.
5. **Command byte** — the second byte; should differ per command type.
6. **Payload encoding** — especially the height field.
7. **Checksum algorithm** — verify by computing it manually.

---

## Step 6 — Decode frames in the notebook

Open `notebooks/01_capture_analysis.ipynb` in JupyterLab:

```bash
jupyter lab
```

Follow the cells to:
- Load the exported CSV.
- Filter write and notify packets.
- Extract payload bytes.
- Correlate payload values with known heights.
- Identify the checksum algorithm.

---

## Step 7 — Update the Rust implementation

Once the protocol is understood:

1. Update UUIDs in `src/bluetooth/mod.rs` (`DESK_SERVICE_UUID`, `WRITE_CHAR_UUID`, `NOTIFY_CHAR_UUID`).
2. Update frame constants in `src/protocol/frames.rs` (`FRAME_START`, `CommandId` values).
3. Fix the frame encoding/decoding logic (`encode` / `decode` methods).
4. Implement height notification parsing in `src/command/status.rs`.
5. Document findings in `docs/protocol.md`.

---

## Step 8 — Test with the real desk

```bash
# Scan for the desk
cargo run -- scan

# Query current height
cargo run -- status

# Move to 72 cm
cargo run -- height 72

# Recall preset 1
cargo run -- preset 1

# Stop movement
cargo run -- stop
```

---

## Tips

- **Perform each action several times** during capture so you can distinguish
  constant bytes (protocol structure) from variable bytes (payload values).
- **Use different heights** when testing `set height` to isolate which bytes
  change with the target height.
- **Compare write frames against notify frames** — they often share a similar
  structure which helps decode the height encoding.
- **Check the Bluetooth log on both directions** — writes go host → desk,
  notifications go desk → host.
