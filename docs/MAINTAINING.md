# Maintaining deskup

This guide is for repository maintainers: dependency upkeep, CI, security
response, releases, and version policy. For contributor-facing instructions see
[CONTRIBUTING.md](../CONTRIBUTING.md) and [DEVELOPMENT.md](./DEVELOPMENT.md).

---

## 1. Toolchain & MSRV

- The minimum supported Rust version (MSRV) is declared in
  [`Cargo.toml`](../Cargo.toml) via `rust-version`.
- CI uses `dtolnay/rust-toolchain@stable`. The MSRV must be **≤** the current
  stable; do not pin CI to an older toolchain.
- When bumping MSRV:
  1. Update `rust-version` in `Cargo.toml`.
  2. Update the Rust version badge and "Requirements" section in `README.md`.
  3. Update `CONTRIBUTING.md` and `docs/DEVELOPMENT.md`.
  4. Note the bump in `CHANGELOG.md` under `## [Unreleased]`.
  5. MSRV bumps are user-visible: at least a **minor** version bump.

---

## 2. Dependency management

### 2.1 Direct dependencies

All direct deps live in `[dependencies]` in `Cargo.toml` with a comment
describing why each is needed. When adding a new direct dependency:

1. Prefer crates with active maintenance and a permissive license
   (MIT/Apache-2.0).
2. Add a one-line `# why this crate` comment above the entry.
3. Pin to a **caret minor** (`"0.x"`) for pre-1.0 crates, **caret major**
   (`"1"`) once they're stable.
4. Avoid enabling default features when only a subset is needed (`ratatui` is
   the canonical example).
5. Justify the addition in the PR — bundle size and supply-chain risk both
   matter.

### 2.2 Automated updates

[`.github/dependabot.yml`](../.github/dependabot.yml) opens weekly PRs for the
`cargo` and `github-actions` ecosystems. Review checklist:

- CI is green (test on 3 OSes, clippy, audit).
- Changelog of the updated crate has no behaviour changes affecting our usage.
- If the bump crosses a major version, scan its release notes and update our
  code if needed before merging.
- Group trivial patch bumps in batches when convenient; merge majors one at a
  time.

### 2.3 Auditing manually

```bash
cargo install cargo-audit --locked     # one-time
cargo audit                            # check advisories
cargo update --dry-run                 # see what would update
cargo tree -d                          # find duplicate transitive versions
```

---

## 3. Security

### 3.1 Vulnerability reports

See [`SECURITY.md`](../SECURITY.md). Acknowledge within 72 hours; aim to
publish a fix or mitigation within 30 days of confirmation.

### 3.2 Advisory workflow

The [`security.yml`](../.github/workflows/security.yml) workflow runs
`cargo audit` on push, PR, and weekly schedule.

When a new advisory fires:

1. **Reachability**: determine whether deskup's code path actually triggers
   the issue. Most ratatui-pulled advisories don't, for example.
2. **Direct fix**: bump the direct dep that pulls the vulnerable transitive,
   if a fixed version exists.
3. **Transitive override**: if needed, pin the transitive via `[patch]` or
   `cargo update -p <crate> --precise <version>`.
4. **Last resort — ignore list**: add the RUSTSEC ID to the `ignore:` field in
   `security.yml` *and* document it in `SECURITY.md` with rationale and
   planned removal date.

The ignore list should always be empty in a healthy state — every entry is
technical debt.

---

## 4. CI

Three workflows, all under `.github/workflows/`:

| Workflow      | Trigger                              | Purpose                                                   |
| ------------- | ------------------------------------ | --------------------------------------------------------- |
| `ci.yml`      | push to `main`, PRs to `main`         | `cargo test` + `cargo build` on Linux/macOS/Windows; lint |
| `security.yml`| push/PR + weekly cron + manual        | `cargo audit` advisory scan                               |
| `release.yml` | push of `v*` tag + manual            | cross-compile 5 targets, checksum, publish GitHub Release |

Conventions:

- All workflows pin actions by major (`@v4`, `@v2`) — Dependabot keeps them
  current.
- All Rust jobs use `Swatinem/rust-cache@v2`.
- All Linux jobs install `libdbus-1-dev pkg-config` before building.
- Lint job runs `cargo fmt --all -- --check` and
  `cargo clippy --all-targets --locked -- -D warnings`.

If you add a new workflow or job, mirror these conventions.

---

## 5. Release process

See [`docs/RELEASE.md`](./RELEASE.md) for the full release checklist. The
short version:

1. Move entries from `## [Unreleased]` to a new `## [X.Y.Z]` section in
   `CHANGELOG.md`; add the release-date.
2. Update the version in `Cargo.toml`.
3. Run `cargo update`, then `cargo build && cargo test && cargo audit`.
4. Commit on `main`: `chore(release): vX.Y.Z`.
5. Tag: `git tag -a vX.Y.Z -m "vX.Y.Z" && git push origin vX.Y.Z`.
6. `release.yml` builds binaries for the five supported targets, generates
   `SHA256SUMS`, and creates a draft-free GitHub Release with generated notes.
7. Verify the release page contains all five archives + `.sha256` files +
   `SHA256SUMS`.

For GA-grade releases, also walk [`docs/GA_READINESS_GATE.md`](./GA_READINESS_GATE.md).

### Versioning

deskup follows [SemVer](https://semver.org/):

- **MAJOR** — breaking CLI changes, config-file format breaks, MSRV bumps that
  drop a stable channel still in widespread use.
- **MINOR** — new commands, new plugins, new flags, MSRV bump within current
  stable range.
- **PATCH** — bug fixes, dependency bumps with no user-visible effect.

Plugin **protocol IDs** are part of the public surface (they're persisted in
user config). Renaming or removing one is a breaking change.

---

## 6. Code-quality gates

Every PR must satisfy (CI enforces all of these):

- `cargo fmt --all -- --check`
- `cargo clippy --all-targets --locked -- -D warnings`
- `cargo test --locked` (unit + e2e) on Linux/macOS/Windows
- `cargo audit` (no new advisories without documented exception)

Locally:

```bash
cargo fmt --all
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo audit
```

---

## 7. Repository housekeeping

- **Branch protection** on `main`: require PR, require CI to pass, require
  branches to be up to date, dismiss stale approvals on new commits.
- **Default reviewers**: at least one maintainer outside the PR author.
- **Stale `copilot/*` branches**: delete after the corresponding PR merges.
- **`docs/` is the source of truth** for protocol and process documentation;
  do not move long-form docs into the GitHub Wiki (the wiki is not
  version-controlled with the code and tends to drift).
- **Captures** (`captures/` and `captures/bluetooth/`) are git-ignored; share
  sanitised samples only and document them in `docs/`.

---

## 8. When something goes wrong

| Symptom                                  | First place to look                                           |
| ---------------------------------------- | ------------------------------------------------------------- |
| `cargo audit` flagged a new advisory     | Section 3.2 above                                             |
| Release workflow failed mid-run          | Re-run from `workflow_dispatch`; check artifact upload step   |
| CI passes locally but fails on macOS/Win | Almost always BLE/permissions — escalate, do not bypass       |
| Plugin not picked up by `deskup scan`    | Check `build.rs` output and that `mod.rs` exposes `register`  |
| Notifications stop mid-move              | Add tracing in the handler; check `enable_notifications` race |

For anything not covered here, open a maintainers' discussion thread before
hot-patching.
