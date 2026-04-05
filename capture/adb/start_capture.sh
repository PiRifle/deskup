#!/usr/bin/env bash
# capture/adb/start_capture.sh
#
# Prepare an Android device for Bluetooth HCI snoop log capture.
#
# Prerequisites
# ─────────────
# 1. Android phone with Developer Options enabled.
# 2. Enable "Enable Bluetooth HCI Snoop Log" in Developer Options.
# 3. ADB installed and device connected via USB.
# 4. The desk's companion app installed on the phone.
#
# Usage
#   ./capture/adb/start_capture.sh [SESSION_NAME]
#
# The SESSION_NAME defaults to the current timestamp and is used to name the
# output file placed in captures/.

set -euo pipefail

SESSION="${1:-$(date +%Y%m%d_%H%M%S)}"
CAPTURES_DIR="$(cd "$(dirname "$0")/../.." && pwd)/captures"

echo "=== ergomate capture — start ==="
echo "Session : $SESSION"
echo "Output  : $CAPTURES_DIR/${SESSION}.log"
echo ""

# Verify ADB is available and a device is connected.
if ! command -v adb &>/dev/null; then
  echo "ERROR: adb not found. Install Android Platform Tools and add to PATH."
  exit 1
fi

DEVICES=$(adb devices | grep -v "List of devices" | grep "device$" | wc -l)
if [[ "$DEVICES" -eq 0 ]]; then
  echo "ERROR: No Android device connected (or not authorised)."
  echo "  1. Connect your phone via USB."
  echo "  2. Enable USB debugging in Developer Options."
  echo "  3. Tap 'Allow' on the phone when prompted."
  exit 1
fi

echo "Device found:"
adb devices

# Clear any existing HCI log to start fresh.
echo ""
echo "Clearing previous HCI snoop log…"
adb shell "su -c 'rm -f /sdcard/btsnoop_hci.log'" 2>/dev/null || true

# Toggle Bluetooth off and on to start logging (some devices require this).
echo "Restarting Bluetooth to activate HCI logging…"
adb shell "svc bluetooth disable" && sleep 1
adb shell "svc bluetooth enable"  && sleep 2

echo ""
echo "Bluetooth HCI logging is active."
echo ""
echo "Next steps:"
echo "  1. Open the desk's companion app on the phone."
echo "  2. Perform all the actions you want to capture (height changes,"
echo "     preset recalls, etc.). Repeat each action at least twice."
echo "  3. Run ./capture/adb/stop_capture.sh $SESSION to pull the log."
echo ""
