# `build.rs` — plugin auto-discovery

## Purpose

Scans `src/plugins/` at build time and generates a `register_generated_plugins`
function that registers every vendor folder with the runtime
[`PluginRegistry`](./core-registry.md). This means adding a plugin requires
**no edits** to `src/plugins/mod.rs`.

## Source

- [`build.rs`](../../build.rs)
- Output (generated): `target/.../plugin_registry_gen.rs`

## Behaviour

1. Emits `cargo:rerun-if-changed=src/plugins` so the script reruns when
   plugin folders change.
2. Enumerates direct children of `src/plugins/`.
3. Skips entries that are not directories, that start with `_`
   (e.g. `_template`), or that lack a `mod.rs`.
4. Validates each remaining folder name is a valid Rust identifier
   (`is_valid_rust_ident`); panics if not.
5. Sorts the list and writes one `crate::plugins::<vendor>::register(registry)`
   call per vendor into the generated file.

## Public surface

None — pure build-time codegen.

## Depends on

- Standard library only.

## Used by

- [`src/core/registry`](./core-registry.md) `include!`s the generated file at
  compile time.

## Notes

- The generated file is a stable contract: every plugin must expose
  `pub fn register(registry: &mut PluginRegistry)` in its `mod.rs`.
- Folder names starting with `_` are reserved for non-registered helpers like
  `_template`.
- The build script intentionally **panics** on invalid identifiers — failing
  loud at build time beats a confusing link-time error later.
