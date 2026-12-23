# AGENTS.md — AI-First Developer Guide for `rune-calc`

`rune-calc` is a native, GPU-rendered Rust calculator built on [`anomalyco/rune`](https://github.com/anomalyco/rune) with a zero-maintenance, automated solo-developer workflow.

## Exact Commands

```sh
# Fast verification (recommended before every commit)
cargo xtask check-all

# Individual checks
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# Visual E2E & filmstrip generation
cargo xtask visual --verify          # compare against tests/visual/golden/
cargo xtask visual --bless           # re-capture and update golden baselines + docs/screenshots/

# Interactive development (watch-and-restart on Windows; hot-patch on macOS/Linux with dx)
rune dev

# Run headless single snapshot / element tree dump
cargo run --features tooling -- --scene scientific --size 580x700 --scale 2 --settle --snap out.png --tree tree.json
```

## Architecture

- `src/engine.rs` — Pure-Rust calculator engine (`CalcEngine`): recursive-descent expression parser, scientific functions, IEEE-754 drift normalization, memory register (`MC`/`MR`/`M+`/`M-`), capped history tape (`100`), undo/redo (`50`), and deterministic `CalcAction` reducer.
- `src/theme.rs` — Three perceptual OKLCH themes (`Obsidian`, `Porcelain`, `Braun` ET66 homage).
- `src/state.rs` — `AppState`, clipboard copy flash timer, and the 6 deterministic `SCENES`.
- `src/view.rs` — Declarative Rune UI with spring motion, gradient bezels, continuous corners, active operator ring, adaptive tabular monospace readout, and full ARIA roles/labels.
- `src/input.rs` — Global keyboard shortcut handler and zero-work-at-rest `poll` hook.
- `src/app.rs` — Shared `AppSpec` builder used by `main.rs`, tests, and headless snapshots.
- `tests/engine_tests.rs` — Layer 1: engine precision, precedence, edge cases, and recovery tests.
- `tests/ui_e2e.rs` — Layer 2: headless `rune::Runtime` pointer/keyboard E2E, geometry non-overlap invariant checks, accessibility tree checks, and spring settle tests across every scene.
- `tests/e2e/scripts/*.json` — Layer 3: scripted input journeys replayed with `--script`, `--strip`, `--snap`, and `--tree`.
- `xtask/` — Pure-Rust visual regression runner that generates `target/visual-report/index.html` and `summary.md`.

## Mandatory Visual Feedback Loop

Whenever you modify `src/view.rs` or `src/theme.rs`:

1. Run `cargo xtask visual --bless` (or `--verify` if visual output should not change).
2. Inspect the generated PNGs in `target/visual-report/images/` and `docs/screenshots/` visually before committing.
3. Verify `cargo xtask check-all` exits `0`.

## Strict Boundaries

- **No `unsafe` code:** `#![forbid(unsafe_code)]` is enforced workspace-wide.
- **No panics in `src/`:** `unwrap()`, `expect()`, and `panic!()` are denied by Clippy in production code (allowed only inside `tests/` and `xtask/`).
- **Keep `El` defaults in mind:** Rune defaults to `flex-shrink: 0`; always use `.shrink()` / `.truncate()` / `.truncate_head()` where overflow is possible, and `.min_h(0.0)` on flex ancestors of `.scroll(...)`.
- **Use `justify_end()` on containers** to right-align text (`El::align` applies only to text nodes).
- **Never commit `target/`** or temporary `*.actual.png` / `*.diff.png` files; only commit golden baselines under `tests/visual/golden/` and curated README screenshots under `docs/screenshots/`.
- **Conventional Commits required:** `feat:`, `fix:`, `perf:`, `style:`, `refactor:`, `docs:`, `test:`, `ci:`, `chore:`.

## Zero-Maintenance Automation

- **Dependabot** opens grouped weekly Cargo updates and monthly GitHub Actions updates with the `automerge` label.
- **Auto-Merge** enables squash auto-merge on Dependabot PRs and any PR labeled `automerge` once all required status checks pass.
- **CI** runs formatting, Clippy, `typos`, `actionlint`, cross-platform tests (Ubuntu + Windows), and headless Visual E2E with PR comments and HTML report artifacts.
- **Security** runs `cargo-deny`, CodeQL (Rust), Dependency Review, and TruffleHog secret scanning.
- **Release** runs `release-plz` on `main` to maintain a Release PR (`CHANGELOG.md` + version bump) and, once merged, tags the release, builds Linux/Windows/macOS binaries with SHA-256 checksums and build provenance attestations, and uploads them to the GitHub Release.
