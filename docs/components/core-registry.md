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
  - `registered_scanner_plugins()` — gate-filtered.
  - `resolve_protocol_by_id(&str)` / `resolve_protocol_by_scanner_id(&str)`
    — unfiltered (saved bindings are gated at `DeskService`).
  - `resolve_handler_by_protocol_id(&str)` — unfiltered.
  - `claim_with_registered_scanners(name, metadata)` /
    `claim_non_scanned_by_name(name)` — gate-filtered.
  - `disabled_opt_in_scanner_matching(name)` — returns the display name of a
    hidden scanner that *would* have matched, used to render the actionable
    "pass `--enable-debug-devices`…" error.
- Opt-in gate (process-wide `AtomicBool`):
  - `pub fn set_debug_devices_enabled(bool)` — called once from `main` after
    parsing `--enable-debug-devices` / `DESKUP_ENABLE_DEBUG_DEVICES`.
  - `pub fn debug_devices_enabled() -> bool`.

## Depends on

- [`core::contracts`](./core-contracts.md)
- [`core::model::ScannerClaim`](./core-model.md)

## Used by

- [`core::discovery`](./core-discovery.md) — iterate scanners during scan.
- [`core::session::DeskService`](./core-session.md) — resolve protocol/handler
  when connecting.

## Notes

- The registry is built **once per process** behind a `OnceLock` and reused by
  every helper; `PluginRegistry` only holds bare `fn` pointers, so it is
  trivially `Send + Sync` and safe to share.
- The cached registry is **unfiltered**. The opt-in gate is applied at each
  enumeration call (not at cache-build time) so it remains consistent across
  parallel tests and can toggle at runtime.
- Protocol IDs are part of the **persisted** binding — renaming one is a
  breaking change for existing users' configs.
- `claim_with_registered_scanners` is what couples advertisement-time matching
  to a concrete `ScannerClaim`.
- See the [Opt-in plugin gate](../EXTENDING.md#5-opt-in-plugin-gate) section
  for how plugin authors mark a scanner as opt-in.
