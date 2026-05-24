# `core::transports` — BLE & virtual transports

## Purpose

Concrete implementations of [`DeskTransport`](./core-contracts.md). The core
owns these (not plugins) because the transport mechanics are vendor-neutral —
plugins only describe *which UUIDs* and *which bytes*.

## Source

- [`src/core/transports/mod.rs`](../../src/core/transports/mod.rs)
- [`src/core/transports/ble_desk_transport.rs`](../../src/core/transports/ble_desk_transport.rs)
- [`src/core/transports/virtual_desk_transport.rs`](../../src/core/transports/virtual_desk_transport.rs)

## Implementations

### `BleDeskTransport`

Wraps a connected [`PeripheralService`](./core-discovery.md). Resolves the
write and notify characteristics from the protocol's UUID hints; writes use
`WriteType::WithoutResponse` by default and fall back to with-response on
error. Notifications are exposed as a `NotificationStream`.

### `VirtualDeskTransport`

A no-op transport used by the [`debug`](./plugins-debug.md) plugin and by e2e
tests. Returns an empty notification stream and accepts any payload.

## Crate-internal API

- `pub(crate) fn transport_from_connected_endpoint(peripheral, protocol)` —
  build a `BleDeskTransport` from an already-connected peripheral (used by
  the scan picker, which connected during validation).
- `pub(crate) async fn connect_transport_from_binding(binding, protocol)` —
  open a fresh BLE connection for a saved `DeviceBinding`.

## Depends on

- `btleplug` (`Peripheral`, `Characteristic`, `WriteType`).
- `futures::Stream` for notifications.
- [`core::contracts`](./core-contracts.md).
- [`core::discovery::PeripheralService`](./core-discovery.md).

## Used by

- [`core::session::DeskService`](./core-session.md).

## Notes

- All BLE I/O bottoms out here. If you find yourself calling `btleplug`
  outside this module, you're probably about to violate the layering rule.
