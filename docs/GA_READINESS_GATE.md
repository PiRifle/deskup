# GA Readiness Gate (Production Open-Source CLI)

Use this checklist as the **single release gate** for a General Availability (GA) release.
If any required criterion fails, the release is blocked.

Scope: `ergomate-cli` tagged stable releases (for example `v1.0.0` and later stable majors/minors).

## How to use this gate

1. For each criterion, record evidence (link to PR, workflow run, commit, or command output).
2. Mark each line PASS or FAIL.
3. Complete the sign-off section.
4. Apply the gate rule:
   - **PASS** only if all required criteria are PASS and all required sign-offs are present.
   - **FAIL** if any required criterion is FAIL/missing evidence or any sign-off is missing.

---

## 1) UX / CLI contract readiness

| ID | Required criterion | Pass condition | Repo source(s) | Status | Evidence |
|---|---|---|---|---|---|
| UX-1 | CLI command surface is stable and documented | `ergomate [scan\|height\|preset\|status]` and global flags in `src/main.rs` match README Usage/Examples | `src/main.rs`, `README.md` | ☐ PASS ☐ FAIL | |
| UX-2 | Script-safe behavior is available and preserved | `ergomate scan --no-prompt` works and remains documented for non-interactive use | `src/main.rs`, `README.md` | ☐ PASS ☐ FAIL | |
| UX-3 | Machine-readable outputs are preserved | `status --json` and `preset list --json` behavior remains backward-compatible for same major version | `src/main.rs`, `README.md`, `src/command/preset.rs` | ☐ PASS ☐ FAIL | |
| UX-4 | Input validation contract is explicit | Invalid height/preset inputs fail with actionable errors; parser/validator tests pass | `src/main.rs`, `src/command/height_util.rs`, `src/command/preset.rs` | ☐ PASS ☐ FAIL | |
| UX-5 | GA messaging is accurate | README/disclaimer/support text does not conflict with a production GA claim | `README.md` | ☐ PASS ☐ FAIL | |

## 2) Reliability / runtime readiness

| ID | Required criterion | Pass condition | Repo source(s) | Status | Evidence |
|---|---|---|---|---|---|
| REL-1 | Height safety bounds enforced | Runtime rejects non-finite, non-positive, and unrepresentable heights | `src/command/height_util.rs` | ☐ PASS ☐ FAIL | |
| REL-2 | Graceful interruption behavior works | Ctrl+C interruption path executes cleanly and reports interruption | `src/command/height_util.rs`, `README.md` | ☐ PASS ☐ FAIL | |
| REL-3 | Persistent config compatibility is maintained | Config/preset schema versioning and legacy load paths pass tests | `src/config.rs`, `src/command/preset.rs` | ☐ PASS ☐ FAIL | |
| REL-4 | Cross-platform runtime confidence | CI test job passes on Linux, macOS, and Windows for release candidate commit | `.github/workflows/ci.yml` | ☐ PASS ☐ FAIL | |

## 3) Test / CI readiness

| ID | Required criterion | Pass condition | Repo source(s) | Status | Evidence |
|---|---|---|---|---|---|
| CI-1 | Local validation is clean | `cargo fmt --all -- --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked`, and `cargo build --locked` succeed on release candidate | `docs/DEVELOPMENT.md`, `.github/workflows/ci.yml` | ☐ PASS ☐ FAIL | |
| CI-2 | CI workflow is green | Latest CI run for candidate commit has passing `Test` and `Lint` jobs | `.github/workflows/ci.yml` | ☐ PASS ☐ FAIL | |
| CI-3 | Core contract tests are present and passing | CLI parse, protocol frame, config schema, and preset schema tests pass | `src/main.rs`, `src/protocol/frames.rs`, `src/config.rs`, `src/command/preset.rs` | ☐ PASS ☐ FAIL | |

## 4) Packaging / release readiness

| ID | Required criterion | Pass condition | Repo source(s) | Status | Evidence |
|---|---|---|---|---|---|
| PKG-1 | Version + changelog prepared | `Cargo.toml` version and `CHANGELOG.md` are updated for the release | `Cargo.toml`, `CHANGELOG.md`, `docs/RELEASE.md` | ☐ PASS ☐ FAIL | |
| PKG-2 | Tagged release automation succeeds | Tag `v*` triggers release workflow successfully | `.github/workflows/release.yml` | ☐ PASS ☐ FAIL | |
| PKG-3 | All expected artifacts are published | Release contains exactly 5 platform archives (`linux x86_64/aarch64`, `macos x86_64/aarch64`, `windows x86_64`) | `.github/workflows/release.yml`, `README.md`, `docs/RELEASE.md` | ☐ PASS ☐ FAIL | |
| PKG-4 | Checksums are complete and verified | `SHA256SUMS` and per-archive `.sha256` files are attached and verification succeeds | `.github/workflows/release.yml`, `README.md`, `docs/RELEASE.md` | ☐ PASS ☐ FAIL | |

## 5) Security / supply-chain readiness

| ID | Required criterion | Pass condition | Repo source(s) | Status | Evidence |
|---|---|---|---|---|---|
| SEC-1 | Dependency advisory scanning passes | Security workflow (`cargo-audit`) is green for candidate commit or latest main before tag | `.github/workflows/security.yml`, `SECURITY.md` | ☐ PASS ☐ FAIL | |
| SEC-2 | Reproducible dependency set is enforced | `Cargo.lock` is committed and CI/release uses `--locked` | `Cargo.lock`, `.github/workflows/ci.yml`, `.github/workflows/release.yml` | ☐ PASS ☐ FAIL | |
| SEC-3 | Vulnerability disclosure path is live | SECURITY.md private reporting guidance is present and accurate | `SECURITY.md` | ☐ PASS ☐ FAIL | |
| SEC-4 | Release integrity assets are present | Published artifacts include checksum manifest and per-file checksums | `.github/workflows/release.yml`, `docs/RELEASE.md` | ☐ PASS ☐ FAIL | |

## 6) Support / maintenance readiness

| ID | Required criterion | Pass condition | Repo source(s) | Status | Evidence |
|---|---|---|---|---|---|
| SUP-1 | User support entry points are available | Bug + feature issue templates are present and usable | `.github/ISSUE_TEMPLATE/bug_report.md`, `.github/ISSUE_TEMPLATE/feature_request.md` | ☐ PASS ☐ FAIL | |
| SUP-2 | Support scope is documented | README Support Policy describes target users, supported artifacts, and compatibility expectations | `README.md` | ☐ PASS ☐ FAIL | |
| SUP-3 | Release process is documented and maintainable | Maintainers can follow documented version/tag/release steps | `docs/RELEASE.md` | ☐ PASS ☐ FAIL | |
| SUP-4 | SemVer intent is documented | Versioning rules for breaking/non-breaking changes are documented | `docs/RELEASE.md` | ☐ PASS ☐ FAIL | |

---

## Final gate decision (explicit pass/fail)

- **Gate result:** ☐ PASS (approved for GA release) ☐ FAIL (release blocked)
- Release version:
- Release commit SHA:
- Tag:
- Decision date:
- Blocking criteria (if FAIL):

### Required sign-off

All required approvers must sign. One person may hold multiple roles only if explicitly noted.

| Role | GitHub handle / name | Decision (Approve / Reject) | Date | Notes |
|---|---|---|---|---|
| Release owner |  |  |  |  |
| QA/CI owner |  |  |  |  |
| Security owner |  |  |  |  |
| Maintainer of record |  |  |  |  |

