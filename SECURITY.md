# Security Policy

## Supported Versions

This is an experimental open-source CLI. Security fixes are generally applied to:

- The latest release
- The `main` branch

Older releases may not receive patches.

## Reporting a Vulnerability

Please **do not** report security issues in public GitHub issues.

Use GitHub's private vulnerability reporting flow instead:

1. Open the repository's **Security** tab.
2. Click **Report a vulnerability**.
3. Include reproduction steps, affected versions/commit, impact, and any proposed remediation.

If private reporting is unavailable, open a minimal public issue requesting a secure contact channel without disclosing exploit details.

## Security Maintenance Baseline

This repository runs automated dependency advisory checks (`cargo-audit`) in GitHub Actions on:

- Pushes to `main`
- Pull requests targeting `main`
- A weekly schedule

No advisory exceptions are currently configured. If a future advisory needs to be temporarily ignored, document it here with the RUSTSEC ID, rationale, affected dependency path, and the planned remediation.
