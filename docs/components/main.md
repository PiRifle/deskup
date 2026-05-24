# `main.rs` — CLI entry point

## Purpose

Parses command-line arguments with `clap` and dispatches to the appropriate
[`commands`](../../src/commands) module. Owns the `tokio` runtime and the
global logger.

## Source

- [`src/main.rs`](../../src/main.rs)

## Public surface

- `#[derive(Parser)] struct Cli` — top-level CLI definition.
- `enum Command` — sub-command variants (`Scan`, `Height`, `Preset`, `Status`).
- `#[tokio::main] async fn main() -> Result<()>` — entry point.

## Depends on

- `clap` (argument parsing, derive feature)
- `env_logger` (`RUST_LOG` driven logging)
- [`commands`](./commands-scan.md) — one call per sub-command
- [`core::Config`](./core-support.md) — to load the saved default device

## Used by

Nothing — it *is* the entry point.

## Global flags

| Flag | Env var | Effect |
| --- | --- | --- |
| `--verbose` | `RUST_LOG=debug` (independent) | Bumps log verbosity. Works at any position. |
| `--enable-debug-devices` | `DESKUP_ENABLE_DEBUG_DEVICES` (accepts `1`/`true`/`yes`) | Unlocks scanners that set `requires_explicit_opt_in() = true` (currently only the synthetic `debug` plugin). Must be set before sub-command dispatch — `main()` calls `core::set_debug_devices_enabled(...)` once on startup. |
| `--device <id-or-name>` | — | Overrides the default device from config; converted to a [`DeskConnectionTarget`](./core-session.md). |

## Notes

- Sub-command modules return `anyhow::Result<()>`; errors propagate to
  `main()` which prints them with `{:?}` for user-visible context chains.
- `--device` is parsed centrally and converted to a
  [`DeskConnectionTarget`](./core-session.md) before dispatch.
- The runtime is `#[tokio::main]` with the `full` feature set — the BLE stack
  (`btleplug`) requires both timers and I/O.
- Both `--verbose` and `--enable-debug-devices` are declared as global args
  on the root `Cli`, so they accept any position (`deskup status --verbose`
  works just like `deskup --verbose status`).
