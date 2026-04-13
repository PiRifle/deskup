# Plugin authoring

This project uses a **compiled-in plugin registry**. Every plugin lives under `src/plugins/<vendor>/` and registers scanner, protocol, and handler factories.

## Required layout

```text
src/plugins/<vendor>/
├─ mod.rs
├─ scanners/
├─ protocols/
├─ handlers/
└─ support/
```

## Responsibilities

- **scanners/**: detect compatible devices and return scanner claims.
- **protocols/**: encode commands and parse notifications for one desk protocol.
- **handlers/**: combine user command intent with protocol payloads and the generic transport interface.
- **support/**: vendor-local helpers (frame builders, parsing helpers, constants).

## Registration

Each plugin exposes `register(registry: &mut PluginRegistry)` in `mod.rs`.

Inside `register()`:
1. Register scanner factory.
2. Register protocol factory with protocol ID.
3. Register handler factory keyed by the same protocol ID.

## Rules

- Keep vendor-specific logic inside `src/plugins/<vendor>/`.
- Do not call BLE primitives directly from command modules.
- Keep command/frontend code in `src/commands/` transport-agnostic.
