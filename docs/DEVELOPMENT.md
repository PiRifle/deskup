# ergomate-cli development guide

This document focuses on developing and releasing the CLI itself.
For protocol internals and capture findings, see `docs/protocol.md` and
`docs/reverse_engineering.md`.

---

## Project structure

```text
ergomate-cli/
├── src/
│   ├── main.rs                 # CLI entry point and command dispatch
│   ├── bluetooth/              # BLE adapter management and device discovery
│   ├── desk.rs                 # High-level desk service (connect/move/status/stop/disconnect)
│   ├── config.rs               # Persistent config (default device)
│   ├── protocol/
│   │   └── frames.rs           # BLE frame encoding/decoding + unit tests
│   └── command/
│       ├── scan.rs             # `ergomate scan`
│       ├── height.rs           # `ergomate height <CM>`
│       ├── height_util.rs      # shared movement/progress utilities
│       ├── preset.rs           # `ergomate preset {save|go|list|delete}`
│       └── status.rs           # `ergomate status`
├── .github/workflows/
│   ├── ci.yml                  # fmt + clippy + test + build
│   └── release.yml             # multi-platform tagged releases + checksum assets
├── docs/
│   ├── protocol.md
│   ├── reverse_engineering.md
│   └── RELEASE.md
└── Cargo.toml
```

---

## Local development workflow

```bash
cargo fmt -- --check
cargo clippy -- -D warnings
cargo test
cargo build
```

Linux requirements for BLE builds:

```bash
sudo apt-get install -y libdbus-1-dev pkg-config
```

---

## CLI command surface

```text
ergomate scan
ergomate height <CM>
ergomate preset save <NAME> <CM>
ergomate preset go <NAME>
ergomate preset list
ergomate preset delete <NAME>
ergomate status
```

Notes:
- `--device` is optional and overrides saved config for the current command.
- Presets are local named entries, stored on disk, and resolved to absolute-height commands.
- A stop frame is sent during disconnect; there is no dedicated `stop` CLI subcommand.

---

## Release workflow

See `docs/RELEASE.md` for versioning, changelog updates, tagging, and release artifact flow.
For production GA pass/fail criteria and required approvals, see `docs/GA_READINESS_GATE.md`.
