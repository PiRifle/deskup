# Contributing to deskup

Thanks for your interest in improving deskup! Whether you're reverse-engineering a
new desk protocol, fixing bugs, or improving the plugin framework, contributions
are welcome.

## Code of Conduct

This project follows the [Contributor Covenant Code of Conduct](./CODE_OF_CONDUCT.md).
By participating you agree to uphold its terms.

## Getting started

1. Fork the repository and create a feature branch:
   ```bash
   git checkout -b feat/<short-description>
   ```
2. Install prerequisites:
   - Rust 1.86+ (`rustup toolchain install stable`)
   - On Linux: `sudo apt-get install libdbus-1-dev pkg-config`
3. Build and test:
   ```bash
   cargo build
   cargo test
   ```

See [`docs/DEVELOPMENT.md`](./docs/DEVELOPMENT.md) for the full developer guide
and [`docs/plugin-authoring.md`](./docs/plugin-authoring.md) for adding new desks.

## Before you open a PR

Run the same checks CI runs:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

If you touch dependencies, also run:

```bash
cargo audit
```

## Commit and PR conventions

- Keep commits focused and use clear messages (imperative mood: "Add scanner for
  vendor X", not "Added").
- Reference issues in the PR body (`Fixes #123`) when applicable.
- Update `CHANGELOG.md` under `## [Unreleased]` for user-facing changes.
- For new desk support, include a brief reverse-engineering note (capture
  source, protocol summary) under `docs/`.

## Reporting issues

- Bugs: use the **Bug report** issue template and include OS, adapter, desk
  model, and logs (`RUST_LOG=debug deskup ...`).
- Security: do **not** open a public issue. Follow [`SECURITY.md`](./SECURITY.md).

## Adding a new desk plugin

1. Create `src/plugins/<vendor>/` with a `mod.rs` exposing a `register()` fn.
2. Implement the `Scanner` and `DeskProtocol` contracts from `src/device/`.
3. Add tests and a short protocol note under `docs/`.
4. The `build.rs` registry generator picks the plugin up automatically.

See `src/plugins/aoke/` as the reference implementation.

## License

By contributing, you agree that your contributions will be licensed under the
[MIT License](./LICENSE).
