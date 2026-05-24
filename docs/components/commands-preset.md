# `commands::preset` — saved height management

## Purpose

Implements `deskup preset {save|go|list|delete}`. Presets are stored in
`<data_dir>/deskup/presets.json` and resolved to absolute heights at `go`
time.

## Source

- [`src/commands/preset.rs`](../../src/commands/preset.rs)

## Public surface

- `pub async fn save(name: &str, cm: f32) -> Result<()>`
- `pub async fn go(target: &DeskConnectionTarget, name: &str) -> Result<()>`
- `pub fn list() -> Result<()>`
- `pub fn delete(name: &str) -> Result<()>`

(See the file for exact signatures — the `run` style of `scan`/`status` is not
used here because the sub-sub-commands differ in their argument shape.)

## Validation

- Names: 1–32 chars, non-empty.
- Heights validated via [`height_util::validate_height_cm`](./commands-height-util.md).

## Depends on

- [`core::support::PresetConfig`](./core-support.md) — JSON read/write.
- [`core::session::DeskService`](./core-session.md) — for `go`.
- [`commands::height_util`](./commands-height-util.md).

## Used by

- [`main.rs`](./main.md) `Command::Preset`.

## Notes

- `list` and `delete` are sync; they do not open any BLE connection.
- Names are case-sensitive and stored verbatim.
