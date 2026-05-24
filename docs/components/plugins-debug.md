# `plugins::debug` — virtual desk for tests

## Purpose

A virtual desk plugin with no hardware. Used by the e2e test suite
(`tests/e2e.rs`) and as a development sanity check that the
plugin-registration path works end-to-end.

## Source

- [`src/plugins/debug/mod.rs`](../../src/plugins/debug/mod.rs)
- [`src/plugins/debug/scanners/debug_scanner.rs`](../../src/plugins/debug/scanners/debug_scanner.rs)
- [`src/plugins/debug/protocols/debug_protocol.rs`](../../src/plugins/debug/protocols/debug_protocol.rs)
- [`src/plugins/debug/handlers/debug_handler.rs`](../../src/plugins/debug/handlers/debug_handler.rs)

## Components

| Type                   | Trait           | Responsibility                                    |
| ---------------------- | --------------- | ------------------------------------------------- |
| `DebugBluetoothScanner`| `ScannerPlugin` | Out-of-band "discovers" a single virtual device.  |
| `DebugProtocol`        | `DeskProtocol`  | Deterministic byte payloads with a stable schema. |
| `DebugHandler`         | `DeskHandler`   | Simulates a smooth move via PID-like progress.    |

## Protocol ID

```rust
pub const DEBUG_PROTOCOL_ID: &str = "debug_v1";
```

## Transport

Uses [`VirtualDeskTransport`](./core-transports.md) — no BLE adapter required.
The scanner sets `discovered_out_of_band() = true` so the discovery layer
yields it without an active adapter scan.

## Depends on

- [`core::contracts`](./core-contracts.md)
- [`core::transports::VirtualDeskTransport`](./core-transports.md)

## Used by

- `tests/e2e.rs` (`preset_go_debug_binding_completes_with_pid_simulation`)
- Manual testing via `deskup --device <virtual-name> …`.

## Notes

- This plugin is intentionally always compiled in. If you ever ship a
  release variant without it, e2e tests will fail loudly.
