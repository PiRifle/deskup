# `core::discovery` — scanning and validation

## Purpose

Wraps `btleplug`'s `Central`/`Peripheral` APIs into a desk-aware scanning
service. Two responsibilities:

1. **Scanner service** — drives the adapter scan loop, dispatches to
   registered scanner plugins, and emits `ScanDevice` updates.
2. **Peripheral service** — wraps a connected `btleplug::Peripheral`,
   discovers characteristics, builds `HandshakeMetadata`, and exposes BLE
   primitives the transport layer uses.

## Source

- [`src/core/discovery/mod.rs`](../../src/core/discovery/mod.rs)
- [`src/core/discovery/scanner_service.rs`](../../src/core/discovery/scanner_service.rs)
- [`src/core/discovery/peripheral_service.rs`](../../src/core/discovery/peripheral_service.rs)
- [`src/core/discovery/validation_result.rs`](../../src/core/discovery/validation_result.rs)

## Public surface

- `pub fn scan_for_devices(...)` — one-shot bounded scan, returns a `Vec<ScanDevice>`.
- `pub struct RealtimeDeskScanner` — streaming scanner used by the interactive picker.
- `pub struct PeripheralService` — connected-peripheral wrapper used by transports.

## Validation pipeline

```
advertisement_match  ──fast filter──►  connect (with retries) ──►
discover characteristics ──►  HandshakeMetadata ──►  handshake_match ──►
ScannerClaim ──►  ScanDevice { status: Desk }
```

Timeouts and retry counts are tuned in constants at the top of each module
(`VALIDATION_TIMEOUT_SECS`, `CONNECT_MAX_ATTEMPTS`, …); change them with care
— they are the difference between a snappy scan and a phantom-fail scan.

## Depends on

- `btleplug` (cross-platform BLE).
- [`core::registry`](./core-registry.md) — iterates registered scanners.
- [`core::model`](./core-model.md) — emits `ScanDevice`, `ScannerClaim`.
- `tokio::task::JoinSet` for parallel validation.

## Used by

- [`commands::scan`](./commands-scan.md).
- [`core::session::DeskService`](./core-session.md) (for `PeripheralService`).
- [`core::transports`](./core-transports.md).

## Notes

- The CCCD UUID (`0000…2902`) is handled here, not in plugins.
- Validation is parallel-bounded; very large adapter advertisement streams
  won't fan out indefinitely.
- **Hot-path caching**: `RealtimeDeskScanner` builds a private `ScannerIndex`
  once in `new()` — it owns `Arc<Vec<Box<dyn ScannerPlugin>>>` and an
  `Arc<HashMap<scanner_id, ProtocolMeta>>`. The scan tick and every spawned
  validation task clone the `Arc`s instead of rebuilding scanner/protocol
  state per peripheral. Net effect: O(1) allocations per poll instead of
  O(N peripherals · M scanners).
- `binding_from_claim` is a HashMap lookup against the cached index, not a
  per-call protocol re-instantiation.
