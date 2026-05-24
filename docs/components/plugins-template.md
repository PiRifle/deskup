# `plugins::_template` — new-vendor skeleton

## Purpose

Empty scaffold copied as the starting point for a new desk family. Skipped by
[`build.rs`](./build-script.md) because its folder name starts with `_`.

## Source

- [`src/plugins/_template/mod.rs`](../../src/plugins/_template/mod.rs)
- [`src/plugins/_template/scanners/mod.rs`](../../src/plugins/_template/scanners/mod.rs)
- [`src/plugins/_template/protocols/mod.rs`](../../src/plugins/_template/protocols/mod.rs)
- [`src/plugins/_template/handlers/mod.rs`](../../src/plugins/_template/handlers/mod.rs)
- [`src/plugins/_template/support/mod.rs`](../../src/plugins/_template/support/mod.rs)

## How to use it

```bash
cp -r src/plugins/_template src/plugins/<vendor>
```

Then implement the four sub-modules following [EXTENDING.md](../EXTENDING.md).

## Notes

- Do **not** delete the template — it doubles as compile-checked documentation
  of the required layout.
- Keep the template in sync with the contracts in
  [`core::contracts`](./core-contracts.md); if a trait gains a method, update
  the template's example signatures too.
