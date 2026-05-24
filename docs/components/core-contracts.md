# `core::contracts` — plugin trait surface

## Purpose

The seam between the transport-agnostic core and vendor plugins. Defines four
traits and the value types that flow across the seam. **This module changes
rarely; every change is a breaking change for every plugin.**

## Source

- [`src/core/contracts/mod.rs`](../../src/core/contracts/mod.rs)

## Public types

| Type                  | Role                                                          |
| --------------------- | ------------------------------------------------------------- |
| `TransportKind`       | `Bluetooth` or `Debug`. Persisted in config.                  |
| `TransportEndpoint`   | Tagged enum (`bluetooth_address` / `debug_virtual`).          |
| `HandshakeMetadata`   | Characteristics discovered after BLE connect; passed to scanners for handshake validation. |
| `NotificationStream`  | `Pin<Box<dyn Stream<Item = ValueNotification> + Send>>`.      |

## Public traits

| Trait           | Implemented by              | Lives in              |
| --------------- | --------------------------- | --------------------- |
| `ScannerPlugin` | Each vendor plugin          | `src/plugins/<v>/scanners/` |
| `DeskProtocol`  | Each vendor plugin          | `src/plugins/<v>/protocols/` |
| `DeskTransport` | Core (`BleDeskTransport`, `VirtualDeskTransport`) | `src/core/transports/` |
| `DeskHandler`   | Each vendor plugin          | `src/plugins/<v>/handlers/` |

## Trait responsibilities

### `ScannerPlugin`
- `id()` / `display_name()` / `transport()` — identity.
- `advertisement_match(name)` — fast pre-connect filter.
- `handshake_match(metadata)` — slow post-connect validation.
- `discovered_out_of_band()` / `endpoint_hint()` / `device_name_hint()` — for
  transports without classic adapter scan.
- `requires_explicit_opt_in() -> bool` (default `false`) — when `true`, the
  scanner is hidden from enumeration and connection unless the process gate is
  on (see [`core::registry`](./core-registry.md)). Used by the synthetic debug
  plugin so it never surfaces in normal runs.

### `DeskProtocol`
- Pure byte encoding/decoding: `encode_set_height`, `encode_stop`,
  `parse_height_notification`.
- Optional GATT UUID hints: `write_characteristic_uuid`,
  `notify_characteristic_uuid`.

### `DeskTransport`
- `enable_notifications`, `notifications`, `send_packet`, `disconnect`.
- All async via `LocalBoxFuture`.

### `DeskHandler`
- `get_height(&transport)`, `set_height(&transport, cm, on_progress)`,
  `stop(&transport)`.

## Depends on

- `btleplug::api::ValueNotification` (for the stream item type).
- `futures::{Stream, future::LocalBoxFuture}`.
- `serde` for the persisted enums.

## Used by

Everything below it: plugins implement these traits; the core dispatches via
them.

## Notes

- Traits are deliberately object-safe — the registry stores them as
  `Box<dyn …>`.
- Changing any trait method signature requires updating every plugin and is a
  semver-breaking change.
