# AGENTS.md

Operational guide for AI coding agents working in this repository. This is the
**first thing a new agent session should read**. It documents the project's
contracts, workflows, and guard rails so you can be productive immediately
without re-deriving them.

For task-specific prompt templates (protocol reverse engineering, plugin
authoring) see [`docs/agents.md`](./docs/agents.md). For human contributor
docs see [`CONTRIBUTING.md`](./CONTRIBUTING.md) and
[`docs/DEVELOPMENT.md`](./docs/DEVELOPMENT.md).

---

## 1. Project at a glance

- **What**: `deskup` — Rust CLI + plugin framework that controls
  Bluetooth-LE standing desks. Ships with an AOKE plugin and a debug
  plugin; designed to grow to other vendors.
- **Crate**: `deskup` (binary), edition 2021, **MSRV 1.86**.
- **License**: MIT. Legal stance and clean-room interop justification:
  [`NOTICE.md`](./NOTICE.md).
- **Distribution**: GitHub Releases only (no crates.io, no funding config).
  v0.1.0 is the first release; 5 platform binaries + SHA256 sums.

### Repo layout

```
src/
  main.rs            -- CLI entry; clap-derive
  commands/          -- subcommands: height, preset, scan, status
  core/              -- contracts, discovery, model, registry, session,
                        support, transports (BLE)
  plugins/
    aoke/            -- AOKE protocol implementation (reference plugin)
    debug/           -- diagnostic plugin (gated: see "debug devices" rule)
    _template/       -- scaffold for new vendor plugins
docs/
  architecture.md          -- C4-style overview
  components/              -- per-component design docs
  protocol/<vendor>/       -- clean-room protocol research notes
  DEVELOPMENT.md           -- human-facing dev guide
  EXTENDING.md             -- how to add a new plugin
  MAINTAINING.md           -- release process & repo upkeep
  RELEASE.md               -- release checklist
  GA_READINESS_GATE.md     -- pre-1.0 gate criteria
  agents.md                -- task-specific agent prompt templates
.github/workflows/
  ci.yml         -- fmt + clippy + test on push/PR
  security.yml   -- cargo-audit on push/PR/schedule
  release.yml    -- 5-platform matrix triggered by `v*` tag
.githooks/pre-push      -- enforced fmt + clippy locally
Cross.toml              -- aarch64 cross-build config (libdbus-1-dev:arm64)
captures/, capture/     -- LOCAL ONLY; gitignored; never commit
research/               -- LOCAL ONLY scratchpad; never commit raw vendor data
```

---

## 2. Hard rules (do not violate)

1. **Never commit capture data.** `captures/**` is gitignored. Raw `.pcap`,
   `.pcapng`, `.btsnoop`, `.csv`, `.log` files must never enter git. The
   history was force-rewritten once to remove leaked captures — do not
   re-introduce them. If you must reference observations, transcribe the
   relevant bytes into a `docs/protocol/<vendor>/` markdown table.
2. **Never commit vendor materials.** No firmware blobs, no decompiled
   binaries, no copy-pasted vendor app source, no documents marked
   confidential. See [`NOTICE.md`](./NOTICE.md) §"No redistribution".
3. **Never push directly to `main`.** It is protected by ruleset
   `protect-main` (PR + maintainer approval required). All changes go via
   a PR. Admin bypass exists (`gh pr merge --admin`) but every change must
   still be on a branch and merged through a PR for auditability.
4. **Never disable the pre-push hook.** `.githooks/pre-push` runs
   `cargo fmt --check` and `cargo clippy --all-targets --locked -- -D warnings`.
   It is wired via `core.hooksPath = .githooks` (committed). If it fails,
   fix the code, do not bypass with `--no-verify`.
5. **Never enable debug plugin/devices by default.** The `debug` plugin
   and debug-only device handlers must remain opt-in (CLI flag /
   environment variable). Production scans should not surface them.
6. **Never weaken the `cargo clippy ... -D warnings` invocation** in CI or
   in the hook. Fix the warning instead.
7. **Never bump `rust-version` (MSRV) without verifying the release matrix
   still builds.** MSRV is 1.86; the GitHub Actions matrix uses
   `dtolnay/rust-toolchain@stable` which floats — keep an eye on it if
   you raise MSRV.

---

