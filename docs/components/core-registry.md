# `core::registry` — plugin factory registry

## Purpose

Holds factory functions for every registered scanner, protocol, and handler.
Lookup happens by **scanner ID** (discovery → protocol) and by **protocol ID**
(persisted binding → handler).

## Source

- [`src/core/registry/mod.rs`](../../src/core/registry/mod.rs)
- Generated file: `target/.../plugin_registry_gen.rs` (see [`build.rs`](./build-script.md))

## Public surface

- `struct PluginRegistry`
- `fn register_scanner_factory(fn() -> Result<Box<dyn ScannerPlugin>>)`
- `fn register_protocol_factory(&'static str, fn() -> Box<dyn DeskProtocol>)`
- `fn register_handler_factory(&'static str, fn() -> Box<dyn DeskHandler>)`
- Free functions used by the rest of the core:
  - `registered_scanner_plugins()`
  - `resolve_protocol_by_id(&str)` / `resolve_protocol_by_scanner_id(&str)`
  - `resolve_handler_by_protocol_id(&str)`
  - `claim_with_registered_scanners(name, metadata)` /
    `claim_non_scanned_by_name(name)`

## Depends on

- [`core::contracts`](./core-contracts.md)
- [`core::model::ScannerClaim`](./core-model.md)

## Used by

- [`core::discovery`](./core-discovery.md) — iterate scanners during scan.
- [`core::session::DeskService`](./core-session.md) — resolve protocol/handler
  when connecting.

## Notes

- The registry is built once, lazily, via `OnceCell`; it's read-only after
  initialisation.
- Protocol IDs are part of the **persisted** binding — renaming one is a
  breaking change for existing users' configs.
- `claim_with_registered_scanners` is what couples advertisement-time matching
  to a concrete `ScannerClaim`.
