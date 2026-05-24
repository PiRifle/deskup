# Component reference

This directory documents every logical component of deskup. Each file follows
the same template:

- **Purpose** — what this component is responsible for.
- **Source** — files on disk.
- **Public surface** — the types/functions other components use.
- **Depends on** — outbound dependencies.
- **Used by** — inbound dependencies.
- **Notes** — invariants, gotchas, extension points.

For the bird's-eye view and C4 diagrams, see
[`../architecture.md`](../architecture.md).

## Index

### Entry points
- [`main.md`](./main.md) — `src/main.rs` CLI entry-point
- [`build-script.md`](./build-script.md) — `build.rs` plugin auto-discovery

### CLI frontends (`src/commands/`)
- [`commands-scan.md`](./commands-scan.md) — `deskup scan` interactive picker
- [`commands-height.md`](./commands-height.md) — `deskup height <cm>`
- [`commands-preset.md`](./commands-preset.md) — `deskup preset {save,go,list,delete}`
- [`commands-status.md`](./commands-status.md) — `deskup status`
- [`commands-height-util.md`](./commands-height-util.md) — shared movement helpers

### Runtime core (`src/core/`)
- [`core-contracts.md`](./core-contracts.md) — plugin trait surface
- [`core-registry.md`](./core-registry.md) — plugin factory registry
- [`core-model.md`](./core-model.md) — value types (ScanDevice, DeviceBinding, …)
- [`core-discovery.md`](./core-discovery.md) — BLE scan + handshake validation
- [`core-session.md`](./core-session.md) — `DeskService` facade
- [`core-transports.md`](./core-transports.md) — BLE + virtual transports
- [`core-support.md`](./core-support.md) — persistent config + utilities

### Plugin layer (`src/plugins/`)
- [`plugins-overview.md`](./plugins-overview.md) — registration model
- [`plugins-aoke.md`](./plugins-aoke.md) — AOKE Bluetooth desk plugin
- [`plugins-debug.md`](./plugins-debug.md) — virtual desk plugin for tests
- [`plugins-template.md`](./plugins-template.md) — skeleton for new vendors
