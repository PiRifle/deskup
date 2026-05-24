# `commands::status` — read current height

## Purpose

Implements `deskup status`. Connects, reads one height notification, prints
it, and disconnects. Supports `--json` for machine-readable output.

## Source

- [`src/commands/status.rs`](../../src/commands/status.rs)

## Public surface

- `pub async fn run(target: &DeskConnectionTarget, json: bool) -> Result<()>`

## Output

```jsonc
{ "height_cm": 110.5 }    // --json
```

Plain mode prints either the height in centimetres or a "Height unavailable"
message if the desk did not emit a notification within the handler's timeout.

## Depends on

- [`core::session::DeskService`](./core-session.md) — `get_height()`.
- `serde_json` for `--json`.

## Used by

- [`main.rs`](./main.md) `Command::Status`.

## Notes

- `get_height` is implemented per-vendor in the [`DeskHandler`](./core-contracts.md).
  AOKE waits for the next height notification; the debug plugin returns a
  deterministic value.
