# ergomate-cli

> **⚠️ Experimental Research Project**  
> This tool was created as a GitHub Copilot experiment and is based on reverse engineering the Ergomate app and AOKE desk Bluetooth communication protocol. **Use at your own risk.** This is a private research project with **no warranty or official support**.

A command-line interface for controlling AOKE Bluetooth standing desks (marketed under various brands including Ergomate, FlexiSpot, and others).

## Features

- 🔍 **Scan** for nearby AOKE desks
- 📏 **Set height** to precise measurements in centimeters
- 💾 **Save and recall named presets** for your favorite positions
- 📊 **Query current status** including desk height
- 🎯 **Progress feedback** with visual indicators during movement
- ⚡ **Graceful interruption** with Ctrl+C support

## Installation

### Download Pre-built Binaries

Download the latest release for your platform from the [Releases page](https://github.com/PiRifle/ergomate-cli/releases):

- **Linux (x86_64)**: `ergomate-linux-x86_64.tar.gz`
- **Linux (ARM64)**: `ergomate-linux-aarch64.tar.gz`
- **macOS (Intel)**: `ergomate-macos-x86_64.tar.gz`
- **macOS (Apple Silicon)**: `ergomate-macos-aarch64.tar.gz`
- **Windows**: `ergomate-windows-x86_64.zip`

Each archive has a matching `<archive>.sha256` checksum file, and every release includes a full `SHA256SUMS` manifest.

Before extracting, verify your download:

```bash
sha256sum -c ergomate-linux-x86_64.tar.gz.sha256
# or verify all files at once
sha256sum -c SHA256SUMS
```

Extract and place the binary in your PATH.

### Build from Source

**Requirements:**
- Rust 1.70+ (`cargo`)
- Linux: `libdbus-1-dev` and `pkg-config`
  ```bash
  sudo apt-get install libdbus-1-dev pkg-config
  ```

**Build:**
```bash
git clone https://github.com/PiRifle/ergomate-cli.git
cd ergomate-cli
cargo build --release
# Binary will be at: target/release/ergomate
```

## Quick Start

### 1. Scan for your desk

```bash
ergomate scan
```

This opens an interactive TUI picker where devices appear as soon as they are discovered. New entries start as `[verifying...]` and are renamed automatically once verification completes, then you can select and save your desk.
For non-interactive environments (scripts/CI), use:

```bash
ergomate scan --no-prompt
```

### 2. Move to a specific height

```bash
ergomate height 120
```

Moves the desk to 120 cm. Press Ctrl+C to stop movement gracefully.

### 3. Save a preset

```bash
ergomate preset save sitting 75
```

Saves 75 cm as preset `sitting`.

### 4. Recall a preset

```bash
ergomate preset go sitting
```

Moves the desk to the saved `sitting` preset.

### 5. Check current status

```bash
ergomate status
```

Displays current desk height and movement state.
Use `--json` for machine-readable output:

```bash
ergomate status --json
```

## Usage

```
ergomate [OPTIONS] <COMMAND>

Commands:
  scan          Scan for nearby Bluetooth desks
  height        Move desk to specified height in cm
  preset        Manage and recall saved height presets
  status        Display current desk height and status
  help          Print this message or the help of the given subcommand(s)

Options:
  -d, --device <DEVICE>  Override saved device (partial match)
  -v, --verbose...       Enable verbose logging (-v, -vv, -vvv)
  -h, --help             Print help
  -V, --version          Print version
```

### Examples

```bash
# Scan in realtime with the live picker, then save a desk
ergomate scan

# Move to standing position (120 cm)
ergomate height 120

# Save presets for sitting/standing
ergomate preset save sitting 75
ergomate preset save standing 120

# Quickly switch between positions
ergomate preset go sitting
ergomate preset go standing

# Manage presets
ergomate preset list
ergomate preset list --json
ergomate preset delete standing

# Check what height you're at
ergomate status
ergomate status --json

# Use a different desk without changing saved config
ergomate --device BLT_ABC123 height 100

# Enable debug logging
ergomate -vv scan
ergomate scan --no-prompt
```

## Configuration

Configuration is stored in your system's data directory:

- **Linux**: `~/.local/share/ergomate/config.json` and `~/.local/share/ergomate/presets.json`
- **macOS**: `~/Library/Application Support/ergomate/config.json` and `~/Library/Application Support/ergomate/presets.json`
- **Windows**: `%APPDATA%\ergomate\config.json` and `%APPDATA%\ergomate\presets.json`

Files store:
- `config.json`: schema-versioned selected default desk device config
- `presets.json`: schema-versioned named height presets

You can edit these files manually or use the CLI commands to manage them.

## Compatibility

This tool works with AOKE desks that use Bluetooth Low Energy (BLE) with the Telink manufacturer-specific protocol. These desks typically:

- Advertise with names like `BLT_*` (e.g., `BLT_F0B22D`)
- Use 16-bit UUID `0xff00` (Telink manufacturer data)
- Have GATT characteristics `0xff01` (notify) and `0xff02` (write)

Brands known to use AOKE desks include Ergomate, FlexiSpot (some models), and various white-label standing desk manufacturers.

**Not compatible with:**
- Desks using proprietary USB or RF protocols
- Non-AOKE Bluetooth desks (e.g., Linak, Jiecang)

## Support Policy

- **Target audience:** open-source CLI users controlling compatible AOKE BLE desks.
- **Supported release artifacts:** Linux (x86_64, ARM64), macOS (Intel, Apple Silicon), Windows (x86_64).
- **Compatibility guarantee:** command and config behavior is intended to stay backward-compatible within the same major version.
- **Hardware scope:** desk models matching the AOKE/Telink BLE profile documented above.

## Troubleshooting

### "No desks found" when scanning

- Ensure your desk's Bluetooth is enabled (usually always on)
- Move closer to the desk (BLE has limited range)
- Check that your system's Bluetooth adapter is working
- Try running with `-vv` for debug logs: `ergomate -vv scan`

### "Permission denied" or Bluetooth errors (Linux)

You may need to grant Bluetooth permissions:

```bash
sudo setcap 'cap_net_raw,cap_net_admin+eip' $(which ergomate)
```

Or run bluetoothd in compat mode and add your user to the `bluetooth` group.

### Desk doesn't respond

- Make sure no other device/app is connected to the desk
- Power cycle the desk (unplug for 10 seconds)
- Re-run `ergomate scan` to refresh the connection

## How It Works

This tool communicates directly with your desk via Bluetooth Low Energy (BLE), bypassing the need for the manufacturer's app. The protocol was reverse-engineered by capturing and analyzing Bluetooth HCI snoop logs from the official Ergomate Android app.

For technical details, see [`docs/DEVELOPMENT.md`](docs/DEVELOPMENT.md) and [`docs/protocol.md`](docs/protocol.md).

## Disclaimer

**This is an unofficial, reverse-engineered tool with no affiliation to AOKE or any desk manufacturer.**

- ⚠️ **No warranty**: Use at your own risk
- 🔬 **Research project**: Created for educational purposes and personal use
- 🤖 **Copilot experiment**: Built as an experiment with GitHub Copilot
- 📡 **Reverse engineered**: Protocol details obtained through independent analysis

The authors are not responsible for any damage, injury, or warranty violations that may occur from using this tool. Always verify your desk is responding correctly and be prepared to manually stop movement if needed.

## Contributing

This is a personal research project, but suggestions and bug reports are welcome via GitHub Issues.
For vulnerability disclosures, follow the private reporting process in [SECURITY.md](SECURITY.md).
For GA release criteria and required sign-off, use [`docs/GA_READINESS_GATE.md`](docs/GA_READINESS_GATE.md).

For development setup and protocol documentation, see [`docs/DEVELOPMENT.md`](docs/DEVELOPMENT.md).

## License

MIT License - see [LICENSE](LICENSE) for details.

## Acknowledgments

- Built with [btleplug](https://github.com/deviceplug/btleplug) for cross-platform BLE support
- Reverse engineering tools: Wireshark, ADB, Jupyter notebooks
- Created as an experiment with GitHub Copilot
