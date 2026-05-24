# Extending deskup

This guide shows how to add support for a new desk manufacturer or transport by
writing a plugin. It assumes you've read [DEVELOPMENT.md](./DEVELOPMENT.md) and
the high-level overview in [plugin-authoring.md](./plugin-authoring.md).

> **TL;DR**: copy `src/plugins/_template/`, rename it, implement four traits,
> and `build.rs` will auto-register your plugin on the next `cargo build`.

---

## 1. Architecture recap

The codebase is layered so that commands, the runtime, and individual desks are
independent:

```
┌──────────────────────┐  user-facing CLI; no BLE/protocol knowledge
│ src/commands/        │
└──────────┬───────────┘
           ▼
┌──────────────────────┐  device orchestration, session lifecycle,
│ src/core/            │  discovery loop, transports, registry
└──────────┬───────────┘
           ▼  trait objects from src/core/contracts/
┌──────────────────────┐  one folder per vendor; everything vendor-specific
│ src/plugins/<vendor> │  lives here and nowhere else
└──────────────────────┘
```

A plugin is the *only* place where vendor knowledge is allowed. The four
contracts (defined in [`src/core/contracts/mod.rs`](../src/core/contracts/mod.rs))
are:

| Trait            | Responsibility                                                       |
| ---------------- | -------------------------------------------------------------------- |
| `ScannerPlugin`  | Detect & identify a desk via advertisement + handshake validation.   |
| `DeskProtocol`   | Encode commands and parse notifications at the byte level.           |
| `DeskTransport`  | Send/receive packets. Provided by the core (BLE, debug) — not by you.|
| `DeskHandler`    | Glue user intent (`set_height`, `stop`, `get_height`) to the above.  |

A plugin contributes a `ScannerPlugin`, a `DeskProtocol`, and a `DeskHandler`
keyed by a stable protocol ID string.

---

## 2. Plugin layout

Every plugin lives at `src/plugins/<vendor>/` with this layout:

```
src/plugins/<vendor>/
├─ mod.rs            # register() entry point; wires factories
├─ scanners/         # one module per scanner (usually one)
├─ protocols/        # frame encoding/decoding; pure functions + unit tests
├─ handlers/         # orchestration: send-then-await-notification logic
└─ support/          # vendor-local helpers, constants, checksum, etc.
```

Rules enforced by `build.rs`:

- Folder name must be a valid Rust identifier (snake_case, no leading digit).
- Folder names starting with `_` (e.g. `_template`) are skipped.
- A `mod.rs` file is required at the plugin root.
- The plugin must expose `pub fn register(registry: &mut PluginRegistry)`.

You do **not** add anything to `src/plugins/mod.rs` — the build script generates
the registration list at compile time.

---

## 3. Step-by-step: adding a new vendor

The reference implementation is `src/plugins/aoke/`. Read it alongside this
guide.

### 3.1 Copy the template

```bash
cp -r src/plugins/_template src/plugins/<vendor>
```

Rename modules and types so they describe your vendor (e.g.
`MyDeskBluetoothScanner`, `MyDeskProtocol`, `MyDeskHandler`).

### 3.2 Define a protocol ID

Pick a short stable string. It's the key that links a scanner to its protocol
and handler in the registry, and it ends up in persisted config — so don't
rename it casually.

```rust
// src/plugins/<vendor>/protocols/<vendor>_protocol.rs
pub const MYDESK_PROTOCOL_ID: &str = "mydesk_v1";
```

### 3.3 Implement `ScannerPlugin`

Two phases of matching:

1. **`advertisement_match(&self, device_name)`** — fast filter on the advertised
   device name. Be conservative; false positives slow down scans.
2. **`handshake_match(&self, metadata)`** — slow validation after we connect
   and enumerate characteristics. Use this to confirm the desk exposes the
   GATT services/characteristics you need.

If your transport is not adapter-scannable (e.g. debug/virtual), return
`true` from `discovered_out_of_band()` and provide an `endpoint_hint()` and
`device_name_hint()`. See `src/plugins/debug/scanners/` for an example.

### 3.4 Implement `DeskProtocol`

This trait is **pure** — no I/O, no async. It only encodes/decodes bytes:

```rust
fn encode_set_height(&self, cm: f32) -> Vec<u8>;
fn encode_stop(&self) -> Vec<u8>;
fn parse_height_notification(&self, data: &[u8]) -> Option<f32>;
```