## 3. Daily commands

All commands assume cwd is the repo root.

```bash
# Build (debug)
cargo build

# Build release for host
cargo build --locked --release

# Run the CLI
cargo run -- scan
cargo run -- status
cargo run -- height set 110

# Format check (what the hook runs)
cargo fmt --all -- --check

# Auto-format
cargo fmt --all

# Lint (what the hook + CI run; -D warnings is mandatory)
cargo clippy --all-targets --locked -- -D warnings

# Tests
cargo test --locked

# Cross-compile aarch64 Linux (matches release.yml job)
cross build --locked --release --target aarch64-unknown-linux-gnu
# Requires Docker and `cargo install cross --locked`.
# Cross.toml installs libdbus-1-dev:arm64 inside the cross container.

# Security audit (what security.yml runs)
cargo audit

# Local CI dry-run with act (validates workflow YAML + steps)
act --list
act -n -W .github/workflows/ci.yml
act -n -W .github/workflows/release.yml \
    -P ubuntu-latest=catthehacker/ubuntu:act-latest \
    -P windows-latest=catthehacker/ubuntu:act-latest
act -n -W .github/workflows/security.yml
# macOS matrix entries are skipped by act (no macOS image). Validate those
# only on the real GitHub runners.

# Secret scan (run before any history-rewriting work)
gitleaks detect --source .            # working tree
gitleaks git                          # full pack history
```

---

## 4. Branching, commits, PRs

- **Default branch**: `main`. Protected.
- **Branch naming**: kebab-case, scoped prefix matching the change kind:
  - `ci/<short-desc>` — CI / GitHub Actions / build infra
  - `docs/<short-desc>` — docs only
  - `feat/<short-desc>` — user-visible features
  - `fix/<short-desc>` — bug fixes
  - `refactor/<short-desc>`, `deps/<short-desc>`, `release/<vX.Y.Z>`
- **Commits**: Conventional Commits (`type(scope): subject`). Example
  scopes seen in history: `release`, `ci(release)`, `docs(protocol)`,
  `refactor(scanner)`, `docs(security)`, `deps(deps)`.
- **Co-author trailer (mandatory when an agent contributes)**:
  ```
  Co-authored-by: Copilot <223556219+Copilot@users.noreply.github.com>
  ```
- **Merge strategy**: **squash** (`gh pr merge <n> --squash --admin`).
  Linear history. No merge commits on `main` except via squash.

### Standard "land a change" loop

```bash
git checkout -b <type>/<slug>
# ... edits ...
cargo fmt --all
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
git add -A
git commit -m "type(scope): subject

Body explaining the why.

Co-authored-by: Copilot <223556219+Copilot@users.noreply.github.com>"
git push -u origin <type>/<slug>      # pre-push hook runs fmt+clippy
gh pr create --title "..." --body "..." --base main
gh pr merge <pr-number> --squash --admin
git checkout main && git pull --ff-only
```

---

## 5. Release workflow

Triggered by pushing a `v*` tag. Currently builds 5 targets:
`x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` (via `cross`),
`x86_64-apple-darwin`, `aarch64-apple-darwin`, `x86_64-pc-windows-msvc`.
Produces per-asset `.sha256` files and an aggregate `SHA256SUMS`.

### Cutting a release

1. Update `CHANGELOG.md` (add the new version section, roll
   `[Unreleased]`).
2. Bump `version` in `Cargo.toml`. Run `cargo build` to refresh
   `Cargo.lock`.
3. Open a `release/vX.Y.Z` PR. Merge via squash.
4. Tag on the resulting `main` commit:
   ```bash
   git pull --ff-only
   git tag -a vX.Y.Z -m "deskup vX.Y.Z"
   git push origin vX.Y.Z
   ```
5. Watch the run: `gh run watch <id> --exit-status`.
6. Verify: `gh release view vX.Y.Z --json assets` shows
   5 archives + 5 `.sha256` files + `SHA256SUMS`.

### Re-rolling a tag (only when a release run failed)

```bash
gh release delete vX.Y.Z --yes --cleanup-tag   # if a partial release exists
git tag -d vX.Y.Z
git push origin :refs/tags/vX.Y.Z
git tag -a vX.Y.Z <new-sha> -m "deskup vX.Y.Z"
git push origin vX.Y.Z
```

