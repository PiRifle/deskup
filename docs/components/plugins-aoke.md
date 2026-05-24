# `plugins::aoke` — AOKE Bluetooth desks

## Purpose

Production plugin for AOKE-family standing desks (BLE devices advertised as
`BLT_*`). This is the canonical reference implementation; reverse-engineering
notes live in [`protocol/aoke/README.md`](../protocol/aoke/README.md).

## Source

- [`src/plugins/aoke/mod.rs`](../../src/plugins/aoke/mod.rs)
- [`src/plugins/aoke/scanners/aoke_bluetooth_scanner.rs`](../../src/plugins/aoke/scanners/aoke_bluetooth_scanner.rs)
- [`src/plugins/aoke/protocols/aoke_protocol.rs`](../../src/plugins/aoke/protocols/aoke_protocol.rs)
- [`src/plugins/aoke/handlers/aoke_handler.rs`](../../src/plugins/aoke/handlers/aoke_handler.rs)
- [`src/plugins/aoke/support/frames.rs`](../../src/plugins/aoke/support/frames.rs) (+ submodules)

## Components

| Type                      | Trait           | Responsibility                                       |
| ------------------------- | --------------- | ---------------------------------------------------- |
| `AokeBluetoothScanner`    | `ScannerPlugin` | Match `BLT_*` advertisements; validate via GATT handshake. |
| `AokeProtocol`            | `DeskProtocol`  | Frame encoding/decoding, checksum, height parsing.   |
| `AokeHandler`             | `DeskHandler`   | Send move command, observe notifications, decide when the move is complete. |

## Protocol ID

```rust
pub const AOKE_PROTOCOL_ID: &str = "aoke_v1";
```

This constant is **public surface** — it is persisted in user config.

## Frames

Move-up, move-down, and stop frames are constructed in
`support/frames/*.rs`. Each builder is unit-tested. The checksum is documented
in [`protocol/aoke/README.md`](../protocol/aoke/README.md).

## Depends on

- [`core::contracts`](./core-contracts.md)
- [`core::registry`](./core-registry.md) (for registration)

## Used by

- Registered automatically by [`build.rs`](./build-script.md).

## Notes

- The scanner intentionally requires *both* an advertisement-name match and a
  characteristic-UUID handshake — neither alone is sufficient.
- Validate any change against a real BLT_* desk before merging; the protocol
  is forgiving but not infinitely so.
