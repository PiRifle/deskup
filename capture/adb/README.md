# Capturing Bluetooth HCI Logs with `adb bugreport`

This guide explains how to capture the AOKE desk's Bluetooth traffic on an
Android phone **without requiring root access**, using the standard
`adb bugreport` command.

---

## Prerequisites

| Item | Notes |
|------|-------|
| Android phone | Developer Options must be enabled |
| USB cable | Data-capable (not charge-only) |
| [Android Platform Tools](https://developer.android.com/tools/releases/platform-tools) | `adb` must be on your `PATH` |
| Desk companion app | Installed on the phone |

### Enable Developer Options

1. Go to **Settings → About phone**.
2. Tap **Build number** seven times until you see *"You are now a developer!"*.

### Enable USB Debugging

1. Go to **Settings → Developer Options**.
2. Toggle **USB debugging** on.
3. Connect the phone via USB and tap **Allow** when prompted.

---

## Step 1 — Enable Bluetooth HCI Snoop Logging

1. Open **Settings → Developer Options**.
2. Toggle **Enable Bluetooth HCI Snoop Log** on.
3. Turn Bluetooth **off** then **on** again on the phone to start a fresh log.

> **Note:** The setting label may vary slightly across Android versions and
> device manufacturers (e.g. *"Bluetooth HCI snoop log"* or
> *"Capture Bluetooth HCI packets"*).

---

## Step 2 — Reproduce the Traffic You Want to Capture

1. Open the desk's companion app.
2. Perform every action you want to reverse-engineer — height changes, preset
   recalls, stop commands, etc.
3. **Repeat each action at least twice** to make patterns easier to identify in
   Wireshark.

---

## Step 3 — Pull the Log via `adb bugreport`

`adb bugreport` creates a ZIP archive that bundles the HCI snoop log regardless
of whether the device is rooted.

```bash
# Create the captures directory if it doesn't exist yet.
mkdir -p captures

# Give the session a meaningful name (timestamp works well).
SESSION="$(date +%Y%m%d_%H%M%S)"

# Pull the bugreport. This may take 30–90 seconds.
adb bugreport "captures/${SESSION}.bugreport.zip"
```

---

## Step 4 — Extract the HCI Log from the ZIP

The snoop log lives at one of these paths inside the ZIP (varies by Android
version and OEM):

| Android version / OEM | Path inside ZIP |
|-----------------------|-----------------|
| Android 8–12 (stock)  | `FS/data/misc/bluetooth/logs/btsnoop_hci.log` |
| Some Samsung devices  | `FS/sdcard/btsnoop_hci.log` |
| Some Pixel devices    | `FS/data/log/bt/btsnoop_hci.log` |

Try the paths in order:

```bash
ZIP="captures/${SESSION}.bugreport.zip"
OUT="captures/${SESSION}.log"

# Try the most common path first.
unzip -p "$ZIP" FS/data/misc/bluetooth/logs/btsnoop_hci.log > "$OUT" 2>/dev/null \
  || unzip -p "$ZIP" FS/sdcard/btsnoop_hci.log > "$OUT" 2>/dev/null \
  || unzip -p "$ZIP" FS/data/log/bt/btsnoop_hci.log > "$OUT" 2>/dev/null \
  || { echo "ERROR: HCI log not found in bugreport ZIP."; exit 1; }

echo "Extracted to $OUT ($(du -sh "$OUT" | cut -f1))"
```

---

## Step 5 — Open in Wireshark

```bash
wireshark "captures/${SESSION}.log"
```

- **Display filter:** `att` — shows only ATT (Attribute Protocol) packets.
- See `capture/wireshark/README.md` for recommended filters, GATT attribute
  table, and the export-to-CSV workflow used by the analysis notebook.

---

## Step 6 — Analyze with the Notebook

```bash
cd notebooks
pip install -r requirements.txt
jupyter lab
```

Open `01_capture_analysis.ipynb`, set `CSV_PATH` to your exported CSV, and run
all cells to separate write/notify packets and plot height-over-time.

---

## Troubleshooting

| Symptom | Likely cause | Fix |
|---------|-------------|-----|
| `adb devices` shows nothing | USB debugging not authorised | Unplug/replug, tap *Allow* on phone |
| ZIP is very small (< 1 MB) | Bugreport failed mid-way | Re-run `adb bugreport` |
| HCI log not found in ZIP | Snoop logging wasn't active | Enable the toggle, restart BT, reproduce traffic, retry |
| Log file is 0 bytes | Wrong ZIP path used | Try the other paths listed in Step 4 |
| Wireshark shows no ATT packets | Log captured wrong session | Repeat Steps 1–4 with a fresh Bluetooth restart |