### Known release-workflow gotchas (fixed; do not regress)

- **aarch64 Linux**: `libdbus-sys` cannot cross-compile under bare
  `cargo`. Build uses `cross-rs/cross` with [`Cross.toml`](./Cross.toml),
  which installs `libdbus-1-dev:arm64` + `pkg-config` inside the cross
  image and passes `PKG_CONFIG_ALLOW_CROSS=1`.
- **Windows bash steps**: when a step has `shell: bash` on
  `windows-latest`, **quote every Windows path** and prefer
  `"${GITHUB_WORKSPACE}"` over `${{ github.workspace }}`. Unquoted
  backslashes (`D:\a\…`) are eaten by bash.
- **Linux native steps**: keep `Install Linux dependencies (native build)`
  gated on `runner.os == 'Linux' && matrix.use_cross == false`. Every
  matrix entry must explicitly set `use_cross: false` or `true`
  (omitting it makes the gate evaluate `null == false`, which is falsy).

---

## 6. Plugin architecture (one-paragraph orientation)

Plugins live in `src/plugins/<vendor>/` and register themselves with the
core registry (see `src/core/registry/`). A plugin provides: protocol
contract impl, scanner, transport binding (BLE GATT today), and command
handlers. The reference is `src/plugins/aoke/`. To add a new vendor,
copy `src/plugins/_template/`, fill the protocol module, and register.
Detailed walkthrough: [`docs/EXTENDING.md`](./docs/EXTENDING.md).

The scanner caches the plugin registry and resolves protocol+transport
automatically. Debug-only devices/plugins are gated behind an explicit
opt-in (CLI flag); do not surface them in default scans.

---

## 7. Protocol research workflow

Raw observations stay **local** in `captures/` (gitignored). Distilled,
human-readable findings are committed to
`docs/protocol/<vendor>/README.md` (and supporting files) — byte maps,
UUIDs, command tables, framing rules. Never paste raw vendor PDFs;
re-state findings in your own words and credit the methodology
("clean-room observation of public BLE traffic from a lawfully-owned
unit").

Task-specific prompt templates for the parsing/extraction phase:
[`docs/agents.md`](./docs/agents.md).

---

## 8. Verification checklist before declaring a task done

- [ ] `cargo fmt --all -- --check` clean
- [ ] `cargo clippy --all-targets --locked -- -D warnings` clean
- [ ] `cargo test --locked` passes
- [ ] If touching workflows: `act -n -W .github/workflows/<file>` succeeds
- [ ] If touching release flow: the `v*` tag triggers all 5 build jobs
      + `Create Release`, and the resulting release page lists 11 assets
- [ ] If rewriting history or handling captures: `gitleaks git` is clean
- [ ] Pre-push hook ran (do not skip with `--no-verify`)
- [ ] Branch protection respected (changes went through a PR)
- [ ] Conventional Commit subject + `Co-authored-by: Copilot` trailer

---

## 9. Tooling versions known to work

- Rust stable ≥ 1.86 (MSRV)
- `cross` 0.2.5
- `act` 0.2.88 with Docker 29.x
- `gitleaks` 8.21.x
- `gh` CLI (any recent)
- GitHub Actions: `dtolnay/rust-toolchain@stable`,
  `Swatinem/rust-cache@v2`, `actions/checkout@v6`,
  `actions/upload-artifact@v7`, `actions/download-artifact@v8`,
  `softprops/action-gh-release@v3`, `taiki-e/install-action@v2`.
  Do not downgrade without reason.

---

## 10. When in doubt

- Architecture / why something exists: [`docs/architecture.md`](./docs/architecture.md)
- Adding a plugin: [`docs/EXTENDING.md`](./docs/EXTENDING.md)
- Releasing: [`docs/RELEASE.md`](./docs/RELEASE.md)
- Maintainer chores: [`docs/MAINTAINING.md`](./docs/MAINTAINING.md)
- Pre-1.0 gate: [`docs/GA_READINESS_GATE.md`](./docs/GA_READINESS_GATE.md)
- Legal posture: [`NOTICE.md`](./NOTICE.md)
- Security policy: [`SECURITY.md`](./SECURITY.md)

If a workflow you need is not documented here or in `docs/`, prefer
extending this file in the same PR rather than improvising silently.
