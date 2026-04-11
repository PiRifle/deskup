# Release Guide

This document explains how to create a new release of ergomate-cli.

Before approving a production GA release, complete and sign off
`docs/GA_READINESS_GATE.md`.

## Prerequisites

- Maintainer access to the repository
- Git configured with push access
- All changes merged to `main` branch
- Tests passing on CI

## Release Process

### 1. Update Version

Update the version number in `Cargo.toml`:

```toml
[package]
version = "0.2.0"  # Update this
```

### 2. Update Changelog

Edit `CHANGELOG.md`:

- Move items from `[Unreleased]` to a new version section
- Add the release date
- Create a new empty `[Unreleased]` section

Example:

```markdown
## [Unreleased]

## [0.2.0] - 2026-04-15

### Added
- New feature X
- New feature Y

### Fixed
- Bug fix Z
```

### 3. Commit and Push

```bash
git add Cargo.toml CHANGELOG.md
git commit -m "Bump version to 0.2.0

Co-authored-by: Copilot <223556219+Copilot@users.noreply.github.com>"
git push origin main
```

### 4. Create and Push Tag

```bash
git tag -a v0.2.0 -m "Release v0.2.0"
git push origin v0.2.0
```

### 5. GitHub Actions Builds Release

The release workflow (`.github/workflows/release.yml`) will automatically:

1. Build binaries for all supported platforms:
   - Linux (x86_64, ARM64)
   - macOS (Intel, Apple Silicon)
   - Windows (x86_64)

2. Create a GitHub Release with:
   - Auto-generated release notes
   - Platform archives attached:
     - `ergomate-linux-x86_64.tar.gz`
     - `ergomate-linux-aarch64.tar.gz`
     - `ergomate-macos-x86_64.tar.gz`
     - `ergomate-macos-aarch64.tar.gz`
     - `ergomate-windows-x86_64.zip`
   - SHA256 checksum assets:
     - `SHA256SUMS` (combined manifest for all archives)
     - `<archive>.sha256` for each archive above

3. The release will appear at: `https://github.com/PiRifle/ergomate-cli/releases`

### 6. Verify Release

After the GitHub Actions workflow completes (5-10 minutes):

1. Go to the Releases page
2. Verify all five platform archives are attached
3. Verify checksum assets are attached (`SHA256SUMS` and all `.sha256` files)
4. Download assets and verify checksums:
   ```bash
   sha256sum -c SHA256SUMS
   ```
5. Test download and extraction on at least one platform
6. Edit the release notes if needed

## Hotfix Release

For urgent fixes:

```bash
# Create hotfix branch from tag
git checkout -b hotfix/0.2.1 v0.2.0

# Make your fix
git add .
git commit -m "Fix critical bug

Co-authored-by: Copilot <223556219+Copilot@users.noreply.github.com>"

# Update version and changelog
# Then tag and push
git tag -a v0.2.1 -m "Hotfix v0.2.1"
git push origin v0.2.1

# Merge back to main
git checkout main
git merge hotfix/0.2.1
git push origin main
```

## Manual Release (if needed)

If GitHub Actions fails, you can build and release manually:

```bash
# Build for your platform
cargo build --locked --release

# The binary will be at:
# target/release/ergomate (Unix)
# target/release/ergomate.exe (Windows)

# Package it
cd target/release
tar czf ergomate-linux-x86_64.tar.gz ergomate
# or for Windows: 7z a ergomate-windows-x86_64.zip ergomate.exe

# Generate checksums
rm -f SHA256SUMS
for archive in *.tar.gz *.zip; do
  [ -f "$archive" ] || continue
  sha256sum "$archive" > "${archive}.sha256"
  cat "${archive}.sha256" >> SHA256SUMS
done

# Create release manually on GitHub and upload archive + .sha256 + SHA256SUMS
```

## Version Numbering

We follow [Semantic Versioning](https://semver.org/):

- **Major (1.0.0)**: Breaking changes, incompatible API changes
- **Minor (0.1.0)**: New features, backwards compatible
- **Patch (0.0.1)**: Bug fixes, backwards compatible

Since this is a CLI tool (not a library), consider:
- Configuration format changes = breaking
- New commands/flags = minor
- Bug fixes = patch
