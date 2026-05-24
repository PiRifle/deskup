# `commands::height` — set absolute height

## Purpose

Implements `deskup height <CM>`. Connects to the selected desk, sends a
set-height command, prints a progress bar, and disconnects.

## Source

- [`src/commands/height.rs`](../../src/commands/height.rs)

## Public surface

- `pub async fn run(target: &DeskConnectionTarget, cm: f32) -> Result<()>`

## Flow

1. `DeskService::connect(target)` — resolves the protocol+handler and opens a
   transport.
2. `height_util::move_to_height(&service, cm, "Moving to")` — validates input,
   subscribes to height notifications, drives the progress bar.
3. `service.disconnect()` — sends the stop frame and closes BLE.

## Depends on

- [`core::session::DeskService`](./core-session.md).
- [`commands::height_util`](./commands-height-util.md).

## Used by

- [`main.rs`](./main.md) `Command::Height`.

## Notes

- This module is intentionally tiny — all retry/timeout/parsing logic lives in
  `height_util` and in the vendor [`DeskHandler`](./core-contracts.md).
- Returning early on input-validation failure means we never open a BLE
  connection for a known-bad height.
