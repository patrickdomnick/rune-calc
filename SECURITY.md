# Security Policy

## Supported Versions

Only the latest release on `main` receives security updates. Dependabot keeps Cargo dependencies and GitHub Actions updated automatically.

## Reporting a Vulnerability

Please report security vulnerabilities privately via [GitHub Security Advisories](https://github.com/patrickdomnick/rune-calc/security/advisories/new). Do not open a public issue for security reports.

## Security Guarantees

- `#![forbid(unsafe_code)]` enforced across the entire workspace.
- Zero `unwrap()`, `expect()`, or `panic!()` in production code (enforced by Clippy).
- Automated checks on every PR and weekly schedule:
  - `cargo-deny` (advisories, licenses, bans, source allowlists)
  - GitHub CodeQL static analysis for Rust
  - Dependency Review on pull requests
  - TruffleHog secret scanning
  - GitHub Build Provenance Attestations on every release artifact
