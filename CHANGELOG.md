# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed
- Hardened BLE connection path by removing blocking lookup during async scan/connect.
- Added input validation for height values (finite, positive, and representable on wire format).
- Aligned project metadata and documentation with current repository URLs and CLI command surface.

## [0.1.0] - TBD

### Added
- Initial release
- Scan for AOKE Bluetooth desks
- Set desk height to precise measurements in centimeters
- Save and recall height presets (1-4)
- Query current desk status and height
- Progress feedback during desk movement
- Graceful interruption with Ctrl+C
- Cross-platform support (Linux, macOS, Windows)
- Persistent configuration storage
- Verbose logging options

### Notes
- Reverse engineered from Ergomate app and AOKE desk protocol
- Experimental research project
- No warranty or official support

[Unreleased]: https://github.com/PiRifle/ergomate-cli/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/PiRifle/ergomate-cli/releases/tag/v0.1.0
