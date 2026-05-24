# `core::support` — persistent config & utilities

## Purpose

Persistent state (default device, presets) and small string helpers.
Config files live in the platform-appropriate user data directory:

| Platform | Path                                              |
| -------- | ------------------------------------------------- |
| Linux    | `~/.local/share/deskup/config.json`               |
| macOS    | `~/Library/Application Support/deskup/config.json`|
| Windows  | `%APPDATA%\deskup\config.json`                    |

## Source

- [`src/core/support/mod.rs`](../../src/core/support/mod.rs)
- [`src/core/support/config.rs`](../../src/core/support/config.rs)
- [`src/core/support/config/versioned_config.rs`](../../src/core/support/config/versioned_config.rs)
- [`src/core/support/preset_config.rs`](../../src/core/support/preset_config.rs)
- [`src/core/support/preset_config/{legacy,versioned}_preset_config.rs`](../../src/core/support/preset_config/)
- [`src/core/support/device_name.rs`](../../src/core/support/device_name.rs)

## Public surface

- `struct Config` — top-level user config (default device binding).
- `struct PresetConfig` — named height presets.
- `fn name_matches_filter(name, filter)` — case-insensitive contains.
- `fn display_name_or_unnamed(name)` — `"(unnamed)"` for empty BLE names.

## Versioning

Both `Config` and `PresetConfig` are loaded through a `VersionedConfig`
envelope (`{ "version": N, "data": … }`). The `version` field allows
forward-compatible schema evolution:

- `CONFIG_SCHEMA_VERSION = 2`
- `PRESET_SCHEMA_VERSION = 1`

Legacy preset files are migrated by `LegacyPresetConfig` on first read.

## Depends on

- `dirs` (platform paths).
- `serde` + `serde_json`.
- [`core::model::DeviceBinding`](./core-model.md).

## Used by

- [`commands::scan`](./commands-scan.md) — saves selected binding.
- [`commands::preset`](./commands-preset.md) — preset CRUD.
- [`main.rs`](./main.md) — initial config load.

## Notes

- Bumping a schema version requires writing a migration in the
  `versioned_*_config.rs` file. Do **not** silently change field names.
- Empty/missing files are treated as defaults — first run never errors.