Also point the core at the right GATT characteristics:

```rust
fn write_characteristic_uuid(&self)  -> Option<&'static str> { Some("…") }
fn notify_characteristic_uuid(&self) -> Option<&'static str> { Some("…") }
```

Because everything here is pure, **write unit tests** that exercise encoding,
decoding, and edge cases (min/max height, checksum boundaries, malformed
notifications). The AOKE protocol module is a good template.

### 3.5 Implement `DeskHandler`

This is the orchestration layer. It receives a `&dyn DeskTransport` from the
core and decides *how* to talk to the desk:

- For `set_height`: encode the target, send the packet, observe notifications,
  invoke `on_progress`, decide when the move is done.
- For `get_height`: enable notifications, wait for one valid height frame, time
  out cleanly.
- For `stop`: send the stop frame; tolerate disconnect races.

Keep all retry/timeout policy here, not in `src/commands/`.

### 3.6 Register everything

Edit `src/plugins/<vendor>/mod.rs`:

```rust
pub mod handlers;
pub mod protocols;
pub mod scanners;
pub mod support;

use anyhow::Result;
use crate::core::contracts::{DeskHandler, DeskProtocol, ScannerPlugin};
use crate::core::registry::PluginRegistry;

fn scanner_factory() -> Result<Box<dyn ScannerPlugin>> {
    Ok(Box::new(scanners::mydesk_scanner::MyDeskScanner::new()?))
}
fn protocol_factory() -> Box<dyn DeskProtocol> {
    Box::new(protocols::mydesk_protocol::MyDeskProtocol)
}
fn handler_factory() -> Box<dyn DeskHandler> {
    Box::new(handlers::mydesk_handler::MyDeskHandler::new())
}

pub fn register(registry: &mut PluginRegistry) {
    registry.register_scanner_factory(scanner_factory);
    registry.register_protocol_factory(
        protocols::mydesk_protocol::MYDESK_PROTOCOL_ID,
        protocol_factory,
    );
    registry.register_handler_factory(
        protocols::mydesk_protocol::MYDESK_PROTOCOL_ID,
        handler_factory,
    );
}
```

`build.rs` will discover the folder and add a `crate::plugins::<vendor>::register(registry)`
call to the generated `plugin_registry_gen.rs`.

### 3.7 Verify

```bash
cargo build
cargo test
cargo clippy --all-targets --locked -- -D warnings
deskup scan        # your scanner should appear when the desk is nearby
```

---

## 4. Reverse engineering a new protocol

If you don't yet know the byte format, follow the existing workflow:

1. Capture HCI snoop logs from the vendor mobile app — see
   [reverse_engineering.md](./reverse_engineering.md).
2. Annotate captures and propose hypotheses — `docs/capture2_findings.md` and
   `docs/next_capture_plan.md` show the format.
3. Document the protocol once stabilised, mirroring the structure of
   [protocol.md](./protocol.md) and [protocol_quickref.md](./protocol_quickref.md).
4. Implement the protocol module with unit tests *before* wiring the handler —
   pure encoding/decoding is easy to test without hardware.

---

## 5. Don'ts

- **Don't** call `btleplug`, `dbus`, or any transport API from
  `src/commands/` or `src/core/` outside the existing transport layer.
- **Don't** edit `src/plugins/mod.rs` manually to add your plugin — it's
  regenerated.
- **Don't** put vendor constants (UUIDs, magic bytes) in the core. They belong
  in `src/plugins/<vendor>/support/`.
- **Don't** silently catch errors in handlers; propagate with `anyhow::Context`
  so users get an actionable message.

---

## 6. Checklist for a new-desk PR

- [ ] New folder under `src/plugins/<vendor>/` with the required layout.
- [ ] Unique, stable protocol ID string.
- [ ] Unit tests for the protocol module (encode, decode, edge cases).
- [ ] Handler tolerates disconnect, timeout, and out-of-order notifications.
- [ ] `cargo fmt`, `cargo clippy -D warnings`, `cargo test` all pass.
- [ ] Brief protocol note added under `docs/` (or extended if it already exists).
- [ ] `CHANGELOG.md` updated under `## [Unreleased]`.
- [ ] Manual smoke test against real hardware noted in the PR description
      (OS, adapter, desk model, firmware where known).
