#!/usr/bin/env bash
# capture/adb/stop_capture.sh
#
# Pull the HCI snoop log from the connected Android device and save it to
# captures/<SESSION_NAME>.log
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

if [[ -z "$FOUND" ]]; then
  echo "ERROR: HCI snoop log not found on device."
  echo "Make sure 'Enable Bluetooth HCI Snoop Log' is enabled in Developer Options."
  exit 1
fi

echo "Pulling $FOUND…"
adb pull "$FOUND" "$OUTPUT"

SIZE=$(du -sh "$OUTPUT" | cut -f1)
echo ""
echo "Saved $OUTPUT ($SIZE)"
echo ""
echo "Next steps:"
echo "  1. Open the file in Wireshark:"
echo "     wireshark $OUTPUT"
echo "  2. Filter to ATT packets: att"
echo "  3. Export as CSV and run notebooks/01_capture_analysis.ipynb"
echo "  4. Document findings in docs/protocol.md"
echo ""
