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
# Root notes
# ──────────
# Several commands in this script (clearing the previous log, toggling
# Bluetooth via `svc`) require elevated privileges on the device.
#
#   • Rooted device: the script calls `adb root` automatically.
#   • Non-rooted device: the log can still be retrieved without root by using
#     `adb bugreport` (see stop_capture.sh).  However, the Bluetooth restart
#     step must be done manually on the phone in that case.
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

# Attempt to obtain root access. This works on rooted devices (and userdebug
# builds). On production non-rooted devices the command is a no-op and we fall
# back to manual steps.
echo ""
ROOT_OK=false
if adb root 2>&1 | grep -q "restarting adbd as root"; then
  ROOT_OK=true
  sleep 1
  echo "ADB is running as root."
else
  echo "WARNING: Could not obtain ADB root. Running in user mode."
  echo "         On non-rooted devices you may need to toggle Bluetooth"
  echo "         manually and retrieve the log via 'adb bugreport'."
  echo "         See stop_capture.sh for details."
fi

# Clear any existing HCI log to start fresh (requires root).
echo ""
echo "Clearing previous HCI snoop log…"
if $ROOT_OK; then
  adb shell "rm -f /sdcard/btsnoop_hci.log /data/misc/bluetooth/logs/btsnoop_hci.log" 2>/dev/null || true
else
  echo "  (Skipped — not root. Old log data may be mixed in with the new capture.)"
fi

# Toggle Bluetooth off and on to start logging (requires root via `svc`).
echo "Restarting Bluetooth to activate HCI logging…"
if $ROOT_OK; then
  adb shell "svc bluetooth disable" && sleep 1
  adb shell "svc bluetooth enable"  && sleep 2
else
  echo "  (Skipped — not root. Please toggle Bluetooth manually on the phone now.)"
  echo "  Waiting 5 s for you to do that…"
  sleep 5
fi

echo ""
echo "Bluetooth HCI logging is active."
echo ""
echo "Next steps:"
echo "  1. Open the desk's companion app on the phone."
echo "  2. Perform all the actions you want to capture (height changes,"
echo "     preset recalls, etc.). Repeat each action at least twice."
echo "  3. Run ./capture/adb/stop_capture.sh $SESSION to pull the log."
echo ""
