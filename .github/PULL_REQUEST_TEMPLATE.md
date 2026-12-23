## Summary

<!-- Briefly describe what changed and why. Use a Conventional Commit PR title (`feat:`, `fix:`, etc.). -->

## Checklist

- [ ] `cargo fmt --check` and `cargo clippy --workspace --all-targets -- -D warnings` pass
- [ ] `cargo test --workspace` passes
- [ ] `cargo xtask visual --verify` passes (or baselines updated via `cargo xtask visual --bless` and reviewed)
- [ ] No `unsafe`, `unwrap()`, `expect()`, or `panic!()` added in `src/`
