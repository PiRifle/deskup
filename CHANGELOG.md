# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-05-24

### Added
- Initial release.
- Scan for AOKE Bluetooth desks.
- Set desk height to precise measurements in centimeters.
- Save and recall height presets (1–4).
- Query current desk status and height.
- Progress feedback during desk movement.
- Graceful interruption with Ctrl+C.
- Cross-platform support (Linux, macOS, Windows).
- Persistent configuration storage.
- Verbose logging options.
- `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, pull-request template, and Dependabot configuration for `cargo` and `github-actions` ecosystems.
- README status badges (CI, security audit, license, Rust version) and a proper License section.
- `rust-version` field in `Cargo.toml` to enforce MSRV.
- Architecture documentation: `docs/architecture.md` with C4 diagrams (Context, Container, Component) and a per-component reference under `docs/components/`.
- `docs/EXTENDING.md` (new-plugin guide) and `docs/MAINTAINING.md` (maintainer guide).
- Research-style protocol documentation layout under `docs/protocol/` with per-vendor folders, dated capture sessions, and a vendor-agnostic methodology guide.
- Opt-in gate for synthetic debug plugins. The debug scanner is hidden from all device enumeration by default; enable it with the global `--enable-debug-devices` flag or `DESKUP_ENABLE_DEBUG_DEVICES=1`. Saved debug bindings and `--device debug-*` invocations produce an explicit "pass --enable-debug-devices" error instead of silently failing through the BLE path.

### Changed
- Hardened BLE connection path by removing blocking lookup during async scan/connect.
- Added input validation for height values (finite, positive, and representable on wire format).
- Aligned project metadata and documentation with current repository URLs and CLI command surface.
- Bumped MSRV to Rust 1.86 and upgraded `ratatui` to 0.30 and `crossterm` to 0.29, clearing `RUSTSEC-2024-0436` and `RUSTSEC-2026-0002`.
- Cached the plugin registry behind a `OnceLock` and pre-instantiate scanner/protocol metadata once per `RealtimeDeskScanner`, eliminating per-poll registry rebuilds and per-peripheral scanner re-instantiation in the live scan loop.

### Notes
- Reverse engineered from the Ergomate app and AOKE desk protocol.
- Experimental research project.
- No warranty or official support.

[Unreleased]: https://github.com/PiRifle/deskup/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/PiRifle/deskup/releases/tag/v0.1.0
