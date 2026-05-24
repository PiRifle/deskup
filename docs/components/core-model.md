# `core::model` — value types

## Purpose

Plain data types shared across the core, CLI, and plugins. No behaviour, no
I/O. Most are `serde`-serializable because they appear in persisted config.

## Source

- [`src/core/model/mod.rs`](../../src/core/model/mod.rs)
- [`src/core/model/device_binding.rs`](../../src/core/model/device_binding.rs)
- [`src/core/model/scan_device.rs`](../../src/core/model/scan_device.rs)
- [`src/core/model/scanner_claim.rs`](../../src/core/model/scanner_claim.rs)

## Public types

### `DeviceBinding` (persisted)

```rust
pub struct DeviceBinding {
    pub device_name: String,
    pub transport: TransportKind,
    pub endpoint: TransportEndpoint,
    pub scanner_id: String,
    pub scanner_display_name: String,
    pub protocol_id: String,
    pub protocol_display_name: String,
}
```

Everything needed to reconnect without re-scanning: which transport, which
endpoint, which scanner produced the binding, and which protocol speaks to
this desk.

### `ScanDevice` + `ScanDeviceStatus`

Lightweight live snapshot of a device during scanning. Status enum:

| Variant            | Meaning                                       |
| ------------------ | --------------------------------------------- |
| `Discovered`       | Advertisement matched; not yet validated.     |
| `Validating`       | Connect + handshake in progress.              |
| `Desk`             | Handshake confirmed a desk.                   |
| `Rejected`         | Handshake failed; this is not our device.     |
| `ValidationFailed` | Couldn't even attempt validation (timeout).   |

### `ScannerClaim`

What a scanner returns once it has identified a desk during discovery — used
to construct a `DeviceBinding`.

## Depends on

- [`core::contracts::{TransportKind, TransportEndpoint}`](./core-contracts.md)
- `serde` for the persisted types.

## Used by

- [`core::support::Config`](./core-support.md) — persists `DeviceBinding`.
- [`core::discovery`](./core-discovery.md) — emits `ScanDevice` updates.
- [`commands::scan`](./commands-scan.md) — renders both.

## Notes

- Field renames in `DeviceBinding` require a config schema bump — see
  [`core::support`](./core-support.md) for the versioned-config machinery.
