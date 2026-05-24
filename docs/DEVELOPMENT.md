# deskup development guide

This document focuses on developing and releasing the CLI itself.

**Where to read next:**

- [Architecture overview & C4 diagrams](./architecture.md) — start here.
- [Component reference](./components/README.md) — one page per component.
- [Extending deskup](./EXTENDING.md) — add a new desk plugin.
- [Maintaining deskup](./MAINTAINING.md) — deps, CI, releases, security.
- [Protocol internals](./protocol/aoke/README.md) and [reverse-engineering methodology](./protocol/methodology.md).

---

## Project structure

```text
deskup/
├── src/
│   ├── main.rs                 # CLI entry point and command dispatch
│   ├── bluetooth/              # BLE adapter management and device discovery
│   ├── desk.rs                 # High-level desk service (connect/move/status/stop/disconnect)
│   ├── config.rs               # Persistent config (default device)
│   ├── protocol/
│   │   └── frames.rs           # BLE frame encoding/decoding + unit tests
│   └── command/
│       ├── scan.rs             # `deskup scan`
│       ├── height.rs           # `deskup height <CM>`
│       ├── height_util.rs      # shared movement/progress utilities
│       ├── preset.rs           # `deskup preset {save|go|list|delete}`
│       └── status.rs           # `deskup status`
├── .github/workflows/
│   ├── ci.yml                  # fmt + clippy + test + build
│   └── release.yml             # multi-platform tagged releases + checksum assets
├── docs/
│   ├── protocol/
│   │   ├── README.md
│   │   ├── methodology.md
│   │   └── aoke/
│   │       ├── README.md       # canonical AOKE protocol spec
│   │       ├── quickref.md
│   │       └── captures/       # dated capture-session findings
│   └── RELEASE.md
└── Cargo.toml
```

---

## Local development workflow

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo test
cargo build
```

Enable repository-managed git hooks once per clone:

```bash
git config core.hooksPath .githooks
```

After setup, `git push` automatically runs the same lint checks as CI.

Linux requirements for BLE builds:

```bash
sudo apt-get install -y libdbus-1-dev pkg-config
```

---

## CLI command surface

```text
deskup scan
deskup height <CM>
deskup preset save <NAME> <CM>
deskup preset go <NAME>
deskup preset list
deskup preset delete <NAME>
deskup status
```

Notes:
- `--device` is optional and overrides saved config for the current command.
- Presets are local named entries, stored on disk, and resolved to absolute-height commands.
- A stop frame is sent during disconnect; there is no dedicated `stop` CLI subcommand.

---

## Release workflow

See `docs/RELEASE.md` for versioning, changelog updates, tagging, and release artifact flow.
For production GA pass/fail criteria and required approvals, see `docs/GA_READINESS_GATE.md`.
