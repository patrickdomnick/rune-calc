# Contributing

`rune-calc` is designed for a streamlined solo-developer & AI-first workflow with maximum automation.

## Quick Verification

Before opening a PR, run:

```sh
cargo xtask check-all
```

Or individually:

```sh
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo xtask visual --verify
```

## Commit Convention

Use [Conventional Commits](https://www.conventionalcommits.org/) so `release-plz` automatically bumps versions and generates changelogs:

- `feat: ...` — minor version bump
- `fix: ...` — patch version bump
- `feat!: ...` / `BREAKING CHANGE:` — major version bump
- `style: ...`, `perf: ...`, `refactor: ...`, `docs: ...`, `test: ...`, `ci: ...`, `chore: ...`

## Visual Baselines

When intentionally changing the UI, re-bless golden screenshots and inspect them before committing:

```sh
cargo xtask visual --bless
```

Inspect `target/visual-report/index.html` and the PNGs in `tests/visual/golden/`.

## Automation

- PRs with the `automerge` label or opened by `dependabot[bot]` squash-merge automatically once required checks pass.
- Merging to `main` triggers `release-plz`, which maintains a Release PR with updated `CHANGELOG.md` and `Cargo.toml` version.
- Merging the Release PR tags the release, builds Linux/Windows/macOS binaries with SHA-256 checksums and build provenance attestations, and uploads them to the GitHub Release.
