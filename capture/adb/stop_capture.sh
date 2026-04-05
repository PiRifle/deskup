#!/usr/bin/env bash
# capture/adb/stop_capture.sh
#
# Pull the HCI snoop log from the connected Android device and save it to
# captures/<SESSION_NAME>.log
#
# Root notes
# ──────────
# Pulling the log directly with `adb pull` works without root only when the
# log lives on the public storage partition (/sdcard/).  On many devices the
# log ends up in /data/misc/bluetooth/logs/ which is root-only.
#
# Two strategies are supported:
#
#   1. Rooted device  — `adb root` is used to elevate privileges, then
#      `adb pull` copies the file from whichever path it is found.
#
#   2. Non-rooted device — `adb bugreport` is invoked instead.  This creates a
#      ZIP archive that always includes the Bluetooth snoop log regardless of
#      root access.  The ZIP is saved alongside the session log so you can
#      open it in Wireshark manually:
#
#        unzip -p <session>.bugreport.zip FS/data/misc/bluetooth/logs/btsnoop_hci.log \
#          > captures/<session>.log
#
# Usage
#   ./capture/adb/stop_capture.sh [SESSION_NAME]

set -euo pipefail

SESSION="${1:-$(date +%Y%m%d_%H%M%S)}"
REPO_ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
CAPTURES_DIR="$REPO_ROOT/captures"
OUTPUT="$CAPTURES_DIR/${SESSION}.log"

mkdir -p "$CAPTURES_DIR"

echo "=== ergomate capture — stop ==="
echo "Session : $SESSION"
echo "Output  : $OUTPUT"
echo ""

if ! command -v adb &>/dev/null; then
  echo "ERROR: adb not found."
  exit 1
fi

DEVICES=$(adb devices | grep -v "List of devices" | grep "device$" | wc -l)
if [[ "$DEVICES" -eq 0 ]]; then
  echo "ERROR: No Android device connected."
  exit 1
fi

# Try to elevate to root so we can access protected log paths.
ROOT_OK=false
if adb root 2>&1 | grep -q "restarting adbd as root"; then
  ROOT_OK=true
  sleep 1
fi

# Common HCI log locations across Android versions.
HCI_PATHS=(
  "/sdcard/btsnoop_hci.log"
  "/data/misc/bluetooth/logs/btsnoop_hci.log"
  "/data/log/bt/btsnoop_hci.log"
)

FOUND=""
for p in "${HCI_PATHS[@]}"; do
  if adb shell "test -f $p" 2>/dev/null; then
    FOUND="$p"
    break
  fi
done

if [[ -n "$FOUND" ]]; then
  echo "Pulling $FOUND…"
  adb pull "$FOUND" "$OUTPUT"

  SIZE=$(du -sh "$OUTPUT" | cut -f1)
  echo ""
  echo "Saved $OUTPUT ($SIZE)"
else
  # Fall back to adb bugreport for non-rooted devices where the log lives in
  # a protected directory and is not mirrored to /sdcard/.
  BUGREPORT_ZIP="$CAPTURES_DIR/${SESSION}.bugreport.zip"
  echo "HCI snoop log not found via adb pull (device may not be rooted)."
  echo "Falling back to adb bugreport — this may take a minute…"
  adb bugreport "$BUGREPORT_ZIP"
  echo ""
  echo "Saved bugreport to $BUGREPORT_ZIP"
  echo "Extract the HCI log with:"
  echo "  unzip -p $BUGREPORT_ZIP FS/data/misc/bluetooth/logs/btsnoop_hci.log > $OUTPUT"
fi

echo ""
echo "Next steps:"
echo "  1. Open the log in Wireshark:"
echo "     wireshark $OUTPUT"
echo "  2. Filter to ATT packets: att"
echo "  3. Export as CSV and run notebooks/01_capture_analysis.ipynb"
echo "  4. Document findings in docs/protocol.md"
echo ""
