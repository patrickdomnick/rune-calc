# GitHub Copilot Instructions

Follow [AGENTS.md](../AGENTS.md) for architecture, lint rules, visual feedback workflow, and Conventional Commits.

- Never use `unsafe`, `unwrap()`, `expect()`, or `panic!()` in `src/`.
- Run `cargo xtask check-all` before finishing changes.
- Re-bless visual baselines with `cargo xtask visual --bless` only when changing the UI intentionally, and inspect the resulting PNGs in `tests/visual/golden/`.
