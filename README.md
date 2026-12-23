# rune-calc

[![CI](https://github.com/patrickdomnick/rune-calc/actions/workflows/ci.yml/badge.svg)](https://github.com/patrickdomnick/rune-calc/actions/workflows/ci.yml)
[![Security](https://github.com/patrickdomnick/rune-calc/actions/workflows/security.yml/badge.svg)](https://github.com/patrickdomnick/rune-calc/actions/workflows/security.yml)
[![Release](https://github.com/patrickdomnick/rune-calc/actions/workflows/release.yml/badge.svg)](https://github.com/patrickdomnick/rune-calc/actions/workflows/release.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-amber.svg)](LICENSE)

A polished, native GPU-rendered calculator built with **Rust** and **[Rune](https://github.com/anomalyco/rune)** — featuring perceptual OKLCH themes, analytic spring physics, scientific expression evaluation with live preview, a 3-layer E2E & visual regression framework, and zero-maintenance CI/CD automation.

## Showcase

| Obsidian (Default) | Live Expression Preview | Porcelain (Light) |
| :---: | :---: | :---: |
| ![Obsidian theme](docs/screenshots/default.png) | ![Expression preview](docs/screenshots/expression.png) | ![Porcelain theme](docs/screenshots/light.png) |

| Scientific Mode | Braun ET66 Homage | History Tape |
| :---: | :---: | :---: |
| ![Scientific mode](docs/screenshots/scientific.png) | ![Braun theme](docs/screenshots/braun.png) | ![History tape](docs/screenshots/history.png) |

### Scripted E2E Animation Filmstrip

`42 × 1.5 = 63` replayed headlessly through Rune's virtual clock and pointer driver:

![Arithmetic E2E filmstrip](docs/screenshots/arithmetic_flow_strip.png)

## Features

- **Precision expression engine** with full operator precedence, nested parentheses, implicit multiplication (`2π`, `3(4+5)`), live pre-evaluation preview, repeat `=`, and floating-point drift normalization (`0.1 + 0.2 = 0.3`, `sin(30°) = 0.5`).
- **Standard & Scientific modes**: `sin`, `cos`, `tan`, `ln`, `log`, `√`, `xʸ`, `x²`, `1/x`, `n!`, `eˣ`, `|x|`, `π`, `e`, and `DEG`/`RAD` switching.
- **Memory & History**: `MC`, `MR`, `M+`, `M−` register with status indicator, scrollable clickable History Tape (up to 100 entries), and 50-step Undo/Redo.
- **3 Curated OKLCH Themes**: **Obsidian** (dark glass + amber), **Porcelain** (crisp studio light + cobalt), and **Braun** (Dieter Rams ET66 industrial homage).
- **Zero `unsafe` & zero panics**: `#![forbid(unsafe_code)]` with Clippy `unwrap_used`, `expect_used`, and `panic` denied across production code.
- **Full Accessibility**: semantic roles, accessible labels on every control, live status readout, and keyboard focus rings.

## Keyboard Shortcuts

| Key | Action |
| --- | --- |
| `0`–`9`, `.`, `+`, `-`, `*`, `/`, `^`, `(`, `)`, `%`, `!` | Enter expression tokens |
| `Enter` / `=` | Evaluate (repeat last op when pressed again) |
| `Backspace` | Delete character or entire function token |
| `Escape` / `Delete` | Clear display |
| `Ctrl+C` / `⌘C` | Copy result with transient feedback badge |
| `Ctrl+Z` / `Ctrl+Shift+Z` | Undo / Redo |
| `S` | Toggle Standard / Scientific mode |
| `H` | Toggle History Tape drawer |
| `T` | Cycle theme (Obsidian → Porcelain → Braun) |
| `D` | Toggle `DEG` / `RAD` |
| `P` | Insert `π` |

## 3-Layer E2E & Visual Testing

1. **Engine unit tests** (`tests/engine_tests.rs`): math precision, precedence, errors, memory, undo/redo, formatting.
2. **Headless UI E2E tests** (`tests/ui_e2e.rs`): pointer & keyboard flows via `rune::Runtime`, zero-overlap geometry invariants, accessibility checks, and spring settle tests across all 6 scenes.
3. **Visual regression & filmstrips** (`cargo xtask visual`): captures high-DPI PNGs, replays scripted JSON journeys, writes magenta pixel diffs, builds an interactive HTML dashboard (`target/visual-report/index.html`), and posts a sticky report comment on every PR.

```sh
cargo xtask check-all        # fmt + clippy + rune pin check + tests + visual verify
cargo xtask visual --verify  # compare against golden baselines
cargo xtask visual --bless   # update golden baselines & README screenshots
```

## Zero-Maintenance Automation Architecture

```mermaid
flowchart LR
  Dev["AI Agent / Solo Dev"] -->|"Conventional Commit PR"| CI["CI: fmt, clippy, typos, actionlint, tests, Visual E2E"]
  Bot["Dependabot (weekly/monthly)"] -->|"Grouped PR + automerge"| CI
  CI --> Sec["Security: cargo-deny, CodeQL (Rust), Dep Review, TruffleHog"]
  Sec -->|"All checks green"| AM["Auto-Merge (squash)"]
  AM --> Main["main branch (protected by Ruleset)"]
  Main --> RP["release-plz (CHANGELOG + version PR)"]
  RP -->|"Release PR merged"| Rel["Tag + GitHub Release"]
  Rel --> Build["Matrix Builds: Linux, Windows, macOS + SHA-256 + Provenance Attestation"]
```

## Development

```sh
rune dev      # Launch with live watch-and-restart
cargo run     # Run desktop app directly
```

See [AGENTS.md](AGENTS.md) for the AI-first workflow and [CONTRIBUTING.md](CONTRIBUTING.md) for contribution standards.

## License

MIT © 2026 [Patrick Domnick](https://github.com/patrickdomnick)
