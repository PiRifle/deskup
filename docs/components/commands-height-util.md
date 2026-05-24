# `commands::height_util` — shared movement helpers

## Purpose

Validation and progress-bar utilities shared between `height` and
`preset go`. Keeps both CLI surfaces consistent without duplicating logic.

## Source

- [`src/commands/height_util.rs`](../../src/commands/height_util.rs)

## Public surface

- `pub fn validate_height_cm(cm: f32) -> Result<()>` — finite, > 0,
  representable on the wire.
- `pub async fn move_to_height(service: &DeskService, cm: f32, action_label: &str) -> Result<()>`
  — drives the `indicatif` progress bar from a progress callback supplied to
  the desk service.

## Depends on

- `indicatif` for the spinner / progress bar.
- [`core::session::DeskService`](./core-session.md).

## Used by

- [`commands::height`](./commands-height.md)
- [`commands::preset`](./commands-preset.md) (the `go` sub-sub-command)

## Notes

- The label parameter is what users see in the CLI ("Moving to 110 cm",
  "Going to preset 'work'"), so changes are user-visible.
- Validation is duplicated between this module and the protocol layer
  intentionally — fail fast on the CLI before opening BLE.
