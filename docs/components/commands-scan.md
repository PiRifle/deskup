# `commands::scan` — interactive device picker

## Purpose

Implements `deskup scan`. Discovers nearby BLE devices, validates each against
registered scanner plugins, and renders a live ratatui picker. The selected
device's [`DeviceBinding`](./core-model.md) is persisted via
[`Config`](./core-support.md).

## Source

- [`src/commands/scan.rs`](../../src/commands/scan.rs)

## Public surface

- `pub async fn run(no_prompt: bool) -> Result<()>`

## Modes

- **Interactive (TTY)** — full-screen alternate-buffer ratatui picker with
  arrow-key navigation; the scanner runs in a background task and pushes
  updates via a `tokio::sync::watch` channel.
- **Non-interactive (`--no-prompt` or non-TTY stdin)** — fixed-window scan
  with an `indicatif` spinner; prints results and exits without writing
  config.

## Depends on

- [`core::discovery`](./core-discovery.md) — `RealtimeDeskScanner`,
  `scan_for_devices`.
- [`core::support::Config`](./core-support.md) — to persist the chosen binding.
- `ratatui` + `crossterm` for rendering and key events.

## Used by

- [`main.rs`](./main.md) `Command::Scan`.

## Notes

- Raw-mode is restored in a `Drop` guard; Ctrl+C cleanly exits the picker.
- Items are coloured by [`ScanDeviceStatus`](./core-model.md) so users can
  see validation progress live.
