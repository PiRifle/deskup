<img src="./assets/branding/logo.svg" alt="deskup" width="120">

# deskup

[![CI](https://github.com/PiRifle/deskup/actions/workflows/ci.yml/badge.svg)](https://github.com/PiRifle/deskup/actions/workflows/ci.yml)
[![Security audit](https://github.com/PiRifle/deskup/actions/workflows/security.yml/badge.svg)](https://github.com/PiRifle/deskup/actions/workflows/security.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](./LICENSE)
[![Rust 1.86+](https://img.shields.io/badge/rust-1.86%2B-orange.svg)](https://www.rust-lang.org)

A modular desk control framework built on protocol reverse engineering and AI-driven vibecoding. Deskup enables seamless integration with multiple standing desk manufacturers through an extensible plugin architecture, starting with AOKE and expanding to support any desk with a discoverable protocol.

## What is deskup?

Deskup is not just another AOKE desk controller—it's a framework. At its core, it's a command-line interface paired with a plugin system that lets you add support for new desk models and manufacturers by implementing a simple protocol contract.

The project originated as an experimental approach to AI vibecoding and hardware protocol reverse engineering, starting with AOKE standing desks. What emerged is a reusable architecture that abstracts away the complexity of Bluetooth communication, device discovery, and protocol handling.

## Features

- **Desk Control Framework**: Unified CLI for controlling multiple desk types
- **Plugin Architecture**: Add support for new desk models without modifying core code
- **Bluetooth Discovery**: Automatic device scanning and smart device detection
- **Preset Management**: Save and recall custom height configurations
- **Protocol Agnostic**: Build protocol handlers for any desk with a reverse-engineered or documented communication spec
- **Cross-Platform**: Linux, macOS, and Windows support

## Getting Started

### Installation

Build from source:

```bash
cargo install --path .
```

### Basic Usage

Scan for available desks:

```bash
deskup scan
```

Control desk height:

```bash
deskup height <TARGET_HEIGHT_CM>
```

Save and load presets:

```bash
deskup preset save 1 120    # Save position 1 at 120cm
deskup preset go 1          # Move to saved preset
```

Get current desk position:

```bash
deskup position
```

### Global flags

| Flag | Env var | What it does |
| --- | --- | --- |
| `--verbose` | — | Increases log verbosity for any sub-command. |
| `--enable-debug-devices` | `DESKUP_ENABLE_DEBUG_DEVICES=1` | Unlocks plugins marked opt-in (currently just the synthetic `debug` desk used for tests). Must come before *or* after the sub-command. |
| `--device <id-or-name>` | — | Overrides the saved default device for a single invocation. |

Both flags are global — `deskup status --verbose` and `deskup --verbose status` are equivalent.

## Architecture

For an end-to-end overview with C4 diagrams (System Context, Container, Component) and request flows, see [`docs/architecture.md`](./docs/architecture.md). Every module has a one-page reference in [`docs/components/`](./docs/components/README.md).

### Core Components

- **CLI Layer** (`src/commands/`): User-facing command interface
- **Runtime Core** (`src/core/`): Device orchestration and communication pipeline
- **Device Abstraction** (`src/device/`): Protocol-agnostic contracts for desk interaction
- **Plugin System** (`src/plugins/`): Extensible registry for desk type implementations

### Creating a Plugin

A minimal plugin requires:

1. **Device Detection** - Scanner to identify desks on BLE advertisements
2. **Protocol Handler** - Message encoding/decoding for the specific protocol
3. **GATT Binding** - Characteristic mapping for read/write/notify operations

```rust
// plugins/your_desk/mod.rs
pub fn register(registry: &mut Registry) {
    registry.register_scanner(YourDeskScanner::new());
    registry.register_protocol(YourDeskProtocol::new());
}
```

See `src/plugins/aoke/` for a complete example.

## Project Philosophy

Deskup embodies a philosophy of practical reverse engineering and extensibility:

- **Vibecoding**: Rapid prototyping through experimentation and iteration
- **Protocol First**: Understand the communication layer, then abstract it
- **Plugin Over Patch**: New desk support means new plugins, never core modifications
- **Batteries Included**: AOKE support out of the box with a clear example for others

## Development

### Requirements

- Rust 1.86+ (see `rust-version` in `Cargo.toml`)
- Linux/macOS/Windows with Bluetooth support

### Building

```bash
cargo build --release
```

### Testing

```bash
cargo test
```

### Code Quality

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo test
```

Enable repository hooks once per clone to run lint checks automatically before push:

```bash
git config core.hooksPath .githooks
```

## Supported Desks

- **AOKE** (BLT_*) - Full control and preset management

### Coming Soon

Contributions welcome! To add support for a new desk:

1. Create a new plugin directory under `src/plugins/`
2. Implement the `Scanner` and `DeskProtocol` contracts
3. Submit a PR with documentation of your reverse engineering process

## Security

See [SECURITY.md](./SECURITY.md) for security policies and incident reporting.

## License

This project is licensed under the [MIT License](./LICENSE).

## Legal notice

This is an independent third-party project and is **not affiliated with,
endorsed by, or sponsored by AOKE** or any other desk manufacturer. All
trademarks are the property of their respective owners. Protocol details
were obtained through clean-room observation of publicly broadcast
Bluetooth Low Energy traffic, for the sole purpose of interoperability,
as permitted by Articles 5(3) and 6 of EU Directive 2009/24/EC. See
[NOTICE.md](./NOTICE.md) for the full statement.

## Contributing

Contributions are welcome! Whether you're reverse-engineering a new desk protocol, improving the plugin system, or fixing bugs — start with [CONTRIBUTING.md](./CONTRIBUTING.md) and [docs/DEVELOPMENT.md](./docs/DEVELOPMENT.md). All participants are expected to follow the [Code of Conduct](./CODE_OF_CONDUCT.md).

## Acknowledgments

This project is an exploration of practical AI-assisted vibecoding and protocol reverse engineering. It started as an AOKE controller and evolved into a framework.
