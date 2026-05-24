# Plugin layer overview

## Purpose

Every desk family lives in its own folder under `src/plugins/<vendor>/`. The
layer is purely vendor-specific — no core code may know anything about a
specific desk.

## Registration

Plugins are registered at compile time by [`build.rs`](./build-script.md),
which generates `register_generated_plugins()` and calls each vendor's
`register(&mut PluginRegistry)`.

You never edit `src/plugins/mod.rs` to add a plugin — it lists `pub mod
<vendor>;` declarations only.

## Layout (per vendor)

```
src/plugins/<vendor>/
├─ mod.rs            register() entry-point
├─ scanners/         ScannerPlugin impl(s)
├─ protocols/        DeskProtocol impl(s) + protocol ID constant
├─ handlers/         DeskHandler impl(s) — orchestration & timing
└─ support/          Vendor-local helpers (frames, checksum, UUIDs, …)
```

## Current plugins

| Plugin                             | Transport  | Purpose                                              |
| ---------------------------------- | ---------- | ---------------------------------------------------- |
| [`aoke`](./plugins-aoke.md)        | Bluetooth  | Production AOKE desk support (BLT_* devices).        |
| [`debug`](./plugins-debug.md)      | Virtual    | E2E tests + plugin-path verification without HW.     |
| [`_template`](./plugins-template.md) | n/a      | Skeleton for new vendors; skipped by `build.rs`.     |

## Rules (enforced by review)

- Vendor knowledge (UUIDs, magic bytes, name patterns) stays under
  `src/plugins/<vendor>/`. Never in `src/core/` or `src/commands/`.
- A plugin must expose `pub fn register(registry: &mut PluginRegistry)`.
- A protocol ID is part of the persisted user config — it is **public API**
  for users, even if it's a `&'static str` in source.

See [EXTENDING.md](../EXTENDING.md) for the step-by-step new-vendor guide.
