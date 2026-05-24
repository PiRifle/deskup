# `core::session` — `DeskService` facade

## Purpose

The single high-level facade used by every CLI command that needs to talk to
a desk. Encapsulates the resolve → connect → orchestrate → disconnect flow so
that command modules stay trivial.

## Source

- [`src/core/session/mod.rs`](../../src/core/session/mod.rs)
- [`src/core/session/desk_service.rs`](../../src/core/session/desk_service.rs)

## Public surface

- `enum DeskConnectionTarget { NameFilter(String), SavedBinding(DeviceBinding) }`
- `struct DeskService`
  - `async fn connect(target: &DeskConnectionTarget) -> Result<Self>`
  - `async fn get_height(&self) -> Result<Option<f32>>`
  - `async fn set_height(&self, cm: f32, on_progress: impl Fn(f32)) -> Result<f32>`
  - `async fn stop(&self) -> Result<()>`
  - `async fn disconnect(self) -> Result<()>`

## Connect flow

1. Resolve a [`ScannerClaim`](./core-model.md) and a
   [`DeskProtocol`](./core-contracts.md):
   - **Saved binding** → look up scanner & protocol by IDs in
     [`registry`](./core-registry.md).
   - **Name filter** → run a short scan, take the first validated match.
2. Build a [`PeripheralService`](./core-discovery.md) (or virtual transport
   for `Debug`).
3. Wrap it in a [`DeskTransport`](./core-contracts.md) — `BleDeskTransport`
   for BLE, `VirtualDeskTransport` for `Debug`.
4. Instantiate the matching [`DeskHandler`](./core-contracts.md).

## Depends on

- [`core::contracts`](./core-contracts.md)
- [`core::registry`](./core-registry.md)
- [`core::discovery::PeripheralService`](./core-discovery.md)
- [`core::transports`](./core-transports.md)
- [`core::model`](./core-model.md)

## Used by

- All four [`commands`](./commands-scan.md) modules.

## Notes

- Every public method here is `async` because every desk operation hits the
  BLE stack.
- `disconnect()` *consumes* `self` and sends the protocol stop frame —
  there's intentionally no separate `stop` CLI sub-command.
